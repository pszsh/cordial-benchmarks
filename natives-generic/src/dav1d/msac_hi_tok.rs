use std::hint::black_box;

use super::msac::{decode_symbol_adapt, fold_context, msac_init, randomize_cdf, MsacContext, BUF_SIZE};
use super::{Draw, Fold, SETS};
use crate::number::Whole;

pub(crate) fn decode_hi_tok<N: Whole>(s: &mut MsacContext<N>, cdf: &mut [N; 16]) -> N {
    let mut tok_br = decode_symbol_adapt(s, cdf, 3);
    let mut tok = N::of(3) + tok_br;
    if tok_br == N::of(3) {
        tok_br = decode_symbol_adapt(s, cdf, 3);
        tok = N::of(6) + tok_br;
        if tok_br == N::of(3) {
            tok_br = decode_symbol_adapt(s, cdf, 3);
            tok = N::of(9) + tok_br;
            if tok_br == N::of(3) {
                tok = N::of(12) + decode_symbol_adapt(s, cdf, 3);
            }
        }
    }
    tok
}

type Kernel<N> = fn(&mut MsacContext<N>, &mut [N; 16]) -> N;

pub(crate) fn run(calls: usize) -> Vec<u8> {
    let mut draw = Draw::new();
    let mut bufs = vec![[0u8; BUF_SIZE]; SETS];
    let mut cdfs = vec![[0u16; 16]; SETS];
    for (buf, cdf) in bufs.iter_mut().zip(cdfs.iter_mut()) {
        for b in buf.iter_mut() {
            *b = draw.next() as u8;
        }
        randomize_cdf(cdf, 3, &mut draw);
    }
    let mut cdfs: Vec<[i64; 16]> = cdfs.iter().map(|cdf| cdf.map(|p| p as i64)).collect();
    let mut contexts: Vec<MsacContext<i64>> = bufs.iter().map(|buf| msac_init(buf, false)).collect();
    let kernel = black_box(decode_hi_tok::<i64> as Kernel<i64>);
    let mut tokens = [0i64; SETS];
    for c in 0..calls {
        let s = c % SETS;
        tokens[s] = kernel(&mut contexts[s], &mut cdfs[s]);
    }
    let mut fold = Fold::new();
    for ((ctx, &token), cdf) in contexts.iter().zip(&tokens).zip(&cdfs) {
        fold.add(token as i32);
        fold_context(&mut fold, ctx);
        for &p in cdf {
            fold.add(p as i32);
        }
    }
    fold.shown()
}
