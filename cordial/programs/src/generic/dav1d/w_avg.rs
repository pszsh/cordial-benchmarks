enable i64

use std::hint::black_box

use super::{clip_u8, Draw, Fold, SETS}
use crate::generic::number::Whole

const W: usize = 16
const H: usize = 16

pub(crate) fn w_avg<N: Whole>(dst: &mut [N], dst_stride: usize, tmp1: &[N], tmp2: &[N], w: usize, h: usize, weight: N) {
    let intermediate_bits: u32 = 4
    let sh = intermediate_bits + 4
    let rnd = N::of(8) << intermediate_bits
    let tmp1 = &tmp1[..w * h]
    let tmp2 = &tmp2[..w * h]
    for (y, (tmp1, tmp2)) in tmp1.chunks_exact(w).zip(tmp2.chunks_exact(w)).enumerate() {
        let dst = &mut dst[y * dst_stride..][..w]
        for ((d, &a), &b) in dst.iter_mut().zip(tmp1).zip(tmp2) {
            *d = clip_u8((a * weight + b * (N::of(16) - weight) + rnd) >> sh)
        }
    }
}

type Kernel<N> = fn(&mut [N], usize, &[N], &[N], usize, usize, N)

pub(crate) fn run(calls: usize) -> Vec<u8> {
    let mut draw = Draw::new()
    let mut tmp1 = vec![[0i64; W * H]; SETS]
    let mut tmp2 = vec![[0i64; W * H]; SETS]
    let mut weight = [0i64; SETS]
    let mut dst = vec![[0i64; W * H]; SETS]
    for s in 0..SETS {
        for i in 0..W * H {
            tmp1[s][i] = (draw.next() % 14345 - 5132) as i64
            tmp2[s][i] = (draw.next() % 14345 - 5132) as i64
        }
        weight[s] = (draw.next() % 15 + 1) as i64
    }
    let kernel = black_box(w_avg::<i64> as Kernel<i64>)
    for c in 0..calls {
        let s = c % SETS
        kernel(&mut dst[s], W, &tmp1[s], &tmp2[s], W, H, weight[s])
    }
    let mut fold = Fold::new()
    for block in &dst {
        for &v in block {
            fold.add(v as i32)
        }
    }
    fold.shown()
}
