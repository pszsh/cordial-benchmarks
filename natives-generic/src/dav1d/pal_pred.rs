use std::hint::black_box;

use super::{Draw, Fold, SETS};
use crate::number::Whole;

const W: usize = 16;
const H: usize = 16;

pub(crate) fn pal_pred<N: Whole>(dst: &mut [N], stride: usize, pal: &[N; 8], idx: &[N], w: usize, h: usize) {
    let idx = &idx[..w * h / 2];
    for (y, idx) in idx.chunks_exact(w / 2).enumerate() {
        let dst = &mut dst[y * stride..][..w];
        for (d, &i) in dst.as_chunks_mut::<2>().0.iter_mut().zip(idx) {
            assert!(i & N::of(0x88) == N::of(0));
            d[0] = pal[(i & N::of(7)).whole() as usize];
            d[1] = pal[(i >> 4).whole() as usize];
        }
    }
}

type Kernel<N> = fn(&mut [N], usize, &[N; 8], &[N], usize, usize);

pub(crate) fn run(calls: usize) -> Vec<u8> {
    let mut draw = Draw::new();
    let mut pals = [[0i64; 8]; SETS];
    let mut idxs = vec![[0i64; W * H / 2]; SETS];
    for (pal, idx) in pals.iter_mut().zip(idxs.iter_mut()) {
        for p in pal.iter_mut() {
            *p = (draw.next() % 256) as i64;
        }
        for i in idx.iter_mut() {
            *i = (draw.next() & 0x77) as i64;
        }
    }
    let kernel = black_box(pal_pred::<i64> as Kernel<i64>);
    let mut dst = vec![[0i64; W * H]; SETS];
    for c in 0..calls {
        let s = c % SETS;
        kernel(&mut dst[s], W, &pals[s], &idxs[s], W, H);
    }
    let mut fold = Fold::new();
    for block in &dst {
        for &v in block {
            fold.add(v as i32);
        }
    }
    fold.shown()
}
