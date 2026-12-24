enable i64

use super::clip_u8
use super::itx::{self, inv_wht4_1d, TMP}
use crate::generic::number::Whole

pub(crate) fn inv_txfm_add_wht_wht_4x4<N: Whole>(dst: &mut [N], stride: usize, coeff: &mut [N], _eob: usize, _tmp: &mut [N; TMP]) {
    let coeff = &mut coeff[..4 * 4]
    let mut tmp = [N::of(0); 4 * 4]
    for (y, c) in tmp.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        for (x, c) in c.iter_mut().enumerate() {
            *c = coeff[y + x * 4] >> 2
        }
        inv_wht4_1d(c, 1)
    }
    coeff.fill(N::of(0))
    for x in 0..4 {
        inv_wht4_1d(&mut tmp[x..], 4)
    }
    for (y, c) in tmp.as_chunks::<4>().0.iter().enumerate() {
        for (d, &c) in dst[y * stride..][..4].iter_mut().zip(c) {
            *d = clip_u8(*d + c)
        }
    }
}

pub(crate) fn run(calls: usize) -> Vec<u8> {
    itx::run(inv_txfm_add_wht_wht_4x4::<i64>, 4, 4, calls)
}
