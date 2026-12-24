enable i64

use super::tables::FILTER_INTRA_TAPS
use super::{clip_u8, ipred, Draw}
use crate::generic::number::Whole

fn filter_fn<N: Whole>(filter: &[i8; 64], at: usize, p: [N; 7]) -> N {
    N::of(filter[at] as i64) * p[0]
        + N::of(filter[at + 8] as i64) * p[1]
        + N::of(filter[at + 16] as i64) * p[2]
        + N::of(filter[at + 24] as i64) * p[3]
        + N::of(filter[at + 32] as i64) * p[4]
        + N::of(filter[at + 40] as i64) * p[5]
        + N::of(filter[at + 48] as i64) * p[6]
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn ipred_filter<N: Whole>(
    dst: &mut [N],
    stride: usize,
    edges: &[N],
    tl: usize,
    width: usize,
    height: usize,
    filt_idx: N,
    _max_width: usize,
    _max_height: usize,
) {
    let filt_idx = filt_idx & N::of(511)
    assert!(filt_idx < N::of(5))
    let filter = &FILTER_INTRA_TAPS[filt_idx.whole() as usize]
    let mut topleft = edges[tl]
    let mut top = &edges[tl + 1..][..width]
    let pairs = dst[..height * stride].chunks_exact_mut(2 * stride)
    for (rows, left_pair) in pairs.zip(edges[tl - height..tl].rchunks_exact(2)) {
        let (upper_row, lower_row) = rows.split_at_mut(stride)
        let (upper_row, lower_row) = (&mut upper_row[..width], &mut lower_row[..width])
        let (mut corner, mut left, mut left_below) = (topleft, left_pair[1], left_pair[0])
        let blocks = upper_row.as_chunks_mut::<4>().0.iter_mut().zip(lower_row.as_chunks_mut::<4>().0)
        for ((upper, lower), top) in blocks.zip(top.as_chunks::<4>().0) {
            let p = [corner, top[0], top[1], top[2], top[3], left, left_below]
            for (yy, row) in [&mut *upper, &mut *lower].into_iter().enumerate() {
                for (xx, px) in row.iter_mut().enumerate() {
                    *px = clip_u8((filter_fn(filter, yy * 4 + xx, p) + N::of(8)) >> 4)
                }
            }
            corner = top[3]
            (left, left_below) = (upper[3], lower[3])
        }
        topleft = left_pair[0]
        top = lower_row
    }
}

fn filter_index(draw: &mut Draw) -> i32 {
    let index = draw.next() % 5
    index | (draw.next() & -512)
}

pub(crate) fn run(calls: usize) -> Vec<u8> {
    ipred::run(ipred_filter::<i64>, filter_index, calls)
}
