//! The one integration-test binary of cloudspec. Every test runs the `cloudspec` binary on the
//! committed fixtures under `fixtures/` and writes only under the cargo target directory. No test
//! makes a network request.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Output;

use serde_json::Value;
use sha2::{Digest, Sha256};

const BUNDLE: &str = "agenticspec/neutral/neutral.bundle.yaml";
const REFS: &str = "cloudspec/refs.yaml";

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
}

fn fx(rel: &str) -> String {
    fixtures().join(rel).to_string_lossy().into_owned()
}

/// A fresh, empty directory under the target directory, one per test.
fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("cloudspec-tests")
        .join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn cloudspec(args: &[&str]) -> Output {
    std::process::Command::new(env!("CARGO_BIN_EXE_cloudspec"))
        .args(args)
        .output()
        .expect("the cloudspec binary runs")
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

#[test]
fn input_fixtures_match_their_sha256sums() {
    let dir = fixtures().join("agenticspec/neutral");
    let sums = std::fs::read_to_string(dir.join("SHA256SUMS")).unwrap();
    let mut n = 0;
    for line in sums.lines() {
        let (want, file) = line.split_once("  ").unwrap();
        let mut got = String::new();
        for b in Sha256::digest(std::fs::read(dir.join(file)).unwrap()) {
            write!(got, "{b:02x}").unwrap();
        }
        assert_eq!(got, want, "{file}");
        n += 1;
    }
    assert_eq!(n, 3);
}

#[test]
fn translate_matches_the_golden_architecture_and_coverage() {
    let dir = scratch("translate");
    let out = dir.join("control-plane-server.yaml");
    ok(&[
        "translate",
        "agenticspec",
        "--from",
        &fx(BUNDLE),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(files(&dir), files(&fixtures().join("cloudspec/neutral")));
}

#[test]
fn generate_from_the_bundle_matches_the_golden_manifests() {
    let out = generate(&fx(BUNDLE), "generate-bundle");
    assert_eq!(files(&out), files(&fixtures().join("kubernetes/neutral")));
}

#[test]
fn generate_from_the_translated_architecture_writes_the_same_manifests() {
    let out = generate(
        &fx("cloudspec/neutral/control-plane-server.yaml"),
        "generate-arch",
    );
    let mut want = files(&fixtures().join("kubernetes/neutral"));
    let mut got = files(&out);
    want.remove("coverage.json");
    got.remove("coverage.json");
    assert_eq!(got, want);
}

#[test]
fn generate_from_a_hand_written_architecture_matches_the_golden_manifests() {
    let out = generate(&fx(REFS), "generate-refs");
    assert_eq!(files(&out), files(&fixtures().join("kubernetes/refs")));
}

#[test]
fn two_runs_give_the_same_bytes() {
    let a = generate(&fx(BUNDLE), "determinism-a");
    let b = generate(&fx(BUNDLE), "determinism-b");
    assert_eq!(files(&a), files(&b));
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
    let cov = coverage(&fixtures().join("kubernetes/neutral/coverage.json"));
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

    // No ingress: no Service.
    assert_eq!(entry(&cov, t, "ingress")["status"], "mapped");
    assert!(!files(&fixtures().join("kubernetes/neutral"))
        .keys()
        .any(|f| f.starts_with("service-")));

    for step in cov["steps"].as_array().unwrap() {
        assert_eq!(step["counts"]["refused"], 0);
    }
}

#[test]
fn every_generated_object_carries_its_source() {
    for set in ["kubernetes/neutral", "kubernetes/refs"] {
        for (name, bytes) in files(&fixtures().join(set)) {
            if !name.ends_with(".yaml") {
                continue;
            }
            let doc: serde_norway::Value = serde_norway::from_slice(&bytes).unwrap();
            let mut metas = Vec::new();
            metadata(&doc, &mut metas);
            assert!(!metas.is_empty(), "{set}/{name}");
            for m in metas {
                for key in [
                    "cloudspec/source-format",
                    "cloudspec/source-digest",
                    "cloudspec/source-path",
                ] {
                    let v = m
                        .get("annotations")
                        .and_then(|a| a.get(key))
                        .and_then(|v| v.as_str());
                    assert!(
                        v.is_some_and(|v| !v.is_empty()),
                        "{set}/{name}: an object lacks {key}"
                    );
                }
            }
        }
    }
}

/// Every `metadata` mapping of a document: the object's, a pod template's, a claim template's.
fn metadata<'a>(v: &'a serde_norway::Value, out: &mut Vec<&'a serde_norway::Value>) {
    match v {
        serde_norway::Value::Mapping(m) => {
            for (k, x) in m {
                if k.as_str() == Some("metadata") {
                    out.push(x);
                }
                metadata(x, out);
            }
        }
        serde_norway::Value::Sequence(xs) => xs.iter().for_each(|x| metadata(x, out)),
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
    ];
    let dirs: Vec<String> = std::fs::read_dir(fixtures().join("kubernetes/broken"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(dirs.len(), cases.len(), "one case per broken set: {dirs:?}");
    for (dir, rule, values) in cases {
        let out = cloudspec(&[
            "check",
            "kubernetes",
            "--dir",
            &fx(&format!("kubernetes/broken/{dir}")),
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

/// The fixture bundle with one text replacement, written to the scratch directory.
fn variant(name: &str, from: &str, to: &str) -> String {
    let text = std::fs::read_to_string(fx(BUNDLE)).unwrap();
    assert!(text.contains(from), "{from}");
    let path = scratch(name).join("bundle.yaml");
    std::fs::write(&path, text.replacen(from, to, 1)).unwrap();
    path.to_string_lossy().into_owned()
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
