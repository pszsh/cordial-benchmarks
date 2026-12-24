use crate::number::{Real, Whole};

#[derive(Clone, Copy)]
struct Planet<N: Real> {
    x: N,
    y: N,
    z: N,
    vx: N,
    vy: N,
    vz: N,
    mass: N,
}

const SOLAR_MASS: f64 = 4.0 * std::f64::consts::PI * std::f64::consts::PI;
const DAYS_PER_YEAR: f64 = 365.24;

fn planet<N: Real>([x, y, z, vx, vy, vz, mass]: [f64; 7]) -> Planet<N> {
    Planet { x: N::of(x), y: N::of(y), z: N::of(z), vx: N::of(vx), vy: N::of(vy), vz: N::of(vz), mass: N::of(mass) }
}

fn nbody_energy<N: Real>(bodies: &[Planet<N>]) -> N {
    let mut e = N::of(0.0);
    for i in 0..bodies.len() {
        let b = bodies[i];
        e += N::of(0.5) * b.mass * (b.vx * b.vx + b.vy * b.vy + b.vz * b.vz);
        for b2 in &bodies[i + 1..] {
            let dx = b.x - b2.x;
            let dy = b.y - b2.y;
            let dz = b.z - b2.z;
            e -= (b.mass * b2.mass) / (dx * dx + dy * dy + dz * dz).sqrt();
        }
    }
    e
}

fn nbody_advance<N: Real>(bodies: &mut [Planet<N>], dt: N) {
    for i in 0..bodies.len() {
        for j in i + 1..bodies.len() {
            let dx = bodies[i].x - bodies[j].x;
            let dy = bodies[i].y - bodies[j].y;
            let dz = bodies[i].z - bodies[j].z;
            let dsq = dx * dx + dy * dy + dz * dz;
            let mag = dt / (dsq * dsq.sqrt());
            let mj = bodies[j].mass * mag;
            bodies[i].vx -= dx * mj;
            bodies[i].vy -= dy * mj;
            bodies[i].vz -= dz * mj;
            let mi = bodies[i].mass * mag;
            bodies[j].vx += dx * mi;
            bodies[j].vy += dy * mi;
            bodies[j].vz += dz * mi;
        }
    }
    for b in bodies.iter_mut() {
        b.x += b.vx * dt;
        b.y += b.vy * dt;
        b.z += b.vz * dt;
    }
}

pub fn nbody(n: usize) -> Vec<u8> {
    nbody_of::<f64>(n)
}

#[allow(clippy::excessive_precision)]
fn nbody_of<N: Real>(n: usize) -> Vec<u8> {
    let mut bodies: [Planet<N>; 5] = [
        planet([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, SOLAR_MASS]),
        planet([
            4.84143144246472090e+00,
            -1.16032004402742839e+00,
            -1.03622044471123109e-01,
            1.66007664274403694e-03 * DAYS_PER_YEAR,
            7.69901118419740425e-03 * DAYS_PER_YEAR,
            -6.90460016972063023e-05 * DAYS_PER_YEAR,
            9.54791938424326609e-04 * SOLAR_MASS,
        ]),
        planet([
            8.34336671824457987e+00,
            4.12479856412430479e+00,
            -4.03523417114321381e-01,
            -2.76742510726862411e-03 * DAYS_PER_YEAR,
            4.99852801234917238e-03 * DAYS_PER_YEAR,
            2.30417297573763929e-05 * DAYS_PER_YEAR,
            2.85885980666130812e-04 * SOLAR_MASS,
        ]),
        planet([
            1.28943695621391310e+01,
            -1.51111514016986312e+01,
            -2.23307578892655734e-01,
            2.96460137564761618e-03 * DAYS_PER_YEAR,
            2.37847173959480950e-03 * DAYS_PER_YEAR,
            -2.96589568540237556e-05 * DAYS_PER_YEAR,
            4.36624404335156298e-05 * SOLAR_MASS,
        ]),
        planet([
            1.53796971148509165e+01,
            -2.59193146099879641e+01,
            1.79258772950371181e-01,
            2.68067772490389322e-03 * DAYS_PER_YEAR,
            1.62824170038242295e-03 * DAYS_PER_YEAR,
            -9.51592254519715870e-05 * DAYS_PER_YEAR,
            5.15138902046611451e-05 * SOLAR_MASS,
        ]),
    ];
    let (mut px, mut py, mut pz) = (N::of(0.0), N::of(0.0), N::of(0.0));
    for b in &bodies {
        px += b.vx * b.mass;
        py += b.vy * b.mass;
        pz += b.vz * b.mass;
    }
    bodies[0].vx = -px / N::of(SOLAR_MASS);
    bodies[0].vy = -py / N::of(SOLAR_MASS);
    bodies[0].vz = -pz / N::of(SOLAR_MASS);
    let before = nbody_energy(&bodies);
    for _ in 0..n {
        nbody_advance(&mut bodies, N::of(0.01));
    }
    format!("{:.9}\n{:.9}\n", before.real(), nbody_energy(&bodies).real()).into_bytes()
}

fn eval_a<N: Real>(i: usize, j: usize) -> N {
    N::of(1.0) / N::of(((i + j) * (i + j + 1) / 2 + i + 1) as f64)
}

fn a_times_u<N: Real>(u: &[N], au: &mut [N]) {
    for (i, slot) in au.iter_mut().enumerate() {
        *slot = N::of(0.0);
        for (j, &uj) in u.iter().enumerate() {
            *slot += eval_a::<N>(i, j) * uj;
        }
    }
}

fn at_times_u<N: Real>(u: &[N], au: &mut [N]) {
    for (i, slot) in au.iter_mut().enumerate() {
        *slot = N::of(0.0);
        for (j, &uj) in u.iter().enumerate() {
            *slot += eval_a::<N>(j, i) * uj;
        }
    }
}

fn ata_times_u<N: Real>(u: &[N], out: &mut [N]) {
    let mut v = vec![N::of(0.0); u.len()];
    a_times_u(u, &mut v);
    at_times_u(&v, out);
}

fn spectralnorm_of<N: Real>(n: usize) -> Vec<u8> {
    let mut u = vec![N::of(1.0); n];
    let mut v = vec![N::of(0.0); n];
    for _ in 0..10 {
        ata_times_u(&u, &mut v);
        ata_times_u(&v, &mut u);
    }
    let (mut vbv, mut vv) = (N::of(0.0), N::of(0.0));
    for i in 0..n {
        vbv += u[i] * v[i];
        vv += v[i] * v[i];
    }
    format!("{:.9}\n", (vbv / vv).sqrt().real()).into_bytes()
}

pub fn spectralnorm(n: usize) -> Vec<u8> {
    spectralnorm_of::<f64>(n)
}

fn fannkuchredux_of<N: Whole>(n: usize) -> Vec<u8> {
    let mut perm1: Vec<usize> = (0..n).collect();
    let mut perm = vec![0usize; n];
    let mut count = vec![0usize; n];
    let (mut flips, mut nperm, mut checksum) = (N::of(0), N::of(0), N::of(0));
    let mut r = n;
    loop {
        while r != 1 {
            count[r - 1] = r;
            r -= 1;
        }
        perm.copy_from_slice(&perm1);
        let mut f = N::of(0);
        let mut k = perm[0];
        while k != 0 {
            let mut i = 0;
            while 2 * i < k {
                perm.swap(i, k - i);
                i += 1;
            }
            k = perm[0];
            f += N::of(1);
        }
        if f > flips {
            flips = f;
        }
        checksum += if nperm % N::of(2) == N::of(0) { f } else { -f };
        loop {
            if r == n {
                return format!("{}\nPfannkuchen({n}) = {}\n", checksum.whole(), flips.whole()).into_bytes();
            }
            let p0 = perm1[0];
            for i in 0..r {
                perm1[i] = perm1[i + 1];
            }
            perm1[r] = p0;
            count[r] -= 1;
            if count[r] > 0 {
                break;
            }
            r += 1;
        }
        nperm += N::of(1);
    }
}

pub fn fannkuchredux(n: usize) -> Vec<u8> {
    fannkuchredux_of::<i64>(n)
}

fn mandelbrot_of<N: Real>(n: usize) -> Vec<u8> {
    let (w, h) = (n, n);
    let mut out = format!("P4\n{w} {h}\n").into_bytes();
    let (mut bit_num, mut byte_acc) = (0, 0u8);
    let limit = N::of(2.0);
    for y in 0..h {
        for x in 0..w {
            let (mut zr, mut zi, mut tr, mut ti) = (N::of(0.0), N::of(0.0), N::of(0.0), N::of(0.0));
            let cr = N::of(2.0) * N::of(x as f64) / N::of(w as f64) - N::of(1.5);
            let ci = N::of(2.0) * N::of(y as f64) / N::of(h as f64) - N::of(1.0);
            let mut i = 0;
            while i < 50 && tr + ti <= limit * limit {
                zi = N::of(2.0) * zr * zi + ci;
                zr = tr - ti + cr;
                tr = zr * zr;
                ti = zi * zi;
                i += 1;
            }
            byte_acc <<= 1;
            if tr + ti <= limit * limit {
                byte_acc |= 0x01;
            }
            bit_num += 1;
            if bit_num == 8 {
                out.push(byte_acc);
                byte_acc = 0;
                bit_num = 0;
            } else if x == w - 1 {
                byte_acc <<= 8 - w % 8;
                out.push(byte_acc);
                byte_acc = 0;
                bit_num = 0;
            }
        }
    }
    out
}

pub fn mandelbrot(n: usize) -> Vec<u8> {
    mandelbrot_of::<f64>(n)
}

const ALU: &[u8] = b"GGCCGGGCGCGGTGGCTCACGCCTGTAATCCCAGCACTTTGGGAGGCCGAGGCGGGCGGATCACCTGAGGTCAGGAGTTCGAGACCAGCCTGGCCAACATGGTGAAACCCCGTCTCTACTAAAAATACAAAAATTAGCCGGGCGTGGTGGCGCGCGCCTGTAATCCCAGCTACTCGGGAGGCTGAGGCAGGAGAATCGCTTGAACCCGGGAGGCGGAGGTTGCAGTGAGCCGAGATCGCGCCACTGCACTCCAGCCTGGGCGACAGAGCGAGACTCCGTCTCAAAAA";
const IUB: &[u8] = b"acgtBDHKMNRSVWY";
const IUB_P: [f64; 15] = [0.27, 0.12, 0.12, 0.27, 0.02, 0.02, 0.02, 0.02, 0.02, 0.02, 0.02, 0.02, 0.02, 0.02, 0.02];
const HOMOSAPIENS: &[u8] = b"acgt";
const HOMOSAPIENS_P: [f64; 4] = [0.3029549426680, 0.1979883004921, 0.1975473066391, 0.3015094502008];

fn repeat_fasta(out: &mut Vec<u8>, seq: &[u8], n: usize) {
    let mut i = 0;
    while i < n {
        out.push(seq[i % seq.len()]);
        if i % 60 == 59 {
            out.push(b'\n');
        }
        i += 1;
    }
    if i % 60 != 0 {
        out.push(b'\n');
    }
}

fn random_fasta<N: Real>(out: &mut Vec<u8>, seed: &mut u32, symb: &[u8], probability: &[N], n: usize) {
    let mut i = 0;
    while i < n {
        *seed = (*seed * 3877 + 29573) % 139968;
        let mut v = N::of((1.0f32 * *seed as f32 / 139968.0f32) as f64);
        let mut j = 0;
        while j < symb.len() - 1 {
            v -= probability[j];
            if v < N::of(0.0) {
                break;
            }
            j += 1;
        }
        out.push(symb[j]);
        if i % 60 == 59 {
            out.push(b'\n');
        }
        i += 1;
    }
    if i % 60 != 0 {
        out.push(b'\n');
    }
}

fn reals<N: Real>(values: &[f64]) -> Vec<N> {
    values.iter().map(|&x| N::of(x)).collect()
}

fn fasta_of<N: Real>(n: usize) -> Vec<u8> {
    let mut out = Vec::new();
    let mut seed = 42u32;
    out.extend_from_slice(b">ONE Homo sapiens alu\n");
    repeat_fasta(&mut out, ALU, n * 2);
    out.extend_from_slice(b">TWO IUB ambiguity codes\n");
    random_fasta(&mut out, &mut seed, IUB, &reals::<N>(&IUB_P), n * 3);
    out.extend_from_slice(b">THREE Homo sapiens frequency\n");
    random_fasta(&mut out, &mut seed, HOMOSAPIENS, &reals::<N>(&HOMOSAPIENS_P), n * 5);
    out
}

pub fn fasta(n: usize) -> Vec<u8> {
    fasta_of::<f64>(n)
}

struct Tree {
    left: Option<Box<Tree>>,
    right: Option<Box<Tree>>,
}

fn bottom_up(depth: u32) -> Box<Tree> {
    match depth {
        0 => Box::new(Tree { left: None, right: None }),
        _ => Box::new(Tree { left: Some(bottom_up(depth - 1)), right: Some(bottom_up(depth - 1)) }),
    }
}

fn item_check<N: Whole>(tree: &Tree) -> N {
    match (&tree.left, &tree.right) {
        (Some(left), Some(right)) => N::of(1) + item_check::<N>(left) + item_check::<N>(right),
        _ => N::of(1),
    }
}

fn binarytrees_of<N: Whole>(n: usize) -> Vec<u8> {
    let min_depth = 4u32;
    let max_depth = (n as u32).max(min_depth + 2);
    let stretch_depth = max_depth + 1;
    let mut out = format!("stretch tree of depth {stretch_depth}\t check: {}\n", item_check::<N>(&bottom_up(stretch_depth)).whole());
    let long_lived = bottom_up(max_depth);
    let mut depth = min_depth;
    while depth <= max_depth {
        let iterations = N::of(1) << (max_depth - depth + min_depth);
        let mut check = N::of(0);
        let mut made = N::of(0);
        while made < iterations {
            check += item_check::<N>(&bottom_up(depth));
            made += N::of(1);
        }
        out += &format!("{}\t trees of depth {depth}\t check: {}\n", iterations.whole(), check.whole());
        depth += 2;
    }
    out += &format!("long lived tree of depth {max_depth}\t check: {}\n", item_check::<N>(&long_lived).whole());
    out.into_bytes()
}

pub fn binarytrees(n: usize) -> Vec<u8> {
    binarytrees_of::<i64>(n)
}

fn mat_gen<N: Real>(n: usize) -> Vec<Vec<N>> {
    let tmp = N::of(1.0) / N::of(n as f64) / N::of(n as f64);
    (0..n)
        .map(|i| {
            (0..n)
                .map(|j| tmp * (N::of(i as f64) - N::of(j as f64)) * (N::of(i as f64) + N::of(j as f64)))
                .collect()
        })
        .collect()
}

fn matmul_of<N: Real>(n: usize) -> Vec<u8> {
    let a = mat_gen::<N>(n);
    let b = mat_gen::<N>(n);
    let mut c = vec![vec![N::of(0.0); n]; n];
    for i in 0..n {
        for k in 0..n {
            for j in 0..n {
                c[i][j] += a[i][k] * b[k][j];
            }
        }
    }
    format!("{:.6}\n", c[n >> 1][n >> 1].real()).into_bytes()
}

pub fn matmul(n: usize) -> Vec<u8> {
    matmul_of::<f64>(n)
}
