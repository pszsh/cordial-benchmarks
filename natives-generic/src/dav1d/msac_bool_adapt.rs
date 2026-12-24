use std::hint::black_box;

use super::msac::{decode_bool, fold_context, msac_init, MsacContext, BUF_SIZE};
use super::{Draw, Fold, SETS};
use crate::number::Whole;

pub(crate) fn decode_bool_adapt<N: Whole>(s: &mut MsacContext<N>, cdf: &mut [N; 2]) -> N {
    let bit = decode_bool(s, cdf[0]);
    if s.allow_update_cdf {
        let count = cdf[1];
        let rate = (N::of(4) + (count >> 4)).whole() as u32;
        if bit != N::of(0) {
            cdf[0] += (N::of(32768) - cdf[0]) >> rate;
        } else {
            cdf[0] -= cdf[0] >> rate;
        }
        cdf[1] = count + N::of((count < N::of(32)) as i64);
    }
    bit
}

type Kernel<N> = fn(&mut MsacContext<N>, &mut [N; 2]) -> N;

pub(crate) fn run(calls: usize) -> Vec<u8> {
    let mut draw = Draw::new();
    let mut bufs = vec![[0u8; BUF_SIZE]; SETS];
    let mut cdfs = [[0i64; 2]; SETS];
    for (buf, cdf) in bufs.iter_mut().zip(cdfs.iter_mut()) {
        for b in buf.iter_mut() {
            *b = draw.next() as u8;
        }
        cdf[0] = (draw.next() % 32767 + 1) as u16 as i64;
        cdf[1] = 0;
    }
    let mut contexts: Vec<MsacContext<i64>> = bufs.iter().map(|buf| msac_init(buf, false)).collect();
    let kernel = black_box(decode_bool_adapt::<i64> as Kernel<i64>);
    let mut bits = [0i64; SETS];
    for c in 0..calls {
        let s = c % SETS;
        bits[s] = kernel(&mut contexts[s], &mut cdfs[s]);
    }
    let mut fold = Fold::new();
    for ((ctx, &bit), cdf) in contexts.iter().zip(&bits).zip(&cdfs) {
        fold.add(bit as i32);
        fold_context(&mut fold, ctx);
        fold.add(cdf[0] as i32);
        fold.add(cdf[1] as i32);
    }
    fold.shown()
}
