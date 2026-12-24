enable i64

use super::{Draw, Fold}
use crate::generic::number::Whole

pub(crate) const N_BS_SIZES: i32 = 22

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Mv<N> {
    pub(crate) y: N,
    pub(crate) x: N,
}

impl<N: Whole> Mv<N> {
    pub(crate) fn new(y: N, x: N) -> Self {
        Mv { y, x }
    }

    pub(crate) fn invalid() -> Self {
        Mv::new(N::of(i16::MIN as i64), N::of(i16::MIN as i64))
    }
}

impl<N: Whole> Default for Mv<N> {
    fn default() -> Self {
        Mv::new(N::of(0), N::of(0))
    }
}

#[derive(Clone, Copy)]
pub(crate) struct TemporalBlock<N> {
    pub(crate) mv: Mv<N>,
    pub(crate) r#ref: N,
}

impl<N: Whole> Default for TemporalBlock<N> {
    fn default() -> Self {
        TemporalBlock { mv: Mv::default(), r#ref: N::of(0) }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct RefmvsBlock<N> {
    pub(crate) mv: [Mv<N>; 2],
    pub(crate) r#ref: [N; 2],
    pub(crate) bs: N,
    pub(crate) mf: N,
}

impl<N: Whole> Default for RefmvsBlock<N> {
    fn default() -> Self {
        RefmvsBlock { mv: [Mv::default(); 2], r#ref: [N::of(0); 2], bs: N::of(0), mf: N::of(0) }
    }
}

pub(crate) fn gen_mv(draw: &mut Draw, total_bits: i32, mut spel_bits: i32) -> i32 {
    let mut bits = draw.next() & ((1 << spel_bits) - 1)
    loop {
        bits |= (draw.next() & 1) << spel_bits
        if draw.next() & 1 == 0 {
            break
        }
        spel_bits += 1
        if spel_bits >= total_bits {
            break
        }
    }
    if draw.next() & 1 != 0 { -bits } else { bits }
}

pub(crate) fn fold_temporal<N: Whole>(fold: &mut Fold, rb: &TemporalBlock<N>) {
    fold.add(rb.mv.y.whole() as i32)
    fold.add(rb.mv.x.whole() as i32)
    fold.add(rb.r#ref.whole() as i32)
}
