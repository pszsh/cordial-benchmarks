enable i64

use super::ipred::{self, dc_gen}
use crate::generic::number::Whole

#[inline(never)]
fn splat_dc<N: Whole>(dst: &mut [N], stride: usize, width: usize, height: usize, dc: N) {
    assert!(dc <= N::of(0xff))
    if width > 4 {
        let dc_n = [dc; 8]
        for y in 0..height {
            for x in dst[y * stride..][..width].chunks_exact_mut(dc_n.len()) {
                x.copy_from_slice(&dc_n)
            }
        }
    } else {
        let dc_n = [dc; 4]
        for y in 0..height {
            for x in dst[y * stride..][..width].chunks_exact_mut(dc_n.len()) {
                x.copy_from_slice(&dc_n)
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn ipred_dc<N: Whole>(
    dst: &mut [N],
    stride: usize,
    edges: &[N],
    tl: usize,
    width: usize,
    height: usize,
    _angle: N,
    _max_width: usize,
    _max_height: usize,
) {
    splat_dc(dst, stride, width, height, dc_gen(edges, tl, width, height))
}

pub(crate) fn run(calls: usize) -> Vec<u8> {
    ipred::run(ipred_dc::<i64>, ipred::no_angle, calls)
}
