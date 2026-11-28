//! `check kubernetes` on an output directory as a whole: the coverage report beside the manifests
//! (`coverage_missing`, `generated_with_refusal`) and the objects the declared architecture needs
//! (`object_missing`). A directory a refused `generate kubernetes` left behind is refused; every
//! complete golden set under `fixtures/kubernetes/` checks valid against its declared source.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{cloudspec, coverage, fixtures, fx, ok, scratch, REFS, REFUSED};

/// Each complete golden set under `fixtures/kubernetes/` and the source it was generated from.
const SETS: [(&str, &str); 22] = [
    ("neutral", "agenticspec/neutral/neutral.bundle.yaml"),
    ("external", "agenticspec/external/external.bundle.yaml"),
    ("crossing", "agenticspec/crossing/crossing.bundle.yaml"),
    ("workload", "agenticspec/workload/workload.bundle.yaml"),
    ("network", "agenticspec/network/network.bundle.yaml"),
    ("agent", "agenticspec/agent/agent.bundle.yaml"),
    ("packing", "agenticspec/packing/packing.bundle.yaml"),
    ("packing", "cloudspec/packing/packing.yaml"),
    (
        "workstation",
        "agenticspec/workstation/workstation.split.yaml",
    ),
    ("split", "agenticspec/split/workstation.split.yaml"),
    (
        "operator-ui",
        "agenticspec/operator-ui/workstation.operator-ui.yaml",
    ),
    ("jobs", "agenticspec/jobs/scheduled-loops.jobs.yaml"),
    (
        "web-bundle",
        "agenticspec/web-bundle/web-bundle.bundle.yaml",
    ),
    ("web-bundle", "cloudspec/web-bundle/web-bundle.yaml"),
    ("refs", REFS),
    ("registry", "architectures/registry.yaml"),
    ("cluster-api", "architectures/cluster-api.yaml"),
    ("host-services", "architectures/host-services.yaml"),
    ("journeys", "architectures/journeys.yaml"),
    ("workload-config", "architectures/workload-config.yaml"),
    ("neutral", "cloudspec/neutral/control-plane-server.yaml"),
    (
        "operator-ui",
        "cloudspec/operator-ui/workstation.operator-ui.yaml",
    ),
];

/// The sets that are the output of a refused generate (coverage only), with their source.
const REFUSED_SETS: [(&str, &str); 1] = [("host-daemon", "architectures/host-daemon.yaml")];

const OPERATOR_UI: &str = "agenticspec/operator-ui/workstation.operator-ui.yaml";

/// `check kubernetes` on a directory: the exit code and the report.
fn check(dir: &Path, declared: &str) -> (Option<i32>, Value) {
    let run = cloudspec(&[
        "check",
        "kubernetes",
        "--dir",
        dir.to_str().unwrap(),
        "--declared",
        declared,
    ]);
    let report = serde_json::from_slice(&run.stdout).unwrap_or_else(|e| {
        panic!(
            "{e}: {}{}",
            String::from_utf8_lossy(&run.stdout),
            String::from_utf8_lossy(&run.stderr)
        )
    });
    (run.status.code(), report)
}

/// A copy of a golden set under the scratch directory of `name`.
fn copy(set: &str, name: &str) -> PathBuf {
    let dir = scratch(name).join("out");
    std::fs::create_dir_all(&dir).unwrap();
    for e in std::fs::read_dir(fixtures().join("kubernetes").join(set)).unwrap() {
        let p = e.unwrap().path();
        std::fs::copy(&p, dir.join(p.file_name().unwrap())).unwrap();
    }
    dir
}

fn violations(report: &Value) -> &[Value] {
    report["violations"].as_array().unwrap()
}

fn rules(report: &Value) -> BTreeSet<String> {
    violations(report)
        .iter()
        .map(|v| v["rule"].as_str().unwrap().to_owned())
        .collect()
}

/// Each `object_missing` violation as (part, kind).
fn missing(report: &Value) -> BTreeSet<(String, String)> {
    violations(report)
        .iter()
        .filter(|v| v["rule"] == "object_missing")
        .map(|v| {
            (
                v["part"].as_str().unwrap().to_owned(),
                v["kind"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

#[test]
fn every_complete_golden_set_checks_valid_against_its_declared_source() {
    let dirs: BTreeSet<String> = std::fs::read_dir(fixtures().join("kubernetes"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|d| d != "broken")
        .collect();
    let named: BTreeSet<String> = SETS
        .iter()
        .chain(&REFUSED_SETS)
        .map(|(s, _)| (*s).to_owned())
        .collect();
    assert_eq!(
        dirs, named,
        "every golden set names its declared source here"
    );
    for (set, declared) in SETS {
        ok(&[
            "check",
            "kubernetes",
            "--dir",
            &fx(&format!("kubernetes/{set}")),
            "--declared",
            &fx(declared),
        ]);
    }
}

#[test]
fn the_directory_a_refused_generate_left_is_refused_naming_each_refused_entry() {
    for (name, from) in [
        ("refused-host-daemon", "architectures/host-daemon.yaml"),
        ("refused-bundle", REFUSED),
    ] {
        let out = scratch(name).join("out");
        let run = cloudspec(&[
            "generate",
            "kubernetes",
            "--from",
            &fx(from),
            "--out",
            out.to_str().unwrap(),
        ]);
        assert_eq!(run.status.code(), Some(1), "{name}: the generate refuses");
        let written: Vec<String> = std::fs::read_dir(&out)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(written, ["coverage.json"], "{name}");

        let (code, report) = check(&out, &fx(from));
        assert_eq!(code, Some(1), "{name}: {report}");
        assert_eq!(report["valid"], false, "{name}");
        assert_eq!(
            rules(&report),
            BTreeSet::from(["generated_with_refusal".into(), "object_missing".into()]),
            "{name}: {report}"
        );

        let cov = coverage(&out.join("coverage.json"));
        let want: Vec<(String, String)> = cov["steps"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|s| s["entries"].as_array().unwrap())
            .filter(|e| e["status"] == "refused")
            .map(|e| {
                (
                    e["object"].as_str().unwrap().to_owned(),
                    e["rule"].as_str().unwrap().to_owned(),
                )
            })
            .collect();
        assert!(!want.is_empty(), "{name}");
        let got: Vec<(String, String)> = violations(&report)
            .iter()
            .filter(|v| v["rule"] == "generated_with_refusal")
            .map(|v| {
                assert_eq!(v["manifest"], "coverage.json", "{v}");
                (
                    v["object"].as_str().unwrap().to_owned(),
                    v["refusal"].as_str().unwrap().to_owned(),
                )
            })
            .collect();
        assert_eq!(
            got, want,
            "{name}: one violation per refused entry, in order"
        );
    }
}

#[test]
fn a_refused_generate_of_process_workloads_misses_each_workload_object() {
    let out = scratch("refused-process").join("out");
    let from = fx("architectures/host-daemon.yaml");
    let run = cloudspec(&[
        "generate",
        "kubernetes",
        "--from",
        &from,
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(1));
    let (_, report) = check(&out, &from);
    let want: BTreeSet<(String, String)> = ["build-job", "node-daemon", "pool-daemon"]
        .iter()
        .map(|p| ((*p).to_owned(), "workload".to_owned()))
        .collect();
    assert_eq!(missing(&report), want, "{report}");
}

#[test]
fn a_directory_without_coverage_is_refused_by_name() {
    let dir = copy("refs", "check-no-coverage");
    std::fs::remove_file(dir.join("coverage.json")).unwrap();
    let (code, report) = check(&dir, &fx(REFS));
    assert_eq!(code, Some(1), "{report}");
    let v = violations(&report);
    assert_eq!(v.len(), 1, "{report}");
    assert_eq!(v[0]["rule"], "coverage_missing");
    assert_eq!(v[0]["manifest"], "coverage.json");
}

#[test]
fn a_directory_lacking_a_declared_object_is_refused_naming_the_part_and_the_kind() {
    let dir = copy("operator-ui", "check-object-missing");
    for f in [
        "deployment-workstation-operator-ui-core.yaml",
        "service-workstation-operator-ui-core.yaml",
        "ingress-workstation-operator-ui-operator-ui.yaml",
        "statefulset-workstation-operator-ui-worker.yaml",
    ] {
        std::fs::remove_file(dir.join(f)).unwrap();
    }
    let (code, report) = check(&dir, &fx(OPERATOR_UI));
    assert_eq!(code, Some(1), "{report}");
    assert_eq!(
        rules(&report),
        BTreeSet::from(["object_missing".into()]),
        "{report}"
    );
    let want: BTreeSet<(String, String)> = [
        ("core", "Deployment"),
        ("core", "Service"),
        ("operator-ui", "Ingress"),
        ("worker", "StatefulSet"),
    ]
    .iter()
    .map(|(p, k)| ((*p).to_owned(), (*k).to_owned()))
    .collect();
    assert_eq!(missing(&report), want, "{report}");
    assert_eq!(violations(&report).len(), want.len(), "{report}");
}

#[test]
fn the_refused_bundle_misses_its_statefulset() {
    let out = scratch("refused-statefulset").join("out");
    let from = fx(REFUSED);
    let run = cloudspec(&[
        "generate",
        "kubernetes",
        "--from",
        &from,
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(1));
    let (_, report) = check(&out, &from);
    assert!(
        missing(&report).contains(&("job".to_owned(), "StatefulSet".to_owned())),
        "{report}"
    );
}
