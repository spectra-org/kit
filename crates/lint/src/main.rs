//! `spectra-lint [<repo root>]`: every check of the kit's lint crate on a
//! repo (default: the current directory); exits 1 on any problem.

use std::path::PathBuf;

fn main() {
    let root = std::env::args_os()
        .nth(1)
        .map_or_else(|| PathBuf::from("."), PathBuf::from);
    if !root.is_dir() {
        eprintln!("spectra-lint: {} is no directory", root.display());
        std::process::exit(2);
    }
    let problems = spectra_lint::check(&root);
    for p in &problems {
        eprintln!("{p}");
    }
    if !problems.is_empty() {
        eprintln!(
            "spectra-lint: {} problem(s); exceptions go in tools/arch-allow.txt",
            problems.len()
        );
        std::process::exit(1);
    }
}
