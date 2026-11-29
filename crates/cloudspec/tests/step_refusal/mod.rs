//! The record of a refused level step (`cloudspec-step-refusal/1`, `docs/layers/runtime-ports.md`
//! § Level steps): the JSON Schema `crates/cloudspec/format/step-refusal.schema.json` and the
//! fixture `fixtures/step-refusal/every-step.jsonl`, the lines a runtime that runs none of the level
//! steps of `blocks/components.yaml` writes at start.
//!
//! No JSON Schema validator is linked: the check below reads the schema and applies the parts of
//! it the record uses (`required`, `properties` with `additionalProperties: false`, each `const`,
//! `type: string`, and the `pattern` of `reason`), and a test pins those parts of the schema, so
//! the schema and the check cannot drift apart.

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

/// The pattern of `reason` that [`is_name`] implements.
const REASON_PATTERN: &str = "^[a-z][a-z0-9]*(_[a-z0-9]+)*$";

fn schema() -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("format/step-refusal.schema.json");
    let text = std::fs::read(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    serde_json::from_slice(&text).expect("the schema is JSON")
}

/// Each line of the fixture, parsed.
fn lines() -> Vec<Value> {
    let p = fixtures().join("step-refusal/every-step.jsonl");
    let text = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    text.lines()
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("{l}: {e}")))
        .collect()
}

/// `^[a-z][a-z0-9]*(_[a-z0-9]+)*$`: a snake_case name.
fn is_name(s: &str) -> bool {
    let lower_or_digit = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit();
    s.starts_with(|c: char| c.is_ascii_lowercase())
        && s.split('_')
            .all(|part| !part.is_empty() && part.chars().all(lower_or_digit))
}

/// What the schema refuses in one record, one entry per refusal.
fn errors(schema: &Value, record: &Value) -> Vec<String> {
    let Some(obj) = record.as_object() else {
        return vec!["the record is not an object".into()];
    };
    let props = schema["properties"].as_object().unwrap();
    let mut out = Vec::new();
    for k in schema["required"].as_array().unwrap() {
        let k = k.as_str().unwrap();
        if !obj.contains_key(k) {
            out.push(format!("{k}: required and missing"));
        }
    }
    for (k, v) in obj {
        let Some(p) = props.get(k) else {
            out.push(format!("{k}: not a property of the schema"));
            continue;
        };
        if let Some(c) = p.get("const") {
            if v != c {
                out.push(format!("{k}: {v} is not {c}"));
            }
            continue;
        }
        let Some(text) = v.as_str() else {
            out.push(format!("{k}: {v} is not a string"));
            continue;
        };
        if k == "reason" && !is_name(text) {
            out.push(format!("{k}: {text:?} does not match {REASON_PATTERN}"));
        }
    }
    out
}

#[test]
fn the_schema_declares_what_the_check_reads() {
    let s = schema();
    assert_eq!(s["type"], "object");
    assert_eq!(s["additionalProperties"], false);
    let required: Vec<&str> = s["required"]
        .as_array()
        .expect("the schema lists required keys")
        .iter()
        .map(|k| k.as_str().unwrap())
        .collect();
    assert_eq!(required, KEYS);
    let props: BTreeSet<&str> = s["properties"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(props, KEYS.into_iter().collect());
    assert_eq!(
        s["properties"]["format"]["const"],
        "cloudspec-step-refusal/1"
    );
    for k in KEYS.into_iter().filter(|k| *k != "format") {
        assert_eq!(s["properties"][k]["type"], "string", "{k}");
    }
    assert_eq!(s["properties"]["reason"]["pattern"], REASON_PATTERN);
}

#[test]
fn each_fixture_line_passes_the_schema() {
    let s = schema();
    let lines = lines();
    assert!(!lines.is_empty(), "the fixture has a line");
    for l in &lines {
        assert_eq!(errors(&s, l), Vec::<String>::new(), "{l}");
        assert_eq!(l["format"], "cloudspec-step-refusal/1", "{l}");
    }
}

#[test]
fn a_line_without_a_reason_is_refused() {
    let s = schema();
    for l in lines() {
        let mut broken = l.clone();
        broken.as_object_mut().unwrap().remove("reason");
        let errs = errors(&s, &broken);
        assert!(
            errs.iter().any(|e| e.contains("reason")),
            "a line without reason passes: {broken} ({errs:?})"
        );
    }
}

#[test]
fn a_line_missing_any_key_or_with_another_is_refused() {
    let s = schema();
    let line = lines().remove(0);
    for k in KEYS {
        let mut broken = line.clone();
        broken.as_object_mut().unwrap().remove(k);
        assert!(
            !errors(&s, &broken).is_empty(),
            "a line without {k} passes: {broken}"
        );
    }
    for (k, bad) in [
        ("format", Value::from("cloudspec-step-refusal/2")),
        ("reason", Value::from("")),
        ("reason", Value::from("not a name")),
        ("reason", Value::from("Step_loop")),
        ("reason", Value::from("step__loop")),
        ("reason", Value::from("step_loop_")),
        ("command", Value::from(1)),
        ("form", Value::from("level")),
    ] {
        let mut broken = line.clone();
        broken
            .as_object_mut()
            .unwrap()
            .insert(k.into(), bad.clone());
        assert!(
            !errors(&s, &broken).is_empty(),
            "a line with {k} = {bad} passes: {broken}"
        );
    }
}

#[test]
fn a_snake_case_name_is_a_reason() {
    for ok in ["step_loop_deferred", "a", "x1", "a_1_b"] {
        assert!(is_name(ok), "{ok}");
    }
    for bad in ["", "_a", "1a", "a_", "a__b", "A", "a-b", "a b"] {
        assert!(!is_name(bad), "{bad}");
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
