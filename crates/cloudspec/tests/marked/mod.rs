//! Values a search may change, written `{value, vary}` in a composed architecture (`docs/layers.md`
//! § Layout): a mapping of exactly `value` and `vary`, `vary` a non-empty list
//! or `{min, max, step}`, at any depth of a part or a link. `check`, `simulate` and `generate`
//! read such a document as the document with each value in its place; `check` also holds each
//! entry of a list to the values of an enum field. A mapping of another form is no such value and
//! is judged as the field it is.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;
use sha2::{Digest, Sha256};

use super::{cloudspec, files, fx, ok, scratch};

const JOURNEYS: &str = "architectures/journeys.yaml";
const PROFILE: &str = "architectures/journeys.load.yaml";
const MINIMAL: &str = "architectures/minimal.yaml";

/// The places of `journeys.yaml` written as values a search may change: a list, a range of
/// numbers, a range of texts with a unit, a link field of an enum, and a value nested in the
/// service figures.
const MARKS: [(&str, &str); 5] = [
    (
        "    replicas: 2\n    spread: {over: node, required: true}",
        "    replicas: {value: 2, vary: [2, 3, 4]}\n    spread: {over: node, required: true}",
    ),
    (
        "    replicas: 3\n    spread: {over: zone, required: true}",
        "    replicas: {value: 3, vary: {min: 1, max: 5, step: 1}}\n    spread: {over: zone, required: true}",
    ),
    (
        "    size: 1Gi",
        "    size: {value: 1Gi, vary: {min: 1Gi, max: 4Gi, step: 1Gi}}",
    ),
    (
        "carries: http, protocol: http, criticality: required}",
        "carries: http, protocol: http, criticality: {value: required, vary: [required, degraded]}}",
    ),
    (
        "error_rate: 0.01}",
        "error_rate: {value: 0.01, vary: [0.005, 0.01, 0.02]}}",
    ),
];

/// A committed architecture with text replacements made once each, written under the test's
/// scratch directory as `<name>.yaml`.
fn written(src: &str, name: &str, pairs: &[(&str, &str)]) -> String {
    let mut text = std::fs::read_to_string(fx(src)).unwrap();
    for (from, to) in pairs {
        assert!(text.contains(from), "{src}: {from}");
        text = text.replacen(from, to, 1);
    }
    let path = scratch(name).join(format!("{name}.yaml"));
    std::fs::write(&path, text).unwrap();
    path.to_string_lossy().into_owned()
}

fn marked() -> String {
    written(JOURNEYS, "marked", &MARKS)
}

/// The report of `check --json` on one file: exit code and the object, its `file` left out.
fn check(path: &str) -> (Option<i32>, Value) {
    let out = cloudspec(&["check", "--json", path]);
    let mut all: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
        panic!(
            "{e}: {}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
    });
    let mut r = all[0].take();
    r.as_object_mut().unwrap().remove("file");
    (out.status.code(), r)
}

fn rules(r: &Value) -> Vec<(String, String)> {
    r["violations"]
        .as_array()
        .unwrap_or_else(|| panic!("{r:#}"))
        .iter()
        .map(|v| {
            (
                v["rule"].as_str().unwrap().to_owned(),
                v["message"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

#[test]
fn check_answers_on_a_marked_architecture_as_on_its_values() {
    let (code, r) = check(&marked());
    let (_, plain) = check(&fx(JOURNEYS));
    assert_eq!(code, Some(0), "{r:#}");
    assert_eq!(r, plain);
}

#[test]
fn simulate_answers_on_a_marked_architecture_with_the_bytes_of_its_values() {
    let run = |arch: &str| {
        ok(&["simulate", "--load", &fx(PROFILE), "--seed", "1", arch])
            .stdout
            .clone()
    };
    let marked = run(&marked());
    assert_eq!(
        String::from_utf8(marked).unwrap(),
        String::from_utf8(run(&fx(JOURNEYS))).unwrap()
    );
}

/// The `sha256:<hex>` digest of a file's bytes, as a manifest's `cloudspec/source-digest` names it.
fn digest(path: &str) -> String {
    let hex: String = Sha256::digest(std::fs::read(path).unwrap())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    format!("sha256:{hex}")
}

#[test]
fn generate_writes_the_manifests_of_the_values_of_a_marked_architecture() {
    // Each manifest names the digest of the file it was generated from; past that, the bytes of
    // a marked architecture's manifests are those of its values.
    let out = |arch: &str, name: &str| {
        let dir = scratch(name).join("out");
        ok(&[
            "generate",
            "kubernetes",
            "--from",
            arch,
            "--out",
            dir.to_str().unwrap(),
        ]);
        let source = digest(arch);
        files(Path::new(&dir))
            .into_iter()
            .map(|(n, b)| {
                let text = String::from_utf8(b).unwrap();
                assert!(text.contains(&source), "{n}: names {source}");
                (n, text.replace(&source, "<source digest>"))
            })
            .collect::<BTreeMap<_, _>>()
    };
    let marked = out(&marked(), "marked-out");
    let plain = out(&fx(JOURNEYS), "plain-out");
    assert_eq!(
        marked.keys().collect::<Vec<_>>(),
        plain.keys().collect::<Vec<_>>()
    );
    for (name, text) in &plain {
        assert_eq!(&marked[name], text, "{name}");
    }
}

#[test]
fn a_list_entry_outside_the_values_of_an_enum_field_is_an_unknown_value() {
    let path = written(
        MINIMAL,
        "isolation-vary",
        &[(
            "    isolation: container",
            "    isolation: {value: container, vary: [container, bogus]}",
        )],
    );
    let (code, r) = check(&path);
    assert_eq!(code, Some(1));
    let found = rules(&r);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, "unknown_value");
    assert!(found[0].1.contains("bogus"), "{found:?}");
}

#[test]
fn a_mapping_of_value_and_vary_in_another_form_is_judged_as_the_field_it_is() {
    for (name, vary) in [
        ("empty-list", "[]"),
        ("scalar", "0.02"),
        ("no-step", "{min: 0.01, max: 0.02}"),
        ("min-above-max", "{min: 0.02, max: 0.01, step: 0.01}"),
        ("step-zero", "{min: 0.01, max: 0.02, step: 0}"),
        ("mixed-units", "{min: 1ms, max: 2s, step: 1ms}"),
        ("text-and-number", "{min: '1', max: 2, step: 1}"),
    ] {
        let path = written(
            JOURNEYS,
            &format!("malformed-{name}"),
            &[(
                "error_rate: 0.01}",
                &format!("error_rate: {{value: 0.01, vary: {vary}}}}}"),
            )],
        );
        let (code, r) = check(&path);
        assert_eq!(code, Some(1), "{name}: {r:#}");
        let found = rules(&r);
        assert_eq!(found.len(), 1, "{name}: {found:?}");
        assert_eq!(found[0].0, "service_form", "{name}: {found:?}");
    }
}
