//! Part names (`story:part-name-form`): the check refuses a part whose name is no RFC 1123
//! label (`part_name_form`), since a target names a container and a label value by it; a name of
//! 1 to 63 lower-case letters, digits and `-`, beginning and ending with a letter or a digit,
//! passes. The variants rename the volume part of `architectures/minimal.yaml`, which nothing
//! else names, so the rule is the only one each variant breaks.

use serde_json::Value;

use super::{cloudspec, fx, scratch};

const MINIMAL: &str = "architectures/minimal.yaml";
const VOLUME: &str = "\n  data:\n";

/// `cloudspec check --json` on `architectures/minimal.yaml` with its volume part renamed to
/// `name`: the exit code and the file's report.
fn check_named(case: &str, name: &str) -> (Option<i32>, Value) {
    let text = std::fs::read_to_string(fx(MINIMAL)).unwrap();
    assert!(text.contains(VOLUME));
    let path = scratch(case).join("arch.yaml");
    let renamed = format!("\n  {}:\n", serde_json::to_string(name).unwrap());
    std::fs::write(&path, text.replacen(VOLUME, &renamed, 1)).unwrap();
    let run = cloudspec(&["check", "--json", path.to_str().unwrap()]);
    let out: Value = serde_json::from_slice(&run.stdout).unwrap_or_else(|e| {
        panic!(
            "{e}: {}{}",
            String::from_utf8_lossy(&run.stdout),
            String::from_utf8_lossy(&run.stderr)
        )
    });
    (run.status.code(), out[0].clone())
}

#[test]
fn the_check_refuses_a_part_name_that_is_no_rfc_1123_label() {
    let long = "a".repeat(64);
    for (case, name) in [
        ("dot", "data.v2"),
        ("upper", "Data"),
        ("underscore", "data_v2"),
        ("long", long.as_str()),
        ("leading-dash", "-data"),
        ("trailing-dash", "data-"),
        ("empty", ""),
    ] {
        let (code, r) = check_named(case, name);
        assert_eq!(code, Some(1), "{case}: {r:#}");
        let found: Vec<(&str, &str, &str)> = r["violations"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| {
                (
                    v["rule"].as_str().unwrap(),
                    v["subject"].as_str().unwrap(),
                    v["message"].as_str().unwrap().split(": ").next().unwrap(),
                )
            })
            .collect();
        let at = format!("parts.{name}");
        assert_eq!(
            found,
            vec![("part_name_form", name, at.as_str())],
            "{case}: refused at the part, for this rule alone"
        );
        let message = r["violations"][0]["message"].as_str().unwrap();
        assert!(
            message.contains("RFC 1123 label") && message.contains("1 to 63"),
            "{case}: the message names the form: {message}"
        );
        assert_eq!(r["kpis"]["part_name_form"], 1, "{case}");
    }
}

#[test]
fn a_part_name_of_1_to_63_label_characters_passes() {
    let longest = "a".repeat(63);
    for (case, name) in [
        ("one", "d"),
        ("digits", "0data9"),
        ("inner-dashes", "data--v2"),
        ("longest", longest.as_str()),
    ] {
        let (code, r) = check_named(case, name);
        assert_eq!(code, Some(0), "{case}: {r:#}");
        assert_eq!(r["kpis"]["part_name_form"], 0, "{case}");
    }
}
