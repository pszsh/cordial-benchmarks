enable i64

use std::hint::black_box

use super::{Draw, Fold, SETS}
use crate::generic::number::Whole

pub(crate) const W: usize = 8
pub(crate) const H: usize = 8

pub(crate) const Z_ANGLES: [i32; 27] = [3, 6, 9, 14, 17, 20, 23, 26, 29, 32, 36, 39, 42, 45, 48, 51, 54, 58, 61, 64, 67, 70, 73, 76, 81, 84, 87]

pub(crate) type Kernel<N> = fn(&mut [N], usize, &[N], usize, usize, usize, N, usize, usize)

#[allow(clippy::useless_vec)]
pub(crate) fn run<N: Whole>(kernel: Kernel<N>, angle: fn(&mut Draw) -> i32, calls: usize) -> Vec<u8> {
    let mut draw = Draw::new()
    let mut edges = vec![[N::of(0); 257]; SETS]
    let mut angles = [N::of(0); SETS]
    for (edge, a) in edges.iter_mut().zip(angles.iter_mut()) {
        for p in &mut edge[128 - H * 2..=128 + W * 2] {
            *p = N::of((draw.next() % 256) as i64)
        }
        *a = N::of(angle(&mut draw) as i64)
    }
    let kernel = black_box(kernel)
    let mut dst = vec![[N::of(0); W * H]; SETS]
    for c in 0..calls {
        let s = c % SETS
        kernel(&mut dst[s], W, &edges[s], 128, W, H, angles[s], W, H)
    }
    let mut fold = Fold::new()
    for block in &dst {
        for &v in block {
            fold.add(v.whole() as i32)
        }
    }
    fold.shown()
}

pub(crate) fn no_angle(_: &mut Draw) -> i32 {
    0
}

pub(crate) fn dc_gen<N: Whole>(edges: &[N], tl: usize, width: usize, height: usize) -> N {
    let mut dc = N::of(((width + height) >> 1) as i64)
    for &p in &edges[tl + 1..][..width] {
        dc += p
    }
    for &p in &edges[tl - height..tl] {
        dc += p
    }
    dc = dc >> (width + height).trailing_zeros()
    if width != height {
        dc *= N::of(if width > height * 2 || height > width * 2 { 0x3334 } else { 0x5556 })
        dc = dc >> 16
    }
    dc
}

macro_rules! edge_filters {
    () => {
        #[inline(never)]
        fn get_filter_strength<N: $crate::generic::number::Whole>(wh: N, angle: N, is_sm: bool) -> N {
            if is_sm {
                if wh <= N::of(8) {
                    if angle >= N::of(64) {
                        return N::of(2);
                    }
                    if angle >= N::of(40) {
                        return N::of(1);
                    }
                } else if wh <= N::of(16) {
                    if angle >= N::of(48) {
                        return N::of(2);
                    }
                    if angle >= N::of(20) {
                        return N::of(1);
                    }
                } else if wh <= N::of(24) {
                    if angle >= N::of(4) {
                        return N::of(3);
                    }
                } else {
                    return N::of(3);
                }
            } else if wh <= N::of(8) {
                if angle >= N::of(56) {
                    return N::of(1);
                }
            } else if wh <= N::of(16) {
                if angle >= N::of(40) {
                    return N::of(1);
                }
            } else if wh <= N::of(24) {
                if angle >= N::of(32) {
                    return N::of(3);
                }
                if angle >= N::of(16) {
                    return N::of(2);
                }
                if angle >= N::of(8) {
                    return N::of(1);
                }
            } else if wh <= N::of(32) {
                if angle >= N::of(32) {
                    return N::of(3);
                }
                if angle >= N::of(4) {
                    return N::of(2);
                }
                return N::of(1);
            } else {
                return N::of(3);
            }
            N::of(0)
        }

        fn at<N: $crate::generic::number::Whole>(input: &[N], i: N, from: N) -> N {
            input[($crate::generic::dav1d::clip(i, from, from + N::of(input.len() as i64) - N::of(1)) - from).whole() as usize]
        }

        #[inline(never)]
        fn filter_edge<N: $crate::generic::number::Whole>(out: &mut [N], sz: N, lim_from: N, lim_to: N, input: &[N], from: N, strength: N) {
            const KERNEL: [[i64; 5]; 3] = [[0, 4, 8, 4, 0], [0, 5, 6, 5, 0], [2, 4, 4, 4, 2]];
            assert!(strength > N::of(0));
            let mut i = N::of(0);
            while i < $crate::generic::dav1d::min(sz, lim_from) {
                out[i.whole() as usize] = at(input, i, from);
                i += N::of(1);
            }
            while i < $crate::generic::dav1d::min(lim_to, sz) {
                let mut s = N::of(0);
                for (j, &k) in KERNEL[(strength - N::of(1)).whole() as usize].iter().enumerate() {
                    s += at(input, i - N::of(2) + N::of(j as i64), from) * N::of(k);
                }
                out[i.whole() as usize] = (s + N::of(8)) >> 4;
                i += N::of(1);
            }
            while i < sz {
                out[i.whole() as usize] = at(input, i, from);
                i += N::of(1);
            }
        }

        fn get_upsample<N: $crate::generic::number::Whole>(wh: N, angle: N, is_sm: bool) -> bool {
            angle < N::of(40) && wh <= N::of(16) >> is_sm as u32
        }

        #[inline(never)]
        fn upsample_edge<N: $crate::generic::number::Whole>(out: &mut [N], hsz: N, input: &[N], from: N) {
            const KERNEL: [i64; 4] = [-1, 9, 9, -1];
            let mut i = N::of(0);
            while i < hsz - N::of(1) {
                out[(i * N::of(2)).whole() as usize] = at(input, i, from);
                let mut s = N::of(0);
                for (j, &k) in KERNEL.iter().enumerate() {
                    s += at(input, i + N::of(j as i64) - N::of(1), from) * N::of(k);
                }
                out[(i * N::of(2) + N::of(1)).whole() as usize] = $crate::generic::dav1d::clip_u8((s + N::of(8)) >> 4);
                i += N::of(1);
            }
            out[(i * N::of(2)).whole() as usize] = at(input, i, from);
        }
    };
}

pub(crate) use edge_filters
