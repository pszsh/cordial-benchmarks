use std::hint::black_box;

use super::{clip_u8, Draw, Fold, SETS};
use crate::number::Whole;

const W: usize = 16;
const H: usize = 16;
const SRC_STRIDE: usize = 32;
const SRC_ROWS: usize = H + 1;
const MID: usize = 128 * 129;

#[inline(always)]
fn filter_bilin<N: Whole>(a: N, b: N, mxy: N) -> N {
    N::of(16) * a + mxy * (b - a)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn put_bilin<N: Whole>(
    dst: &mut [N],
    dst_stride: usize,
    src: &[N],
    src_stride: usize,
    w: usize,
    h: usize,
    mx: N,
    my: N,
    mid: &mut [N; MID],
) {
    let intermediate_bits = 4;
    let intermediate_rnd = (N::of(1) << intermediate_bits) >> 1;
    match (mx != N::of(0), my != N::of(0)) {
        (true, true) => {
            let sh = 4 - intermediate_bits;
            for y in 0..h + 1 {
                let row = &src[y * src_stride..][..w + 1];
                let mid = &mut mid[y * 128..][..w];
                for ((m, &a), &b) in mid.iter_mut().zip(&row[..w]).zip(&row[1..]) {
                    *m = (filter_bilin(a, b, mx) + ((N::of(1) << sh) >> 1)) >> sh;
                }
            }
            let sh = 4 + intermediate_bits;
            for y in 0..h {
                let dst = &mut dst[y * dst_stride..][..w];
                let above = &mid[y * 128..][..w];
                let below = &mid[(y + 1) * 128..][..w];
                for ((d, &a), &b) in dst.iter_mut().zip(above).zip(below) {
                    *d = clip_u8((filter_bilin(a, b, my) + ((N::of(1) << sh) >> 1)) >> sh);
                }
            }
        }
        (true, false) => {
            let sh = 4 - intermediate_bits;
            for y in 0..h {
                let row = &src[y * src_stride..][..w + 1];
                let dst = &mut dst[y * dst_stride..][..w];
                for ((d, &a), &b) in dst.iter_mut().zip(&row[..w]).zip(&row[1..]) {
                    let px = (filter_bilin(a, b, mx) + ((N::of(1) << sh) >> 1)) >> sh;
                    *d = clip_u8((px + intermediate_rnd) >> intermediate_bits);
                }
            }
        }
        (false, true) => {
            for y in 0..h {
                let above = &src[y * src_stride..][..w];
                let below = &src[(y + 1) * src_stride..][..w];
                let dst = &mut dst[y * dst_stride..][..w];
                for ((d, &a), &b) in dst.iter_mut().zip(above).zip(below) {
                    *d = clip_u8((filter_bilin(a, b, my) + N::of(8)) >> 4);
                }
            }
        }
        (false, false) => {
            for y in 0..h {
                dst[y * dst_stride..][..w].copy_from_slice(&src[y * src_stride..][..w]);
            }
        }
    }
}

type Kernel<N> = fn(&mut [N], usize, &[N], usize, usize, usize, N, N, &mut [N; MID]);

pub(crate) fn run(calls: usize) -> Vec<u8> {
    let mut draw = Draw::new();
    let mut src = vec![[0i64; SRC_ROWS * SRC_STRIDE]; SETS];
    let mut mx = [0i64; SETS];
    let mut my = [0i64; SETS];
    let mut dst = vec![[0i64; W * H]; SETS];
    for s in 0..SETS {
        for p in src[s].iter_mut() {
            *p = (draw.next() % 256) as i64;
        }
        mx[s] = (draw.next() % 15 + 1) as i64;
        my[s] = (draw.next() % 15 + 1) as i64;
    }
    let mut mid = Box::new([0i64; MID]);
    let kernel = black_box(put_bilin::<i64> as Kernel<i64>);
    for c in 0..calls {
        let s = c % SETS;
        kernel(&mut dst[s], W, &src[s], SRC_STRIDE, W, H, mx[s], my[s], &mut mid);
    }
    let mut fold = Fold::new();
    for block in &dst {
        for &v in block {
            fold.add(v as i32);
        }
    }
    fold.shown()
}
