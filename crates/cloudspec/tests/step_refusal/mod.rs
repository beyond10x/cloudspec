//! The record of a refused level step (`cloudspec-step-refusal/1`, `docs/layers/runtime-ports.md`
//! § Level steps): the JSON Schema `crates/cloudspec/format/step-refusal.schema.json` and the
//! fixture `fixtures/step-refusal/every-step.jsonl`, the lines a runtime that runs none of the level
//! steps of `blocks/components.yaml` writes at start.

use std::collections::BTreeSet;
use std::path::PathBuf;

use serde_json::Value;

use super::fixtures;

const KEYS: [&str; 7] = [
    "format",
    "component",
    "view",
    "command",
    "actor",
    "every",
    "reason",
];

fn validator() -> jsonschema::Validator {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("format/step-refusal.schema.json");
    let text = std::fs::read(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    let schema: Value = serde_json::from_slice(&text).expect("the schema is JSON");
    jsonschema::draft202012::new(&schema).expect("the schema is a valid JSON Schema 2020-12")
}

/// Each line of the fixture, parsed.
fn lines() -> Vec<Value> {
    let p = fixtures().join("step-refusal/every-step.jsonl");
    let text = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    text.lines()
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("{l}: {e}")))
        .collect()
}

/// The errors of one record, one per line.
fn errors(v: &jsonschema::Validator, record: &Value) -> Vec<String> {
    v.iter_errors(record).map(|e| e.to_string()).collect()
}

#[test]
fn each_fixture_line_validates_against_the_schema() {
    let v = validator();
    let lines = lines();
    assert!(!lines.is_empty(), "the fixture has a line");
    for l in &lines {
        assert_eq!(errors(&v, l), Vec::<String>::new(), "{l}");
        let keys: BTreeSet<&str> = l.as_object().unwrap().keys().map(String::as_str).collect();
        assert_eq!(keys, KEYS.into_iter().collect(), "{l}");
        assert_eq!(l["format"], "cloudspec-step-refusal/1", "{l}");
    }
}

#[test]
fn a_line_without_a_reason_is_refused() {
    let v = validator();
    for l in lines() {
        let mut broken = l.clone();
        broken.as_object_mut().unwrap().remove("reason");
        let errs = errors(&v, &broken);
        assert!(
            errs.iter().any(|e| e.contains("\"reason\"")),
            "a line without reason passes: {broken} ({errs:?})"
        );
    }
}

#[test]
fn a_line_missing_any_key_or_with_another_is_refused() {
    let v = validator();
    let line = lines().remove(0);
    for k in KEYS {
        let mut broken = line.clone();
        broken.as_object_mut().unwrap().remove(k);
        assert!(!v.is_valid(&broken), "a line without {k} passes: {broken}");
    }
    for (k, bad) in [
        ("format", Value::from("cloudspec-step-refusal/2")),
        ("reason", Value::from("")),
        ("reason", Value::from("not a name")),
        ("every", Value::from("5s")),
        ("view", Value::from("PendingSessions")),
        ("form", Value::from("level")),
    ] {
        let mut broken = line.clone();
        broken
            .as_object_mut()
            .unwrap()
            .insert(k.into(), bad.clone());
        assert!(
            !v.is_valid(&broken),
            "a line with {k} = {bad} passes: {broken}"
        );
    }
}

/// The fixture is the start of a runtime that runs no level step: one line for each level step of
/// `blocks/components.yaml`, with its component, view, command, actor and period, and no other.
#[test]
fn the_fixture_names_each_level_step_of_the_blocks() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../blocks/components.yaml");
    let doc: serde_norway::Value =
        serde_norway::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
    let s = |v: &serde_norway::Value| v.as_str().unwrap().to_owned();
    let mut steps = BTreeSet::new();
    for c in doc["components"].as_sequence().unwrap() {
        for st in c["steps"].as_sequence().into_iter().flatten() {
            if st["form"].as_str() == Some("level") {
                steps.insert([
                    s(&c["component"]),
                    s(&st["view"]),
                    s(&st["command"]),
                    s(&st["actor"]),
                    s(&st["every"]),
                ]);
            }
        }
    }
    assert!(!steps.is_empty(), "blocks/components.yaml has a level step");
    let named: BTreeSet<[String; 5]> = lines()
        .iter()
        .map(|l| {
            ["component", "view", "command", "actor", "every"]
                .map(|k| l[k].as_str().unwrap().to_owned())
        })
        .collect();
    assert_eq!(named, steps);
}
