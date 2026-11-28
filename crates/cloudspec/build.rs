//! Embeds the contract packs: every `contracts/<pack>/<contract>.yaml` of the repository becomes
//! one entry `(pack, file stem, text)` of `PACKS` in `$OUT_DIR/packs.rs`, read by
//! `src/contracts.rs`. The build reruns when anything under `contracts/` changes.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

fn sorted(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|e| e.expect("a directory entry").path())
        .collect();
    out.sort();
    out
}

fn main() {
    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"))
        .join("../../contracts");
    println!("cargo:rerun-if-changed={}", root.display());
    let mut out = String::from("pub const PACKS: &[(&str, &str, &str)] = &[\n");
    for pack in sorted(&root).into_iter().filter(|p| p.is_dir()) {
        let name = pack.file_name().unwrap().to_string_lossy().into_owned();
        for file in sorted(&pack) {
            if file.extension().is_none_or(|x| x != "yaml") {
                continue;
            }
            let stem = file.file_stem().unwrap().to_string_lossy().into_owned();
            let path = file.canonicalize().expect("a contract document");
            writeln!(out, "    ({name:?}, {stem:?}, include_str!({path:?})),").unwrap();
        }
    }
    out.push_str("];\n");
    let dest = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR")).join("packs.rs");
    std::fs::write(&dest, out).unwrap_or_else(|e| panic!("{}: {e}", dest.display()));
}
