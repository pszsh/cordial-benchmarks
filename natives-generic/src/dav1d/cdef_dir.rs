use std::hint::black_box;

use super::cdef::init_tmp;
use super::{Draw, Fold, SETS};
use crate::number::Whole;

fn cdef_find_dir<N: Whole>(img: &[N], stride: usize, var: &mut N) -> N {
    let bitdepth_min_8 = 0;
    let mut partial_sum_hv = [[N::of(0); 8]; 2];
    let mut partial_sum_diag = [[N::of(0); 15]; 2];
    let mut partial_sum_alt = [[N::of(0); 11]; 4];
    for y in 0..8 {
        for (x, &p) in img[y * stride..][..8].iter().enumerate() {
            let px = (p >> bitdepth_min_8) - N::of(128);
            partial_sum_diag[0][y + x] += px;
            partial_sum_alt[0][y + (x >> 1)] += px;
            partial_sum_hv[0][y] += px;
            partial_sum_alt[1][3 + y - (x >> 1)] += px;
            partial_sum_diag[1][7 + y - x] += px;
            partial_sum_alt[2][3 - (y >> 1) + x] += px;
            partial_sum_hv[1][x] += px;
            partial_sum_alt[3][(y >> 1) + x] += px;
        }
    }
    let mut cost = [N::of(0); 8];
    for n in 0..8 {
        cost[2] += partial_sum_hv[0][n] * partial_sum_hv[0][n];
        cost[6] += partial_sum_hv[1][n] * partial_sum_hv[1][n];
    }
    cost[2] *= N::of(105);
    cost[6] *= N::of(105);
    const DIV_TABLE: [i64; 7] = [840, 420, 280, 210, 168, 140, 120];
    for (n, &d) in DIV_TABLE.iter().enumerate() {
        cost[0] += (partial_sum_diag[0][n] * partial_sum_diag[0][n] + partial_sum_diag[0][14 - n] * partial_sum_diag[0][14 - n]) * N::of(d);
        cost[4] += (partial_sum_diag[1][n] * partial_sum_diag[1][n] + partial_sum_diag[1][14 - n] * partial_sum_diag[1][14 - n]) * N::of(d);
    }
    cost[0] += partial_sum_diag[0][7] * partial_sum_diag[0][7] * N::of(105);
    cost[4] += partial_sum_diag[1][7] * partial_sum_diag[1][7] * N::of(105);
    for (n, alt) in partial_sum_alt.iter().enumerate() {
        let cost = &mut cost[n * 2 + 1];
        for m in 0..5 {
            *cost += alt[3 + m] * alt[3 + m];
        }
        *cost *= N::of(105);
        for m in 0..3 {
            let d = DIV_TABLE[2 * m + 1];
            *cost += (alt[m] * alt[m] + alt[10 - m] * alt[10 - m]) * N::of(d);
        }
    }
    let mut best_dir = 0;
    let mut best_cost = cost[0];
    for (n, &c) in cost.iter().enumerate().skip(1) {
        if c > best_cost {
            best_cost = c;
            best_dir = n;
        }
    }
    *var = (best_cost - cost[best_dir ^ 4]) >> 10;
    N::of(best_dir as i64)
}

type Kernel<N> = fn(&[N], usize, &mut N) -> N;

pub(crate) fn run(calls: usize) -> Vec<u8> {
    let mut draw = Draw::new();
    let mut blocks = vec![[0u8; 8 * 8]; SETS];
    for block in &mut blocks {
        init_tmp(block, 0xff, &mut draw);
    }
    let blocks: Vec<[i64; 8 * 8]> = blocks.iter().map(|block| block.map(|p| p as i64)).collect();
    let kernel = black_box(cdef_find_dir::<i64> as Kernel<i64>);
    let mut dirs = [0i64; SETS];
    let mut vars = [0i64; SETS];
    for c in 0..calls {
        let s = c % SETS;
        dirs[s] = kernel(&blocks[s], 8, &mut vars[s]);
    }
    let mut fold = Fold::new();
    for (&dir, &var) in dirs.iter().zip(&vars) {
        fold.add(dir as i32);
        fold.add(var as i32);
    }
    fold.shown()
}
