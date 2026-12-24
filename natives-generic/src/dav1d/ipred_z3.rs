use super::ipred::{self, Z_ANGLES};
use super::tables::DR_INTRA_DERIVATIVE;
use super::{max, Draw};
use crate::number::Whole;

ipred::edge_filters!();

#[allow(clippy::too_many_arguments)]
pub(crate) fn ipred_z3<N: Whole>(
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
    assert!(angle > N::of(180));
    let (w, h) = (N::of(width as i64), N::of(height as i64));
    let mut dy = N::of(DR_INTRA_DERIVATIVE[((N::of(270) - angle) >> 1).whole() as usize] as i64);
    let mut left_out = [zero; 64 + 64];
    let from = max(w - h, zero);
    let input = &edges[tl - (w + h).whole() as usize + from.whole() as usize..][..(w + h + one - from).whole() as usize];
    let upsample_left = enable_intra_edge_filter && get_upsample(w + h, angle - N::of(180), is_sm);
    let (left, max_base_y) = if upsample_left {
        upsample_edge(&mut left_out, w + h, input, from);
        dy = dy << 1;
        (&left_out[..], 2 * (width + height) - 2)
    } else {
        let filter_strength = if enable_intra_edge_filter { get_filter_strength(w + h, angle - N::of(180), is_sm) } else { zero };
        if filter_strength != zero {
            filter_edge(&mut left_out, w + h, zero, w + h, input, from, filter_strength);
            (&left_out[..], width + height - 1)
        } else {
            let max_base_y = height + width.min(height) - 1;
            (&edges[tl - 1 - max_base_y..], max_base_y)
        }
    };
    let left = &left[..=max_base_y];
    let base_inc = 1 + upsample_left as usize;
    let dy = dy.whole() as usize;
    let mut ypos = dy;
    for x in 0..width {
        let frac = N::of((ypos & 0x3E) as i64);
        let mut base = ypos >> 6;
        let mut y = 0;
        while y < height {
            if base < max_base_y {
                let at = max_base_y - base;
                let v = left[at] * (N::of(64) - frac) + left[at - 1] * frac;
                dst[y * stride + x] = (v + N::of(32)) >> 6;
            } else {
                let fill = left[0];
                while y < height {
                    dst[y * stride + x] = fill;
                    y += 1;
                }
                break;
            }
            y += 1;
            base += base_inc;
        }
        ypos += dy;
    }
}

fn z3_angle(draw: &mut Draw) -> i32 {
    let angle = 180 + Z_ANGLES[(draw.next() % 27) as usize];
    angle | (draw.next() & 0x600)
}

pub(crate) fn run(calls: usize) -> Vec<u8> {
    ipred::run(ipred_z3::<i64>, z3_angle, calls)
}
