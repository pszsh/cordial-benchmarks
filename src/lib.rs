use std::path::{Path, PathBuf};
use std::process::Command;

mod c;

pub type Native = fn(usize) -> Vec<u8>;

#[derive(Clone, Copy, PartialEq)]
pub enum Compare {
    Exact,
    Within(f64),
}

pub enum Truth {
    Value(&'static str),
    Recorded,
    Dav1d(Native),
}

pub struct Program {
    pub name: &'static str,
    pub size: usize,
    pub truth: Truth,
    pub compare: Compare,
}

const fn euler(name: &'static str, answer: &'static str) -> Program {
    Program { name, size: 0, truth: Truth::Value(answer), compare: Compare::Exact }
}

const fn recorded(name: &'static str, size: usize, compare: Compare) -> Program {
    Program { name, size, truth: Truth::Recorded, compare }
}

const fn dav1d(name: &'static str, size: usize, c: Native) -> Program {
    Program { name, size, truth: Truth::Dav1d(c), compare: Compare::Exact }
}

pub const PROGRAMS: [Program; 55] = [
    euler("fib", "832040"),
    euler("primes", "5133"),
    euler("euler3", "6857"),
    euler("palindrome_arith", "906609"),
    euler("euler4", "961198"),
    euler("euler7", "104743"),
    euler("euler14", "77031"),
    euler("euler14_recursive", "77031"),
    recorded("nbody", 50000, Compare::Exact),
    recorded("spectralnorm", 200, Compare::Exact),
    recorded("fannkuchredux", 9, Compare::Exact),
    recorded("mandelbrot", 400, Compare::Exact),
    recorded("fasta", 25000, Compare::Exact),
    recorded("binarytrees", 12, Compare::Exact),
    recorded("matmul", 100, Compare::Within(1.0e-6)),
    dav1d("avg", 100000, c::avg),
    dav1d("w_avg", 100000, c::w_avg),
    dav1d("mask", 100000, c::mask),
    dav1d("mc_8tap", 20000, c::mc_8tap),
    dav1d("mc_bilinear", 100000, c::mc_bilinear),
    dav1d("warp", 20000, c::warp),
    dav1d("emu_edge", 50000, c::emu_edge),
    dav1d("ipred_dc", 100000, c::ipred_dc),
    dav1d("ipred_paeth", 100000, c::ipred_paeth),
    dav1d("ipred_smooth", 100000, c::ipred_smooth),
    dav1d("ipred_z1", 50000, c::ipred_z1),
    dav1d("ipred_filter", 50000, c::ipred_filter),
    dav1d("itx_dct_dct_8x8", 20000, c::itx_dct_dct_8x8),
    dav1d("itx_adst_adst_4x4", 100000, c::itx_adst_adst_4x4),
    dav1d("lpf_h_sb_y", 10000, c::lpf_h_sb_y),
    dav1d("cdef_dir", 50000, c::cdef_dir),
    dav1d("cdef_filter_8x8", 10000, c::cdef_filter_8x8),
    dav1d("wiener_7tap", 200, c::wiener_7tap),
    dav1d("msac_symbol_adapt16", 100000, c::msac_symbol_adapt16),
    dav1d("gen_grain_y_ar3", 64, c::gen_grain_y_ar3),
    dav1d("blend", 200000, c::blend),
    dav1d("blend_h", 300000, c::blend_h),
    dav1d("w_mask_420", 30000, c::w_mask_420),
    dav1d("ipred_z2", 30000, c::ipred_z2),
    dav1d("ipred_z3", 30000, c::ipred_z3),
    dav1d("ipred_cfl", 100000, c::ipred_cfl),
    dav1d("cfl_ac_420", 20000, c::cfl_ac_420),
    dav1d("pal_pred", 50000, c::pal_pred),
    dav1d("itx_dct_dct_16x16", 5000, c::itx_dct_dct_16x16),
    dav1d("itx_wht_wht_4x4", 200000, c::itx_wht_wht_4x4),
    dav1d("lpf_v_sb_uv", 20000, c::lpf_v_sb_uv),
    dav1d("sgr_5x5", 128, c::sgr_5x5),
    dav1d("fgy_32x32xn", 2000, c::fgy_32x32xn),
    dav1d("fguv_32x32xn_420", 4000, c::fguv_32x32xn_420),
    dav1d("gen_grain_uv_ar3_420", 128, c::gen_grain_uv_ar3_420),
    dav1d("msac_bool_adapt", 1000000, c::msac_bool_adapt),
    dav1d("msac_hi_tok", 200000, c::msac_hi_tok),
    dav1d("splat_mv", 50000, c::splat_mv),
    dav1d("save_tmvs", 500, c::save_tmvs),
    dav1d("load_tmvs", 128, c::load_tmvs),
];

fn dir() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

impl Program {
    pub fn truth_at_size(&self, scratch: &Path) -> Vec<u8> {
        match self.truth {
            Truth::Value(value) => value.as_bytes().to_vec(),
            Truth::Recorded => self.recorded_answer(),
            Truth::Dav1d(_) => self.answer_of_dav1d(scratch),
        }
    }

    /// stdout of the published C program at this size
    fn recorded_answer(&self) -> Vec<u8> {
        let path = dir().join("answers").join(format!("{}-{}.txt", self.name, self.size));
        std::fs::read(&path).unwrap_or_else(|why| panic!("{}: {why}", path.display()))
    }

    fn answer_of_dav1d(&self, scratch: &Path) -> Vec<u8> {
        let exe = scratch.join(format!("{}-c", self.name));
        let built = Command::new("clang")
            .arg("-O2")
            .args(self.dav1d_sources())
            .arg("-o")
            .arg(&exe)
            .arg("-lm")
            .output()
            .expect("clang starts");
        assert!(built.status.success(), "{}: {}", self.name, String::from_utf8_lossy(&built.stderr));
        let ran = Command::new(&exe).arg(self.size.to_string()).output().expect("the C program runs");
        assert!(ran.status.success(), "the C {} fails", self.name);
        ran.stdout
    }

    fn dav1d_sources(&self) -> Vec<PathBuf> {
        let dav1d = dir().join("dav1d");
        let mut shared: Vec<PathBuf> = std::fs::read_dir(&dav1d)
            .expect("the dav1d sources are listed")
            .map(|entry| entry.expect("a directory entry reads").path())
            .filter(|path| path.extension().is_some_and(|extension| extension == "c"))
            .collect();
        shared.sort();
        let mut sources = vec![dav1d.join(self.name).join(format!("{}.c", self.name))];
        sources.extend(shared);
        sources
    }
}

pub fn program(name: &str) -> Option<&'static Program> {
    PROGRAMS.iter().find(|program| program.name == name)
}

pub fn c_native(name: &str, calls: usize) -> Option<Vec<u8>> {
    match program(name)?.truth {
        Truth::Dav1d(run) => Some(run(calls)),
        Truth::Value(_) | Truth::Recorded => None,
    }
}

pub fn same(compare: Compare, got: &[u8], wanted: &[u8]) -> bool {
    match compare {
        Compare::Exact => got == wanted,
        Compare::Within(tolerance) => {
            let got = String::from_utf8_lossy(got);
            let wanted = String::from_utf8_lossy(wanted);
            let got: Vec<&str> = got.split_whitespace().collect();
            let wanted: Vec<&str> = wanted.split_whitespace().collect();
            got.len() == wanted.len()
                && got.iter().zip(&wanted).all(|(a, b)| match (a.parse::<f64>(), b.parse::<f64>()) {
                    (Ok(a), Ok(b)) => (a - b).abs() <= tolerance,
                    _ => a == b,
                })
        }
    }
}

pub fn summary(output: &[u8]) -> String {
    let text = String::from_utf8_lossy(output);
    match text.trim_end().lines().count() {
        0 | 1 if output.len() <= 40 => text.trim_end().to_string(),
        _ => format!("{} bytes", output.len()),
    }
}
