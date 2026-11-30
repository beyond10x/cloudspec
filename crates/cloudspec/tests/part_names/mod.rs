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

/// The hand-written bundle of `story:agenticspec-part-names-lowered`: a unit and part named
/// `agent_callers`.
const BUNDLE: &str = "agenticspec/part-names/part-names.bundle.yaml";

/// The bundle with every `from` replaced by `to`, written to the scratch directory `case`.
fn bundle_variant(case: &str, from: &str, to: &str) -> String {
    let text = std::fs::read_to_string(fx(BUNDLE)).unwrap();
    assert!(text.contains(from), "{from}");
    let path = scratch(case).join("bundle.yaml");
    std::fs::write(&path, text.replace(from, to)).unwrap();
    path.to_string_lossy().into_owned()
}

/// `translate agenticspec` of a bundle into the scratch directory `case`: the exit code, the
/// architecture (when written) and the coverage report.
fn translate(case: &str, bundle: &str) -> (Option<i32>, Option<serde_norway::Value>, Value) {
    let dir = scratch(case);
    let out = dir.join("arch.yaml");
    let run = cloudspec(&[
        "translate",
        "agenticspec",
        "--from",
        bundle,
        "--out",
        out.to_str().unwrap(),
    ]);
    let arch = std::fs::read(&out)
        .ok()
        .map(|b| serde_norway::from_slice(&b).unwrap());
    let cov =
        serde_json::from_slice(&std::fs::read(dir.join("arch.coverage.json")).unwrap()).unwrap();
    (run.status.code(), arch, cov)
}

/// Every entry of every step of a coverage report.
fn entries(cov: &Value) -> Vec<&Value> {
    cov["steps"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| s["entries"].as_array().unwrap())
        .collect()
}

#[test]
fn a_bundle_name_that_is_no_label_is_written_under_its_label_and_generates() {
    let upper = bundle_variant("upper-in", "agent_callers", "Agent_Callers");
    for (case, bundle, original) in [
        ("underscore", fx(BUNDLE), "agent_callers"),
        ("upper", upper, "Agent_Callers"),
    ] {
        let (code, arch, cov) = translate(case, &bundle);
        assert_eq!(code, Some(0), "{case}: {cov:#}");
        let arch = arch.unwrap();
        let parts = arch["parts"].as_mapping().unwrap();
        assert!(parts.contains_key("agent-callers"), "{case}: {arch:?}");
        assert!(!parts.contains_key(original), "{case}");
        let links: Vec<(&str, &str)> = arch["links"]
            .as_sequence()
            .unwrap()
            .iter()
            .map(|l| (l["from"].as_str().unwrap(), l["to"].as_str().unwrap()))
            .collect();
        assert_eq!(
            links,
            [("front", "agent-callers"), ("agent-callers", "archive")],
            "{case}: every reference follows the label"
        );
        assert_eq!(
            arch["parts"]["agent-callers"]["egress"][0]["to"].as_str(),
            Some("archive"),
            "{case}"
        );
        let text = serde_norway::to_string(&arch).unwrap();
        assert!(!text.contains(&format!(": {original}\n")), "{case}: {text}");
        let renamed: Vec<&Value> = entries(&cov)
            .into_iter()
            .filter(|e| e.get("renamed").is_some())
            .collect();
        assert_eq!(renamed.len(), 1, "{case}: {renamed:?}");
        let e = renamed[0];
        assert_eq!(e["status"], "mapped_with_loss", "{case}");
        assert_eq!(e["object"], format!("units.{original}"), "{case}");
        assert_eq!(e["to"], "parts.agent-callers", "{case}");
        assert_eq!(e["renamed"]["original"], original, "{case}");
        assert_eq!(e["renamed"]["label"], "agent-callers", "{case}");
        let note = e["note"].as_str().unwrap();
        assert!(
            note.contains(original) && note.contains("agent-callers"),
            "{case}: the note names the source and the label: {note}"
        );
        let object = format!("units.{original}");
        let listed: Vec<&Value> = entries(&cov)
            .into_iter()
            .filter(|e| e["object"] == object.as_str())
            .collect();
        assert_eq!(
            listed.len(),
            1,
            "{case}: the unit has one entry, its rename a field of it: {listed:#?}"
        );
        assert!(
            note.starts_with("a unit of kind service: a workload of kind service; "),
            "{case}: the entry keeps what the unit maps to, the rename after it: {note}"
        );

        let out = scratch(&format!("{case}-generate")).join("out");
        let run = cloudspec(&[
            "generate",
            "kubernetes",
            "--from",
            &bundle,
            "--out",
            out.to_str().unwrap(),
        ]);
        assert_eq!(
            run.status.code(),
            Some(0),
            "{case}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        let gen: Value = serde_json::from_slice(
            &std::fs::read(out.with_file_name("out.coverage.json")).unwrap(),
        )
        .unwrap();
        for s in gen["steps"].as_array().unwrap() {
            assert_eq!(s["counts"]["refused"], 0, "{case}: {}", s["step"]);
        }
        for f in [
            "deployment-callers-desk-agent-callers.yaml",
            "service-callers-desk-agent-callers.yaml",
        ] {
            assert!(out.join(f).is_file(), "{case}: {f}");
        }
    }
}

#[test]
fn two_bundle_names_of_one_label_are_refused_naming_both() {
    let bundle = bundle_variant("collision-in", "front", "agent.callers");
    let (code, arch, cov) = translate("collision", &bundle);
    assert_ne!(code, Some(0), "{cov:#}");
    assert!(
        arch.is_none(),
        "a refused translation writes no architecture"
    );
    let refused: Vec<&Value> = entries(&cov)
        .into_iter()
        .filter(|e| e["rule"] == "part_name_collision")
        .collect();
    let objects: Vec<&str> = refused
        .iter()
        .map(|e| e["object"].as_str().unwrap())
        .collect();
    assert_eq!(objects, ["units.agent.callers", "units.agent_callers"]);
    for o in objects {
        let listed = entries(&cov).iter().filter(|e| e["object"] == o).count();
        assert_eq!(listed, 1, "{o}: refused in its one entry: {cov:#}");
    }
    for e in refused {
        let note = e["note"].as_str().unwrap();
        assert!(
            note.contains("agent.callers")
                && note.contains("agent_callers")
                && note.contains("agent-callers"),
            "the note names both and their label: {note}"
        );
    }
}
