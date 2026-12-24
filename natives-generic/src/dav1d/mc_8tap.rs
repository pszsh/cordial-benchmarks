use std::hint::black_box;

use super::tables::MC_SUBPEL_FILTERS;
use super::{clip_u8, Draw, Fold, SETS};
use crate::number::Whole;

const W: usize = 16;
const H: usize = 16;
const SRC_STRIDE: usize = 32;
const SRC_ROWS: usize = H + 7;
const MID: usize = 128 * 135;

#[inline(always)]
fn taps8<N: Whole>(f: &[i8; 8], px: [N; 8]) -> N {
    let mut sum = N::of(0);
    for (&tap, p) in f.iter().zip(px) {
        sum += N::of(tap as i64) * p;
    }
    sum
}

#[inline(always)]
fn rows<T: Copy>(buf: &[T], at: usize, stride: usize, w: usize) -> [&[T]; 8] {
    [
        &buf[at..][..w],
        &buf[at + stride..][..w],
        &buf[at + 2 * stride..][..w],
        &buf[at + 3 * stride..][..w],
        &buf[at + 4 * stride..][..w],
        &buf[at + 5 * stride..][..w],
        &buf[at + 6 * stride..][..w],
        &buf[at + 7 * stride..][..w],
    ]
}

#[inline(always)]
fn column<N: Whole>(rows: &[&[N]; 8], x: usize) -> [N; 8] {
    [
        rows[0][x],
        rows[1][x],
        rows[2][x],
        rows[3][x],
        rows[4][x],
        rows[5][x],
        rows[6][x],
        rows[7][x],
    ]
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn put_8tap<N: Whole>(
    dst: &mut [N],
    dst_stride: usize,
    src: &[N],
    src_at: usize,
    src_stride: usize,
    w: usize,
    h: usize,
    mx: usize,
    my: usize,
    filter_type: usize,
    mid: &mut [N; MID],
) {
    let intermediate_bits = 4;
    let intermediate_rnd = N::of(32) + ((N::of(1) << (6 - intermediate_bits)) >> 1);
    let fh = (mx != 0).then(|| match w > 4 {
        true => &MC_SUBPEL_FILTERS[filter_type & 3][mx - 1],
        false => &MC_SUBPEL_FILTERS[3 + (filter_type & 1)][mx - 1],
    });
    let fv = (my != 0).then(|| match h > 4 {
        true => &MC_SUBPEL_FILTERS[filter_type >> 2][my - 1],
        false => &MC_SUBPEL_FILTERS[3 + ((filter_type >> 2) & 1)][my - 1],
    });
    match (fh, fv) {
        (Some(fh), Some(fv)) => {
            let sh = 6 - intermediate_bits;
            for y in 0..h + 7 {
                let taps = rows(src, src_at + y * src_stride - 3 * src_stride - 3, 1, w);
                let mid = &mut mid[y * 128..][..w];
                for (m, x) in mid.iter_mut().zip(0..w) {
                    *m = (taps8(fh, column(&taps, x)) + ((N::of(1) << sh) >> 1)) >> sh;
                }
            }
            let sh = 6 + intermediate_bits;
            for y in 0..h {
                let dst = &mut dst[y * dst_stride..][..w];
                let rows = rows(&mid[..], y * 128, 128, w);
                for (x, d) in dst.iter_mut().enumerate() {
                    *d = clip_u8((taps8(fv, column(&rows, x)) + ((N::of(1) << sh) >> 1)) >> sh);
                }
            }
        }
        (Some(fh), None) => {
            for y in 0..h {
                let taps = rows(src, src_at + y * src_stride - 3, 1, w);
                let dst = &mut dst[y * dst_stride..][..w];
                for (x, d) in dst.iter_mut().enumerate() {
                    *d = clip_u8((taps8(fh, column(&taps, x)) + intermediate_rnd) >> 6);
                }
            }
        }
        (None, Some(fv)) => {
            for y in 0..h {
                let dst = &mut dst[y * dst_stride..][..w];
                let rows = rows(src, src_at + y * src_stride - 3 * src_stride, src_stride, w);
                for (x, d) in dst.iter_mut().enumerate() {
                    *d = clip_u8((taps8(fv, column(&rows, x)) + N::of(32)) >> 6);
                }
            }
        }
        (None, None) => {
            for y in 0..h {
                dst[y * dst_stride..][..w].copy_from_slice(&src[src_at + y * src_stride..][..w]);
            }
        }
    }
}

type Kernel<N> = fn(&mut [N], usize, &[N], usize, usize, usize, usize, usize, usize, usize, &mut [N; MID]);

pub(crate) fn run(calls: usize) -> Vec<u8> {
    let mut draw = Draw::new();
    let mut src = vec![[0i64; SRC_ROWS * SRC_STRIDE]; SETS];
    let mut mx = [0usize; SETS];
    let mut my = [0usize; SETS];
    let mut dst = vec![[0i64; W * H]; SETS];
    for s in 0..SETS {
        for p in src[s].iter_mut() {
            *p = (draw.next() % 256) as i64;
        }
        mx[s] = (draw.next() % 15 + 1) as usize;
        my[s] = (draw.next() % 15 + 1) as usize;
    }
    let mut mid = Box::new([0i64; MID]);
    let kernel = black_box(put_8tap::<i64> as Kernel<i64>);
    for c in 0..calls {
        let s = c % SETS;
        kernel(&mut dst[s], W, &src[s], 3 * SRC_STRIDE + 3, SRC_STRIDE, W, H, mx[s], my[s], 0, &mut mid);
    }
    let mut fold = Fold::new();
    for block in &dst {
        for &v in block {
            fold.add(v as i32);
        }
    }
    fold.shown()
}
