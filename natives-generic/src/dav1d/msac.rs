use super::{Draw, Fold};
use crate::number::Whole;

pub(crate) const EC_PROB_SHIFT: u32 = 6;
pub(crate) const EC_MIN_PROB: u32 = 4;
pub(crate) const EC_WIN_SIZE: i32 = u64::BITS as i32;

pub(crate) const BUF_SIZE: usize = 128;

pub(crate) struct MsacContext<'a, N> {
    buf: &'a [u8],
    buf_pos: usize,
    pub(crate) dif: u64,
    pub(crate) rng: N,
    cnt: i32,
    pub(crate) allow_update_cdf: bool,
}

fn ctx_refill<N>(s: &mut MsacContext<N>) {
    let mut buf_pos = s.buf_pos;
    let mut c = EC_WIN_SIZE - s.cnt - 24;
    let mut dif = s.dif;
    loop {
        if buf_pos >= s.buf.len() {
            dif |= !(!0xffu64 << c);
            break;
        }
        dif |= ((s.buf[buf_pos] ^ 0xff) as u64) << c;
        buf_pos += 1;
        c -= 8;
        if c < 0 {
            break;
        }
    }
    s.dif = dif;
    s.cnt = EC_WIN_SIZE - c - 24;
    s.buf_pos = buf_pos;
}

pub(crate) fn ctx_norm<N: Whole>(s: &mut MsacContext<N>, dif: u64, rng: N) {
    let d = 15 ^ (31 ^ (rng.whole() as u32).leading_zeros() as i32);
    let cnt = s.cnt;
    assert!(rng <= N::of(65535));
    s.dif = dif << d;
    s.rng = rng << d as u32;
    s.cnt = cnt - d;
    if (cnt as u32) < d as u32 {
        ctx_refill(s);
    }
}

pub(crate) fn decode_bool<N: Whole>(s: &mut MsacContext<N>, f: N) -> N {
    let r = s.rng;
    let mut dif = s.dif;
    assert!(dif >> (EC_WIN_SIZE - 16) < r.whole() as u64);
    let mut v = (((r >> 8) * (f >> EC_PROB_SHIFT)) >> (7 - EC_PROB_SHIFT)) + N::of(EC_MIN_PROB as i64);
    let vw = (v.whole() as u64) << (EC_WIN_SIZE - 16);
    let ret = dif >= vw;
    dif -= ret as u64 * vw;
    v += N::of(ret as i64) * (r - N::of(2) * v);
    ctx_norm(s, dif, v);
    N::of(!ret as i64)
}

pub(crate) fn decode_symbol_adapt<N: Whole>(s: &mut MsacContext<N>, cdf: &mut [N; 16], n_symbols: usize) -> N {
    let c = N::of((s.dif >> (EC_WIN_SIZE - 16)) as i64);
    let r = s.rng >> 8;
    let mut u;
    let (mut v, mut val) = (s.rng, N::of(-1));
    assert!(n_symbols <= 15);
    assert!(cdf[n_symbols] <= N::of(32));
    loop {
        val += N::of(1);
        u = v;
        v = r * (cdf[val.whole() as usize] >> EC_PROB_SHIFT);
        v = v >> (7 - EC_PROB_SHIFT);
        v += N::of(EC_MIN_PROB as i64) * (N::of(n_symbols as i64) - val);
        if c >= v {
            break;
        }
    }
    assert!(u <= s.rng);
    ctx_norm(s, s.dif - ((v.whole() as u64) << (EC_WIN_SIZE - 16)), u - v);
    if s.allow_update_cdf {
        let count = cdf[n_symbols];
        let rate = (N::of(4) + (count >> 4) + N::of((n_symbols > 2) as i64)).whole() as u32;
        let (below, above) = cdf[..n_symbols].split_at_mut(val.whole() as usize);
        for p in below {
            *p += (N::of(32768) - *p) >> rate;
        }
        for p in above {
            *p -= *p >> rate;
        }
        cdf[n_symbols] = count + N::of((count < N::of(32)) as i64);
    }
    val
}

pub(crate) fn msac_init<N: Whole>(data: &[u8], disable_cdf_update_flag: bool) -> MsacContext<'_, N> {
    let mut s = MsacContext { buf: data, buf_pos: 0, dif: 0, rng: N::of(0x8000), cnt: -15, allow_update_cdf: !disable_cdf_update_flag };
    ctx_refill(&mut s);
    s
}

pub(crate) fn randomize_cdf(cdf: &mut [u16; 16], n: usize, draw: &mut Draw) {
    let mut i = 15;
    while i > n {
        cdf[i] = 0;
        i -= 1;
    }
    cdf[i] = 0;
    loop {
        cdf[i - 1] = cdf[i] + (draw.next() % (32768 - cdf[i] as i32 - i as i32)) as u16 + 1;
        i -= 1;
        if i == 0 {
            break;
        }
    }
}

pub(crate) fn fold_context<N: Whole>(fold: &mut Fold, ctx: &MsacContext<N>) {
    fold.add(ctx.buf_pos as i32);
    fold.add((ctx.dif >> 32) as i32);
    fold.add((ctx.dif & 0xffffffff) as i32);
    fold.add(ctx.rng.whole() as i32);
    fold.add(ctx.cnt);
}
