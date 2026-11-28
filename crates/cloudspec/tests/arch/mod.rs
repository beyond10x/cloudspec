//! The architecture check (`cloudspec check [--json]`): every committed architecture and every
//! translator output is valid, each `fixtures/cloudspec/broken/<rule>.yaml` is refused for its
//! rule alone, a file that is not YAML gives an error object, and `generate`, `render` and
//! `translate` refuse an architecture the check refuses.

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{cloudspec, coverage, entry, fixtures, fx, scratch, variant_of, yaml_file, T};

const RULES: [&str; 28] = [
    "activation_form",
    "border_without_part",
    "check_form",
    "container_cycle",
    "contract_form",
    "contract_remote_unsupported",
    "contract_version",
    "data_protocol",
    "deployer_path_without_deployer",
    "guarantee_unknown",
    "guarantee_value",
    "host_path_relative",
    "image_digest_missing",
    "instance_without_per",
    "link_declared_twice",
    "parity_form",
    "placement_form",
    "port_published_twice",
    "run_as_missing",
    "socket_cross_scope",
    "unknown_block",
    "unknown_container",
    "unknown_contract",
    "unknown_field",
    "unknown_link_parts",
    "unknown_parity_scope",
    "unknown_protocol",
    "unknown_value",
];

/// The YAML files under a directory, recursively, sorted.
fn yaml_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            yaml_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "yaml") {
            out.push(p);
        }
    }
}

/// `cloudspec check --json` on the files: the exit code and the array it prints.
fn check(files: &[String]) -> (Option<i32>, Vec<Value>) {
    let mut args = vec!["check", "--json"];
    args.extend(files.iter().map(String::as_str));
    let run = cloudspec(&args);
    let out: Value = serde_json::from_slice(&run.stdout).unwrap_or_else(|e| {
        panic!(
            "{e}: {}{}",
            String::from_utf8_lossy(&run.stdout),
            String::from_utf8_lossy(&run.stderr)
        )
    });
    (run.status.code(), out.as_array().unwrap().clone())
}

fn rules_of(r: &Value) -> Vec<&str> {
    r["violations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["rule"].as_str().unwrap())
        .collect()
}

/// The hand-written architectures, `architectures/` (`docs/layers.md` § Layout).
fn architectures() -> PathBuf {
    fixtures().join("../architectures")
}

#[test]
fn every_committed_architecture_and_translator_output_is_valid() {
    let mut paths = Vec::new();
    yaml_files(&fixtures().join("cloudspec"), &mut paths);
    yaml_files(&architectures(), &mut paths);
    let files: Vec<String> = paths
        .iter()
        .filter(|p| !p.components().any(|c| c.as_os_str() == "broken"))
        .filter(|p| !p.to_string_lossy().ends_with(".binding.yaml"))
        .map(|p| p.to_string_lossy().into_owned())
        .chain([fx("render/shop.yaml")])
        .collect();
    assert!(files.len() >= 10, "{files:?}");
    let (code, reports) = check(&files);
    for r in &reports {
        assert_eq!(r["valid"], true, "{r:#}");
        assert_eq!(r["violations"].as_array().unwrap().len(), 0, "{r:#}");
    }
    assert_eq!(code, Some(0));
    assert_eq!(reports.len(), files.len());
}

#[test]
fn the_minimal_example_is_valid_with_a_count_of_0_for_every_rule() {
    let (code, reports) = check(&[fx("cloudspec/minimal.yaml")]);
    assert_eq!(code, Some(0));
    let r = &reports[0];
    assert_eq!(r["valid"], true);
    assert_eq!(r["architecture"], "minimal");
    let kpis = r["kpis"].as_object().unwrap();
    assert_eq!(kpis.keys().map(String::as_str).collect::<Vec<_>>(), RULES);
    assert!(kpis.values().all(|n| n == 0), "{kpis:?}");
}

#[test]
fn each_broken_architecture_is_refused_for_its_rule_alone() {
    let mut paths = Vec::new();
    yaml_files(&fixtures().join("cloudspec/broken"), &mut paths);
    yaml_files(&architectures().join("broken"), &mut paths);
    paths.retain(|p| !p.to_string_lossy().ends_with(".contract.yaml"));
    paths.sort_by_key(|p| p.file_stem().unwrap().to_owned());
    let stems: Vec<String> = paths
        .iter()
        .map(|p| p.file_stem().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(stems, RULES, "one broken architecture per rule");
    for (p, rule) in paths.iter().zip(RULES) {
        let (code, reports) = check(&[p.to_string_lossy().into_owned()]);
        let r = &reports[0];
        assert_eq!(code, Some(1), "{rule}");
        assert_eq!(r["valid"], false, "{rule}");
        let rules = rules_of(r);
        assert!(
            !rules.is_empty() && rules.iter().all(|x| *x == rule),
            "{rule}: {r:#}"
        );
        for (k, n) in r["kpis"].as_object().unwrap() {
            let want = if k == rule { rules.len() } else { 0 };
            assert_eq!(n, want, "{rule}: kpis.{k}");
        }
        for v in r["violations"].as_array().unwrap() {
            assert_eq!(v["gate"], true);
            let subject = v["subject"].as_str().unwrap();
            let link = matches!(
                rule,
                "unknown_link_parts"
                    | "link_declared_twice"
                    | "unknown_protocol"
                    | "socket_cross_scope"
                    | "data_protocol"
            );
            if link {
                let (ends, carries) = subject.split_once(':').unwrap();
                assert!(ends.contains("->") && !carries.is_empty(), "{subject}");
            } else {
                assert!(!subject.is_empty() && !subject.contains("->"), "{subject}");
            }
        }
    }
}

#[test]
fn an_unknown_field_is_named_with_its_path() {
    let (_, reports) = check(&[fx("cloudspec/broken/unknown_field.yaml")]);
    let got: Vec<(&str, &str)> = reports[0]["violations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| {
            let m = v["message"].as_str().unwrap();
            (v["subject"].as_str().unwrap(), m.split(':').next().unwrap())
        })
        .collect();
    assert_eq!(
        got,
        [
            ("shop", "parts.shop.region"),
            ("api", "parts.api.run_as"),
            ("api", "parts.api.shape"),
        ]
    );
}

#[test]
fn a_file_that_is_not_yaml_gives_an_error_object() {
    let path = scratch("arch-not-yaml").join("notes.txt");
    std::fs::write(&path, "not: [yaml\n").unwrap();
    let missing = scratch("arch-missing").join("absent.yaml");
    let files = [
        path.to_string_lossy().into_owned(),
        missing.to_string_lossy().into_owned(),
    ];
    let (code, reports) = check(&files);
    assert_eq!(code, Some(1));
    for (r, f) in reports.iter().zip(&files) {
        let keys: Vec<&str> = r.as_object().unwrap().keys().map(String::as_str).collect();
        assert_eq!(keys, ["error", "file", "valid"], "{r:#}");
        assert_eq!(r["file"], f.as_str());
        assert_eq!(r["valid"], false);
    }
}

#[test]
fn generate_and_render_refuse_a_broken_architecture_with_the_check_printed() {
    let from = fx("cloudspec/broken/unknown_link_parts.yaml");
    let dir = scratch("arch-generate-broken");
    let out = dir.join("out");
    let run = cloudspec(&[
        "generate",
        "kubernetes",
        "--from",
        &from,
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(1));
    let printed: Value = serde_json::from_slice(&run.stdout).unwrap();
    assert_eq!(rules_of(&printed[0]), ["unknown_link_parts"]);
    assert_eq!(std::fs::read_dir(&out).unwrap().count(), 0, "no manifest");

    let page = dir.join("page.html");
    let run = cloudspec(&[
        "render",
        "html",
        "--from",
        &from,
        "--out",
        page.to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(1));
    assert!(!page.exists());
}

#[test]
fn translate_lists_a_violation_of_its_output_as_refused_by_rule() {
    let bundle = variant_of(
        "agenticspec/crossing/crossing.bundle.yaml",
        "arch-translate-protocol",
        "transport: http}",
        "transport: carrier-pigeon}",
    );
    let dir = Path::new(&bundle).parent().unwrap();
    let out = dir.join("arch.yaml");
    let run = cloudspec(&[
        "translate",
        "agenticspec",
        "--from",
        &bundle,
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(1));
    assert!(!out.exists(), "no architecture written on a refusal");
    let cov = coverage(&dir.join("arch.coverage.json"));
    let refused: Vec<&Value> = cov["steps"][0]["entries"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["status"] == "refused")
        .collect();
    assert_eq!(refused.len(), 1, "{refused:?}");
    assert_eq!(refused[0]["rule"], "unknown_protocol");
    assert!(refused[0]["note"]
        .as_str()
        .unwrap()
        .contains("carrier-pigeon"));
}

#[test]
fn a_link_end_packed_in_a_unit_names_the_unit_and_a_link_inside_one_unit_is_a_loss() {
    let dir = fixtures().join("cloudspec/jobs");
    let arch = yaml_file(&dir.join("scheduled-loops.jobs.yaml"));
    let parts = arch["parts"].as_mapping().unwrap();
    for l in arch["links"].as_sequence().unwrap() {
        for k in ["from", "to"] {
            assert!(parts.contains_key(&l[k]), "{l:?}");
        }
    }
    let cov = coverage(&dir.join("scheduled-loops.jobs.coverage.json"));
    let inside = entry(&cov, T, "architecture.document.links[2]");
    assert_eq!(inside["status"], "mapped_with_loss");
    assert_eq!(inside["to"], "parts.core");
    assert_eq!(
        entry(&cov, T, "architecture.document.links[0]")["to"],
        "links[0]"
    );
}
