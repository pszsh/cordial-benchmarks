enable rust

use std::path::Path;

#[path = "../../run/tables.rs"]
mod tables;

fn main() {
    tables::write(Path::new("../../dav1d/tables.h"));
}
