//! One coverage entry per source object (`story:coverage-rename-one-entry`): a translate step
//! lists each object of its input once. A name the translator lowered to a label is the
//! `renamed` field of that object's entry (`docs/layers.md` § Layout), not an entry of its own.
//! Every committed coverage report under `fixtures/` is held to it here; every report a test
//! writes, by the `cloudspec` helper of `tests/main.rs`.

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{fixtures, listed_twice};

/// Every `*.coverage.json` under `dir`, at any depth, in path order.
fn reports(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            reports(&p, out);
        } else if p.to_string_lossy().ends_with(".coverage.json") {
            out.push(p);
        }
    }
}

#[test]
fn every_committed_coverage_lists_each_object_of_a_translate_step_once() {
    let mut paths = Vec::new();
    reports(&fixtures(), &mut paths);
    let mut twice = Vec::new();
    let mut steps = 0;
    for p in &paths {
        let cov: Value = serde_json::from_slice(&std::fs::read(p).unwrap())
            .unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        let (found, n) = listed_twice(&cov);
        steps += n;
        let rel = p.strip_prefix(fixtures()).unwrap().display().to_string();
        twice.extend(found.into_iter().map(|t| format!("{rel}: {t}")));
    }
    // The renames of the goldens: translate agenticspec (part-names, nested) and translate
    // kubernetes (kubernetes-part-names, kubernetes-secrets) each lower a name in one.
    assert!(
        steps >= 40,
        "{steps} translate steps read in {} reports",
        paths.len()
    );
    assert!(twice.is_empty(), "objects listed twice: {twice:#?}");
}

#[test]
fn a_lowered_name_is_a_field_of_its_object_entry_in_every_golden() {
    let mut paths = Vec::new();
    reports(&fixtures(), &mut paths);
    let mut renamed = 0;
    for p in &paths {
        let cov: Value = serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap();
        for s in cov["steps"].as_array().unwrap() {
            for e in s["entries"].as_array().unwrap() {
                let Some(r) = e.get("renamed") else {
                    continue;
                };
                renamed += 1;
                let what = format!("{}: {}", p.display(), e["object"]);
                assert_eq!(e["status"], "mapped_with_loss", "{what}");
                let note = e["note"].as_str().unwrap();
                for k in ["original", "label"] {
                    let name = r[k].as_str().unwrap();
                    assert!(
                        note.contains(name),
                        "{what}: the note names {k} {name}: {note}"
                    );
                }
                assert!(e.get("to").is_some(), "{what}: a lowered name is written");
            }
        }
    }
    assert!(renamed >= 14, "{renamed} renamed entries in the goldens");
}
