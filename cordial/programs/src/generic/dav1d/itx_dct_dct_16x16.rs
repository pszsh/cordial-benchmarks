enable i64

use super::itx::{self, inv_dct16_1d, inv_txfm_add, Itx1d, Transform, LAST_NONZERO_COL_FROM_EOB_16X16}
use crate::generic::number::Whole

struct DctDct16x16

impl<N: Whole> Transform<N> for DctDct16x16 {
    const W: usize = 16
    const H: usize = 16
    const SHIFT: u32 = 2
    const HAS_DCONLY: bool = true
    const FIRST: Itx1d<N> = inv_dct16_1d::<N>
    const SECOND: Itx1d<N> = inv_dct16_1d::<N>
    const LAST_NONZERO_COL_FROM_EOB: &'static [u8] = &LAST_NONZERO_COL_FROM_EOB_16X16
}

pub(crate) fn run(calls: usize) -> Vec<u8> {
    itx::run(inv_txfm_add::<i64, DctDct16x16>, 16, 16, calls)
}
