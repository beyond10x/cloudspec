//! `cloudspec check --known <file>` (`docs/layers.md` § Known violations): a list of accepted
//! violations `{rule, subject, reason, file?}`. A listed violation still reported is `known` and
//! does not fail the run; a violation the list does not name stays in `violations` and fails it
//! (exit 1); a listed entry no longer reported is `stale` and fails it too. A list with a
//! missing or empty `reason`, or any other fault, is a usage error (exit 2, nothing on stdout).

use std::path::Path;
use std::process::{Command, Output, Stdio};

use serde_json::{json, Value};

use super::{fx, scratch};

const BROKEN_LINK: &str = "architectures/broken/unknown_link_parts.yaml";
const LINK_SUBJECT: &str = "api->nowhere:http";

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cloudspec"))
        .args(args)
        .stdin(Stdio::null())
        .output()
        .expect("the cloudspec binary runs")
}

fn parse(out: &Output) -> Value {
    serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
        panic!(
            "{e}: {}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
    })
}

fn write(dir: &Path, name: &str, text: &str) -> String {
    let path = dir.join(name);
    std::fs::write(&path, text).unwrap();
    path.to_string_lossy().into_owned()
}

/// `check --json [flags] --known <known> <files>`: the exit code and the answer.
fn check(flags: &[&str], known: &str, files: &[&str]) -> (Option<i32>, Value) {
    let mut args = vec!["check", "--json"];
    args.extend_from_slice(flags);
    args.extend(["--known", known]);
    args.extend_from_slice(files);
    let out = run(&args);
    (out.status.code(), parse(&out))
}

fn rules_subjects(list: &Value) -> Vec<(String, String)> {
    list.as_array()
        .unwrap_or_else(|| panic!("{list:#}"))
        .iter()
        .map(|v| {
            (
                v["rule"].as_str().unwrap().to_owned(),
                v["subject"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

#[test]
fn a_listed_violation_still_reported_is_known_and_does_not_fail_the_run() {
    let dir = scratch("listed");
    let known = write(
        &dir,
        "known.yaml",
        &format!("- {{rule: unknown_link_parts, subject: \"{LINK_SUBJECT}\", reason: the provider joins in the next release}}\n"),
    );
    let (code, answer) = check(&[], &known, &[&fx(BROKEN_LINK)]);
    let r = &answer[0];
    assert_eq!(code, Some(0), "{r:#}");
    assert_eq!(r["valid"], true);
    assert_eq!(r["violations"], json!([]));
    assert_eq!(
        rules_subjects(&r["known"]),
        [("unknown_link_parts".into(), LINK_SUBJECT.into())]
    );
    assert_eq!(
        r["known"][0]["reason"],
        "the provider joins in the next release"
    );
    assert!(r["known"][0]["message"].as_str().is_some(), "{r:#}");
    assert_eq!(r["stale"], json!([]));
    assert_eq!(
        r["kpis"]["unknown_link_parts"], 1,
        "kpis count every finding"
    );
}

#[test]
fn a_violation_the_list_does_not_name_fails_the_run() {
    let dir = scratch("unlisted");
    let known = write(&dir, "known.yaml", "[]\n");
    let (code, answer) = check(&[], &known, &[&fx(BROKEN_LINK)]);
    let r = &answer[0];
    assert_eq!(code, Some(1), "{r:#}");
    assert_eq!(r["valid"], false);
    assert_eq!(
        rules_subjects(&r["violations"]),
        [("unknown_link_parts".into(), LINK_SUBJECT.into())]
    );
    assert_eq!(r["known"], json!([]));
    assert_eq!(r["stale"], json!([]));
}

#[test]
fn a_listed_entry_no_longer_reported_fails_the_run_as_stale() {
    let dir = scratch("stale");
    let known = write(
        &dir,
        "known.yaml",
        &format!("- {{rule: unknown_link_parts, subject: \"{LINK_SUBJECT}\", reason: accepted}}\n"),
    );
    let (code, answer) = check(&[], &known, &[&fx("architectures/minimal.yaml")]);
    let r = &answer[0];
    assert_eq!(code, Some(1), "{r:#}");
    assert_eq!(r["valid"], false);
    assert_eq!(r["violations"], json!([]));
    assert_eq!(r["known"], json!([]));
    assert_eq!(
        r["stale"],
        json!([{"rule": "unknown_link_parts", "subject": LINK_SUBJECT, "reason": "accepted"}])
    );
}

#[test]
fn a_new_violation_and_a_stale_entry_are_named_separately() {
    let dir = scratch("both");
    let known = write(
        &dir,
        "known.yaml",
        "- {rule: unknown_container, subject: api, reason: accepted}\n",
    );
    let (code, answer) = check(&[], &known, &[&fx(BROKEN_LINK)]);
    let r = &answer[0];
    assert_eq!(code, Some(1));
    assert_eq!(
        rules_subjects(&r["violations"]),
        [("unknown_link_parts".into(), LINK_SUBJECT.into())]
    );
    assert_eq!(
        rules_subjects(&r["stale"]),
        [("unknown_container".into(), "api".into())]
    );
    assert_eq!(r["known"], json!([]));
}

#[test]
fn an_entry_without_a_reason_or_any_other_fault_of_the_list_is_a_usage_error() {
    let dir = scratch("faults");
    let arch = fx(BROKEN_LINK);
    for (name, text, says) in [
        ("missing.yaml", "- {rule: unknown_link_parts, subject: x}\n", "reason"),
        ("empty.yaml", "- {rule: unknown_link_parts, subject: x, reason: \"\"}\n", "reason"),
        ("blank.yaml", "- {rule: unknown_link_parts, subject: x, reason: \"  \"}\n", "reason"),
        ("rule.yaml", "- {rule: no_such_rule, subject: x, reason: r}\n", "no_such_rule"),
        ("subject.yaml", "- {rule: unknown_link_parts, reason: r}\n", "subject"),
        ("field.yaml", "- {rule: unknown_link_parts, subject: x, reason: r, until: 2027}\n", "until"),
        ("map.yaml", "rule: unknown_link_parts\n", "a list"),
        ("twice.yaml", "- {rule: unknown_link_parts, subject: x, reason: r}\n- {rule: unknown_link_parts, subject: x, reason: s}\n", "twice"),
    ] {
        let known = write(&dir, name, text);
        let out = run(&["check", "--json", "--known", &known, &arch]);
        assert_eq!(out.status.code(), Some(2), "{name}");
        assert!(out.stdout.is_empty(), "{name}: nothing on stdout");
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(err.contains(says), "{name}: {err}");
    }
    let out = run(&[
        "check",
        "--json",
        "--known",
        &dir.join("absent.yaml").to_string_lossy(),
        &arch,
    ]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
}

#[test]
fn with_strict_a_listed_warning_is_known_and_without_it_a_listed_warning_is_not_stale() {
    let arch = fx("architectures/broken/single_point_of_failure.yaml");
    let strict = run(&["check", "--json", "--strict", &arch]);
    assert_eq!(strict.status.code(), Some(1));
    let found = parse(&strict)[0]["violations"].clone();
    let mut list = String::new();
    let mut seen = Vec::new();
    for (rule, subject) in rules_subjects(&found) {
        if seen.contains(&(rule.clone(), subject.clone())) {
            continue;
        }
        list.push_str(&format!(
            "- {{rule: {rule}, subject: \"{subject}\", reason: one instance for now}}\n"
        ));
        seen.push((rule, subject));
    }
    assert!(!seen.is_empty());
    let dir = scratch("strict");
    let known = write(&dir, "known.yaml", &list);
    let (code, answer) = check(&["--strict"], &known, &[&arch]);
    let r = &answer[0];
    assert_eq!(code, Some(0), "{r:#}");
    assert_eq!(r["violations"], json!([]));
    assert_eq!(
        r["known"].as_array().unwrap().len(),
        found.as_array().unwrap().len()
    );
    assert_eq!(r["stale"], json!([]));

    let (code, answer) = check(&[], &known, &[&arch]);
    let r = &answer[0];
    assert_eq!(code, Some(0), "a warning is still reported: {r:#}");
    assert_eq!(r["stale"], json!([]));
}

#[test]
fn a_batch_keys_entries_by_path_and_each_entry_is_its_single_run() {
    let dir = scratch("batch");
    let broken = fx(BROKEN_LINK);
    let minimal = fx("architectures/minimal.yaml");
    let other = dir.join("elsewhere.yaml").to_string_lossy().into_owned();
    let known = write(
        &dir,
        "known.yaml",
        &format!(
            "- {{file: \"{broken}\", rule: unknown_link_parts, subject: \"{LINK_SUBJECT}\", reason: accepted}}\n\
             - {{file: \"{minimal}\", rule: unknown_container, subject: api, reason: gone}}\n\
             - {{file: \"{other}\", rule: unknown_container, subject: api, reason: not in this run}}\n"
        ),
    );
    let out = run(&[
        "check", "--json", "--known", &known, "--batch", &broken, &minimal,
    ]);
    assert_eq!(
        out.status.code(),
        Some(1),
        "the stale entry of minimal fails the run"
    );
    let answer = parse(&out);
    let results = answer["results"].as_array().unwrap();
    assert_eq!(results[0]["valid"], true, "{:#}", results[0]);
    assert_eq!(results[0]["known"].as_array().unwrap().len(), 1);
    assert_eq!(results[1]["valid"], false);
    assert_eq!(
        rules_subjects(&results[1]["stale"]),
        [("unknown_container".into(), "api".into())]
    );
    for (entry, path) in results.iter().zip([&broken, &minimal]) {
        let (_, single) = check(&[], &known, &[path]);
        assert_eq!(*entry, single[0], "{path}");
    }
    // With --strict too.
    let out = run(&[
        "check", "--json", "--strict", "--known", &known, "--batch", &broken,
    ]);
    assert_eq!(out.status.code(), Some(0));
}

#[test]
fn a_batch_needs_the_path_on_every_entry() {
    let dir = scratch("batch-path");
    let known = write(
        &dir,
        "known.yaml",
        &format!("- {{rule: unknown_link_parts, subject: \"{LINK_SUBJECT}\", reason: accepted}}\n"),
    );
    let out = run(&[
        "check",
        "--json",
        "--known",
        &known,
        "--batch",
        &fx(BROKEN_LINK),
    ]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    assert!(String::from_utf8_lossy(&out.stderr).contains("file"));
}

#[test]
fn the_text_answer_lists_known_and_stale_entries() {
    let dir = scratch("text");
    let known = write(
        &dir,
        "known.yaml",
        &format!(
            "- {{rule: unknown_link_parts, subject: \"{LINK_SUBJECT}\", reason: accepted}}\n\
             - {{rule: unknown_container, subject: api, reason: gone}}\n"
        ),
    );
    let out = run(&["check", "--known", &known, &fx(BROKEN_LINK)]);
    assert_eq!(out.status.code(), Some(1));
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains(&format!(
            "{LINK_SUBJECT} [unknown_link_parts] known: accepted"
        )),
        "{text}"
    );
    assert!(
        text.contains("api [unknown_container] stale: gone"),
        "{text}"
    );
}
