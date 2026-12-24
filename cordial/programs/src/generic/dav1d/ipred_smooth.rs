enable i64

use super::ipred
use super::tables::SM_WEIGHTS
use crate::generic::number::Whole

#[allow(clippy::too_many_arguments)]
pub(crate) fn ipred_smooth<N: Whole>(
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
    let weights_hor = &SM_WEIGHTS[width..][..width]
    let weights_ver = &SM_WEIGHTS[height..][..height]
    let right = edges[tl + width]
    let bottom = edges[tl - height]
    let top = &edges[tl + 1..][..width]
    for (y, &wv) in weights_ver.iter().enumerate() {
        let left = edges[tl - (1 + y)]
        let wv = N::of(wv as i64)
        let dst = &mut dst[y * stride..][..width]
        for ((d, &top), &wh) in dst.iter_mut().zip(top).zip(weights_hor) {
            let wh = N::of(wh as i64)
            let pred = wv * top + (N::of(256) - wv) * bottom + wh * left + (N::of(256) - wh) * right
            *d = (pred + N::of(256)) >> 9
        }
    }
}

pub(crate) fn run(calls: usize) -> Vec<u8> {
    ipred::run(ipred_smooth::<i64>, ipred::no_angle, calls)
}
