use std::hint::black_box;

use super::{clip, Draw, Fold, SETS};
use crate::number::Whole;

const BW: usize = 23;
const BH: usize = 23;
const DST_STRIDE: usize = 32;
const HAVE_TOP: i32 = 1;
const HAVE_BOTTOM: i32 = 2;
const HAVE_LEFT: i32 = 4;
const HAVE_RIGHT: i32 = 8;

#[allow(clippy::too_many_arguments)]
pub(crate) fn emu_edge<N: Whole>(
    bw: usize,
    bh: usize,
    iw: N,
    ih: N,
    x: N,
    y: N,
    dst: &mut [N],
    dst_stride: usize,
    image: &[N],
    image_stride: usize,
) {
    let (zero, one) = (N::of(0), N::of(1));
    let (bw_n, bh_n) = (N::of(bw as i64), N::of(bh as i64));
    let at = clip(y, zero, ih - one).whole() as usize * image_stride + clip(x, zero, iw - one).whole() as usize;
    let left_ext = clip(-x, zero, bw_n - one).whole() as usize;
    let right_ext = clip(x + bw_n - iw, zero, bw_n - one).whole() as usize;
    assert!(left_ext + right_ext < bw);
    let top_ext = clip(-y, zero, bh_n - one).whole() as usize;
    let bottom_ext = clip(y + bh_n - ih, zero, bh_n - one).whole() as usize;
    assert!(top_ext + bottom_ext < bh);
    let center_w = bw - left_ext - right_ext;
    let center_h = bh - top_ext - bottom_ext;
    for row in 0..center_h {
        let blk = &mut dst[(top_ext + row) * dst_stride..][..bw];
        blk[left_ext..left_ext + center_w].copy_from_slice(&image[at + row * image_stride..][..center_w]);
        if left_ext > 0 {
            let edge = blk[left_ext];
            blk[..left_ext].fill(edge);
        }
        if right_ext > 0 {
            let edge = blk[left_ext + center_w - 1];
            blk[left_ext + center_w..].fill(edge);
        }
    }
    for row in 0..top_ext {
        let (above, from) = dst.split_at_mut(top_ext * dst_stride);
        above[row * dst_stride..][..bw].copy_from_slice(&from[..bw]);
    }
    for row in top_ext + center_h..top_ext + center_h + bottom_ext {
        let (above, here) = dst.split_at_mut(row * dst_stride);
        here[..bw].copy_from_slice(&above[(row - 1) * dst_stride..][..bw]);
    }
}

fn place(draw: &mut Draw, edge: i32, have1: i32, have2: i32, b: i32) -> (i64, i64) {
    let image = if edge & (have1 | have2) != 0 { 160 } else { 1 + draw.next() % (b - 2) };
    let at = match edge & (have1 | have2) {
        0 => -(1 + draw.next() % (b - image - 1)),
        both if both == have1 | have2 => draw.next() % (image - b + 1),
        one if one == have1 => (image - b) + 1 + draw.next() % (b - 1),
        _ => -(1 + draw.next() % (b - 1)),
    };
    (image as i64, at as i64)
}

type Kernel<N> = fn(usize, usize, N, N, N, N, &mut [N], usize, &[N], usize);

pub(crate) fn run(calls: usize) -> Vec<u8> {
    let mut draw = Draw::new();
    let mut image = vec![0i64; 160 * 160];
    for p in image.iter_mut() {
        *p = (draw.next() % 256) as i64;
    }
    let mut placed = [(0i64, 0i64, 0i64, 0i64); SETS];
    for (s, placed) in placed.iter_mut().enumerate() {
        let edge = 1 << (s % 4);
        let (image_w, at_x) = place(&mut draw, edge, HAVE_LEFT, HAVE_RIGHT, BW as i32);
        let (image_h, at_y) = place(&mut draw, edge, HAVE_TOP, HAVE_BOTTOM, BH as i32);
        *placed = (image_w, image_h, at_x, at_y);
    }
    let mut dst = vec![[0i64; BH * DST_STRIDE]; SETS];
    let kernel = black_box(emu_edge::<i64> as Kernel<i64>);
    for c in 0..calls {
        let s = c % SETS;
        let (image_w, image_h, at_x, at_y) = placed[s];
        kernel(BW, BH, image_w, image_h, at_x, at_y, &mut dst[s], DST_STRIDE, &image, 160);
    }
    let mut fold = Fold::new();
    for block in &dst {
        for y in 0..BH {
            for &v in &block[y * DST_STRIDE..][..BW] {
                fold.add(v as i32);
            }
        }
    }
    fold.shown()
}
