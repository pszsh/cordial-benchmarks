#[path = "../run/tables.rs"]
mod tables;

fn main() {
    tables::write(std::path::Path::new("../dav1d/tables.h"));
}
