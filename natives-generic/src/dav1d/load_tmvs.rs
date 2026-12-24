use std::hint::black_box;

use super::cdef::apply_sign;
use super::refmvs::{fold_temporal, Mv, TemporalBlock};
use super::{clip, iclip, Draw, Fold, SETS};
use crate::number::Whole;

const IW8: usize = 240;
const IH8: usize = 63;
const ROWS: usize = 16;
const N_MFMVS: usize = 3;
const INVALID_REF2CUR: i64 = -32;

pub(crate) struct RefmvsFrame<'a, N> {
    iw8: N,
    ih8: N,
    mfmv_ref: [N; 3],
    mfmv_ref2cur: [N; 3],
    mfmv_ref2ref: [[N; 7]; 3],
    n_mfmvs: usize,
    rp_ref: [&'a [TemporalBlock<N>]; 7],
    rp_stride: usize,
    n_tile_threads: N,
}

fn projection_frac<N: Whole>(num: N, den: N) -> N {
    const DIV_MULT: [u16; 32] = [
        0, 16384, 8192, 5461, 4096, 3276, 2730, 2340, 2048, 1820, 1638, 1489, 1365, 1260, 1170, 1092, 1024, 963, 910, 862, 819, 780, 744, 712,
        682, 655, 630, 606, 585, 564, 546, 528,
    ];
    assert!(den > N::of(0) && den < N::of(32));
    assert!(num > N::of(-32) && num < N::of(32));
    num * N::of(DIV_MULT[den.whole() as usize] as i64)
}

fn projected<N: Whole>(v: N, frac: N) -> N {
    let p = v * frac;
    clip((p + N::of(8192) + (p >> 31)) >> 14, N::of(-0x3fff), N::of(0x3fff))
}

fn moved<N: Whole>(at: N, offset: N, ref_sign: N) -> N {
    at + apply_sign(offset.abs() >> 6, offset ^ ref_sign)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn load_tmvs<N: Whole>(rf: &RefmvsFrame<N>, rp_proj: &mut [TemporalBlock<N>], tile_row_idx: usize, col_start8: N, col_end8: N, row_start8: N, row_end8: N) {
    let tile_row_idx = if rf.n_tile_threads == N::of(1) { 0 } else { tile_row_idx };
    assert!(row_start8 >= N::of(0));
    assert!(row_end8 - row_start8 >= N::of(0) && row_end8 - row_start8 <= N::of(16));
    let row_end8 = row_end8.min(rf.ih8);
    let col_start8i = (col_start8 - N::of(8)).max(N::of(0)).whole() as usize;
    let col_end8i = (col_end8 + N::of(8)).min(rf.iw8).whole() as usize;
    let stride = rf.rp_stride;
    let proj = &mut rp_proj[16 * stride * tile_row_idx..];
    for k in 0..(row_end8 - row_start8).max(N::of(0)).whole() as usize {
        let row = &mut proj[((row_start8 & N::of(15)).whole() as usize + k) * stride..];
        for x in col_start8.whole()..col_end8.whole() {
            row[x as usize].mv = Mv::invalid();
        }
    }
    for n in 0..rf.n_mfmvs {
        let ref2cur = rf.mfmv_ref2cur[n];
        if ref2cur == N::of(INVALID_REF2CUR) {
            continue;
        }
        let r#ref = rf.mfmv_ref[n];
        let ref_sign = r#ref - N::of(4);
        let ref2refs = &rf.mfmv_ref2ref[n];
        let refs = &rf.rp_ref[r#ref.whole() as usize][row_start8.whole() as usize * stride..];
        for (k, y) in (row_start8.whole()..row_end8.whole()).map(N::of).enumerate() {
            let r = &refs[k * stride..][..col_end8i];
            let y_sb_align = y & N::of(!7);
            let y_proj_start = y_sb_align.max(row_start8);
            let y_proj_end = (y_sb_align + N::of(8)).min(row_end8);
            let mut x = col_start8i;
            while x < col_end8i {
                let b = r[x];
                let b_ref = b.r#ref;
                if b_ref == N::of(0) {
                    x += 1;
                    continue;
                }
                let ref2ref = ref2refs[(b_ref - N::of(1)).whole() as usize];
                if ref2ref == N::of(0) {
                    x += 1;
                    continue;
                }
                let b_mv = b.mv;
                let same = |t: TemporalBlock<N>| t.r#ref == b_ref && t.mv == b_mv;
                let frac = projection_frac(ref2cur, ref2ref);
                let pos_y = moved(y, projected(b_mv.y, frac), ref_sign);
                if pos_y >= y_proj_start && pos_y < y_proj_end {
                    let mut pos_x = moved(N::of(x as i64), projected(b_mv.x, frac), ref_sign);
                    let row = &mut proj[(pos_y & N::of(15)).whole() as usize * stride..][..col_end8.whole() as usize];
                    loop {
                        let x_sb_align = N::of((x & !7) as i64);
                        if pos_x >= (x_sb_align - N::of(8)).max(col_start8) && pos_x < (x_sb_align + N::of(16)).min(col_end8) {
                            row[pos_x.whole() as usize] = TemporalBlock { mv: b_mv, r#ref: ref2ref };
                        }
                        x += 1;
                        if x >= col_end8i || !same(r[x]) {
                            break;
                        }
                        pos_x += N::of(1);
                    }
                } else {
                    x += 1;
                    while x < col_end8i && same(r[x]) {
                        x += 1;
                    }
                }
            }
        }
    }
}

fn get_min_mv_val(idx: i32) -> i32 {
    if idx <= 9 {
        idx
    } else if idx <= 18 {
        (idx - 9) * 10
    } else if idx <= 27 {
        (idx - 18) * 100
    } else if idx <= 36 {
        (idx - 27) * 1000
    } else {
        (idx - 36) * 10000
    }
}

fn wide_draw(draw: &mut Draw) -> i32 {
    let high = draw.next() % 32768;
    high * 32768 + draw.next() % 32768
}

fn component(draw: &mut Draw, probs: &[i32; 32], prob: i32, ref2ref: i32) -> Option<i16> {
    let mut acc = 0;
    for (i, &p) in probs.iter().enumerate() {
        acc += p;
        if prob < acc {
            let min = get_min_mv_val(i as i32);
            let max = get_min_mv_val(i as i32 + 1);
            let val = min + draw.next() % (max - min);
            return Some(iclip(val * ref2ref, -(1 << 15), (1 << 15) - 1) as i16);
        }
    }
    None
}

fn gen_tmv(draw: &mut Draw, ref2ref: &[u8; 7]) -> TemporalBlock<i64> {
    const X_PROB: [i32; 32] = [
        26447556, 6800591, 3708783, 2198592, 1635940, 1145901, 1052602, 1261759, 1099739, 755108, 6075404, 4355916, 3254908, 2897157, 2273676,
        2154432, 1937436, 1694818, 1466863, 10203087, 5241546, 3328819, 2187483, 1458997, 1030842, 806863, 587219, 525024, 1858953, 422368, 114626,
        16992,
    ];
    const Y_PROB: [i32; 32] = [
        33845001, 7591218, 6425971, 4115838, 4032161, 2515962, 2614601, 2343656, 2898897, 1397254, 10125350, 5124449, 3232914, 2185499, 1608775,
        1342585, 980208, 795714, 649665, 3369250, 1298716, 486002, 279588, 235990, 110318, 89372, 66895, 46980, 153322, 32960, 4500, 389,
    ];
    let mut rb = TemporalBlock { r#ref: (draw.next() % 7) as u8 as i64, ..Default::default() };
    if rb.r#ref == 0 {
        return rb;
    }
    let scale = ref2ref[rb.r#ref as usize] as i32;
    let prob = wide_draw(draw) % 100000000;
    let x = component(draw, &X_PROB, prob, scale).unwrap_or(0);
    let y = component(draw, &Y_PROB, prob, scale).unwrap_or(0);
    rb.mv = Mv::new(y as i64, x as i64);
    rb
}

fn get_ref2cur(draw: &mut Draw) -> i32 {
    const REF2CUR: [i32; 11] = [35, 55, 67, 73, 78, 83, 84, 87, 90, 93, 100];
    let prob = draw.next() % 100;
    for (i, &limit) in REF2CUR.iter().enumerate() {
        if prob < limit {
            let k = i as i32 + 1;
            return if draw.next() & 1 != 0 { -k } else { k };
        }
    }
    0
}

fn get_seqlen(draw: &mut Draw) -> usize {
    let prob = draw.next() % 100000;
    let (len, max_len) = match prob {
        p if p < 25000 => (1, 0),
        p if p < 63000 => (2, 0),
        p if p < 65500 => (3, 0),
        p if p < 84500 => (4, 0),
        p if p < 88000 => (0, 7),
        p if p < 93500 => (8, 0),
        p if p < 95500 => (0, 15),
        p if p < 97370 => (16, 0),
        p if p < 98230 => (0, 31),
        p if p < 98630 => (32, 0),
        p if p < 98810 => (0, 47),
        p if p < 99010 => (48, 0),
        p if p < 99077 => (0, 63),
        p if p < 99242 => (64, 0),
        p if p < 99720 => (0, 239),
        _ => (240, 0),
    };
    if len != 0 { len } else { (1 + draw.next() % max_len) as usize }
}

struct Setup {
    mfmv_ref: [u8; 3],
    slots: [usize; 7],
}

type Kernel<N> = fn(&RefmvsFrame<N>, &mut [TemporalBlock<N>], usize, N, N, N, N);

pub(crate) fn run(calls: usize) -> Vec<u8> {
    let mut draw = Draw::new();
    let mut refs = vec![[[TemporalBlock::<i64>::default(); ROWS * IW8]; N_MFMVS]; SETS];
    let mut setups = Vec::with_capacity(SETS);
    for set in refs.iter_mut() {
        let mut mfmv_ref = [0u8; 3];
        let mut ref2ref = [[0u8; 7]; 3];
        for n in 0..N_MFMVS {
            mfmv_ref[n] = (draw.next() % 7) as u8;
            get_ref2cur(&mut draw);
            for r in ref2ref[n].iter_mut() {
                *r = (draw.next() & 31) as u8;
            }
        }
        let mut slots = [usize::MAX; 7];
        for (n, &r) in mfmv_ref.iter().enumerate() {
            if slots[r as usize] == usize::MAX {
                slots[r as usize] = n;
            }
        }
        for n in 0..N_MFMVS {
            let rp_ref = &mut set[slots[mfmv_ref[n] as usize]];
            for i in 0..ROWS {
                let mut j = 0;
                while j < IW8 {
                    let rb = gen_tmv(&mut draw, &ref2ref[n]);
                    let mut k = get_seqlen(&mut draw);
                    while k != 0 && j < IW8 {
                        rp_ref[i * IW8 + j] = rb;
                        k -= 1;
                        j += 1;
                    }
                }
            }
        }
        setups.push(Setup { mfmv_ref, slots });
    }
    let empty: &[TemporalBlock<i64>] = &[];
    let frames: Vec<RefmvsFrame<i64>> = refs
        .iter()
        .zip(&setups)
        .map(|(set, setup)| {
            let mut rp_ref = [empty; 7];
            for (r, &slot) in setup.slots.iter().enumerate() {
                if slot != usize::MAX {
                    rp_ref[r] = &set[slot];
                }
            }
            RefmvsFrame {
                iw8: IW8 as i64,
                ih8: IH8 as i64,
                mfmv_ref: setup.mfmv_ref.map(|r| r as i64),
                mfmv_ref2cur: [1; 3],
                mfmv_ref2ref: [[1; 7]; 3],
                n_mfmvs: N_MFMVS,
                rp_ref,
                rp_stride: IW8,
                n_tile_threads: 1,
            }
        })
        .collect();
    let kernel = black_box(load_tmvs::<i64> as Kernel<i64>);
    let mut projected = vec![[TemporalBlock::<i64>::default(); ROWS * IW8]; SETS];
    for c in 0..calls {
        let s = c % SETS;
        kernel(&frames[s], &mut projected[s], 0, 0, IW8 as i64, 0, ROWS as i64);
    }
    let mut fold = Fold::new();
    for set in &projected {
        for rb in set {
            fold_temporal(&mut fold, rb);
        }
    }
    fold.shown()
}
