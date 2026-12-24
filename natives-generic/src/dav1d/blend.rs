use std::hint::black_box;

use super::{Draw, Fold, SETS};
use crate::number::Whole;

const W: usize = 16;
const H: usize = 16;

pub(crate) fn blend<N: Whole>(dst: &mut [N], dst_stride: usize, tmp: &[N], w: usize, h: usize, mask: &[N]) {
    let tmp = &tmp[..w * h];
    let mask = &mask[..w * h];
    for (y, (tmp, mask)) in tmp.chunks_exact(w).zip(mask.chunks_exact(w)).enumerate() {
        let dst = &mut dst[y * dst_stride..][..w];
        for ((d, &t), &m) in dst.iter_mut().zip(tmp).zip(mask) {
            let (a, b) = (*d, t);
            *d = (a * (N::of(64) - m) + b * m + N::of(32)) >> 6;
        }
    }
}

type Kernel<N> = fn(&mut [N], usize, &[N], usize, usize, &[N]);

pub(crate) fn run(calls: usize) -> Vec<u8> {
    let mut draw = Draw::new();
    let mut tmp = vec![[0i64; W * H]; SETS];
    let mut masks = vec![[0i64; W * H]; SETS];
    let mut dst = vec![[0i64; W * H]; SETS];
    for s in 0..SETS {
        for i in 0..W * H {
            tmp[s][i] = (draw.next() % 256) as i64;
            masks[s][i] = (draw.next() % 65) as i64;
            dst[s][i] = (draw.next() % 256) as i64;
        }
    }
    let kernel = black_box(blend::<i64> as Kernel<i64>);
    for c in 0..calls {
        let s = c % SETS;
        kernel(&mut dst[s], W, &tmp[s], W, H, &masks[s]);
    }
    let mut fold = Fold::new();
    for block in &dst {
        for &v in block {
            fold.add(v as i32);
        }
    }
    fold.shown()
}
