use super::tables::GAUSSIAN_SEQUENCE;
use super::{clip, Draw};
use crate::number::Whole;

pub(crate) const GRAIN_WIDTH: usize = 82;
pub(crate) const GRAIN_HEIGHT: usize = 73;
pub(crate) const SUB_GRAIN_WIDTH: usize = 44;
pub(crate) const SUB_GRAIN_HEIGHT: usize = 38;
pub(crate) const FG_BLOCK_SIZE: usize = 32;
pub(crate) const SCALING_SIZE: usize = 256;

pub(crate) type Grain<N> = [[N; GRAIN_WIDTH]; GRAIN_HEIGHT];

#[derive(Clone, Default)]
pub(crate) struct FilmGrainData {
    pub(crate) seed: u32,
    pub(crate) num_y_points: i32,
    pub(crate) y_points: [[u8; 2]; 14],
    pub(crate) chroma_scaling_from_luma: bool,
    pub(crate) num_uv_points: [i32; 2],
    pub(crate) uv_points: [[[u8; 2]; 10]; 2],
    pub(crate) scaling_shift: u64,
    pub(crate) ar_coeff_lag: i32,
    pub(crate) ar_coeffs_y: [i8; 24],
    pub(crate) ar_coeffs_uv: [[i8; 28]; 2],
    pub(crate) ar_coeff_shift: u64,
    pub(crate) grain_scale_shift: i32,
    pub(crate) uv_mult: [i32; 2],
    pub(crate) uv_luma_mult: [i32; 2],
    pub(crate) uv_offset: [i32; 2],
    pub(crate) overlap_flag: bool,
    pub(crate) clip_to_restricted_range: bool,
}

pub(crate) fn get_random_number<N: Whole>(bits: u32, state: &mut N) -> N {
    let r = *state;
    let bit = (r ^ (r >> 1) ^ (r >> 3) ^ (r >> 12)) & N::of(1);
    *state = (r >> 1) | (bit << 15);
    (*state >> (16 - bits)) & ((N::of(1) << bits) - N::of(1))
}

pub(crate) fn round2<N: Whole>(x: N, shift: u32) -> N {
    (x + ((N::of(1) << shift) >> 1)) >> shift
}

pub(crate) fn generate_grain_y<N: Whole>(buf: &mut Grain<N>, data: &FilmGrainData) {
    let bitdepth_min_8 = 0;
    let mut seed = N::of(data.seed as i64);
    let shift = 4 - bitdepth_min_8 + data.grain_scale_shift;
    let grain_ctr = N::of(128) << bitdepth_min_8 as u32;
    let (grain_min, grain_max) = (-grain_ctr, grain_ctr - N::of(1));
    for row in buf.iter_mut() {
        for g in row.iter_mut() {
            let value = get_random_number(11, &mut seed);
            *g = round2(N::of(GAUSSIAN_SEQUENCE[value.whole() as usize] as i64), shift as u32);
        }
    }
    let ar_pad = 3;
    let ar_lag = data.ar_coeff_lag;
    assert!((0..=ar_pad as i32).contains(&ar_lag));
    let lag = ar_lag as usize;
    for y in ar_pad..GRAIN_HEIGHT {
        for x in ar_pad..GRAIN_WIDTH - ar_pad {
            let mut coeff = &data.ar_coeffs_y[..];
            let mut sum = N::of(0);
            for above in (0..=lag).rev() {
                let taps = if above == 0 { lag } else { 2 * lag + 1 };
                let (row_coeffs, rest) = coeff.split_at(taps);
                for (&c, &g) in row_coeffs.iter().zip(&buf[y - above][x - lag..][..taps]) {
                    sum += N::of(c as i64) * g;
                }
                coeff = rest;
            }
            let grain = buf[y][x] + round2(sum, data.ar_coeff_shift as u32);
            buf[y][x] = clip(grain, grain_min, grain_max);
        }
    }
}

#[inline(never)]
pub(crate) fn generate_grain_uv<N: Whole>(buf: &mut Grain<N>, buf_y: &Grain<N>, data: &FilmGrainData, uv: usize, subx: usize, suby: usize) {
    let bitdepth_min_8 = 0;
    let mut seed = N::of(data.seed as i64) ^ N::of(if uv != 0 { 0x49d8 } else { 0xb524 });
    let shift = 4 - bitdepth_min_8 + data.grain_scale_shift;
    let grain_ctr = N::of(128) << bitdepth_min_8 as u32;
    let (grain_min, grain_max) = (-grain_ctr, grain_ctr - N::of(1));
    let chroma_w = if subx != 0 { SUB_GRAIN_WIDTH } else { GRAIN_WIDTH };
    let chroma_h = if suby != 0 { SUB_GRAIN_HEIGHT } else { GRAIN_HEIGHT };
    for row in &mut buf[..chroma_h] {
        for g in &mut row[..chroma_w] {
            let value = get_random_number(11, &mut seed);
            *g = round2(N::of(GAUSSIAN_SEQUENCE[value.whole() as usize] as i64), shift as u32);
        }
    }
    let ar_pad = 3;
    let ar_lag = data.ar_coeff_lag;
    assert!((0..=ar_pad as i32).contains(&ar_lag));
    let lag = ar_lag as usize;
    for y in ar_pad..chroma_h {
        for x in ar_pad..chroma_w - ar_pad {
            let mut coeff = &data.ar_coeffs_uv[uv][..];
            let mut sum = N::of(0);
            for above in (0..=lag).rev() {
                let taps = if above == 0 { lag } else { 2 * lag + 1 };
                let (row_coeffs, rest) = coeff.split_at(taps);
                for (&c, &g) in row_coeffs.iter().zip(&buf[y - above][x - lag..][..taps]) {
                    sum += N::of(c as i64) * g;
                }
                coeff = rest;
            }
            if data.num_y_points != 0 {
                let luma_x = ((x - ar_pad) << subx) + ar_pad;
                let luma_y = ((y - ar_pad) << suby) + ar_pad;
                let mut luma = N::of(0);
                for row in &buf_y[luma_y..=luma_y + suby] {
                    for &g in &row[luma_x..=luma_x + subx] {
                        luma += g;
                    }
                }
                sum += round2(luma, (subx + suby) as u32) * N::of(coeff[0] as i64);
            }
            let grain = buf[y][x] + round2(sum, data.ar_coeff_shift as u32);
            buf[y][x] = clip(grain, grain_min, grain_max);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn sample_lut<N: Whole>(grain_lut: &Grain<N>, offsets: &[[N; 2]; 2], subx: usize, suby: usize, bx: usize, by: usize, x: usize, y: usize) -> N {
    let randval = offsets[bx][by];
    let offx = 3 + (2 >> subx) * (N::of(3) + (randval >> 4)).whole() as usize;
    let offy = 3 + (2 >> suby) * (N::of(3) + (randval & N::of(0xF))).whole() as usize;
    grain_lut[offy + y + (FG_BLOCK_SIZE >> suby) * by][offx + x + (FG_BLOCK_SIZE >> subx) * bx]
}

pub(crate) fn generate_scaling(points: &[[u8; 2]], scaling: &mut [u8; SCALING_SIZE]) {
    let Some((first, last)) = points.first().zip(points.last()) else {
        scaling.fill(0);
        return;
    };
    scaling[..first[0] as usize].fill(first[1]);
    for pair in points.windows(2) {
        let (bx, by) = (pair[0][0] as i32, pair[0][1] as i32);
        let (ex, ey) = (pair[1][0] as i32, pair[1][1] as i32);
        let dx = ex - bx;
        let dy = ey - by;
        assert!(dx > 0);
        let delta = dy * ((0x10000 + (dx >> 1)) / dx);
        let mut d = 0x8000;
        for s in &mut scaling[bx as usize..ex as usize] {
            *s = (by + (d >> 16)) as u8;
            d += delta;
        }
    }
    scaling[last[0] as usize..].fill(last[1]);
}

pub(crate) fn draw_points(points: &mut [[u8; 2]], scaling: &mut [u8; SCALING_SIZE], draw: &mut Draw) {
    let num = points.len() as i32;
    let pad = 0xff / num;
    for (n, point) in points.iter_mut().enumerate() {
        point[0] = (0xff * n as i32 / num + draw.next() % pad) as u8;
        point[1] = (draw.next() & 0xff) as u8;
    }
    generate_scaling(points, scaling);
}
