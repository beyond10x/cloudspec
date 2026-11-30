//! The `placement` of a coverage entry whose object is a source part
//! (`architecture.document.parts.<id>`): `packed_in` with `unit`, the target part whose workload
//! runs it, or `kept`, the part written under its own id (the part a unit is named after, an
//! external part, a volume), or `nested` with `digest`, a part that nests another architecture,
//! whose parts `<id>.<part>` are source parts too. Entries for other objects carry none.

use std::collections::BTreeSet;

use super::{coverage, entry, fixtures, T};

const PART: &str = "architecture.document.parts.";

/// Whether an object is a source part itself, not a field of one: an id with no `.`, or
/// `<module>.<part>` under a module the report places `nested`.
fn source_part<'a>(object: &'a str, modules: &BTreeSet<&str>) -> Option<&'a str> {
    let id = object.strip_prefix(PART)?;
    match id.rsplit_once('.') {
        None => Some(id),
        Some((m, _)) => modules.contains(m).then_some(id),
    }
}

#[test]
fn a_packed_part_is_placed_in_its_unit() {
    let cov = coverage(&fixtures().join("cloudspec/packing/packing.coverage.json"));
    for id in ["loop", "page", "chat"] {
        let e = entry(&cov, T, &format!("{PART}{id}"));
        assert_eq!(e["placement"], "packed_in", "{e}");
        assert_eq!(e["unit"], "assistant", "{e}");
    }
}

#[test]
fn the_part_a_unit_is_named_after_is_kept() {
    let cov = coverage(&fixtures().join("cloudspec/packing/packing.coverage.json"));
    let e = entry(&cov, T, &format!("{PART}assistant"));
    assert_eq!(e["placement"], "kept", "{e}");
    assert!(e.get("unit").is_none(), "{e}");
}

#[test]
fn an_external_part_is_kept() {
    let cov = coverage(&fixtures().join("cloudspec/packing/packing.coverage.json"));
    for id in ["model", "user"] {
        let e = entry(&cov, T, &format!("{PART}{id}"));
        assert_eq!(e["placement"], "kept", "{e}");
        assert!(e.get("unit").is_none(), "{e}");
    }
}

#[test]
fn a_volume_part_is_kept() {
    let cov = coverage(&fixtures().join("cloudspec/workload/workload.coverage.json"));
    let e = entry(&cov, T, &format!("{PART}cache"));
    assert_eq!(e["placement"], "kept", "{e}");
    assert!(e.get("unit").is_none(), "{e}");
}

#[test]
fn entries_for_other_objects_carry_no_placement() {
    let cov = coverage(&fixtures().join("cloudspec/packing/packing.coverage.json"));
    for object in [
        "units.assistant",
        "architecture.document.links[0]",
        "ingress[0]",
    ] {
        let e = entry(&cov, T, object);
        assert!(e.get("placement").is_none(), "{e}");
        assert!(e.get("unit").is_none(), "{e}");
    }
}

/// Every coverage report under `fixtures/`: each entry of a source part that is not refused is
/// placed, `kept` exactly when its `to` is the part's own id and `packed_in` when its `to` is the
/// unit's workload; no other entry is placed.
#[test]
fn every_source_part_entry_of_every_fixture_coverage_is_placed() {
    let mut reports = Vec::new();
    for dir in ["cloudspec", "kubernetes"] {
        collect(&fixtures().join(dir), &mut reports);
    }
    let mut placed = 0;
    for path in reports {
        let cov = coverage(&path);
        let steps = cov["steps"].as_array().unwrap();
        // A part whose name is no RFC 1123 label is kept under its label: the entry that says so
        // carries `renamed` (`story:agenticspec-part-names-lowered`).
        let labels: std::collections::BTreeMap<&str, &str> = steps
            .iter()
            .flat_map(|s| s["entries"].as_array().unwrap())
            .filter_map(|e| {
                let r = e.get("renamed")?;
                Some((r["original"].as_str()?, r["label"].as_str()?))
            })
            .collect();
        let modules: BTreeSet<&str> = steps
            .iter()
            .flat_map(|s| s["entries"].as_array().unwrap())
            .filter(|e| e["placement"] == "nested")
            .filter_map(|e| e["object"].as_str()?.strip_prefix(PART))
            .collect();
        for e in steps.iter().flat_map(|s| s["entries"].as_array().unwrap()) {
            let object = e["object"].as_str().unwrap();
            let Some(id) = source_part(object, &modules).filter(|_| e["status"] != "refused")
            else {
                assert!(e.get("placement").is_none(), "{}: {e}", path.display());
                assert!(e.get("unit").is_none(), "{}: {e}", path.display());
                continue;
            };
            placed += 1;
            match e["placement"].as_str() {
                Some("kept") => {
                    let written = labels.get(id).copied().unwrap_or(id);
                    assert_eq!(
                        e["to"],
                        format!("parts.{written}"),
                        "{}: {e}",
                        path.display()
                    );
                    assert!(e.get("unit").is_none(), "{}: {e}", path.display());
                }
                Some("packed_in") => {
                    let unit = e["unit"].as_str().unwrap_or_default();
                    assert!(!unit.is_empty() && unit != id, "{}: {e}", path.display());
                    assert_eq!(e["to"], format!("parts.{unit}"), "{}: {e}", path.display());
                }
                Some("nested") => {
                    let digest = e["digest"].as_str().unwrap_or_default();
                    assert!(digest.starts_with("sha256:"), "{}: {e}", path.display());
                    assert!(e.get("to").is_none(), "{}: {e}", path.display());
                    assert!(e.get("unit").is_none(), "{}: {e}", path.display());
                }
                _ => panic!("{}: no placement on {e}", path.display()),
            }
        }
    }
    assert!(placed >= 40, "{placed} placed entries");
}

fn collect(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            collect(&p, out);
        } else if p.to_string_lossy().ends_with(".coverage.json") {
            out.push(p);
        }
    }
}
