use std::io::Write;

use acord_natives_cordial as natives;
use acord_natives_generic_cordial as generic;

include!("../../../run/natives.rs");
include!("../../../run/generic.rs");

mod typed {
    use acord_programs::typed as natives;

    include!("../../../run/natives.rs");
    include!("../../../run/floats.rs");
}

mod i64s {
    use acord_programs::generic;

    include!("../../../run/generic.rs");
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [column, name, calls, repeat] = args.as_slice() else {
        panic!("usage: run-cordial <rust|rust-generic|typed|typed-float|generic> <program> <calls> <repeat>");
    };
    let calls: usize = calls.parse().expect("calls is a whole number");
    let repeat: usize = repeat.parse().expect("repeat is a whole number");
    let once = || match column.as_str() {
        "rust" => native(name, calls),
        "rust-generic" => generic(name, calls),
        "typed" => typed::native(name, calls),
        "typed-float" => typed::float(name, calls),
        "generic" => i64s::generic(name, calls),
        other => panic!("no column {other}: rust, rust-generic, typed, typed-float or generic"),
    };
    let mut out = None;
    for _ in 0..repeat {
        out = Some(std::hint::black_box(once()));
    }
    let out = out.flatten().unwrap_or_else(|| panic!("no {column} version of {name}"));
    std::io::stdout().write_all(&out).expect("stdout takes the result");
}
