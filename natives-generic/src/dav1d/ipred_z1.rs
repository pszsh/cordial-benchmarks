use super::ipred::{self, Z_ANGLES};
use super::tables::DR_INTRA_DERIVATIVE;
use super::{min, Draw};
use crate::number::Whole;

ipred::edge_filters!();

#[allow(clippy::too_many_arguments)]
pub(crate) fn ipred_z1<N: Whole>(
    dst: &mut [N],
    stride: usize,
    edges: &[N],
    tl: usize,
    width: usize,
    height: usize,
    angle: N,
    _max_width: usize,
    _max_height: usize,
) {
    let (zero, one) = (N::of(0), N::of(1));
    let is_sm = (angle >> 9) & one != zero;
    let enable_intra_edge_filter = angle >> 10 != zero;
    let angle = angle & N::of(511);
    assert!(angle < N::of(90));
    let (w, h) = (N::of(width as i64), N::of(height as i64));
    let mut dx = N::of(DR_INTRA_DERIVATIVE[(angle >> 1).whole() as usize] as i64);
    let mut top_out = [zero; 64 + 64];
    let edge = &edges[tl..][..(one + w + min(w, h)).whole() as usize];
    let upsample_above = enable_intra_edge_filter && get_upsample(w + h, N::of(90) - angle, is_sm);
    let (top, max_base_x): (&[N], N) = if upsample_above {
        upsample_edge(&mut top_out, w + h, edge, -one);
        dx = dx << 1;
        (&top_out, N::of(2) * (w + h) - N::of(2))
    } else {
        let filter_strength = if enable_intra_edge_filter { get_filter_strength(w + h, N::of(90) - angle, is_sm) } else { zero };
        if filter_strength != zero {
            filter_edge(&mut top_out, w + h, zero, w + h, edge, -one, filter_strength);
            (&top_out, w + h - one)
        } else {
            (&edges[tl + 1..], w + min(w, h) - one)
        }
    };
    let max_base_x = max_base_x.whole() as usize;
    let top = &top[..=max_base_x];
    let base_inc = 1 + upsample_above as usize;
    let dx = dx.whole() as usize;
    let mut xpos = dx;
    for y in 0..height {
        let frac = N::of((xpos & 0x3E) as i64);
        let dst = &mut dst[y * stride..][..width];
        let mut base = xpos >> 6;
        for x in 0..width {
            if base < max_base_x {
                let v = top[base] * (N::of(64) - frac) + top[base + 1] * frac;
                dst[x] = (v + N::of(32)) >> 6;
            } else {
                dst[x..].fill(top[max_base_x]);
                break;
            }
            base += base_inc;
        }
        xpos += dx;
    }
}

fn z1_angle(draw: &mut Draw) -> i32 {
    let angle = Z_ANGLES[(draw.next() % 27) as usize];
    angle | (draw.next() & 0x600)
}

pub(crate) fn run(calls: usize) -> Vec<u8> {
    ipred::run(ipred_z1::<i64>, z1_angle, calls)
}
