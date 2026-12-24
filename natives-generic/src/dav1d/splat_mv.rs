use std::hint::black_box;

use super::refmvs::{Mv, RefmvsBlock, N_BS_SIZES};
use super::{Draw, Fold, SETS};
use crate::number::Whole;

const W: usize = 16;
const H: usize = 16;

pub(crate) fn splat_mv<N: Whole>(rr: &mut [&mut [RefmvsBlock<N>]], rmv: &RefmvsBlock<N>, bx4: usize, bw4: usize, bh4: usize) {
    for r in &mut rr[..bh4] {
        r[bx4..][..bw4].fill(*rmv);
    }
}

type Kernel<N> = fn(&mut [&mut [RefmvsBlock<N>]], &RefmvsBlock<N>, usize, usize, usize);

pub(crate) fn run(calls: usize) -> Vec<u8> {
    let mut draw = Draw::new();
    let mut splatted = [RefmvsBlock::<i64>::default(); SETS];
    for b in splatted.iter_mut() {
        let mut mv = || {
            let y = (draw.next() % 65536 - 32768) as i16 as i64;
            Mv::new(y, (draw.next() % 65536 - 32768) as i16 as i64)
        };
        let first = mv();
        b.mv = [first, mv()];
        b.r#ref[0] = (draw.next() % 9 - 1) as i8 as i64;
        b.r#ref[1] = (draw.next() % 9 - 1) as i8 as i64;
        b.bs = (draw.next() % N_BS_SIZES) as u8 as i64;
        b.mf = (draw.next() % 4) as u8 as i64;
    }
    let kernel = black_box(splat_mv::<i64> as Kernel<i64>);
    let mut blocks = vec![[RefmvsBlock::<i64>::default(); W * H]; SETS];
    {
        let mut rows: Vec<Vec<&mut [RefmvsBlock<i64>]>> =
            blocks.iter_mut().map(|b| b.as_chunks_mut::<W>().0.iter_mut().map(|row| row.as_mut_slice()).collect()).collect();
        for c in 0..calls {
            let s = c % SETS;
            kernel(&mut rows[s], &splatted[s], 0, W, H);
        }
    }
    let mut fold = Fold::new();
    for block in &blocks {
        for b in block {
            fold.add(b.mv[0].y as i32);
            fold.add(b.mv[0].x as i32);
            fold.add(b.mv[1].y as i32);
            fold.add(b.mv[1].x as i32);
            fold.add(b.r#ref[0] as i32);
            fold.add(b.r#ref[1] as i32);
            fold.add(b.bs as i32);
            fold.add(b.mf as i32);
        }
    }
    fold.shown()
}
