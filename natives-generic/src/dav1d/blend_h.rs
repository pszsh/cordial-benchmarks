use std::hint::black_box;

use super::tables::OBMC_MASKS;
use super::{Draw, Fold, SETS};
use crate::number::Whole;

const W: usize = 16;
const H: usize = 16;

pub(crate) fn blend_h<N: Whole>(dst: &mut [N], dst_stride: usize, tmp: &[N], w: usize, h: usize) {
    let rows = (h * 3) >> 2;
    let masks = &OBMC_MASKS[h..][..rows];
    let tmp = &tmp[..w * rows];
    for ((dst, tmp), &m) in dst.chunks_mut(dst_stride).zip(tmp.chunks_exact(w)).zip(masks) {
        let m = N::of(m as i64);
        let dst = &mut dst[..w];
        for (d, &t) in dst.iter_mut().zip(tmp) {
            *d = (*d * (N::of(64) - m) + t * m + N::of(32)) >> 6;
        }
    }
}

type Kernel<N> = fn(&mut [N], usize, &[N], usize, usize);

pub(crate) fn run(calls: usize) -> Vec<u8> {
    let mut draw = Draw::new();
    let mut tmp = vec![[0i64; W * H]; SETS];
    let mut dst = vec![[0i64; W * H]; SETS];
    for s in 0..SETS {
        for i in 0..W * H {
            tmp[s][i] = (draw.next() % 256) as i64;
            dst[s][i] = (draw.next() % 256) as i64;
        }
    }
    let kernel = black_box(blend_h::<i64> as Kernel<i64>);
    for c in 0..calls {
        let s = c % SETS;
        kernel(&mut dst[s], W, &tmp[s], W, H);
    }
    let mut fold = Fold::new();
    for block in &dst {
        for &v in block {
            fold.add(v as i32);
        }
    }
    fold.shown()
}
