use std::hint::black_box;

use super::refmvs::{fold_temporal, gen_mv, Mv, RefmvsBlock, TemporalBlock, N_BS_SIZES};
use super::tables::BLOCK_DIMENSIONS;
use super::{Draw, Fold, SETS};
use crate::number::Whole;

const COLS: usize = 128;
const ROWS: usize = 16;

fn block_width8<N: Whole>(bs: N) -> usize {
    ((BLOCK_DIMENSIONS[bs.whole() as usize][0] + 1) >> 1) as usize
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn save_tmvs<N: Whole>(
    rp: &mut [TemporalBlock<N>],
    stride: usize,
    rr: &[&[RefmvsBlock<N>]],
    ref_sign: &[N; 7],
    col_end8: usize,
    row_end8: usize,
    col_start8: usize,
    row_start8: usize,
) {
    for y in row_start8..row_end8 {
        let b = &rr[(y & 15) * 2][..col_end8 * 2];
        let rp = &mut rp[(y - row_start8) * stride..];
        let mut x = col_start8;
        while x < col_end8 {
            let cand_b = &b[x * 2 + 1];
            let bw8 = block_width8(cand_b.bs);
            let usable = |k: usize| {
                let r = cand_b.r#ref[k];
                let mv = cand_b.mv[k];
                r > N::of(0) && ref_sign[(r - N::of(1)).whole() as usize] != N::of(0) && (mv.y.abs() | mv.x.abs()) < N::of(4096)
            };
            let tmv = if usable(1) {
                TemporalBlock { mv: cand_b.mv[1], r#ref: cand_b.r#ref[1] }
            } else if usable(0) {
                TemporalBlock { mv: cand_b.mv[0], r#ref: cand_b.r#ref[0] }
            } else {
                TemporalBlock::default()
            };
            rp[x..][..bw8].fill(tmv);
            x += bw8;
        }
    }
}

type Kernel<N> = fn(&mut [TemporalBlock<N>], usize, &[&[RefmvsBlock<N>]], &[N; 7], usize, usize, usize, usize);

pub(crate) fn run(calls: usize) -> Vec<u8> {
    let mut draw = Draw::new();
    let mut blocks = vec![[[RefmvsBlock::<i64>::default(); COLS * 2]; ROWS]; SETS];
    let mut ref_signs = [[0i64; 7]; SETS];
    for (set, ref_sign) in blocks.iter_mut().zip(ref_signs.iter_mut()) {
        for r in ref_sign.iter_mut() {
            *r = (draw.next() & 1) as i64;
        }
        for row in set.iter_mut() {
            let mut j = 0;
            while j < COLS {
                let mut bs = draw.next() % N_BS_SIZES;
                while j + block_width8(bs as u8 as i64) > COLS {
                    bs += 1;
                }
                let b = &mut row[j * 2 + 1];
                let first_x = gen_mv(&mut draw, 14, 10) as i16 as i64;
                let first_y = gen_mv(&mut draw, 14, 10) as i16 as i64;
                let second_x = gen_mv(&mut draw, 14, 10) as i16 as i64;
                let second_y = gen_mv(&mut draw, 14, 10) as i16 as i64;
                b.mv = [Mv::new(first_y, first_x), Mv::new(second_y, second_x)];
                b.r#ref[0] = (draw.next() % 9 - 1) as i8 as i64;
                b.r#ref[1] = (draw.next() % 9 - 1) as i8 as i64;
                b.bs = bs as u8 as i64;
                j += block_width8(bs as u8 as i64);
            }
        }
    }
    let empty: &[RefmvsBlock<i64>] = &[];
    let rows: Vec<[&[RefmvsBlock<i64>]; 31]> = blocks
        .iter()
        .map(|set| {
            let mut rr = [empty; 31];
            for (i, row) in set.iter().enumerate() {
                rr[i * 2] = row;
            }
            rr
        })
        .collect();
    let kernel = black_box(save_tmvs::<i64> as Kernel<i64>);
    let mut saved = vec![[TemporalBlock::<i64>::default(); ROWS * COLS]; SETS];
    for c in 0..calls {
        let s = c % SETS;
        kernel(&mut saved[s], COLS, &rows[s], &ref_signs[s], COLS, ROWS, 0, 0);
    }
    let mut fold = Fold::new();
    for set in &saved {
        for rb in set {
            fold_temporal(&mut fold, rb);
        }
    }
    fold.shown()
}
