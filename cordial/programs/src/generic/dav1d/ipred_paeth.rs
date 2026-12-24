enable i64

use super::{abs, ipred}
use crate::generic::number::Whole

#[allow(clippy::too_many_arguments)]
pub(crate) fn ipred_paeth<N: Whole>(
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
    let topleft = edges[tl]
    let top = &edges[tl + 1..][..width]
    for y in 0..height {
        let left = edges[tl - (y + 1)]
        let dst = &mut dst[y * stride..][..width]
        for (d, &top) in dst.iter_mut().zip(top) {
            let base = left + top - topleft
            let ldiff = abs(left - base)
            let tdiff = abs(top - base)
            let tldiff = abs(topleft - base)
            *d = if ldiff <= tdiff && ldiff <= tldiff {
                left
            } else if tdiff <= tldiff {
                top
            } else {
                topleft
            }
        }
    }
}

pub(crate) fn run(calls: usize) -> Vec<u8> {
    ipred::run(ipred_paeth::<i64>, ipred::no_angle, calls)
}
