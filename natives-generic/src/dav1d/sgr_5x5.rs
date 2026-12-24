use std::hint::black_box;

use super::lr::{init_tmp, LR_H, LR_HAVE_BOTTOM, LR_HAVE_LEFT, LR_HAVE_RIGHT, LR_HAVE_TOP, LR_STRIDE, LR_W};
use super::tables::{SGR_PARAMS, SGR_X_BY_X};
use super::{clip_u8, Draw, Fold, SETS};
use crate::number::Whole;

const BUF_STRIDE: usize = 384 + 16;
const FILTER_OUT_STRIDE: usize = 384;

pub(crate) struct SgrParams<N> {
    s0: N,
    w0: N,
}

pub(crate) struct Scratch<N> {
    sumsq: [N; BUF_STRIDE * 5 + 16],
    sum: [N; BUF_STRIDE * 5 + 16],
    a: [N; BUF_STRIDE * 2 + 16],
    b: [N; BUF_STRIDE * 2 + 16],
    tmp: [N; 2 * FILTER_OUT_STRIDE],
}

#[allow(clippy::too_many_arguments)]
#[inline(never)]
fn sgr_box5_row_h<N: Whole>(sumsq: &mut [N], sum: &mut [N], left: Option<&[N; 4]>, src: &[N], at: usize, w: usize, edges: u32) {
    let px = |i: isize| src[at.wrapping_add_signed(i)];
    let (mut a, mut b, mut c) = if edges & LR_HAVE_LEFT != 0 {
        match left {
            Some(l) => (l[1], l[2], l[3]),
            None => (px(-3), px(-2), px(-1)),
        }
    } else {
        (px(0), px(0), px(0))
    };
    let mut d = px(0);
    let w = w as isize;
    for x in -1..w + 1 {
        let e = if x + 2 < w || edges & LR_HAVE_RIGHT != 0 { px(x + 2) } else { px(w - 1) };
        let k = (x + 1) as usize;
        sum[k] = a + b + c + d + e;
        sumsq[k] = a * a + b * b + c * c + d * d + e * e;
        a = b;
        b = c;
        c = d;
        d = e;
    }
}

#[inline(never)]
fn sgr_box5_row_v<N: Whole>(sumsq: &[N], sum: &[N], rows: &[usize; 5], sumsq_out: &mut [N], sum_out: &mut [N], w: usize) {
    for x in 0..w + 2 {
        let mut sq = N::of(0);
        let mut s = N::of(0);
        for &r in rows {
            sq += sumsq[r * BUF_STRIDE + x];
            s += sum[r * BUF_STRIDE + x];
        }
        sumsq_out[x] = sq;
        sum_out[x] = s;
    }
}

#[inline(never)]
fn sgr_calc_row_ab<N: Whole>(aa: &mut [N], bb: &mut [N], w: usize, s: N, n: N, sgr_one_by_x: N) {
    for (a_i, b_i) in aa[..w + 2].iter_mut().zip(&mut bb[..w + 2]) {
        let a = *a_i;
        let b = *b_i;
        let p = (a * n - b * b).max(N::of(0));
        let z = (p * s + (N::of(1) << 19)) >> 20;
        let x = N::of(SGR_X_BY_X[z.min(N::of(255)).whole() as usize] as i64);
        *a_i = (x * *b_i * sgr_one_by_x + (N::of(1) << 11)) >> 12;
        *b_i = x;
    }
}

#[allow(clippy::too_many_arguments)]
#[inline(never)]
fn sgr_finish_filter2<N: Whole>(tmp: &mut [N], src: &[N], at: usize, src_stride: usize, a: &[N], b: &[N], ab: &[usize; 2], w: usize, h: usize) {
    let (a0, a1) = (&a[ab[0] * BUF_STRIDE..], &a[ab[1] * BUF_STRIDE..]);
    let (b0, b1) = (&b[ab[0] * BUF_STRIDE..], &b[ab[1] * BUF_STRIDE..]);
    for i in 0..w {
        let k = i + 1;
        let from_b = (b0[k] + b1[k]) * N::of(6) + (b0[k - 1] + b1[k - 1] + b0[k + 1] + b1[k + 1]) * N::of(5);
        let from_a = (a0[k] + a1[k]) * N::of(6) + (a0[k - 1] + a1[k - 1] + a0[k + 1] + a1[k + 1]) * N::of(5);
        tmp[i] = (from_a - from_b * src[at + i] + (N::of(1) << 8)) >> 9;
    }
    if h <= 1 {
        return;
    }
    let at = at + src_stride;
    for i in 0..w {
        let k = i + 1;
        let from_b = b1[k] * N::of(6) + (b1[k - 1] + b1[k + 1]) * N::of(5);
        let from_a = a1[k] * N::of(6) + (a1[k - 1] + a1[k + 1]) * N::of(5);
        tmp[FILTER_OUT_STRIDE + i] = (from_a - from_b * src[at + i] + (N::of(1) << 7)) >> 8;
    }
}

#[inline(never)]
fn sgr_weighted_row1<N: Whole>(dst: &mut [N], t1: &[N], w: usize, w1: N) {
    for (d, &t) in dst[..w].iter_mut().zip(&t1[..w]) {
        let v = w1 * t;
        *d = clip_u8(*d + ((v + (N::of(1) << 10)) >> 11));
    }
}

struct Sgr<'a, N> {
    scratch: &'a mut Scratch<N>,
    rows: [usize; 5],
    ab: [usize; 2],
    w: usize,
    s0: N,
    w0: N,
    edges: u32,
}

impl<N: Whole> Sgr<'_, N> {
    fn row_h(&mut self, row: usize, left: Option<&[N; 4]>, src: &[N], at: usize) {
        let offset = row * BUF_STRIDE;
        let (sumsq, sum) = (&mut self.scratch.sumsq[offset..][..self.w + 2], &mut self.scratch.sum[offset..][..self.w + 2]);
        sgr_box5_row_h(sumsq, sum, left, src, at, self.w, self.edges);
    }

    fn vert(&mut self) {
        let offset = self.ab[1] * BUF_STRIDE;
        let scratch = &mut *self.scratch;
        let (aa, bb) = (&mut scratch.a[offset..][..self.w + 2], &mut scratch.b[offset..][..self.w + 2]);
        sgr_box5_row_v(&scratch.sumsq, &scratch.sum, &self.rows, aa, bb, self.w);
        sgr_calc_row_ab(aa, bb, self.w, self.s0, N::of(25), N::of(164));
        self.rows.rotate_left(2);
    }

    fn rotate(&mut self) {
        self.ab.swap(0, 1);
    }

    fn finish2(&mut self, dst: &mut [N], at: &mut usize, stride: usize, h: usize) {
        let scratch = &mut *self.scratch;
        sgr_finish_filter2(&mut scratch.tmp, dst, *at, stride, &scratch.a, &scratch.b, &self.ab, self.w, h);
        sgr_weighted_row1(&mut dst[*at..], &scratch.tmp, self.w, self.w0);
        *at += stride;
        if h > 1 {
            sgr_weighted_row1(&mut dst[*at..], &scratch.tmp[FILTER_OUT_STRIDE..], self.w, self.w0);
            *at += stride;
        }
        self.rotate();
    }

    fn output_1(&mut self, dst: &mut [N], at: &mut usize, stride: usize) {
        self.rows[3] = self.rows[2];
        self.rows[4] = self.rows[2];
        self.vert();
        self.finish2(dst, at, stride, 1);
    }
}

enum End {
    Vert1,
    Vert2,
    Odd,
    Output2,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn sgr_5x5<N: Whole>(
    dst: &mut [N],
    at: usize,
    stride: usize,
    left: &[[N; 4]],
    lpf: &[N],
    lpf_at: usize,
    w: usize,
    h: usize,
    params: &SgrParams<N>,
    edges: u32,
    scratch: &mut Scratch<N>,
) {
    let mut sgr = Sgr { scratch, rows: [0; 5], ab: [0, 1], w, s0: params.s0, w0: params.w0, edges };
    let mut h = h as i32;
    let (mut src, mut dst_at, mut lpf_at, mut l) = (at, at, lpf_at, 0);
    let mut lpf_bottom = lpf_at + 6 * stride;
    let end = 'flow: {
        if edges & LR_HAVE_TOP != 0 {
            sgr.rows = [0, 0, 1, 2, 3];
            sgr.row_h(0, None, lpf, lpf_at);
            lpf_at += stride;
            sgr.row_h(1, None, lpf, lpf_at);
            sgr.row_h(2, Some(&left[l]), dst, src);
            l += 1;
            src += stride;
            h -= 1;
            if h <= 0 {
                break 'flow End::Vert1;
            }
            sgr.row_h(3, Some(&left[l]), dst, src);
            l += 1;
            src += stride;
            sgr.vert();
            sgr.rotate();
            h -= 1;
            if h <= 0 {
                break 'flow End::Vert2;
            }
            sgr.rows[3] = 4;
        } else {
            sgr.rows = [0; 5];
            sgr.row_h(0, Some(&left[l]), dst, src);
            l += 1;
            src += stride;
            h -= 1;
            if h <= 0 {
                break 'flow End::Vert1;
            }
            sgr.rows[4] = 1;
            sgr.row_h(1, Some(&left[l]), dst, src);
            l += 1;
            src += stride;
            sgr.vert();
            sgr.rotate();
            h -= 1;
            if h <= 0 {
                break 'flow End::Vert2;
            }
            sgr.rows[3] = 2;
            sgr.rows[4] = 3;
            sgr.row_h(2, Some(&left[l]), dst, src);
            l += 1;
            src += stride;
            h -= 1;
            if h <= 0 {
                break 'flow End::Odd;
            }
            sgr.row_h(3, Some(&left[l]), dst, src);
            l += 1;
            src += stride;
            sgr.vert();
            sgr.finish2(dst, &mut dst_at, stride, 2);
            h -= 1;
            if h <= 0 {
                break 'flow End::Vert2;
            }
            sgr.rows[3] = 4;
        }
        loop {
            sgr.row_h(sgr.rows[3], Some(&left[l]), dst, src);
            l += 1;
            src += stride;
            h -= 1;
            if h <= 0 {
                break 'flow End::Odd;
            }
            sgr.row_h(sgr.rows[4], Some(&left[l]), dst, src);
            l += 1;
            src += stride;
            sgr.vert();
            sgr.finish2(dst, &mut dst_at, stride, 2);
            h -= 1;
            if h <= 0 {
                break;
            }
        }
        if edges & LR_HAVE_BOTTOM == 0 {
            break 'flow End::Vert2;
        }
        sgr.row_h(sgr.rows[3], None, lpf, lpf_bottom);
        lpf_bottom += stride;
        sgr.row_h(sgr.rows[4], None, lpf, lpf_bottom);
        End::Output2
    };
    match end {
        End::Output2 => {
            sgr.vert();
            sgr.finish2(dst, &mut dst_at, stride, 2);
        }
        End::Vert2 => {
            sgr.rows[3] = sgr.rows[2];
            sgr.rows[4] = sgr.rows[2];
            sgr.vert();
            sgr.finish2(dst, &mut dst_at, stride, 2);
        }
        End::Odd => {
            sgr.rows[4] = sgr.rows[3];
            sgr.vert();
            sgr.finish2(dst, &mut dst_at, stride, 2);
            sgr.output_1(dst, &mut dst_at, stride);
        }
        End::Vert1 => {
            sgr.rows[4] = sgr.rows[3];
            sgr.vert();
            sgr.rotate();
            sgr.output_1(dst, &mut dst_at, stride);
        }
    }
}

type Kernel<N> = fn(&mut [N], usize, usize, &[[N; 4]], &[N], usize, usize, usize, &SgrParams<N>, u32, &mut Scratch<N>);

pub(crate) fn run(calls: usize) -> Vec<u8> {
    let mut draw = Draw::new();
    let mut blocks = vec![[0u8; LR_H * LR_STRIDE]; SETS];
    let mut above_below = vec![[0u8; 8 * LR_STRIDE]; SETS];
    let mut lefts = vec![[[0u8; 4]; LR_H]; SETS];
    let mut params = Vec::with_capacity(SETS);
    for s in 0..SETS {
        let w0 = (draw.next() & 127) - 96;
        params.push(SgrParams { s0: SGR_PARAMS[14][0] as i64, w0: w0 as i64 });
        init_tmp(&mut blocks[s], LR_STRIDE, LR_STRIDE, LR_H, 0xff, &mut draw);
        init_tmp(&mut above_below[s], LR_STRIDE, LR_STRIDE, 8, 0xff, &mut draw);
        init_tmp(lefts[s].as_flattened_mut(), 4, 4, LR_H, 0xff, &mut draw);
    }
    let mut blocks: Vec<[i64; LR_H * LR_STRIDE]> = blocks.iter().map(|block| block.map(|p| p as i64)).collect();
    let above_below: Vec<[i64; 8 * LR_STRIDE]> = above_below.iter().map(|rows| rows.map(|p| p as i64)).collect();
    let lefts: Vec<[[i64; 4]; LR_H]> = lefts.iter().map(|left| left.map(|column| column.map(|p| p as i64))).collect();
    let kernel = black_box(sgr_5x5::<i64> as Kernel<i64>);
    let mut scratch = Box::new(Scratch {
        sumsq: [0i64; BUF_STRIDE * 5 + 16],
        sum: [0i64; BUF_STRIDE * 5 + 16],
        a: [0i64; BUF_STRIDE * 2 + 16],
        b: [0i64; BUF_STRIDE * 2 + 16],
        tmp: [0i64; 2 * FILTER_OUT_STRIDE],
    });
    for c in 0..calls {
        let s = c % SETS;
        kernel(&mut blocks[s], 4, LR_STRIDE, &lefts[s], &above_below[s], 4, LR_W, LR_H, &params[s], 0xf, &mut scratch);
    }
    let mut fold = Fold::new();
    for block in &blocks {
        for &v in block {
            fold.add(v as i32);
        }
    }
    fold.shown()
}
