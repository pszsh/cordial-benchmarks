use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use acord_benchmarks::{PROGRAMS, Program, Truth, program, same};

const WORKERS: usize = 4;
const READINGS: usize = 5;

#[derive(Clone, Copy)]
enum Runner {
    Stock,
    Cordial,
}

struct Column {
    heading: &'static str,
    runner: Runner,
    version: &'static str,
    over: usize,
    has: fn(&Program) -> bool,
}

const COLUMNS: [Column; 8] = [
    Column { heading: "rust", runner: Runner::Stock, version: "rust", over: 0, has: every },
    Column { heading: "c", runner: Runner::Stock, version: "c", over: 0, has: has_c },
    Column { heading: "rust, spore", runner: Runner::Cordial, version: "rust", over: 0, has: every },
    Column { heading: "cordial", runner: Runner::Cordial, version: "typed", over: 0, has: every },
    Column { heading: "rust i64", runner: Runner::Stock, version: "generic", over: 4, has: every },
    Column { heading: "cordial i64", runner: Runner::Cordial, version: "generic", over: 4, has: every },
    Column { heading: "rust f64", runner: Runner::Stock, version: "float", over: 6, has: has_f64 },
    Column { heading: "cordial f64", runner: Runner::Cordial, version: "typed-float", over: 6, has: has_f64 },
];

fn every(_: &Program) -> bool {
    true
}

fn has_c(program: &Program) -> bool {
    matches!(program.truth, Truth::Dav1d(_))
}

fn has_f64(program: &Program) -> bool {
    matches!(program.truth, Truth::Value(_))
}

struct Runners {
    stock: PathBuf,
    cordial: PathBuf,
}

struct Run {
    instructions: u64,
    output: Vec<u8>,
}

impl Runners {
    fn path(&self, runner: Runner) -> &Path {
        match runner {
            Runner::Stock => &self.stock,
            Runner::Cordial => &self.cordial,
        }
    }

    fn run(&self, column: &Column, program: &Program, repeat: usize) -> Result<Run, String> {
        let ran = Command::new("/usr/bin/time")
            .arg("-l")
            .arg(self.path(column.runner))
            .args([column.version, program.name, &program.size.to_string(), &repeat.to_string()])
            .output()
            .map_err(|e| format!("the runner does not start: {e}"))?;
        let report = String::from_utf8_lossy(&ran.stderr);
        if !ran.status.success() {
            return Err(report.lines().take(2).collect::<Vec<_>>().join(" "));
        }
        let instructions = report
            .lines()
            .find_map(|line| line.trim().strip_suffix("instructions retired"))
            .and_then(|count| count.trim().parse().ok())
            .ok_or("no count of instructions retired")?;
        Ok(Run { instructions, output: ran.stdout })
    }

    fn measure(&self, column: &Column, program: &Program, truth: &[u8]) -> Result<u64, String> {
        let once = self.lowest(column, program, 1, truth)?;
        let thrice = self.lowest(column, program, 3, truth)?;
        Ok(thrice.saturating_sub(once) / 2)
    }

    /// the lowest of several counts, since the address macOS loads a program at adds to some
    fn lowest(&self, column: &Column, program: &Program, repeat: usize, truth: &[u8]) -> Result<u64, String> {
        let mut lowest = u64::MAX;
        for _ in 0..READINGS {
            let run = self.run(column, program, repeat)?;
            if !same(program.compare, &run.output, truth) {
                return Err(format!(
                    "wrong answer: {}, not {}",
                    acord_benchmarks::summary(&run.output),
                    acord_benchmarks::summary(truth)
                ));
            }
            lowest = lowest.min(run.instructions);
        }
        Ok(lowest)
    }
}

type Row = Vec<Option<Result<u64, String>>>;

fn row(runners: &Runners, program: &Program, scratch: &Path) -> Row {
    let truth = program.truth_at_size(scratch);
    COLUMNS
        .iter()
        .map(|column| (column.has)(program).then(|| runners.measure(column, program, &truth)))
        .collect()
}

fn counted(row: &Row, column: usize) -> Option<u64> {
    row[column].as_ref()?.as_ref().ok().copied().filter(|&count| count > 0)
}

fn ratio(row: &Row, column: usize) -> Option<f64> {
    Some(counted(row, column)? as f64 / counted(row, COLUMNS[column].over)? as f64)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [stock, cordial, names @ ..] = args.as_slice() else {
        panic!("usage: bench <run> <run-cordial> [program ...]");
    };
    let runners = Runners { stock: stock.into(), cordial: cordial.into() };
    let programs: Vec<&Program> = if names.is_empty() {
        PROGRAMS.iter().collect()
    } else {
        names.iter().map(|name| program(name).unwrap_or_else(|| panic!("no program {name}"))).collect()
    };
    let scratch = std::env::temp_dir().join(format!("acord-bench-{}", std::process::id()));
    std::fs::create_dir_all(&scratch).expect("the scratch folder is made");

    let next = AtomicUsize::new(0);
    let mut rows: Vec<(usize, Row)> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..WORKERS)
            .map(|_| {
                scope.spawn(|| {
                    let mut done = Vec::new();
                    loop {
                        let at = next.fetch_add(1, Ordering::Relaxed);
                        let Some(program) = programs.get(at) else { return done };
                        done.push((at, row(&runners, program, &scratch)));
                    }
                })
            })
            .collect();
        workers.into_iter().flat_map(|worker| worker.join().expect("a worker finishes")).collect()
    });
    rows.sort_by_key(|(at, _)| *at);
    std::fs::remove_dir_all(&scratch).expect("the scratch folder is cleared");

    print!("{:<22}{:>16}", "program", "instructions");
    for column in &COLUMNS {
        print!("{:>15}", column.heading);
    }
    println!();
    for (at, row) in &rows {
        let base = counted(row, 0).map_or("-".to_string(), |count| count.to_string());
        print!("{:<22}{base:>16}", programs[*at].name);
        for column in 0..COLUMNS.len() {
            let cell = match &row[column] {
                None => "-".to_string(),
                Some(Err(_)) => "failed".to_string(),
                Some(Ok(_)) => ratio(row, column).map_or("-".to_string(), |ratio| format!("{ratio:.3}")),
            };
            print!("{cell:>15}");
        }
        println!();
    }
    print!("{:<38}", "geometric mean");
    for column in 0..COLUMNS.len() {
        let logs: Vec<f64> = rows.iter().filter_map(|(_, row)| ratio(row, column)).map(f64::ln).collect();
        let mean = (logs.iter().sum::<f64>() / logs.len() as f64).exp();
        print!("{mean:>15.3}");
    }
    println!();

    let mut failed = false;
    for (at, row) in &rows {
        for (column, cell) in COLUMNS.iter().zip(row) {
            if let Some(Err(why)) = cell {
                failed = true;
                eprintln!("{}, {}: {why}", programs[*at].name, column.heading);
            }
        }
    }
    if failed {
        std::process::exit(1);
    }
}
