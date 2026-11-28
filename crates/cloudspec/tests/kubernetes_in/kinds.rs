//! The kinds table `translation/kubernetes-kinds.yaml` (`story:kubernetes-kinds-table`): each
//! `apiVersion` and `kind` to a construct of the architecture format, a field of the binding, or
//! `ignored` with its reason. `translate kubernetes` decides by it alone and reads it once per
//! run.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::Value as Json;
use serde_norway::Value;
use sha2::{Digest, Sha256};

use super::{copy_dir, entries, translate, SHOP};
use crate::{coverage, fixtures, scratch};

fn table_path() -> PathBuf {
    fixtures().join("../translation/kubernetes-kinds.yaml")
}

fn table() -> Value {
    serde_norway::from_slice(&std::fs::read(table_path()).unwrap()).unwrap()
}

fn rows(t: &Value) -> &[Value] {
    t["kinds"].as_sequence().unwrap()
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn format_json() -> Json {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("format/format.json");
    serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap()
}

/// Whether the compiled format table knows a construct: a field of the document, a block, a kind
/// of a block, or a field of a block or of one of its kinds.
fn known(format: &Json, construct: &str) -> bool {
    let segs: Vec<&str> = construct.split('.').collect();
    let blocks = &format["blocks"];
    match segs.as_slice() {
        [one] => {
            format["document"]
                .as_array()
                .unwrap()
                .iter()
                .any(|f| f == one)
                || blocks.get(one).is_some()
        }
        [b, k] => blocks[b]["kinds"].get(k).is_some() || blocks[b]["fields"].get(k).is_some(),
        [b, k, f] => blocks[b]["kinds"][k]["fields"].get(f).is_some(),
        _ => false,
    }
}

/// The top-level fields of a binding file (`src/main.rs`, the binding of `generate kubernetes`).
const BINDING_FIELDS: [&str; 8] = [
    "roles",
    "needs",
    "image_build",
    "frontend",
    "images",
    "target",
    "local_images",
    "systemd",
];

#[test]
fn every_construct_of_the_kinds_table_is_known_to_the_format_table() {
    let format = format_json();
    assert!(
        !known(&format, "workloads.service.colour") && !known(&format, "scopes"),
        "the lookup refuses a construct the format does not know"
    );
    let shapes: BTreeSet<&str> = format["blocks"]["workloads"]["kinds"]["service"]["fields"]
        ["shape"]["values"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    let t = table();
    assert_eq!(t["format"].as_str(), Some("cloudspec-kubernetes-kinds/1"));
    let mut seen = BTreeSet::new();
    for r in rows(&t) {
        let api = r["api_version"].as_str().unwrap();
        let kind = r["kind"].as_str().unwrap();
        assert!(seen.insert((api, kind)), "{api} {kind} twice");
        let forms: Vec<&str> = ["construct", "binding", "ignored"]
            .into_iter()
            .filter(|k| r.get(k).is_some())
            .collect();
        assert_eq!(
            forms.len(),
            1,
            "{api} {kind}: one of construct, binding, ignored"
        );
        if let Some(c) = r.get("construct").and_then(Value::as_str) {
            assert!(
                known(&format, c),
                "{api} {kind}: construct {c} is not in the format table"
            );
            if let Some(shape) = r.get("shape").and_then(Value::as_str) {
                assert!(c.starts_with("workloads."), "{api} {kind}: a shape on {c}");
                assert!(shapes.contains(shape), "{api} {kind}: shape {shape}");
            }
        }
        if let Some(b) = r.get("binding").and_then(Value::as_str) {
            let top = b.split('.').next().unwrap();
            assert!(BINDING_FIELDS.contains(&top), "{api} {kind}: binding {b}");
        }
        if let Some(why) = r.get("ignored") {
            assert!(
                why.as_str().is_some_and(|w| !w.trim().is_empty()),
                "{api} {kind}: ignored names its reason"
            );
        }
    }
}

#[test]
fn translate_kubernetes_reads_the_kinds_table_once_and_lists_every_ignored_row() {
    let (run, out) = translate(&fixtures().join(SHOP), "kinds-once", "arch");
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let cov = coverage(&out.with_file_name("arch.coverage.json"));
    let digest = sha256_hex(&std::fs::read(table_path()).unwrap());
    let read: Vec<&Json> = entries(&cov)
        .into_iter()
        .filter(|e| e["object"] == "translation/kubernetes-kinds.yaml")
        .collect();
    assert_eq!(read.len(), 1, "the table is listed once");
    assert!(
        read[0]["note"].as_str().unwrap().contains(&digest),
        "{}",
        read[0]
    );
    let t = table();
    let ignored: BTreeSet<String> = rows(&t)
        .iter()
        .filter(|r| r.get("ignored").is_some())
        .map(|r| {
            format!(
                "translation/kubernetes-kinds.yaml: {} {}",
                r["api_version"].as_str().unwrap(),
                r["kind"].as_str().unwrap()
            )
        })
        .collect();
    assert!(!ignored.is_empty());
    let listed: BTreeSet<String> = entries(&cov)
        .into_iter()
        .filter(|e| {
            e["object"]
                .as_str()
                .unwrap()
                .starts_with("translation/kubernetes-kinds.yaml: ")
        })
        .map(|e| e["object"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(listed, ignored, "every ignored row is listed");
    for r in rows(&t).iter().filter(|r| r.get("ignored").is_some()) {
        let obj = format!(
            "translation/kubernetes-kinds.yaml: {} {}",
            r["api_version"].as_str().unwrap(),
            r["kind"].as_str().unwrap()
        );
        let e = entries(&cov)
            .into_iter()
            .find(|e| e["object"] == obj.as_str())
            .unwrap();
        assert!(
            e["note"]
                .as_str()
                .unwrap()
                .contains(r["ignored"].as_str().unwrap()),
            "{e}"
        );
    }
}

/// Every object of the files under `dir`: `(apiVersion, kind, id)`.
fn objects(dir: &Path, t: &Value, out: &mut Vec<(String, String, String)>) {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    paths.sort();
    for p in paths {
        if p.is_dir() {
            objects(&p, t, out);
            continue;
        }
        let body = std::fs::read_to_string(&p).unwrap();
        for de in serde_norway::Deserializer::from_str(&body) {
            let d = Value::deserialize(de).unwrap();
            if d.is_null() {
                continue;
            }
            let api = d["apiVersion"].as_str().unwrap().to_owned();
            let kind = d["kind"].as_str().unwrap().to_owned();
            let name = d["metadata"]["name"].as_str().unwrap();
            let cluster = rows(t).iter().any(|r| {
                r["api_version"] == api.as_str()
                    && r["kind"] == kind.as_str()
                    && r.get("cluster").and_then(Value::as_bool) == Some(true)
            });
            let id = match d["metadata"].get("namespace").and_then(Value::as_str) {
                Some(ns) => format!("{kind} {ns}/{name}"),
                None if cluster => format!("{kind} {name}"),
                None => format!("{kind} default/{name}"),
            };
            out.push((api, kind, id));
        }
    }
}

#[test]
fn every_kind_of_the_fixture_render_is_mapped_bound_ignored_or_refused_by_name() {
    let dir = scratch("every-kind").join("in");
    copy_dir(&fixtures().join(SHOP), &dir);
    std::fs::write(
        dir.join("widget.yaml"),
        "apiVersion: example.org/v1\nkind: Widget\nmetadata:\n  name: blue\n  namespace: shop\n",
    )
    .unwrap();
    let (run, out) = translate(&dir, "every-kind-out", "arch");
    assert_eq!(
        run.status.code(),
        Some(1),
        "the foreign Widget stops the run"
    );
    let cov = coverage(&out.with_file_name("arch.coverage.json"));
    let t = table();
    let mut objs = Vec::new();
    objects(&dir, &t, &mut objs);
    let mut kinds = BTreeSet::new();
    for (api, kind, id) in &objs {
        kinds.insert((api.clone(), kind.clone()));
        let e = entries(&cov)
            .into_iter()
            .find(|e| e["object"] == id.as_str())
            .unwrap_or_else(|| panic!("{id} is not in the coverage"));
        let row = rows(&t)
            .iter()
            .find(|r| r["api_version"] == api.as_str() && r["kind"] == kind.as_str());
        match row {
            None => {
                assert_eq!(e["status"], "refused", "{e}");
                assert_eq!(e["rule"], "foreign", "{e}");
            }
            Some(r) if r.get("ignored").is_some() => {
                assert_eq!(e["status"], "mapped", "{e}");
                assert_eq!(
                    e["note"].as_str().unwrap(),
                    format!("ignored: {}", r["ignored"].as_str().unwrap()),
                    "{e}"
                );
            }
            Some(r) if r.get("binding").is_some() => {
                assert_eq!(e["status"], "mapped_with_loss", "{e}");
            }
            Some(_) => assert_ne!(e["status"], "refused", "{e}"),
        }
    }
    assert!(kinds.len() >= 15, "{kinds:?}");
}
