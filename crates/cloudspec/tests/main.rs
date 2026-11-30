//! The one integration-test binary of cloudspec. Every test runs the `cloudspec` binary on the
//! committed fixtures under `fixtures/` and writes only under the cargo target directory. No test
//! makes a network request.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Output;

use serde_json::Value;
use sha2::{Digest, Sha256};

mod agents;
mod apart;
mod arch;
mod batch;
mod beside_media;
mod binding;
mod bundles;
mod check;
mod config;
mod contract_ports;
mod contracts;
mod coverage_objects;
mod devices;
mod egress_hosts;
mod endpoint_hosts;
mod ess_kubernetes;
mod esssystem;
mod frontends;
mod gateway;
mod groups;
mod host;
mod journeys;
mod kinds;
mod known;
mod kpis;
mod kubernetes_in;
mod l4;
mod load;
mod marked;
mod measured;
mod nested;
mod nodeaddr;
mod nodes;
mod not_expressed;
mod packing;
mod part_names;
mod placement;
mod pool_labels;
mod pools;
mod ports;
mod programs;
mod reference;
mod remote;
mod render;
mod runtime_ports;
mod scope_pools;
mod scope_tolerations;
mod scratchdirs;
mod secrets;
mod simulate;
mod spread;
mod step_refusal;
mod systemd;
mod telemetry;
mod tiers;
mod unitfiles;
mod volumes;
mod weft;
mod workloads;

const BUNDLE: &str = "agenticspec/neutral/neutral.bundle.yaml";
const REFS: &str = "architectures/refs.yaml";
const CLUSTER_API: &str = "architectures/cluster-api.yaml";

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
}

/// The hand-written architectures (`docs/layers.md` § Layout): `architectures/<name>.yaml`, a
/// binding beside as `<name>.binding.yaml`, and `broken/<rule>.yaml`.
fn architectures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../architectures")
}

/// A committed input: a path under `architectures/` from the repository root, any other path
/// under `fixtures/`.
fn fx(rel: &str) -> String {
    match rel.strip_prefix("architectures/") {
        Some(rest) => architectures().join(rest),
        None => fixtures().join(rel),
    }
    .to_string_lossy()
    .into_owned()
}

/// The name of the running test: `NEXTEST_TEST_NAME` under cargo-nextest (one process per
/// test), else the name of the thread libtest runs it on.
fn test_name() -> String {
    std::env::var("NEXTEST_TEST_NAME")
        .ok()
        .or_else(|| std::thread::current().name().map(String::from))
        .unwrap_or_else(|| "main".into())
        .replace("::", "-")
}

/// A fresh, empty directory under the target directory, below one directory per test, so no
/// test removes a directory another test running beside it writes, whatever name both pass.
fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("cloudspec-tests")
        .join(test_name())
        .join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn a_scratch_directory_lies_in_a_directory_of_its_own_test() {
    let dir = scratch("probe");
    let parent = dir
        .parent()
        .unwrap()
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    assert_eq!(
        parent, "a_scratch_directory_lies_in_a_directory_of_its_own_test",
        "two tests passing one name get two directories"
    );
}

/// Run the `cloudspec` binary. Every directory a `generate kubernetes` run writes is held to
/// [`assert_apply_order`], so each directory a test generates is; every coverage report a
/// `translate` or `generate kubernetes` run writes beside its `--out` is held to
/// [`assert_one_entry_per_object`].
fn cloudspec(args: &[&str]) -> Output {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_cloudspec"))
        .args(args)
        .output()
        .expect("the cloudspec binary runs");
    let target = args
        .windows(2)
        .find(|w| w[0] == "--out")
        .map(|w| PathBuf::from(w[1]));
    if args.starts_with(&["generate", "kubernetes"]) {
        if let Some(dir) = target.as_ref().filter(|d| d.is_dir()) {
            assert_apply_order(dir);
        }
    }
    if args.first() == Some(&"translate") || args.starts_with(&["generate", "kubernetes"]) {
        let cov = target.map(|t| t.with_extension("coverage.json"));
        if let Some(text) = cov.as_ref().and_then(|c| std::fs::read(c).ok()) {
            let cov: Value = serde_json::from_slice(&text).unwrap();
            assert_one_entry_per_object(&cov, &format!("{args:?}"));
        }
    }
    out
}

/// The objects a translate step of the coverage report `cov` lists more than once, each with
/// its step (`story:coverage-rename-one-entry`), and the number of translate steps read.
fn listed_twice(cov: &Value) -> (Vec<String>, usize) {
    let mut twice = Vec::new();
    let mut steps = 0;
    for s in cov["steps"].as_array().into_iter().flatten() {
        let step = s["step"].as_str().unwrap_or("");
        if !step.starts_with("translate ") {
            continue;
        }
        steps += 1;
        let mut seen = std::collections::BTreeSet::new();
        for e in s["entries"].as_array().into_iter().flatten() {
            let object = e["object"].as_str().unwrap_or("");
            if !seen.insert(object) {
                twice.push(format!("{step}: {object}"));
            }
        }
    }
    (twice, steps)
}

/// A translator lists each source object of its step once: a name it lowered is the `renamed`
/// field of that object's entry, never an entry of its own.
fn assert_one_entry_per_object(cov: &Value, what: &str) {
    let (twice, _) = listed_twice(cov);
    assert!(
        twice.is_empty(),
        "{what}: an object listed twice in one translate step: {twice:#?}"
    );
}

/// `story:manifests-apply-order`: `kubectl apply -f <dir>` reads the files in byte order, so each
/// Namespace's file sorts before every file of an object in that namespace, and no two files
/// sort as equal (not even with case folded). Returns the number of Namespaces seen.
fn assert_apply_order(dir: &Path) -> usize {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".yaml") || n.ends_with(".yml") || n.ends_with(".json"))
        .collect();
    names.sort();
    let folded: std::collections::BTreeSet<String> =
        names.iter().map(|n| n.to_lowercase()).collect();
    assert_eq!(
        folded.len(),
        names.len(),
        "{}: two files sort as equal",
        dir.display()
    );
    // The namespace of each file's objects, and the file of each Namespace.
    let mut of_file: Vec<(String, Vec<String>)> = Vec::new();
    let mut namespace_file: BTreeMap<String, String> = BTreeMap::new();
    for n in &names {
        let text = std::fs::read_to_string(dir.join(n)).unwrap();
        let mut nss = Vec::new();
        for doc in serde_norway::Deserializer::from_str(&text) {
            let Ok(v) = <serde_norway::Value as serde::Deserialize>::deserialize(doc) else {
                continue;
            };
            let kind = v.get("kind").and_then(serde_norway::Value::as_str);
            let meta = |k: &str| {
                v.get("metadata")
                    .and_then(|m| m.get(k))
                    .and_then(serde_norway::Value::as_str)
                    .map(String::from)
            };
            if kind == Some("Namespace") {
                if let Some(ns) = meta("name") {
                    assert!(
                        namespace_file.insert(ns.clone(), n.clone()).is_none(),
                        "{}: Namespace {ns} twice",
                        dir.display()
                    );
                }
            } else if let Some(ns) = meta("namespace") {
                nss.push(ns);
            }
        }
        of_file.push((n.clone(), nss));
    }
    for (file, nss) in &of_file {
        for ns in nss {
            if let Some(nf) = namespace_file.get(ns) {
                assert!(
                    nf.as_bytes() < file.as_bytes(),
                    "{}: Namespace {ns} is in {nf}, which sorts after {file}, a file of an object in it",
                    dir.display()
                );
            }
        }
    }
    namespace_file.len()
}

#[test]
fn every_golden_namespace_file_sorts_before_the_objects_of_its_namespace() {
    let mut dirs = 0;
    let mut namespaces = 0;
    for set in std::fs::read_dir(fixtures().join("kubernetes")).unwrap() {
        let set = set.unwrap().path();
        if !set.is_dir() {
            continue;
        }
        let nested: Vec<PathBuf> = if set.file_name().unwrap() == "broken" {
            std::fs::read_dir(&set)
                .unwrap()
                .map(|e| e.unwrap().path())
                .collect()
        } else {
            vec![set]
        };
        for d in nested {
            namespaces += assert_apply_order(&d);
            dirs += 1;
        }
    }
    assert!(dirs >= 30, "{dirs} golden directories");
    assert!(namespaces >= 30, "{namespaces} Namespaces");
    // The file name itself: `00-namespace-<ns>.yaml`.
    let refs = fixtures().join("kubernetes/refs");
    assert!(refs.join("00-namespace-shop.yaml").is_file());
    assert!(!refs.join("namespace-shop.yaml").exists());
}

fn ok(args: &[&str]) -> Output {
    let out = cloudspec(args);
    assert!(
        out.status.success(),
        "cloudspec {args:?} failed:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    out
}

/// Every file of a directory, by name, with its bytes.
fn files(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .map(|p| {
            (
                p.file_name().unwrap().to_string_lossy().into_owned(),
                std::fs::read(&p).unwrap(),
            )
        })
        .collect()
}

/// The coverage report `generate kubernetes` and `generate systemd` write beside the output
/// directory `<dir>` when `--coverage` names none: `<dir>.coverage.json`.
fn beside(dir: &Path) -> PathBuf {
    let name = dir.file_name().unwrap().to_string_lossy();
    dir.with_file_name(format!("{name}.coverage.json"))
}

/// The key of the coverage report in [`output`].
const BESIDE: &str = "<coverage beside>";

/// The files of an output directory, by name, and the coverage report beside it under [`BESIDE`].
fn output(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    let files = if dir.is_dir() {
        files(dir)
    } else {
        BTreeMap::new()
    };
    with_coverage(dir, files)
}

/// `files` of the output directory `dir` with the coverage report beside it under [`BESIDE`].
fn with_coverage(dir: &Path, mut files: BTreeMap<String, Vec<u8>>) -> BTreeMap<String, Vec<u8>> {
    if let Ok(bytes) = std::fs::read(beside(dir)) {
        files.insert(BESIDE.into(), bytes);
    }
    files
}

fn generate(from: &str, name: &str) -> PathBuf {
    let out = scratch(name).join("out");
    ok(&[
        "generate",
        "kubernetes",
        "--from",
        from,
        "--out",
        out.to_str().unwrap(),
    ]);
    out
}

fn coverage(path: &Path) -> Value {
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

/// The entry of a coverage report for an object, in the named step.
fn entry<'a>(cov: &'a Value, step: &str, object: &str) -> &'a Value {
    cov["steps"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["step"] == step)
        .flat_map(|s| s["entries"].as_array().unwrap())
        .find(|e| e["object"] == object)
        .unwrap_or_else(|| panic!("no coverage entry for {object} in {step}"))
}

/// The bundles with golden outputs: the case directory, the bundle file and the stem of the
/// translated architecture under `fixtures/cloudspec/<case>/`. `neutral` is the older bundle
/// format (no `external`, no `mount`, no `bind`).
const CASES: [(&str, &str, &str); 11] = [
    ("neutral", BUNDLE, "control-plane-server"),
    (
        "external",
        "agenticspec/external/external.bundle.yaml",
        "external",
    ),
    (
        "crossing",
        "agenticspec/crossing/crossing.bundle.yaml",
        "crossing",
    ),
    (
        "workload",
        "agenticspec/workload/workload.bundle.yaml",
        "workload",
    ),
    ("network", NETWORK, "network"),
    ("agent", "agenticspec/agent/agent.bundle.yaml", "agent"),
    (
        "packing",
        "agenticspec/packing/packing.bundle.yaml",
        "packing",
    ),
    (
        "shared-volume",
        "agenticspec/shared-volume/shared-volume.bundle.yaml",
        "shared-volume",
    ),
    (
        "unit-files",
        "agenticspec/unit-files/unit-files.bundle.yaml",
        "unit-files",
    ),
    (
        "part-names",
        "agenticspec/part-names/part-names.bundle.yaml",
        "part-names",
    ),
    ("nested", "agenticspec/nested/nested.bundle.yaml", "nested"),
];
const EXTERNAL: &str = "agenticspec/external/external.bundle.yaml";
const CROSSING: &str = "agenticspec/crossing/crossing.bundle.yaml";
const WORKLOAD: &str = "agenticspec/workload/workload.bundle.yaml";
const REFUSED: &str = "agenticspec/refused/refused.bundle.yaml";
const NETWORK: &str = "agenticspec/network/network.bundle.yaml";

#[test]
fn input_fixtures_match_their_sha256sums() {
    let mut n = 0;
    for d in std::fs::read_dir(fixtures().join("agenticspec")).unwrap() {
        let dir = d.unwrap().path();
        let sums = std::fs::read_to_string(dir.join("SHA256SUMS")).unwrap();
        for line in sums.lines() {
            let (want, file) = line.split_once("  ").unwrap();
            let mut got = String::new();
            for b in Sha256::digest(std::fs::read(dir.join(file)).unwrap()) {
                write!(got, "{b:02x}").unwrap();
            }
            assert_eq!(got, want, "{}/{file}", dir.display());
            n += 1;
        }
    }
    assert_eq!(n, 22);
}

#[test]
fn translate_matches_the_golden_architecture_and_coverage() {
    for (case, bundle, stem) in CASES {
        let dir = scratch(&format!("translate-{case}"));
        let out = dir.join(format!("{stem}.yaml"));
        ok(&[
            "translate",
            "agenticspec",
            "--from",
            &fx(bundle),
            "--out",
            out.to_str().unwrap(),
        ]);
        assert_eq!(
            files(&dir),
            files(&fixtures().join(format!("cloudspec/{case}"))),
            "{case}"
        );
    }
}

#[test]
fn generate_from_the_bundle_matches_the_golden_manifests() {
    for (case, bundle, _) in CASES {
        let out = generate(&fx(bundle), &format!("generate-bundle-{case}"));
        assert_eq!(
            output(&out),
            output(&fixtures().join(format!("kubernetes/{case}"))),
            "{case}"
        );
    }
}

#[test]
fn generate_from_the_translated_architecture_writes_the_same_manifests() {
    for (case, _, stem) in CASES {
        if case == "workload" {
            continue; // target.images lives in the bundle only; covered below
        }
        if case == "agent" {
            continue; // the runtime of role agent-runtime is bound in the bundle; tests/agents
        }
        let out = generate(
            &fx(&format!("cloudspec/{case}/{stem}.yaml")),
            &format!("generate-arch-{case}"),
        );
        let want = files(&fixtures().join(format!("kubernetes/{case}")));
        let got = files(&out);
        assert_eq!(got, want, "{case}");
    }
}

#[test]
fn generate_from_a_hand_written_architecture_matches_the_golden_manifests() {
    let out = generate(&fx(REFS), "generate-refs");
    assert_eq!(output(&out), output(&fixtures().join("kubernetes/refs")));
}

#[test]
fn a_pod_mounts_the_cluster_api_token_only_for_a_declared_cluster_api_need() {
    let out = generate(&fx(CLUSTER_API), "generate-cluster-api");
    let golden = fixtures().join("kubernetes/cluster-api");
    assert_eq!(output(&out), output(&golden));
    let read = |f: &str| std::fs::read_to_string(golden.join(f)).unwrap();
    assert!(read("deployment-ops-controller.yaml").contains("automountServiceAccountToken: true\n"));
    assert!(read("deployment-ops-worker.yaml").contains("automountServiceAccountToken: false\n"));
    let cov = coverage(&beside(&golden));
    let g = "generate kubernetes";
    let e = entry(&cov, g, "parts.controller.needs[0]");
    assert_eq!(e["to"], "automountServiceAccountToken: true");
    assert!(e["note"]
        .as_str()
        .unwrap()
        .contains("mounted for the declared cluster_api need"));
    let e = entry(&cov, g, "parts.worker.needs");
    assert_eq!(e["to"], "automountServiceAccountToken: false");
    assert!(e["note"]
        .as_str()
        .unwrap()
        .contains("cluster API token not mounted"));
    ok(&[
        "check",
        "kubernetes",
        "--dir",
        golden.to_str().unwrap(),
        "--declared",
        &fx(CLUSTER_API),
    ]);
}

#[test]
fn every_golden_pod_spec_sets_the_token_mount_false_but_for_the_declared_need() {
    let mut pods = 0;
    for set in std::fs::read_dir(fixtures().join("kubernetes")).unwrap() {
        let set = set.unwrap().path();
        if !set.is_dir() || set.file_name().unwrap() == "broken" {
            continue;
        }
        for (name, bytes) in files(&set) {
            if !name.ends_with(".yaml") {
                continue;
            }
            let doc: serde_norway::Value = serde_norway::from_slice(&bytes).unwrap();
            let mut specs = Vec::new();
            pod_specs(&doc, &mut specs);
            for spec in specs {
                pods += 1;
                let want = set.ends_with("cluster-api") && name == "deployment-ops-controller.yaml";
                assert_eq!(
                    spec.get("automountServiceAccountToken")
                        .and_then(serde_norway::Value::as_bool),
                    Some(want),
                    "{}/{name}",
                    set.display()
                );
            }
        }
    }
    assert!(pods >= 30, "{pods} pod specs");
}

/// Every pod spec of a document: a mapping that holds `containers`.
fn pod_specs<'a>(v: &'a serde_norway::Value, out: &mut Vec<&'a serde_norway::Value>) {
    match v {
        serde_norway::Value::Mapping(m) => {
            if m.contains_key("containers") {
                out.push(v);
            }
            m.values().for_each(|x| pod_specs(x, out));
        }
        serde_norway::Value::Sequence(xs) => xs.iter().for_each(|x| pod_specs(x, out)),
        _ => {}
    }
}

#[test]
fn two_runs_give_the_same_bytes() {
    let a = generate(&fx(BUNDLE), "determinism-a");
    let b = generate(&fx(BUNDLE), "determinism-b");
    assert_eq!(output(&a), output(&b));
    let dir = scratch("determinism-translate");
    let (x, y) = (dir.join("x.yaml"), dir.join("y.yaml"));
    for p in [&x, &y] {
        ok(&[
            "translate",
            "agenticspec",
            "--from",
            &fx(BUNDLE),
            "--out",
            p.to_str().unwrap(),
        ]);
    }
    assert_eq!(std::fs::read(&x).unwrap(), std::fs::read(&y).unwrap());
    assert_eq!(
        std::fs::read(dir.join("x.coverage.json")).unwrap(),
        std::fs::read(dir.join("y.coverage.json")).unwrap()
    );
}

#[test]
fn coverage_names_each_quirk_of_the_bundle() {
    let cov = coverage(&fixtures().join("kubernetes/neutral.coverage.json"));
    let t = "translate agenticspec";
    let g = "generate kubernetes";

    // The loopback address is no served port; no port is derived from it.
    let address = entry(
        &cov,
        t,
        "architecture.document.parts.control-plane-server.address",
    );
    assert_eq!(address["status"], "mapped_with_loss");
    for check in ["ready", "alive"] {
        let e = entry(
            &cov,
            g,
            &format!("parts.control-plane-server.checks.{check}"),
        );
        assert_eq!(e["status"], "mapped_with_loss");
        assert!(e["note"]
            .as_str()
            .unwrap()
            .contains("no served port declared"));
    }
    let manifests = std::fs::read_to_string(
        fixtures().join("kubernetes/neutral/statefulset-cluster-control-plane-server.yaml"),
    )
    .unwrap();
    assert!(!manifests.contains("8080") && !manifests.contains("Probe"));

    // Image name and digest come from two fields.
    let image = entry(&cov, t, "units.control-plane-server.code.runtime");
    assert_eq!(image["status"], "mapped");
    assert!(image["note"]
        .as_str()
        .unwrap()
        .contains("runtimes.<digest>.image"));
    assert!(manifests.contains(
        "image: registry.example/control-plane-server@sha256:0000000000000000000000000000000000000000000000000000000000000000"
    ));

    // The unit's isolation is what its parts need; the target gives more: no conflict.
    let iso = entry(&cov, t, "units.control-plane-server.isolation");
    assert_eq!(iso["status"], "mapped");
    assert!(iso["note"]
        .as_str()
        .unwrap()
        .contains("the target gives container"));

    // No ingress: no ClusterIP Service, only the headless governing Service of the StatefulSet.
    assert_eq!(entry(&cov, t, "ingress")["status"], "mapped");
    let services: Vec<String> = files(&fixtures().join("kubernetes/neutral"))
        .into_keys()
        .filter(|f| f.starts_with("service-"))
        .collect();
    assert_eq!(
        services,
        ["service-cluster-control-plane-server-headless.yaml"]
    );

    for step in cov["steps"].as_array().unwrap() {
        assert_eq!(step["counts"]["refused"], 0);
    }
}

#[test]
fn every_generated_object_carries_its_source() {
    for set in [
        "kubernetes/neutral",
        "kubernetes/refs",
        "kubernetes/external",
        "kubernetes/crossing",
        "kubernetes/workload",
        "kubernetes/network",
        "kubernetes/packing",
        "kubernetes/split",
        "kubernetes/operator-ui",
        "kubernetes/jobs",
        "kubernetes/served-names",
        "kubernetes/registry",
        "kubernetes/cluster-api",
        "kubernetes/host-services",
        "kubernetes/web-bundle",
        "kubernetes/ess-directory",
        "kubernetes/ess-artifact",
        "kubernetes/model-gateway",
    ] {
        for (name, bytes) in files(&fixtures().join(set)) {
            if !name.ends_with(".yaml") {
                continue;
            }
            let doc: serde_norway::Value = serde_norway::from_slice(&bytes).unwrap();
            let mut metas = Vec::new();
            metadata(&doc, false, &mut metas);
            assert!(!metas.is_empty(), "{set}/{name}");
            for (m, claim) in metas {
                for key in [
                    "cloudspec/source-format",
                    "cloudspec/source-digest",
                    "cloudspec/source-path",
                ] {
                    let v = m
                        .get("annotations")
                        .and_then(|a| a.get(key))
                        .and_then(|v| v.as_str());
                    if claim {
                        // A claim template cannot change in place: it carries no provenance.
                        assert!(v.is_none(), "{set}/{name}: a claim template has {key}");
                    } else {
                        assert!(
                            v.is_some_and(|v| !v.is_empty()),
                            "{set}/{name}: an object lacks {key}"
                        );
                    }
                }
            }
        }
    }
}

/// Every `metadata` mapping of a document: the object's, a pod template's, a claim template's;
/// true for one under `volumeClaimTemplates`.
fn metadata<'a>(
    v: &'a serde_norway::Value,
    claim: bool,
    out: &mut Vec<(&'a serde_norway::Value, bool)>,
) {
    match v {
        serde_norway::Value::Mapping(m) => {
            for (k, x) in m {
                if k.as_str() == Some("metadata") {
                    out.push((x, claim));
                }
                metadata(x, claim || k.as_str() == Some("volumeClaimTemplates"), out);
            }
        }
        serde_norway::Value::Sequence(xs) => xs.iter().for_each(|x| metadata(x, claim, out)),
        _ => {}
    }
}

#[test]
fn the_check_accepts_the_golden_manifest_sets() {
    ok(&[
        "check",
        "kubernetes",
        "--dir",
        &fx("kubernetes/neutral"),
        "--declared",
        &fx(BUNDLE),
    ]);
    ok(&[
        "check",
        "kubernetes",
        "--dir",
        &fx("kubernetes/neutral"),
        "--declared",
        &fx("cloudspec/neutral/control-plane-server.yaml"),
    ]);
    ok(&[
        "check",
        "kubernetes",
        "--dir",
        &fx("kubernetes/refs"),
        "--declared",
        &fx(REFS),
    ]);
    for (case, bundle, stem) in &CASES[1..] {
        for declared in [fx(bundle), fx(&format!("cloudspec/{case}/{stem}.yaml"))] {
            ok(&[
                "check",
                "kubernetes",
                "--dir",
                &fx(&format!("kubernetes/{case}")),
                "--declared",
                &declared,
            ]);
        }
    }
}

#[test]
fn the_check_refuses_each_broken_set_for_its_case_alone_and_never_prints_the_value() {
    let cases = [
        (
            "secret-undeclared-ref",
            "secret_undeclared",
            vec!["db-password"],
        ),
        (
            "secret-undeclared-generator",
            "secret_undeclared",
            vec!["db-password"],
        ),
        (
            "secret-value-literal",
            "secret_value",
            vec!["lit-7f3a9c-never-print"],
        ),
        (
            "secret-value-data",
            "secret_value",
            vec!["ZmFrZQ==", "fake"],
        ),
        (
            "secret-value-stringdata",
            "secret_value",
            vec!["str-7f3a9c-never-print"],
        ),
        (
            "egress-undeclared",
            "egress_undeclared",
            vec!["exfil.example"],
        ),
        (
            "egress-unknown-key",
            "egress_unknown_key",
            vec!["payments.example"],
        ),
        (
            "egress-rule-undeclared",
            "egress_undeclared",
            vec!["192.0.2"],
        ),
    ];
    let dirs: Vec<String> = std::fs::read_dir(fixtures().join("kubernetes/broken"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(dirs.len(), cases.len(), "one case per broken set: {dirs:?}");
    for (dir, rule, values) in cases {
        // A broken set is the files that, laid over the complete set `kubernetes/refs` (its
        // coverage beside it and every object REFS needs), make one refusal of the check.
        let set = scratch(&format!("broken-{dir}")).join("set");
        std::fs::create_dir_all(&set).unwrap();
        for from in [
            "kubernetes/refs".to_owned(),
            format!("kubernetes/broken/{dir}"),
        ] {
            for e in std::fs::read_dir(fixtures().join(from)).unwrap() {
                let p = e.unwrap().path();
                std::fs::copy(&p, set.join(p.file_name().unwrap())).unwrap();
            }
        }
        std::fs::copy(beside(&fixtures().join("kubernetes/refs")), beside(&set)).unwrap();
        let out = cloudspec(&[
            "check",
            "kubernetes",
            "--dir",
            set.to_str().unwrap(),
            "--declared",
            &fx(REFS),
        ]);
        assert_eq!(out.status.code(), Some(1), "{dir}");
        let report: Value = serde_json::from_slice(&out.stdout).unwrap();
        let v = report["violations"].as_array().unwrap();
        assert_eq!(v.len(), 1, "{dir}: {v:?}");
        assert_eq!(v[0]["rule"], rule, "{dir}");
        assert!(
            v[0]["manifest"].as_str().is_some_and(|m| !m.is_empty())
                && v[0]["path"].as_str().is_some_and(|p| !p.is_empty())
        );
        let all = [out.stdout, out.stderr].concat();
        for value in values {
            assert!(
                !all.windows(value.len()).any(|w| w == value.as_bytes()),
                "{dir} printed {value}"
            );
        }
    }
}

/// The neutral fixture bundle with one text replacement, written to the scratch directory.
fn variant(name: &str, from: &str, to: &str) -> String {
    variant_of(BUNDLE, name, from, to)
}

/// A fixture file with one text replacement, written to the scratch directory.
fn variant_of(src: &str, name: &str, from: &str, to: &str) -> String {
    let text = std::fs::read_to_string(fx(src)).unwrap();
    assert!(text.contains(from), "{from}");
    let path = scratch(name).join("bundle.yaml");
    std::fs::write(&path, text.replacen(from, to, 1)).unwrap();
    path.to_string_lossy().into_owned()
}

fn read(path: &str) -> String {
    std::fs::read_to_string(fixtures().join(path)).unwrap()
}

fn translate_variant(bundle: &str) -> (Option<i32>, Value, Option<String>) {
    let dir = Path::new(bundle).parent().unwrap();
    let out = dir.join("arch.yaml");
    let run = cloudspec(&[
        "translate",
        "agenticspec",
        "--from",
        bundle,
        "--out",
        out.to_str().unwrap(),
    ]);
    (
        run.status.code(),
        coverage(&dir.join("arch.coverage.json")),
        std::fs::read_to_string(&out).ok(),
    )
}

const ZEROS: &str = "sha256:0000000000000000000000000000000000000000000000000000000000000000";

#[test]
fn an_image_named_with_its_digest_is_accepted_in_the_unit_and_in_runtimes() {
    let joined = format!("registry.example/control-plane-server@{ZEROS}");
    let unit = variant(
        "image-unit",
        &format!("  code:\n    runtime: {ZEROS}"),
        &format!("  code:\n    runtime: {joined}"),
    );
    let (code, _, arch) = translate_variant(&unit);
    assert_eq!(code, Some(0));
    assert!(arch.unwrap().contains(&format!("image: {joined}")));
    let rt = variant(
        "image-runtime",
        "    image: registry.example/control-plane-server\n    name: core",
        &format!("    image: {joined}\n    name: core"),
    );
    let (code, _, arch) = translate_variant(&rt);
    assert_eq!(code, Some(0));
    assert!(arch.unwrap().contains(&format!("image: {joined}")));
}

#[test]
fn a_runtime_without_a_digest_is_refused_by_name() {
    let b = variant(
        "image-no-digest",
        &format!("  code:\n    runtime: {ZEROS}"),
        "  code:\n    runtime: registry.example/control-plane-server",
    );
    let (code, cov, arch) = translate_variant(&b);
    assert_eq!(code, Some(1));
    assert!(arch.is_none());
    let e = entry(
        &cov,
        "translate agenticspec",
        "units.control-plane-server.code.runtime",
    );
    assert_eq!(
        (e["status"].as_str(), e["rule"].as_str()),
        (Some("refused"), Some("runtime_digest_missing"))
    );
}

#[test]
fn a_served_port_from_ingress_gives_probes_and_a_service() {
    let b = variant(
        "ingress",
        "\ningress: []\n",
        "\ningress:\n- unit: control-plane-server\n  port: 9090\n",
    );
    let out = generate(&b, "ingress-out");
    let got = files(&out);
    assert!(got.contains_key("service-cluster-control-plane-server.yaml"));
    let sts =
        String::from_utf8(got["statefulset-cluster-control-plane-server.yaml"].clone()).unwrap();
    assert_eq!(sts.matches("port: 9090").count(), 2, "{sts}");
    assert!(sts.contains("containerPort: 9090") && !sts.contains("8080"));
}

#[test]
fn every_statefulset_is_governed_by_a_headless_service_beside_its_clusterip_service() {
    let mut seen = 0;
    for case in std::fs::read_dir(fixtures().join("kubernetes")).unwrap() {
        let dir = case.unwrap().path();
        if !dir.is_dir() || dir.ends_with("broken") {
            continue;
        }
        for (file, bytes) in files(&dir) {
            if !file.starts_with("statefulset-") {
                continue;
            }
            seen += 1;
            let sts: serde_norway::Value = serde_norway::from_slice(&bytes).unwrap();
            let name = sts["metadata"]["name"].as_str().unwrap();
            let ns = sts["metadata"]["namespace"].as_str().unwrap();
            let headless = format!("{name}-headless");
            assert_eq!(
                sts["spec"]["serviceName"].as_str(),
                Some(headless.as_str()),
                "{file}"
            );
            let svc = yaml_file(&dir.join(format!("service-{ns}-{headless}.yaml")));
            assert_eq!(svc["metadata"]["name"].as_str(), Some(headless.as_str()));
            assert_eq!(svc["spec"]["clusterIP"].as_str(), Some("None"), "{file}");
            assert!(svc["spec"].get("publishNotReadyAddresses").is_none());
            assert_eq!(
                svc["spec"]["selector"], sts["spec"]["selector"]["matchLabels"],
                "{file}"
            );
            let cov = coverage(&beside(&dir));
            let governing = cov["steps"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|s| s["step"] == G)
                .flat_map(|s| s["entries"].as_array().unwrap())
                .find(|e| e["to"] == format!("Service {ns}/{headless}"))
                .unwrap_or_else(|| panic!("{file}: no coverage entry for the headless Service"));
            assert_eq!(governing["object"], format!("parts.{name}"));
            let note = governing["note"].as_str().unwrap();
            assert!(note.contains("governing Service"), "{note}");
            let ports = entry(&cov, G, &format!("parts.{name}.ports"));
            let clusterip = dir.join(format!("service-{ns}-{name}.yaml"));
            if clusterip.exists() {
                let svc_ip = yaml_file(&clusterip);
                assert!(svc_ip["spec"].get("clusterIP").is_none());
                assert_eq!(svc["spec"]["ports"], svc_ip["spec"]["ports"], "{file}");
                assert_eq!(
                    ports["to"],
                    format!("containerPort, Service {name} and Service {headless}")
                );
                assert!(note.contains(&format!(
                    "Service {ns}/{name} (ClusterIP) carries its ingress"
                )));
            } else {
                assert!(svc["spec"].get("ports").is_none(), "{file}");
                assert_eq!(ports["to"], format!("Service {headless}"));
            }
        }
    }
    assert!(seen >= 5, "{seen} StatefulSets in the golden sets");
}

#[test]
fn isolation_needed_above_what_the_target_gives_is_refused() {
    let b = variant("isolation", "  isolation: none\n", "  isolation: vm\n");
    let (code, cov, _) = translate_variant(&b);
    assert_eq!(code, Some(1));
    let e = entry(
        &cov,
        "translate agenticspec",
        "units.control-plane-server.isolation",
    );
    assert_eq!(e["rule"], "isolation_unmet");
}

fn status_rule(e: &Value) -> (Option<&str>, Option<&str>) {
    (e["status"].as_str(), e["rule"].as_str())
}

const T: &str = "translate agenticspec";
const G: &str = "generate kubernetes";

#[test]
fn external_parts_are_external_dependencies_with_their_reach_and_never_deployed() {
    let cov = coverage(&fixtures().join("kubernetes/external.coverage.json"));
    let arch: serde_norway::Value =
        serde_norway::from_str(&read("cloudspec/external/external.yaml")).unwrap();
    let catalog = &arch["parts"]["catalog"];
    assert_eq!(catalog["kind"].as_str(), Some("tool"));
    assert!(catalog.get("block").is_none());
    assert_eq!(catalog["external"].as_bool(), Some(true));
    assert_eq!(
        catalog["reach"]["address"].as_str(),
        Some("https://catalog.example:443")
    );
    assert_eq!(
        arch["parts"]["ledger"]["reach"]["name"].as_str(),
        Some("ledger")
    );
    assert_eq!(arch["parts"]["operator"]["kind"].as_str(), Some("human"));
    for i in 0..3 {
        assert_eq!(
            entry(&cov, T, &format!("external[{i}]"))["status"],
            "mapped"
        );
    }
    for p in ["catalog", "ledger"] {
        let e = entry(&cov, G, &format!("parts.{p}"));
        assert_eq!(e["status"], "mapped");
        assert!(e["note"].as_str().unwrap().contains("never deployed"));
    }
    let names: Vec<String> = files(&fixtures().join("kubernetes/external"))
        .into_keys()
        .collect();
    assert!(!names
        .iter()
        .any(|f| f.contains("catalog") || f.contains("ledger")));
}

#[test]
fn an_external_entry_without_reach_is_mapped_with_loss() {
    let b = variant_of(
        EXTERNAL,
        "external-no-reach",
        "{part: ledger, kind: store, reach: {name: ledger}}",
        "{part: ledger, kind: store}",
    );
    let (code, cov, arch) = translate_variant(&b);
    assert_eq!(code, Some(0));
    let e = entry(&cov, T, "external[2]");
    assert_eq!(e["status"], "mapped_with_loss");
    assert_eq!(e["note"], "reached: not declared");
    let arch: serde_norway::Value = serde_norway::from_str(&arch.unwrap()).unwrap();
    assert!(arch["parts"]["ledger"].get("reach").is_none());
}

#[test]
fn the_older_packing_external_list_is_read_with_reach_not_declared() {
    let cov = coverage(&fixtures().join("cloudspec/neutral/control-plane-server.coverage.json"));
    let e = entry(&cov, T, "packing.document.external[0]");
    assert_eq!(e["status"], "mapped_with_loss");
    assert_eq!(e["note"], "reached: not declared");
    assert_eq!(
        entry(&cov, T, "architecture.document.parts.operator")["status"],
        "mapped"
    );
}

#[test]
fn a_part_in_no_unit_and_not_external_is_refused() {
    let b = variant_of(
        EXTERNAL,
        "external-unlisted",
        "- {part: ledger, kind: store, reach: {name: ledger}}\n",
        "",
    );
    let (code, cov, arch) = translate_variant(&b);
    assert_eq!(code, Some(1));
    assert!(arch.is_none());
    let e = entry(&cov, T, "architecture.document.parts.ledger");
    assert_eq!(status_rule(e), (Some("refused"), Some("part_unpacked")));
}

#[test]
fn egress_objects_name_their_destination_and_the_check_reads_those_names() {
    let d = read("kubernetes/external/deployment-edge-gateway.yaml");
    assert!(d.contains("egress.cloudspec/destinations: https://catalog.example:443,ledger"));
    let arch = read("cloudspec/external/external.yaml");
    assert!(
        arch.contains("link: gateway -> catalog carries read") && arch.contains("carries: read")
    );
}

#[test]
fn an_egress_object_without_name_falls_back_to_to() {
    let b = variant_of(EXTERNAL, "egress-no-name", "{name: ledger, link:", "{link:");
    let (code, cov, arch) = translate_variant(&b);
    assert_eq!(code, Some(0));
    assert_eq!(
        entry(&cov, T, "units.gateway.egress[1]")["status"],
        "mapped"
    );
    let arch: serde_norway::Value = serde_norway::from_str(&arch.unwrap()).unwrap();
    assert_eq!(
        arch["parts"]["gateway"]["egress"][1]["name"].as_str(),
        Some("ledger")
    );
}

#[test]
fn an_egress_entry_crossing_to_another_unit_is_a_link_with_its_protocol_not_egress() {
    let arch: serde_norway::Value =
        serde_norway::from_str(&read("cloudspec/crossing/crossing.yaml")).unwrap();
    let link = &arch["links"][1];
    assert_eq!(
        (
            link["from"].as_str(),
            link["to"].as_str(),
            link["protocol"].as_str()
        ),
        (Some("front"), Some("index"), Some("http"))
    );
    let egress = arch["parts"]["front"]["egress"].as_sequence().unwrap();
    assert_eq!(egress.len(), 1);
    assert_eq!(egress[0].as_str(), Some("metrics.example:443"));
    let cov = coverage(&fixtures().join("cloudspec/crossing/crossing.coverage.json"));
    assert_eq!(
        entry(&cov, T, "units.front.egress[0]")["to"],
        "links[1].protocol"
    );
    let d = read("kubernetes/crossing/deployment-pair-front.yaml");
    assert!(d.contains("egress.cloudspec/destinations: metrics.example:443\n"));

    // With no architecture link like it, the crossing is a link of its own.
    let b = variant_of(
        CROSSING,
        "crossing-own-link",
        "link: front -> index carries lookup, ",
        "",
    );
    let (code, cov, arch) = translate_variant(&b);
    assert_eq!(code, Some(0));
    assert_eq!(entry(&cov, T, "units.front.egress[0]")["to"], "links[2]");
    let arch: serde_norway::Value = serde_norway::from_str(&arch.unwrap()).unwrap();
    assert_eq!(arch["links"][2]["protocol"].as_str(), Some("http"));
}

#[test]
fn ingress_bind_decides_the_service_and_the_probes() {
    let sts = read("kubernetes/workload/statefulset-local-worker.yaml");
    let svc = read("kubernetes/workload/service-local-worker.yaml");
    assert!(svc.contains("port: 8080") && !svc.contains("9090"));
    assert!(sts.contains("containerPort: 8080") && !sts.contains("containerPort: 9090"));
    assert!(sts.contains(
        "readinessProbe:\n          httpGet:\n            path: /ready\n            port: 8080"
    ));
    assert!(
        sts.contains("startupProbe:\n          exec:\n            command:\n            - worker")
    );
    assert!(!sts.contains("livenessProbe"));
    let cov = coverage(&fixtures().join("kubernetes/workload.coverage.json"));
    let alive = entry(&cov, G, "parts.worker.checks.alive");
    assert_eq!(alive["status"], "mapped_with_loss");
    assert!(alive["note"]
        .as_str()
        .unwrap()
        .contains("kubelet probes the pod IP"));

    let b = variant_of(WORKLOAD, "ingress-bind", "bind: loopback", "bind: public");
    let (code, cov, _) = translate_variant(&b);
    assert_eq!(code, Some(1));
    assert_eq!(
        status_rule(entry(&cov, T, "ingress[1]")),
        (Some("refused"), Some("ingress_bind"))
    );
}

#[test]
fn a_volume_is_mounted_at_its_mount_and_one_without_is_refused() {
    let sts = read("kubernetes/workload/statefulset-local-worker.yaml");
    assert!(sts.contains("mountPath: /var/cache/worker"));
    // The older format keeps /state, mapped with loss.
    let cov = coverage(&fixtures().join("cloudspec/neutral/control-plane-server.coverage.json"));
    let e = entry(
        &cov,
        T,
        "units.control-plane-server.claims.volumes.state.mount",
    );
    assert_eq!(e["status"], "mapped_with_loss");
    assert!(
        read("kubernetes/neutral/statefulset-cluster-control-plane-server.yaml")
            .contains("mountPath: /state")
    );
    // A hand-written architecture with a volume and no mount: the generator refuses it.
    let a = variant_of(
        "cloudspec/workload/workload.yaml",
        "arch-no-mount",
        "    mount: /var/cache/worker\n",
        "",
    );
    let out = Path::new(&a).parent().unwrap().join("out");
    let run = cloudspec(&[
        "generate",
        "kubernetes",
        "--from",
        &a,
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(1));
    let cov = coverage(&beside(&out));
    assert_eq!(
        status_rule(entry(&cov, G, "parts.cache")),
        (Some("refused"), Some("volume_mount_missing"))
    );
    assert_eq!(cov["steps"][0]["status"], "refused");
}

#[test]
fn image_pull_comes_from_the_flag_else_the_binding_else_is_not_written() {
    let sts = read("kubernetes/workload/statefulset-local-worker.yaml");
    assert!(sts.contains("imagePullPolicy: Never"));
    let cov = coverage(&fixtures().join("kubernetes/workload.coverage.json"));
    let e = entry(&cov, G, "binding.document.target.images");
    assert_eq!(e["to"], "containers[].imagePullPolicy");

    let neutral = coverage(&fixtures().join("kubernetes/neutral.coverage.json"));
    assert!(entry(&neutral, G, "image_pull").get("to").is_none());
    assert!(
        !read("kubernetes/neutral/statefulset-cluster-control-plane-server.yaml")
            .contains("imagePullPolicy")
    );

    let out = scratch("image-pull-flag").join("out");
    ok(&[
        "generate",
        "kubernetes",
        "--from",
        &fx(WORKLOAD),
        "--out",
        out.to_str().unwrap(),
        "--image-pull",
        "if-not-present",
    ]);
    let got = std::fs::read_to_string(out.join("statefulset-local-worker.yaml")).unwrap();
    assert!(got.contains("imagePullPolicy: IfNotPresent"));
    let cov = coverage(&beside(&out));
    assert_eq!(entry(&cov, G, "--image-pull")["status"], "mapped");

    let out = scratch("image-pull-bad").join("out");
    let run = cloudspec(&[
        "generate",
        "kubernetes",
        "--from",
        &fx(WORKLOAD),
        "--out",
        out.to_str().unwrap(),
        "--image-pull",
        "sometimes",
    ]);
    assert_eq!(run.status.code(), Some(2));
}

#[test]
fn a_refusal_run_exits_1_and_writes_coverage_with_a_status_on_every_step() {
    let out = scratch("refusal-run").join("out");
    let run = cloudspec(&[
        "generate",
        "kubernetes",
        "--from",
        &fx(REFUSED),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(1));
    let bytes = std::fs::read(beside(&out)).unwrap();
    let cov: Value = serde_json::from_slice(&bytes).unwrap();
    let steps = cov["steps"].as_array().unwrap();
    assert!(!steps.is_empty());
    for s in steps {
        assert!(s["status"].is_string(), "{s}");
    }
    assert_eq!(steps[0]["status"], "refused");
    assert!(files(&out).is_empty(), "no manifest on a refusal");
    for (object, rule) in [
        ("architecture.document.parts.stray", "part_unpacked"),
        ("units.job.egress[0]", "egress_form"),
        (
            "units.job.claims.volumes.notes.mount",
            "volume_mount_missing",
        ),
    ] {
        assert_eq!(
            status_rule(entry(&cov, T, object)),
            (Some("refused"), Some(rule))
        );
    }
    let value = b"never-print-7f3a9c";
    for all in [&run.stdout, &run.stderr, &bytes] {
        assert!(!all.windows(value.len()).any(|w| w == value));
    }
}

const FIVES: &str = "sha256:5555555555555555555555555555555555555555555555555555555555555555";

/// `generate kubernetes` from `from` with extra arguments: the run and the output directory.
fn generate_with(from: &str, name: &str, extra: &[&str]) -> (Output, PathBuf) {
    let out = scratch(name).join("out");
    let mut args = vec![
        "generate",
        "kubernetes",
        "--from",
        from,
        "--out",
        out.to_str().unwrap(),
    ];
    args.extend_from_slice(extra);
    (cloudspec(&args), out)
}

/// The one workload file of a generated set and the coverage entry of its image.
fn image_of(out: &Path, part: &str) -> (String, Value) {
    let file = files(out)
        .into_iter()
        .find(|(f, _)| f.starts_with("deployment-") || f.starts_with("statefulset-"))
        .unwrap();
    let cov = coverage(&beside(out));
    let e = entry(&cov, G, &format!("parts.{part}.image")).clone();
    (String::from_utf8(file.1).unwrap(), e)
}

#[test]
fn a_local_image_with_a_tag_from_the_bundle_is_written_by_name_and_tag() {
    let sts = read("kubernetes/workload/statefulset-local-worker.yaml");
    assert!(sts.contains("image: worker:dev\n"));
    assert!(sts.contains(&format!("cloudspec/image-digest: {FIVES}")));
    let cov = coverage(&fixtures().join("kubernetes/workload.coverage.json"));
    assert!(entry(&cov, T, "units.worker.code.runtime")["note"]
        .as_str()
        .unwrap()
        .contains("`tag` field"));
    assert!(entry(&cov, G, "parts.worker.image")["note"]
        .as_str()
        .unwrap()
        .contains("the tag from the image reference"));

    // name:tag@digest in the runtime's image, and in the unit's code.
    for (case, from, to) in [
        (
            "tag-in-runtime-image",
            "    image: worker\n    tag: dev\n".to_owned(),
            format!("    image: worker:1.0@{FIVES}\n"),
        ),
        (
            "tag-in-unit-code",
            format!("runtime: \"{FIVES}\""),
            format!("runtime: \"worker:2.0@{FIVES}\""),
        ),
    ] {
        let b = variant_of(WORKLOAD, case, &from, &to);
        let (run, out) = generate_with(&b, &format!("{case}-out"), &[]);
        assert_eq!(run.status.code(), Some(0), "{case}");
        let (sts, _) = image_of(&out, "worker");
        let want = if case == "tag-in-unit-code" {
            "image: worker:2.0\n"
        } else {
            "image: worker:1.0\n"
        };
        assert!(sts.contains(want), "{case}: {sts}");
    }
}

#[test]
fn image_tag_on_the_command_line_wins_over_the_bundle() {
    let (run, out) = generate_with(
        &fx(WORKLOAD),
        "image-tag-cli",
        &["--image-tag", "worker=ci-7"],
    );
    assert_eq!(run.status.code(), Some(0));
    let (sts, e) = image_of(&out, "worker");
    assert!(sts.contains("image: worker:ci-7\n") && sts.contains("cloudspec/image-digest"));
    assert!(e["note"]
        .as_str()
        .unwrap()
        .contains("the tag from --image-tag"));

    // --image-pull never makes the images local too.
    let (run, out) = generate_with(
        &fx(EXTERNAL),
        "image-tag-never",
        &["--image-pull", "never", "--image-tag", "gateway=dev"],
    );
    assert_eq!(run.status.code(), Some(0));
    let (dep, _) = image_of(&out, "gateway");
    assert!(dep.contains("image: registry.example/gateway:dev\n"));

    for bad in ["worker", "worker=", "nobody=dev"] {
        let (run, _) = generate_with(&fx(WORKLOAD), "image-tag-bad", &["--image-tag", bad]);
        assert_eq!(run.status.code(), Some(2), "{bad}");
    }
}

#[test]
fn a_local_image_without_a_tag_keeps_its_digest_with_a_loss() {
    let b = variant_of(WORKLOAD, "local-no-tag", "    tag: dev\n", "");
    let (run, out) = generate_with(&b, "local-no-tag-out", &[]);
    assert_eq!(run.status.code(), Some(0));
    let (sts, e) = image_of(&out, "worker");
    assert!(sts.contains(&format!("image: worker@{FIVES}\n")));
    assert!(!sts.contains("cloudspec/image-digest"));
    assert_eq!(e["status"], "mapped_with_loss");
    assert_eq!(
        e["note"],
        "local image without tag: a never-pushed image resolves by name:tag only"
    );
}

#[test]
fn a_registry_image_is_written_by_digest_and_its_tag_ignored() {
    let b = variant(
        "registry-tag",
        "    image: registry.example/control-plane-server\n    name: core",
        "    image: registry.example/control-plane-server:1.0\n    name: core",
    );
    for (name, extra, from) in [
        ("registry-tag-bundle", vec![], "the image reference"),
        (
            "registry-tag-cli",
            vec!["--image-tag", "control-plane-server=x"],
            "--image-tag",
        ),
    ] {
        let (run, out) = generate_with(&b, name, &extra);
        assert_eq!(run.status.code(), Some(0), "{name}");
        let (sts, e) = image_of(&out, "control-plane-server");
        assert!(sts.contains(&format!(
            "image: registry.example/control-plane-server@{ZEROS}\n"
        )));
        assert!(!sts.contains("cloudspec/image-digest"));
        let note = e["note"].as_str().unwrap();
        assert!(
            note.contains(&format!("the tag from {from} is ignored")),
            "{name}: {note}"
        );
    }
}

/// A fixture file with several text replacements, written to the scratch directory.
fn variant_many(src: &str, name: &str, pairs: &[(&str, &str)]) -> String {
    let mut text = std::fs::read_to_string(fx(src)).unwrap();
    for (from, to) in pairs {
        assert!(text.contains(from), "{from}");
        text = text.replacen(from, to, 1);
    }
    let path = scratch(name).join("bundle.yaml");
    std::fs::write(&path, text).unwrap();
    path.to_string_lossy().into_owned()
}

fn yaml_file(path: &Path) -> serde_norway::Value {
    serde_norway::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

/// The block of a part, worked out from its kind by the kind vocabulary of `format.json`; an
/// external part whose kind is no kind of the format by that kind.
fn block_of(p: &serde_norway::Value) -> String {
    let format: Value = serde_json::from_slice(
        &std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("format/format.json")).unwrap(),
    )
    .unwrap();
    let kind = p["kind"].as_str().unwrap_or("");
    format["kinds"][kind].as_str().unwrap_or(kind).to_owned()
}

/// Every entry of the generator step whose `to` names a NetworkPolicy.
fn rule_entries(cov: &Value) -> Vec<&Value> {
    cov["steps"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["step"] == G)
        .flat_map(|s| s["entries"].as_array().unwrap())
        .filter(|e| {
            e["to"]
                .as_str()
                .is_some_and(|t| t.starts_with("NetworkPolicy "))
        })
        .collect()
}

const ENFORCED: &str = "network_policy: enforced";

#[test]
fn network_rules_deny_by_default_and_allow_each_link_and_addressed_destination() {
    let dir = fixtures().join("kubernetes/network");
    let names: Vec<String> = files(&dir)
        .into_keys()
        .filter(|f| f.starts_with("networkpolicy-"))
        .collect();
    assert_eq!(
        names,
        [
            "networkpolicy-relay-allow-api.yaml",
            "networkpolicy-relay-allow-web.yaml",
            "networkpolicy-relay-allow-worker.yaml",
            "networkpolicy-relay-default-deny.yaml",
        ]
    );
    let deny = yaml_file(&dir.join("networkpolicy-relay-default-deny.yaml"));
    assert_eq!(
        deny["spec"]["podSelector"],
        serde_norway::Value::Mapping(Default::default())
    );
    assert_eq!(deny["spec"]["policyTypes"].as_sequence().unwrap().len(), 2);
    assert!(deny["spec"].get("ingress").is_none() && deny["spec"].get("egress").is_none());

    let api = yaml_file(&dir.join("networkpolicy-relay-allow-api.yaml"));
    let web = yaml_file(&dir.join("networkpolicy-relay-allow-web.yaml"));
    let worker = yaml_file(&dir.join("networkpolicy-relay-allow-worker.yaml"));

    // api's declared ingress first: from any source on its served port.
    let open = &api["spec"]["ingress"][0];
    assert!(open.get("from").is_none());
    assert_eq!(open["ports"][0]["port"].as_u64(), Some(9000));

    // web -> api on api's served port: ingress on api, egress on web.
    let ing = &api["spec"]["ingress"][1];
    assert_eq!(
        ing["from"][0]["podSelector"]["matchLabels"]["app.kubernetes.io/name"].as_str(),
        Some("web")
    );
    assert_eq!(ing["ports"][0]["port"].as_u64(), Some(9000));
    let out = &web["spec"]["egress"][0];
    assert_eq!(
        out["to"][0]["podSelector"]["matchLabels"]["app.kubernetes.io/name"].as_str(),
        Some("api")
    );
    assert_eq!(out["ports"][0]["port"].as_u64(), Some(9000));

    // api -> worker: worker serves no port, the rule allows the whole unit.
    let ing = &worker["spec"]["ingress"][0];
    assert_eq!(
        ing["from"][0]["podSelector"]["matchLabels"]["app.kubernetes.io/name"].as_str(),
        Some("api")
    );
    assert!(ing.get("ports").is_none());
    assert!(worker["spec"].get("egress").is_none());

    // api's egress: worker, the addressed archive, then DNS; nothing for the name-only audit.
    let egress = api["spec"]["egress"].as_sequence().unwrap();
    assert_eq!(egress.len(), 3);
    assert_eq!(
        egress[1]["to"][0]["ipBlock"]["cidr"].as_str(),
        Some("198.51.100.7/32")
    );
    assert_eq!(egress[1]["ports"][0]["port"].as_u64(), Some(5432));
    let dns = &egress[2];
    assert_eq!(
        dns["to"][0]["namespaceSelector"]["matchLabels"]["kubernetes.io/metadata.name"].as_str(),
        Some("kube-system")
    );
    assert_eq!(
        dns["to"][0]["podSelector"]["matchLabels"]["k8s-app"].as_str(),
        Some("kube-dns")
    );
    let ports: Vec<(&str, u64)> = dns["ports"]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|p| (p["protocol"].as_str().unwrap(), p["port"].as_u64().unwrap()))
        .collect();
    assert_eq!(ports, [("UDP", 53), ("TCP", 53)]);
    assert_eq!(web["spec"]["egress"].as_sequence().unwrap().len(), 2);

    // Every rule is mapped: the target enforces network rules.
    let cov = coverage(&beside(&dir));
    let rules = rule_entries(&cov);
    assert_eq!(rules.len(), 8, "{rules:?}");
    let open = entry(&cov, G, "parts.api.ports[0]");
    assert_eq!(open["status"], "mapped");
    assert!(open["note"]
        .as_str()
        .unwrap()
        .starts_with("declared ingress"));
    assert_eq!(
        status_rule(entry(&cov, G, "parts.api.network")),
        (Some("mapped"), None)
    );
}

#[test]
fn network_rules_give_the_same_bytes_twice() {
    let a = generate(&fx(NETWORK), "network-determinism-a");
    let b = generate(&fx(NETWORK), "network-determinism-b");
    assert_eq!(output(&a), output(&b));
}

#[test]
fn coverage_names_the_link_with_no_served_port_and_the_destination_with_no_address() {
    let cov = coverage(&fixtures().join("kubernetes/network.coverage.json"));
    let link = entry(&cov, G, "links[1].network");
    assert_eq!(link["status"], "mapped_with_loss");
    assert!(link["note"].as_str().unwrap().starts_with("no served port"));
    let audit = entry(&cov, G, "parts.api.egress[1]");
    assert_eq!(audit["status"], "mapped_with_loss");
    assert!(audit.get("to").is_none());
    assert!(audit["note"]
        .as_str()
        .unwrap()
        .starts_with("destination has no address"));
    assert_eq!(entry(&cov, G, "parts.api.egress[0]")["status"], "mapped");
    // A host name has no NetworkPolicy form.
    let cov = coverage(&fixtures().join("kubernetes/crossing.coverage.json"));
    assert!(entry(&cov, G, "parts.front.egress[0]")["note"]
        .as_str()
        .unwrap()
        .starts_with("address is a host name"));
}

#[test]
fn a_target_that_does_not_enforce_network_rules_gets_every_rule_with_loss() {
    let b = variant_many(
        NETWORK,
        "network-not-enforced",
        &[
            (ENFORCED, "network_policy: not_enforced"),
            ("  network: isolated\n", ""),
        ],
    );
    let (run, out) = generate_with(&b, "network-not-enforced-out", &[]);
    assert_eq!(run.status.code(), Some(0));
    let want = files(&fixtures().join("kubernetes/network"));
    let got = files(&out);
    assert_eq!(got, want, "every rule is still written");
    let cov = coverage(&beside(&out));
    let rules = rule_entries(&cov);
    assert_eq!(rules.len(), 8);
    for e in rules {
        assert_eq!(e["status"], "mapped_with_loss", "{e}");
        assert!(e["note"]
            .as_str()
            .unwrap()
            .contains("the target does not enforce network rules"));
    }
}

#[test]
fn required_network_isolation_on_a_target_that_does_not_enforce_it_is_refused() {
    let b = variant_of(
        NETWORK,
        "network-isolation-unmet",
        ENFORCED,
        "network_policy: not_enforced",
    );
    let (run, out) = generate_with(&b, "network-isolation-unmet-out", &[]);
    assert_eq!(run.status.code(), Some(1));
    assert!(files(&out).is_empty(), "no manifest on a refusal");
    let cov = coverage(&beside(&out));
    assert_eq!(
        status_rule(entry(&cov, G, "parts.api.network")),
        (Some("refused"), Some("network_isolation_unmet"))
    );
}

#[test]
fn an_egress_address_becomes_an_ip_block_or_a_pod_selector_and_a_host_name_none() {
    let from = "named: true, address: \"198.51.100.7:5432\"";
    for (case, to, cidr) in [
        (
            "cidr",
            "named: true, address: \"192.0.2.9/24\"",
            Some("192.0.2.0/24"),
        ),
        (
            "pods",
            "named: true, address: {namespace: data, labels: {app: store}}",
            None,
        ),
        (
            "host",
            "named: true, address: \"archive.example:5432\"",
            None,
        ),
    ] {
        let b = variant_of(NETWORK, &format!("address-{case}"), from, to);
        let (run, out) = generate_with(&b, &format!("address-{case}-out"), &[]);
        assert_eq!(run.status.code(), Some(0), "{case}");
        let api = yaml_file(&out.join("networkpolicy-relay-allow-api.yaml"));
        let egress = api["spec"]["egress"].as_sequence().unwrap();
        let cov = coverage(&beside(&out));
        let e = entry(&cov, G, "parts.api.egress[0]");
        match case {
            "cidr" => {
                assert_eq!(egress[1]["to"][0]["ipBlock"]["cidr"].as_str(), cidr);
                assert!(egress[1].get("ports").is_none());
            }
            "pods" => {
                let peer = &egress[1]["to"][0];
                assert_eq!(
                    peer["namespaceSelector"]["matchLabels"]["kubernetes.io/metadata.name"]
                        .as_str(),
                    Some("data")
                );
                assert_eq!(
                    peer["podSelector"]["matchLabels"]["app"].as_str(),
                    Some("store")
                );
            }
            _ => {
                assert_eq!(egress.len(), 2, "worker and DNS only");
                assert_eq!(e["status"], "mapped_with_loss");
                assert!(e["note"]
                    .as_str()
                    .unwrap()
                    .starts_with("address is a host name"));
            }
        }
    }
}

#[test]
fn declared_ingress_opens_its_port_to_any_source_and_maps_a_link_from_outside() {
    // crossing: user -> front (border), front serves 8080 on every address.
    let front =
        yaml_file(&fixtures().join("kubernetes/crossing/networkpolicy-pair-allow-front.yaml"));
    let open = &front["spec"]["ingress"][0];
    assert!(open.get("from").is_none());
    assert_eq!(open["ports"][0]["port"].as_u64(), Some(8080));
    let cov = coverage(&fixtures().join("kubernetes/crossing.coverage.json"));
    let link = entry(&cov, G, "links[0].network");
    assert_eq!(link["status"], "mapped");
    assert_eq!(link["to"], "NetworkPolicy pair/allow-front ingress[0]");
    assert!(entry(&cov, G, "parts.front.ports[0]")["note"]
        .as_str()
        .unwrap()
        .starts_with("declared ingress"));

    // workload: 8080 on every address gets a rule, 9090 on loopback none.
    let worker =
        yaml_file(&fixtures().join("kubernetes/workload/networkpolicy-local-allow-worker.yaml"));
    let ingress = worker["spec"]["ingress"].as_sequence().unwrap();
    assert_eq!(ingress.len(), 1);
    assert!(ingress[0].get("from").is_none());
    assert_eq!(ingress[0]["ports"][0]["port"].as_u64(), Some(8080));

    // neutral: the operator's link to a server that declares no ingress stays blocked.
    let cov = coverage(&fixtures().join("kubernetes/neutral.coverage.json"));
    let link = entry(&cov, G, "links[0].network");
    assert_eq!(link["status"], "mapped_with_loss");
    assert!(link["note"]
        .as_str()
        .unwrap()
        .contains("declares no ingress"));
    assert!(!files(&fixtures().join("kubernetes/neutral"))
        .keys()
        .any(|f| f.contains("allow-")));
}

fn translate_yaml(arch: Option<String>) -> serde_norway::Value {
    serde_norway::from_str(&arch.expect("an architecture is written")).unwrap()
}

#[test]
fn a_missing_bind_is_loopback_in_the_newer_format_and_every_address_in_the_older() {
    // The workload bundle is of the newer format: its volume claim has `mount`.
    let b = variant_of(
        WORKLOAD,
        "bind-newer",
        "port: 9090, bind: loopback}",
        "port: 9090}",
    );
    let (code, cov, arch) = translate_variant(&b);
    assert_eq!(code, Some(0));
    let e = entry(&cov, T, "ingress[1]");
    assert_eq!(e["status"], "mapped");
    assert!(e["note"].as_str().unwrap().contains(
        "no bind declared: loopback, the default of the newer bundle format (a volume claim with `mount`)"
    ));
    let arch = translate_yaml(arch);
    let port = &arch["parts"]["worker"]["ports"][1];
    assert_eq!(
        (port["port"].as_u64(), port["bind"].as_str()),
        (Some(9090), Some("loopback"))
    );

    // The neutral bundle is of the older format.
    let b = variant(
        "bind-older",
        "\ningress: []\n",
        "\ningress:\n- unit: control-plane-server\n  port: 9090\n",
    );
    let (code, cov, arch) = translate_variant(&b);
    assert_eq!(code, Some(0));
    let e = entry(&cov, T, "ingress[0]");
    assert_eq!(e["status"], "mapped_with_loss");
    assert!(e["note"]
        .as_str()
        .unwrap()
        .contains("every address, the default of the older bundle format"));
    let arch = translate_yaml(arch);
    assert_eq!(
        arch["parts"]["control-plane-server"]["ports"][0].as_u64(),
        Some(9090)
    );
}

const WORKLOAD_INGRESS: &str = "- {unit: worker, part: worker, port: 8080, bind: all}\n- {unit: worker, part: worker, port: 9090, bind: loopback}\n";

#[test]
fn an_ingress_entry_without_unit_or_part_is_the_core_units_control_part() {
    let b = variant_of(
        WORKLOAD,
        "ingress-defaults",
        WORKLOAD_INGRESS,
        "- {ingress: api, protocol: http, port: 8080, bind: all}\n- {ingress: api, protocol: ui, port: 8080, bind: all}\n- {ingress: metrics, protocol: metrics_scrape, part: worker, port: 9100, bind: all}\n",
    );
    let (run, out) = generate_with(&b, "ingress-defaults-out", &[]);
    assert_eq!(run.status.code(), Some(0));
    let cov = coverage(&beside(&out));
    for i in 0..2 {
        let e = entry(&cov, T, &format!("ingress[{i}]"));
        assert_eq!(e["to"], "parts.worker.ports");
        let note = e["note"].as_str().unwrap();
        assert!(
            note.contains("no unit declared: the core unit")
                && note.contains("no part declared: the control part"),
            "{note}"
        );
    }
    // A part names its unit: the unit that packs it.
    let note = entry(&cov, T, "ingress[2]")["note"].as_str().unwrap();
    assert!(!note.contains("no unit declared") && !note.contains("no part declared"));

    // One port per number: 8080 carries two protocols of one ingress and takes its name.
    let svc = yaml_file(&out.join("service-local-worker.yaml"));
    let ports: Vec<(Option<&str>, Option<u64>, Option<&str>)> = svc["spec"]["ports"]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|p| {
            (
                p["name"].as_str(),
                p["port"].as_u64(),
                p.get("appProtocol").and_then(|x| x.as_str()),
            )
        })
        .collect();
    assert_eq!(
        ports,
        [
            (Some("api"), Some(8080), None),
            (Some("metrics-scrape"), Some(9100), None)
        ]
    );
    let sts = read_file(&out.join("statefulset-local-worker.yaml"));
    assert_eq!(sts.matches("containerPort: 8080").count(), 1);

    // One protocol, http: the port's name and its appProtocol.
    let b = variant_of(
        WORKLOAD,
        "ingress-http",
        "{unit: worker, part: worker, port: 8080, bind: all}",
        "{ingress: api, protocol: http, port: 8080, bind: all}",
    );
    let (run, out) = generate_with(&b, "ingress-http-out", &[]);
    assert_eq!(run.status.code(), Some(0));
    let svc = yaml_file(&out.join("service-local-worker.yaml"));
    let p = &svc["spec"]["ports"][0];
    assert_eq!(
        (p["name"].as_str(), p["appProtocol"].as_str()),
        (Some("http"), Some("http"))
    );

    // A part its unit does not pack is refused.
    let b = variant_of(
        WORKLOAD,
        "ingress-wrong-part",
        "{unit: worker, part: worker, port: 8080, bind: all}",
        "{unit: worker, part: nowhere, port: 8080, bind: all}",
    );
    let (code, cov, _) = translate_variant(&b);
    assert_eq!(code, Some(1));
    assert_eq!(
        status_rule(entry(&cov, T, "ingress[0]")),
        (Some("refused"), Some("ingress_target"))
    );
}

fn read_file(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap()
}

#[test]
fn external_parts_are_read_from_packing_document_first_where_kind_is_the_block() {
    let b = variant_many(
        WORKLOAD,
        "external-packing",
        &[
            (
                "      cache: {block: workspace, per: worker, sharing: exclusive}\n",
                "      cache: {block: workspace, per: worker, sharing: exclusive}\n      model: {block: model, kind: hosted}\n",
            ),
            (
                "    - {name: worker, kind: core, parts: [worker, cache], replicas: 1}\n",
                "    - {name: worker, kind: core, parts: [worker, cache], replicas: 1}\n    external:\n    - {part: model, kind: model, reach: {address: \"models.example:443\"}}\n",
            ),
        ],
    );
    // The bundle's top-level `external: []` stays: packing.document.external is read first.
    let (code, cov, arch) = translate_variant(&b);
    assert_eq!(code, Some(0));
    let e = entry(&cov, T, "packing.document.external[0]");
    assert_eq!(
        (e["status"].as_str(), e["to"].as_str()),
        (Some("mapped"), Some("parts.model.reach"))
    );
    let arch = translate_yaml(arch);
    let model = &arch["parts"]["model"];
    assert_eq!(model["kind"].as_str(), Some("model"));
    assert_eq!(model["variant"].as_str(), Some("hosted"));
    assert!(model.get("block").is_none());
    assert_eq!(model["external"].as_bool(), Some(true));
    assert_eq!(
        model["reach"]["address"].as_str(),
        Some("models.example:443")
    );
}

#[test]
fn a_local_runtime_with_image_tag_and_digest_gives_the_local_image_its_tag() {
    let keyed = format!("  {FIVES}:\n    image: worker\n    tag: dev\n    name: worker\n");
    for (case, pairs, want) in [
        (
            "runtime-by-name",
            vec![(
                keyed.clone(),
                format!("  worker:\n    image: worker\n    tag: dev\n    digest: \"{FIVES}\"\n"),
            )],
            "image: worker:dev\n",
        ),
        (
            "runtime-in-binding",
            vec![
                (keyed.clone(), format!("  {FIVES}:\n    image: worker\n    name: worker\n")),
                (
                    "    target: {isolation: container, images: local}\n".to_owned(),
                    format!("    target: {{isolation: container, images: local}}\n    runtimes:\n      worker: {{image: worker, tag: rc1, digest: \"{FIVES}\"}}\n"),
                ),
            ],
            "image: worker:rc1\n",
        ),
    ] {
        let pairs: Vec<(&str, &str)> = pairs.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        let b = variant_many(WORKLOAD, case, &pairs);
        let (run, out) = generate_with(&b, &format!("{case}-out"), &[]);
        assert_eq!(
            run.status.code(),
            Some(0),
            "{case}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        let (sts, e) = image_of(&out, "worker");
        assert!(sts.contains(want), "{case}: {sts}");
        assert!(sts.contains(&format!("cloudspec/image-digest: {FIVES}")), "{case}");
        assert_eq!(e["status"], "mapped", "{case}");
    }
}

#[test]
fn a_local_image_by_name_and_tag_keeps_the_digest_its_bundle_states() {
    // The unit's code names the local image by name:tag; the bundle states its digest as the key
    // of its runtime, as the runtime's `digest`, in the runtime's image reference, or in the
    // binding's runtime of that image.
    let code = (
        format!("runtime: \"{FIVES}\""),
        "runtime: \"worker:dev\"".to_owned(),
    );
    let keyed = format!("  {FIVES}:\n    image: worker\n    tag: dev\n    name: worker\n");
    let by_tag = |fields: &str| format!("  worker:dev:\n{fields}");
    let target = "    target: {isolation: container, images: local}\n".to_owned();
    let cases = [
        ("key", vec![code.clone()]),
        (
            "field",
            vec![
                code.clone(),
                (
                    keyed.clone(),
                    by_tag(&format!("    image: worker\n    tag: dev\n    digest: \"{FIVES}\"\n")),
                ),
            ],
        ),
        (
            "reference",
            vec![
                code.clone(),
                (keyed.clone(), by_tag(&format!("    image: \"worker:dev@{FIVES}\"\n"))),
            ],
        ),
        (
            "binding",
            vec![
                code.clone(),
                (keyed.clone(), by_tag("    image: worker\n    tag: dev\n    name: worker\n")),
                (
                    target,
                    format!("    target: {{isolation: container, images: local}}\n    runtimes:\n      worker: {{image: worker, tag: dev, digest: \"{FIVES}\"}}\n"),
                ),
            ],
        ),
    ];
    for (case, pairs) in cases {
        let pairs: Vec<(&str, &str)> = pairs
            .iter()
            .map(|(a, b)| (a.as_str(), b.as_str()))
            .collect();
        let b = variant_many(WORKLOAD, case, &pairs);
        let (run, out) = generate_with(&b, &format!("{case}-out"), &[]);
        let err = String::from_utf8_lossy(&run.stderr);
        assert_eq!(run.status.code(), Some(0), "{case}: {err}");
        let (sts, e) = image_of(&out, "worker");
        assert!(sts.contains("image: worker:dev\n"), "{case}: {sts}");
        assert!(sts.contains("imagePullPolicy: Never"), "{case}: {sts}");
        assert!(
            sts.contains(&format!("cloudspec/image-digest: {FIVES}")),
            "{case}: {sts}"
        );
        assert_eq!(e["status"], "mapped", "{case}");
        let cov = coverage(&beside(&out));
        let code = entry(&cov, T, "units.worker.code.runtime");
        assert_eq!(code["status"], "mapped", "{case}: {code}");
        let lost: Vec<&Value> = cov["steps"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|s| s["step"] == T)
            .flat_map(|s| s["entries"].as_array().unwrap())
            .filter(|e| {
                e["note"]
                    .as_str()
                    .unwrap_or("")
                    .contains("without a digest")
            })
            .collect();
        assert!(lost.is_empty(), "{case}: {lost:?}");
    }

    // A local image whose bundle states no digest keeps the loss and gets no annotation.
    let b = variant_many(
        WORKLOAD,
        "no-digest",
        &[
            (code.0.as_str(), code.1.as_str()),
            (
                keyed.as_str(),
                by_tag("    image: worker\n    tag: dev\n    name: worker\n").as_str(),
            ),
        ],
    );
    let (run, out) = generate_with(&b, "no-digest-out", &[]);
    assert_eq!(run.status.code(), Some(0));
    let (sts, _) = image_of(&out, "worker");
    assert!(sts.contains("image: worker:dev\n") && sts.contains("imagePullPolicy: Never"));
    assert!(!sts.contains("cloudspec/image-digest"), "{sts}");
    let cov = coverage(&beside(&out));
    let code = entry(&cov, T, "units.worker.code.runtime");
    assert_eq!(code["status"], "mapped_with_loss");
    assert!(code["note"].as_str().unwrap().contains("without a digest"));
}
