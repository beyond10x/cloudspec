//! `translate kubernetes` on workload names a cluster allows and an RFC 1123 label does not hold
//! (`story:part-name-form`): a workload with a dot in its name, or over 63 characters, is written
//! under the part name derived as a Secret name is (`story:translate-secret-names`), with a loss
//! naming both, and every link and reference uses it; two workloads of one derived name are
//! refused by name (`part_name_collision`). `generate kubernetes` then writes no container name
//! or label value a cluster refuses. The input is `fixtures/kubernetes-in/part-names`, synthetic.

use std::path::{Path, PathBuf};
use std::process::Output;

use serde_json::Value as Json;
use serde_norway::Value;
use sha2::{Digest, Sha256};

use super::{entries, y};
use crate::{cloudspec, coverage, files, fixtures, scratch};

const NAMES: &str = "kubernetes-in/part-names";
const GOLDEN: &str = "cloudspec/kubernetes-part-names";

const DOTTED: &str = "web.v2";
const LONG: &str = "statement-renderer-for-the-quarterly-reports-of-every-region-and-tenant";

/// The derived name the story names: dots to `-`, and a name still over 63 characters cut to 54
/// characters, `-` and the first 8 hex digits of the SHA-256 of the original name.
fn label(original: &str) -> String {
    let dashed = original.replace('.', "-");
    if dashed.len() <= 63 {
        return dashed;
    }
    let hex: String = Sha256::digest(original.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    format!("{}-{}", &dashed[..54], &hex[..8])
}

/// An RFC 1123 label: 1 to 63 lower-case letters, digits and `-`, no `-` at either end.
fn rfc1123_label(x: &str) -> bool {
    (1..=63).contains(&x.len())
        && x.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !x.starts_with('-')
        && !x.ends_with('-')
}

/// `translate kubernetes --from <fixture> --out <scratch>/part-names.yaml`: the run, the output
/// path, the architecture when written and the coverage.
fn run(name: &str) -> (Output, PathBuf, Option<Value>, Json) {
    let out = scratch(name).join("part-names.yaml");
    let o = cloudspec(&[
        "translate",
        "kubernetes",
        "--from",
        fixtures().join(NAMES).to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ]);
    let arch = out
        .is_file()
        .then(|| serde_norway::from_slice(&std::fs::read(&out).unwrap()).unwrap());
    let cov = coverage(&out.with_file_name("part-names.coverage.json"));
    (o, out, arch, cov)
}

/// The run on the fixture: exit 1 for the refused pair, the architecture written all the same.
fn translated(name: &str) -> (Output, PathBuf, Value, Json) {
    let (o, out, arch, cov) = run(name);
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    assert_eq!(
        o.status.code(),
        Some(1),
        "the colliding pair is refused:\n{said}"
    );
    let arch = arch.unwrap_or_else(|| panic!("the architecture of the rest is written:\n{said}"));
    (o, out, arch, cov)
}

fn entry<'a>(cov: &'a Json, object: &str) -> &'a Json {
    entries(cov)
        .into_iter()
        .find(|e| e["object"] == object)
        .unwrap_or_else(|| panic!("{object} is not in the coverage"))
}

/// Every text of `v` outside a `source` mapping, with its path.
fn texts(v: &Value, at: &str, out: &mut Vec<(String, String)>) {
    match v {
        Value::String(t) => out.push((at.to_owned(), t.clone())),
        Value::Sequence(xs) => {
            for (i, x) in xs.iter().enumerate() {
                texts(x, &format!("{at}[{i}]"), out);
            }
        }
        Value::Mapping(m) => {
            for (k, x) in m {
                let k = k.as_str().unwrap_or_default();
                out.push((format!("{at}.<key>"), k.to_owned()));
                if k != "source" {
                    texts(x, &format!("{at}.{k}"), out);
                }
            }
        }
        _ => {}
    }
}

#[test]
fn the_derived_part_names_are_the_ones_the_story_names() {
    assert_eq!(label(DOTTED), "web-v2");
    assert_eq!(LONG.len(), 71);
    assert_eq!(
        label(LONG),
        "statement-renderer-for-the-quarterly-reports-of-every--65fbf3a2"
    );
    for x in [DOTTED, LONG] {
        assert!(!rfc1123_label(x), "{x} is no RFC 1123 label");
        assert!(rfc1123_label(&label(x)), "{} is one", label(x));
    }
}

#[test]
fn part_names_match_the_golden_architecture_and_coverage() {
    let (_, out, _, _) = translated("golden");
    assert_eq!(
        files(out.parent().unwrap()),
        files(&fixtures().join(GOLDEN))
    );
}

#[test]
fn a_dotted_or_long_workload_is_written_under_its_derived_name_in_every_link_and_reference() {
    let (_, _, a, _) = translated("names");
    let parts = a["parts"].as_mapping().unwrap();
    let names: Vec<&str> = parts.keys().filter_map(Value::as_str).collect();
    for n in &names {
        assert!(rfc1123_label(n), "part {n} is an RFC 1123 label: {names:?}");
    }
    for x in [DOTTED, LONG] {
        let part = &a["parts"][label(x).as_str()];
        assert_eq!(part["kind"], y("service"), "{x}: {names:?}");
        assert_eq!(part["in"], y("apps"), "{x}");
    }
    assert_eq!(a["parts"]["worker"]["kind"], y("service"), "a label stays");
    let link = a["links"]
        .as_sequence()
        .unwrap()
        .iter()
        .find(|l| l["from"] == y(&label(DOTTED)))
        .unwrap_or_else(|| panic!("a link from {}: {:?}", label(DOTTED), a["links"]));
    assert_eq!(link["to"], y(&label(LONG)), "{link:?}");
    assert!(
        a["border"]
            .as_sequence()
            .unwrap()
            .contains(&y(&label(DOTTED))),
        "{:?}",
        a["border"]
    );
    let mut all = Vec::new();
    texts(&a, "", &mut all);
    for (at, t) in all {
        assert!(
            !t.contains(DOTTED) && !t.contains(LONG),
            "{at}: {t} names the original outside its source"
        );
    }
}

#[test]
fn every_derived_part_name_is_a_loss_entry_naming_the_kind_object_original_and_label() {
    let (_, _, _, cov) = translated("losses");
    for original in [DOTTED, LONG] {
        let e = entry(&cov, &format!("Deployment apps/{original}"));
        assert_eq!(e["status"], "mapped_with_loss", "{e}");
        assert_eq!(e["to"], format!("parts.{}", label(original)), "{e}");
        assert_eq!(
            e["renamed"],
            serde_json::json!({"kind": "Deployment", "original": original, "label": label(original)}),
            "{e}"
        );
        let note = e["note"].as_str().unwrap();
        assert!(
            note.contains(original) && note.contains(&label(original)),
            "{e}"
        );
    }
    let renamed: Vec<&str> = entries(&cov)
        .into_iter()
        .filter(|e| e.get("renamed").is_some())
        .map(|e| e["object"].as_str().unwrap())
        .collect();
    assert_eq!(
        renamed,
        vec![
            format!("Deployment apps/{DOTTED}"),
            format!("Deployment apps/{LONG}")
        ],
        "a workload named by a label is not renamed"
    );
    assert_eq!(entry(&cov, "Deployment apps/worker")["status"], "mapped");
}

#[test]
fn two_workloads_of_one_derived_name_are_refused_by_name_and_both_listed() {
    let (o, _, a, cov) = translated("collision");
    let refused: Vec<(&str, &str)> = entries(&cov)
        .into_iter()
        .filter(|e| e["status"] == "refused")
        .map(|e| (e["object"].as_str().unwrap(), e["rule"].as_str().unwrap()))
        .collect();
    assert_eq!(
        refused,
        vec![
            ("Deployment apps/api.v1", "part_name_collision"),
            ("Deployment apps/api-v1", "part_name_collision"),
        ]
    );
    for object in ["Deployment apps/api.v1", "Deployment apps/api-v1"] {
        let note = entry(&cov, object)["note"].as_str().unwrap().to_owned();
        assert!(
            note.contains("api-v1, api.v1") && note.contains("name api-v1"),
            "{object}: {note}"
        );
    }
    let stderr = String::from_utf8_lossy(&o.stderr);
    assert!(
        stderr.contains("Deployment apps/api.v1 [part_name_collision]")
            && stderr.contains("Deployment apps/api-v1 [part_name_collision]"),
        "{stderr}"
    );
    assert!(
        a["parts"].get("api-v1").is_none() && a["parts"].get("api.v1").is_none(),
        "neither is written: {:?}",
        a["parts"]
    );
}

/// The generated manifests' container names and `app.kubernetes.io/name` values, by file.
fn names_of(dir: &Path) -> Vec<(String, String)> {
    fn walk(v: &Value, file: &str, out: &mut Vec<(String, String)>) {
        match v {
            Value::Mapping(m) => {
                for (k, x) in m {
                    match (k.as_str(), x) {
                        (Some("app.kubernetes.io/name"), Value::String(t)) => {
                            out.push((format!("{file}: label"), t.clone()));
                        }
                        (Some("containers" | "initContainers"), Value::Sequence(cs)) => {
                            for c in cs {
                                if let Some(n) = c["name"].as_str() {
                                    out.push((format!("{file}: container"), n.to_owned()));
                                }
                            }
                        }
                        _ => {}
                    }
                    walk(x, file, out);
                }
            }
            Value::Sequence(xs) => {
                for x in xs {
                    walk(x, file, out);
                }
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for (file, bytes) in files(dir) {
        let v: Value = serde_norway::from_slice(&bytes).unwrap();
        walk(&v, &file, &mut out);
    }
    out
}

#[test]
fn generate_kubernetes_writes_no_container_name_or_label_value_a_cluster_refuses() {
    let (_, out, _, _) = translated("generate");
    let dir = scratch("generate-out").join("manifests");
    let o = cloudspec(&[
        "generate",
        "kubernetes",
        "--from",
        out.to_str().unwrap(),
        "--out",
        dir.to_str().unwrap(),
    ]);
    assert!(
        o.status.success(),
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    let names = names_of(&dir);
    assert!(
        names.iter().any(|(_, n)| *n == label(DOTTED))
            && names.iter().any(|(_, n)| *n == label(LONG)),
        "{names:?}"
    );
    for (at, n) in &names {
        assert!(rfc1123_label(n), "{at}: {n} is no RFC 1123 label");
    }
}

#[test]
fn the_same_input_gives_the_same_part_names_and_bytes_twice() {
    let (_, x, _, _) = run("twice-a");
    let (_, z, _, _) = run("twice-b");
    assert_eq!(std::fs::read(&x).unwrap(), std::fs::read(&z).unwrap());
    assert_eq!(
        std::fs::read(x.with_file_name("part-names.coverage.json")).unwrap(),
        std::fs::read(z.with_file_name("part-names.coverage.json")).unwrap()
    );
}
