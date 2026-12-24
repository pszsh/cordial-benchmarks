use std::hint::black_box;

use super::{clip_u8, Draw, Fold, SETS};
use crate::number::Whole;

const W: usize = 16;
const H: usize = 16;

pub(crate) fn mask<N: Whole>(dst: &mut [N], dst_stride: usize, tmp1: &[N], tmp2: &[N], w: usize, h: usize, mask: &[N]) {
    let intermediate_bits = 4;
    let sh = intermediate_bits + 6;
    let rnd = N::of(32) << intermediate_bits;
    let tmp1 = &tmp1[..w * h];
    let tmp2 = &tmp2[..w * h];
    let mask = &mask[..w * h];
    let rows = tmp1.chunks_exact(w).zip(tmp2.chunks_exact(w)).zip(mask.chunks_exact(w));
    for (y, ((tmp1, tmp2), mask)) in rows.enumerate() {
        let dst = &mut dst[y * dst_stride..][..w];
        for (((d, &a), &b), &m) in dst.iter_mut().zip(tmp1).zip(tmp2).zip(mask) {
            *d = clip_u8((a * m + b * (N::of(64) - m) + rnd) >> sh);
        }
    }
}

type Kernel<N> = fn(&mut [N], usize, &[N], &[N], usize, usize, &[N]);

pub(crate) fn run(calls: usize) -> Vec<u8> {
    let mut draw = Draw::new();
    let mut tmp1 = vec![[0i64; W * H]; SETS];
    let mut tmp2 = vec![[0i64; W * H]; SETS];
    let mut masks = vec![[0i64; W * H]; SETS];
    let mut dst = vec![[0i64; W * H]; SETS];
    for s in 0..SETS {
        for i in 0..W * H {
            tmp1[s][i] = (draw.next() % 14345 - 5132) as i64;
            tmp2[s][i] = (draw.next() % 14345 - 5132) as i64;
            masks[s][i] = (draw.next() % 65) as i64;
        }
    }
    let kernel = black_box(mask::<i64> as Kernel<i64>);
    for c in 0..calls {
        let s = c % SETS;
        kernel(&mut dst[s], W, &tmp1[s], &tmp2[s], W, H, &masks[s]);
    }
    let mut fold = Fold::new();
    for block in &dst {
        for &v in block {
            fold.add(v as i32);
        }
    }
    fold.shown()
}
