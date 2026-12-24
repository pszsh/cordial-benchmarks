use std::io::Write;

use acord_natives as natives;
use acord_natives_generic as generic;

include!("../../run/natives.rs");
include!("../../run/generic.rs");
include!("../../run/floats.rs");

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [column, name, calls, repeat] = args.as_slice() else {
        panic!("usage: run <c|rust|float|generic> <program> <calls> <repeat>");
    };
    let calls: usize = calls.parse().expect("calls is a whole number");
    let repeat: usize = repeat.parse().expect("repeat is a whole number");
    let once = || match column.as_str() {
        "rust" => native(name, calls),
        "c" => acord_benchmarks::c_native(name, calls),
        "float" => float(name, calls),
        "generic" => generic(name, calls),
        other => panic!("no column {other}: c, rust, float or generic"),
    };
    let mut out = None;
    for _ in 0..repeat {
        out = Some(std::hint::black_box(once()));
    }
    let out = out.flatten().unwrap_or_else(|| panic!("no {column} version of {name}"));
    std::io::stdout().write_all(&out).expect("stdout takes the result");
}
