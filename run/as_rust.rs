enable rust

use std::path::{Path, PathBuf};

#[path = "tables.rs"]
mod tables;

fn read_as_rust(source: &Path, copy: &Path) {
    std::fs::create_dir_all(copy).expect("the copy's folder is made");
    for entry in std::fs::read_dir(source).expect("the port's source folder reads") {
        let from = entry.expect("the port's source folder lists").path();
        let to = copy.join(from.file_name().expect("a listed file has a name"));
        if from.is_dir() {
            read_as_rust(&from, &to);
        } else {
            let text = std::fs::read_to_string(&from).expect("a port's source reads");
            std::fs::write(&to, format!("enable rust\n{text}")).expect("a port's copy is written");
        }
    }
}

fn main() {
    tables::write(Path::new("../dav1d/tables.h"));
    let package = std::env::var("CARGO_PKG_NAME").expect("cargo names the package");
    let port = package
        .strip_prefix("acord-")
        .and_then(|name| name.strip_suffix("-cordial"))
        .expect("a port's package is named acord-<port>-cordial");
    let source = Path::new("..").join(port).join("src");
    println!("cargo::rerun-if-changed={}", source.display());

    let out = PathBuf::from(std::env::var("OUT_DIR").expect("cargo names the build's output directory"));
    let ports = out.join("ports");
    if ports.exists() {
        std::fs::remove_dir_all(&ports).expect("the last copy is cleared");
    }
    read_as_rust(&source, &ports);
    std::fs::copy(source.join("lib.rs"), ports.join("lib.rs")).expect("the port's root is copied");
}
