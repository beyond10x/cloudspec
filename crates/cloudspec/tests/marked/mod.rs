//! Values a search may change, written `{value, vary}` in a composed architecture (`docs/layers.md`
//! § Layout): a mapping of exactly `value` and `vary`, `vary` a non-empty list
//! or `{min, max, step}`, at any depth of a part or a link. `check`, `simulate` and `generate`
//! read such a document as the document with each value in its place; `check` also holds each
//! entry of a list to the values of an enum field. A mapping of another form is no such value and
//! is judged as the field it is.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;
use serde_norway::Value as Y;
use sha2::{Digest, Sha256};

use super::{cloudspec, files, fx, ok, scratch};

const JOURNEYS: &str = "architectures/journeys.yaml";
const PROFILE: &str = "architectures/journeys.load.yaml";
const MINIMAL: &str = "architectures/minimal.yaml";

/// The values a search may change that the committed `journeys.yaml` carries, each with its plain
/// value: the replicas of search (a range) and of payments (a list).
const COMMITTED: [(&str, &str); 2] = [
    (
        "    replicas: {value: 3, vary: {min: 3, max: 6, step: 1}}",
        "    replicas: 3",
    ),
    (
        "    replicas: {value: 2, vary: [2, 3, 4]}",
        "    replicas: 2",
    ),
];

/// The places of the plain `journeys.yaml` written as values a search may change: a list, a range
/// of numbers, a range of texts with a unit, a link field of an enum, and a value nested in the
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

/// `journeys.yaml` with each value a search may change written as its plain value.
fn plain() -> String {
    written(JOURNEYS, "plain", &COMMITTED)
}

/// The plain `journeys.yaml` with the places of [`MARKS`] marked.
fn marked() -> String {
    written(JOURNEYS, "marked", &[&COMMITTED[..], &MARKS[..]].concat())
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
    let (_, plain) = check(&plain());
    for arch in [marked(), fx(JOURNEYS)] {
        let (code, r) = check(&arch);
        assert_eq!(code, Some(0), "{arch}: {r:#}");
        assert_eq!(r, plain, "{arch}");
    }
}

#[test]
fn simulate_answers_on_a_marked_architecture_with_the_bytes_of_its_values() {
    let run = |arch: &str| {
        ok(&["simulate", "--load", &fx(PROFILE), "--seed", "1", arch])
            .stdout
            .clone()
    };
    let plain = String::from_utf8(run(&plain())).unwrap();
    for arch in [marked(), fx(JOURNEYS)] {
        assert_eq!(String::from_utf8(run(&arch)).unwrap(), plain, "{arch}");
    }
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
    let plain = out(&plain(), "plain-out");
    for (arch, name) in [(marked(), "marked-out"), (fx(JOURNEYS), "committed-out")] {
        let marked = out(&arch, name);
        assert_eq!(
            marked.keys().collect::<Vec<_>>(),
            plain.keys().collect::<Vec<_>>()
        );
        for (name, text) in &plain {
            assert_eq!(&marked[name], text, "{name}");
        }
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

/// Whether `v` is a value a search may change in a form metaspec's search reads (`docs/layers.md`
/// § Layout): a mapping of exactly `value` and `vary`, `vary` a non-empty list, or `{min, max,
/// step}` all numbers or all texts of a number with one unit suffix, `step` above 0, `min` not
/// above `max`.
fn is_marked(v: &Y) -> bool {
    let Some(m) = v.as_mapping() else {
        return false;
    };
    let (Some(_), Some(vary), 2) = (m.get("value"), m.get("vary"), m.len()) else {
        return false;
    };
    let read = |x: &Y| -> Option<(f64, String)> {
        match x {
            Y::Number(n) => n.as_f64().map(|f| (f, String::new())),
            Y::String(s) => {
                let at = s.find(|c: char| c.is_ascii_alphabetic()).unwrap_or(s.len());
                let (number, unit) = s.split_at(at);
                if !unit.chars().all(|c| c.is_ascii_alphabetic()) {
                    return None;
                }
                number.parse().ok().map(|f| (f, unit.to_owned()))
            }
            _ => None,
        }
    };
    match vary {
        Y::Sequence(s) => !s.is_empty(),
        Y::Mapping(r) if r.len() == 3 => match (
            r.get("min").and_then(read),
            r.get("max").and_then(read),
            r.get("step").and_then(read),
        ) {
            (Some((lo, u1)), Some((hi, u2)), Some((by, u3))) => {
                u1 == u2 && u2 == u3 && by > 0.0 && lo <= hi
            }
            _ => false,
        },
        _ => false,
    }
}

/// The paths of the values a search may change in the parts and links of `doc`.
fn marked_places(doc: &Y) -> Vec<String> {
    fn walk(v: &Y, at: String, out: &mut Vec<String>) {
        if is_marked(v) {
            out.push(at);
            return;
        }
        match v {
            Y::Mapping(m) => {
                for (k, x) in m {
                    let k = k.as_str().map_or_else(|| format!("{k:?}"), String::from);
                    walk(x, format!("{at}.{k}"), out);
                }
            }
            Y::Sequence(s) => {
                for (i, x) in s.iter().enumerate() {
                    walk(x, format!("{at}[{i}]"), out);
                }
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for key in ["parts", "links"] {
        if let Some(v) = doc.get(key) {
            walk(v, key.to_owned(), &mut out);
        }
    }
    out
}

/// `doc` with each value a search may change replaced by the entry `pick` takes from its `vary`.
fn at_point(doc: &Y, pick: fn(&Y) -> Y) -> Y {
    if is_marked(doc) {
        return pick(&doc["vary"]);
    }
    match doc {
        Y::Mapping(m) => Y::Mapping(
            m.iter()
                .map(|(k, x)| (k.clone(), at_point(x, pick)))
                .collect(),
        ),
        Y::Sequence(s) => Y::Sequence(s.iter().map(|x| at_point(x, pick)).collect()),
        other => other.clone(),
    }
}

#[test]
fn a_hand_written_architecture_carries_a_value_a_search_may_change() {
    // metaspec's search over the pack refuses an architecture with no such value: at least one
    // of `architectures/*.yaml`, without the files beside them, has one in a part or a link.
    let mut names = Vec::new();
    let mut found = BTreeMap::new();
    for e in std::fs::read_dir(super::architectures()).unwrap() {
        let p = e.unwrap().path();
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        if !p.is_file() || !super::arch::is_architecture(&name) {
            continue;
        }
        let places = marked_places(&super::yaml_file(&p));
        if !places.is_empty() {
            found.insert(name.clone(), places);
        }
        names.push(name);
    }
    names.sort();
    assert!(!names.is_empty(), "no architecture under architectures/");
    assert!(
        !found.is_empty(),
        "none of the {} architectures carries a value a search may change ({{value, vary}}, \
         docs/layers.md § Layout): {names:?}",
        names.len()
    );
}

#[test]
fn two_points_of_the_marked_places_of_journeys_answer_different_kpis() {
    // The committed `journeys.yaml` written once with each marked place at the first entry or
    // `min` of its `vary` and once at the last entry or `max`: under its load profile the two
    // answers differ in the architecture's KPIs.
    let doc = super::yaml_file(Path::new(&fx(JOURNEYS)));
    let places = marked_places(&doc);
    assert!(!places.is_empty(), "{JOURNEYS} carries no marked place");
    let write = |name: &str, pick: fn(&Y) -> Y| {
        let path = scratch(name).join(format!("{name}.yaml"));
        std::fs::write(
            &path,
            serde_norway::to_string(&at_point(&doc, pick)).unwrap(),
        )
        .unwrap();
        path.to_string_lossy().into_owned()
    };
    let low = write("low", |vary| match vary {
        Y::Sequence(s) => s[0].clone(),
        r => r["min"].clone(),
    });
    let high = write("high", |vary| match vary {
        Y::Sequence(s) => s[s.len() - 1].clone(),
        r => r["max"].clone(),
    });
    let out = ok(&[
        "simulate",
        "--load",
        &fx(PROFILE),
        "--seed",
        "1",
        "--batch",
        &low,
        &high,
    ]);
    let all: Value = serde_json::from_slice(&out.stdout).unwrap();
    let results = all["results"].as_array().unwrap();
    assert_eq!(results.len(), 2, "{all}");
    assert!(results.iter().all(|r| r.get("kpis").is_some()), "{all}");
    assert_ne!(results[0]["kpis"], results[1]["kpis"], "{places:?}");
}
