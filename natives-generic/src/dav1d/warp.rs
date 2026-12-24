use std::hint::black_box;

use super::tables::MC_WARP_FILTER;
use super::{clip_u8, Draw, Fold, SETS};
use crate::number::Whole;

const SRC_STRIDE: usize = 15;

#[inline(always)]
fn taps8<N: Whole>(f: &[i8; 8], px: &[N; 8]) -> N {
    let mut sum = N::of(0);
    for (&tap, &p) in f.iter().zip(px) {
        sum += N::of(tap as i64) * p;
    }
    sum
}

#[inline(always)]
fn filter<N: Whole>(position: N) -> &'static [i8; 8] {
    &MC_WARP_FILTER[(N::of(64) + ((position + N::of(512)) >> 10)).whole() as usize]
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn warp_affine_8x8<N: Whole>(
    dst: &mut [N],
    dst_stride: usize,
    src: &[N],
    src_at: usize,
    src_stride: usize,
    abcd: &[N; 4],
    mut mx: N,
    mut my: N,
) {
    let intermediate_bits = 4;
    let mut mid = [N::of(0); 15 * 8];
    let sh = 7 - intermediate_bits;
    for (y, mid) in mid.as_chunks_mut::<8>().0.iter_mut().enumerate() {
        let row = &src[src_at + y * src_stride - 3 * src_stride - 3..][..15];
        let mut tmx = mx;
        for (m, px) in mid.iter_mut().zip(row.windows(8)) {
            let px: &[N; 8] = px.try_into().expect("a window holds eight pixels");
            *m = (taps8(filter(tmx), px) + ((N::of(1) << sh) >> 1)) >> sh;
            tmx += abcd[0];
        }
        mx += abcd[1];
    }
    let sh = 7 + intermediate_bits;
    for y in 0..8 {
        let dst = &mut dst[y * dst_stride..][..8];
        let mut tmy = my;
        for (x, d) in dst.iter_mut().enumerate() {
            let f = filter(tmy);
            let mut sum = N::of(0);
            for (k, &tap) in f.iter().enumerate() {
                sum += N::of(tap as i64) * mid[(y + k) * 8 + x];
            }
            *d = clip_u8((sum + ((N::of(1) << sh) >> 1)) >> sh);
            tmy += abcd[2];
        }
        my += abcd[3];
    }
}

type Kernel<N> = fn(&mut [N], usize, &[N], usize, usize, &[N; 4], N, N);

pub(crate) fn run(calls: usize) -> Vec<u8> {
    let mut draw = Draw::new();
    let mut src = vec![[0i64; 15 * 15]; SETS];
    let mut abcd = [[0i64; 4]; SETS];
    let mut mx = [0i64; SETS];
    let mut my = [0i64; SETS];
    let mut dst = vec![[0i64; 8 * 8]; SETS];
    for s in 0..SETS {
        mx[s] = (draw.next() % 8192 - 2560) as i64;
        my[s] = (draw.next() % 8192 - 2560) as i64;
        for a in abcd[s].iter_mut() {
            *a = (draw.next() % 8192 - 2560) as i64;
        }
        for p in src[s].iter_mut() {
            *p = (draw.next() % 256) as i64;
        }
    }
    let kernel = black_box(warp_affine_8x8::<i64> as Kernel<i64>);
    for c in 0..calls {
        let s = c % SETS;
        kernel(&mut dst[s], 8, &src[s], 15 * 3 + 3, SRC_STRIDE, &abcd[s], mx[s], my[s]);
    }
    let mut fold = Fold::new();
    for block in &dst {
        for &v in block {
            fold.add(v as i32);
        }
    }
    fold.shown()
}
