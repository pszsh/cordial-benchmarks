use super::ipred::{self, Z_ANGLES};
use super::tables::DR_INTRA_DERIVATIVE;
use super::Draw;
use crate::number::Whole;

const TOPLEFT: usize = 64;

ipred::edge_filters!();

#[allow(clippy::too_many_arguments)]
pub(crate) fn ipred_z2<N: Whole>(
    dst: &mut [N],
    stride: usize,
    edges: &[N],
    tl: usize,
    width: usize,
    height: usize,
    angle: N,
    max_width: usize,
    max_height: usize,
) {
    let (zero, one) = (N::of(0), N::of(1));
    let is_sm = (angle >> 9) & one != zero;
    let enable_intra_edge_filter = angle >> 10 != zero;
    let angle = angle & N::of(511);
    assert!(angle > N::of(90) && angle < N::of(180));
    let (w, h) = (N::of(width as i64), N::of(height as i64));
    let mut dy = N::of(DR_INTRA_DERIVATIVE[((angle - N::of(90)) >> 1).whole() as usize] as i64);
    let mut dx = N::of(DR_INTRA_DERIVATIVE[((N::of(180) - angle) >> 1).whole() as usize] as i64);
    let upsample_left = enable_intra_edge_filter && get_upsample(w + h, N::of(180) - angle, is_sm);
    let upsample_above = enable_intra_edge_filter && get_upsample(w + h, angle - N::of(90), is_sm);
    let mut edge = [zero; 64 + 64 + 1];
    if upsample_above {
        upsample_edge(&mut edge[TOPLEFT..], w + one, &edges[tl..][..width + 1], zero);
        dx = dx << 1;
    } else {
        let filter_strength = if enable_intra_edge_filter { get_filter_strength(w + h, angle - N::of(90), is_sm) } else { zero };
        if filter_strength != zero {
            filter_edge(&mut edge[TOPLEFT + 1..], w, zero, N::of(max_width as i64), &edges[tl..][..width + 1], -one, filter_strength);
        } else {
            edge[TOPLEFT + 1..][..width].copy_from_slice(&edges[tl + 1..][..width]);
        }
    }
    if upsample_left {
        upsample_edge(&mut edge[TOPLEFT - 2 * height..], h + one, &edges[tl - height..][..height + 1], zero);
        dy = dy << 1;
    } else {
        let filter_strength = if enable_intra_edge_filter { get_filter_strength(w + h, N::of(180) - angle, is_sm) } else { zero };
        if filter_strength != zero {
            filter_edge(&mut edge[TOPLEFT - height..], h, h - N::of(max_height as i64), h, &edges[tl - height..][..height + 1], zero, filter_strength);
        } else {
            edge[TOPLEFT - height..TOPLEFT].copy_from_slice(&edges[tl - height..tl]);
        }
    }
    edge[TOPLEFT] = edges[tl];
    let base_inc_x = 1 + upsample_above as usize;
    let left = N::of(TOPLEFT as i64) - (one + N::of(upsample_left as i64));
    let top = &edge[TOPLEFT..];
    let mut xpos = ((one + N::of(upsample_above as i64)) << 6) - dx;
    for y in 0..height {
        let base_x = xpos >> 6;
        let frac_x = xpos & N::of(0x3E);
        let dst = &mut dst[y * stride..][..width];
        let split = if base_x >= zero { 0 } else { ((-base_x).whole() as usize).div_ceil(base_inc_x).min(width) };
        let (from_left, from_top) = dst.split_at_mut(split);
        let mut ypos = (N::of(y as i64) << (6 + upsample_left as u32)) - dy;
        for d in from_left {
            let base_y = ypos >> 6;
            assert!(base_y >= -(one + N::of(upsample_left as i64)));
            let frac_y = ypos & N::of(0x3E);
            let at = (left - base_y).whole() as usize;
            *d = (edge[at] * (N::of(64) - frac_y) + edge[at - 1] * frac_y + N::of(32)) >> 6;
            ypos -= dy;
        }
        if let Some(last) = from_top.len().checked_sub(1) {
            let start = (base_x + N::of((base_inc_x * split) as i64)).whole() as usize;
            let row = &top[start..][..last * base_inc_x + 2];
            let blend = |a: N, b: N| (a * (N::of(64) - frac_x) + b * frac_x + N::of(32)) >> 6;
            match upsample_above {
                false => from_top.iter_mut().zip(row.windows(2)).for_each(|(d, p)| *d = blend(p[0], p[1])),
                true => from_top.iter_mut().zip(row.as_chunks::<2>().0).for_each(|(d, p)| *d = blend(p[0], p[1])),
            }
        }
        xpos -= dx;
    }
}

fn z2_angle(draw: &mut Draw) -> i32 {
    let angle = 90 + Z_ANGLES[(draw.next() % 27) as usize];
    angle | (draw.next() & 0x600)
}

pub(crate) fn run(calls: usize) -> Vec<u8> {
    ipred::run(ipred_z2::<i64>, z2_angle, calls)
}
