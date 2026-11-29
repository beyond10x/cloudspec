//! `cloudspec check --json --batch <path>...`: one answer `{"results": [...]}` with one entry
//! per path, in argument order, each entry the object a single `cloudspec check --json <path>`
//! prints for that path (its answer at `/0`); a document that cannot be read or parsed is an
//! entry with the error text of the single run and the other entries are still answered; an
//! entry does not depend on its position or the batch size; any other failure exits 2 with
//! nothing on stdout. Every run has stdin closed.

use std::process::{Command, Output, Stdio};

use serde_json::Value;

use super::{fx, scratch};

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

/// The text of each entry of a pretty-printed list whose entries are objects indented by
/// `indent` spaces, the list's own lines given as `lines`, each entry de-indented to column 0.
fn raw_entries(lines: &[&str], indent: usize) -> Vec<String> {
    let pad = " ".repeat(indent);
    let mut entries = Vec::new();
    let mut entry = String::new();
    for line in lines {
        let line = line
            .strip_prefix(pad.as_str())
            .unwrap_or_else(|| panic!("an entry line indented by {indent}: {line:?}"));
        if line == "}," {
            entry.push('}');
            entries.push(std::mem::take(&mut entry));
        } else {
            entry.push_str(line);
            entry.push('\n');
        }
    }
    entries.push(entry.trim_end().to_owned());
    entries
}

/// The single run of one path: its exit code and the bytes of its one entry.
fn single(path: &str) -> (Option<i32>, String) {
    single_with(&[], path)
}

/// As `single`, with the flags before the path.
fn single_with(flags: &[&str], path: &str) -> (Option<i32>, String) {
    let mut args = vec!["check", "--json"];
    args.extend_from_slice(flags);
    args.push(path);
    let out = run(&args);
    let answer = parse(&out);
    let list = answer.as_array().expect("the single answer is a list");
    assert_eq!(list.len(), 1, "one entry for one path: {answer:#}");
    let text = String::from_utf8(out.stdout).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!((lines[0], lines[lines.len() - 1]), ("[", "]"));
    let entries = raw_entries(&lines[1..lines.len() - 1], 2);
    assert_eq!(entries.len(), 1);
    (out.status.code(), entries[0].clone())
}

/// The batch run of the paths: its exit code and the bytes of each entry.
fn batch(paths: &[&str]) -> (Option<i32>, Vec<String>) {
    batch_with(&[], paths)
}

/// As `batch`, with the flags before `--batch`.
fn batch_with(flags: &[&str], paths: &[&str]) -> (Option<i32>, Vec<String>) {
    let mut args = vec!["check", "--json"];
    args.extend_from_slice(flags);
    args.push("--batch");
    args.extend_from_slice(paths);
    let out = run(&args);
    let answer = parse(&out);
    let keys: Vec<&str> = answer
        .as_object()
        .expect("the batch answer is an object")
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(keys, ["results"], "{answer:#}");
    let n = answer["results"]
        .as_array()
        .expect("results is a list")
        .len();
    let text = String::from_utf8(out.stdout).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let k = lines.len();
    assert_eq!(
        (lines[0], lines[1], lines[k - 2], lines[k - 1]),
        ("{", "  \"results\": [", "  ]", "}"),
        "{text}"
    );
    let entries = raw_entries(&lines[2..k - 2], 4);
    assert_eq!(entries.len(), n, "{text}");
    (out.status.code(), entries)
}

/// Four documents: valid, refused by a rule, a path that does not exist, a file that is not YAML.
fn four(name: &str) -> Vec<String> {
    let dir = scratch(name);
    let not_yaml = dir.join("notes.yaml");
    std::fs::write(&not_yaml, "not: [yaml\n").unwrap();
    vec![
        fx("architectures/minimal.yaml"),
        fx("architectures/broken/unknown_link_parts.yaml"),
        dir.join("absent.yaml").to_string_lossy().into_owned(),
        not_yaml.to_string_lossy().into_owned(),
    ]
}

#[test]
fn a_batch_of_four_answers_each_path_byte_for_byte_as_its_single_run() {
    let paths = four("batch-four");
    let refs: Vec<&str> = paths.iter().map(String::as_str).collect();
    let singles: Vec<(Option<i32>, String)> = refs.iter().map(|p| single(p)).collect();
    let (code, entries) = batch(&refs);
    assert_eq!(entries.len(), 4, "one entry per path: {entries:#?}");
    for (i, (entry, (_, one))) in entries.iter().zip(&singles).enumerate() {
        assert_eq!(
            entry, one,
            "entry {i} ({}) differs from its single run",
            refs[i]
        );
    }
    let kinds: Vec<(bool, bool)> = entries
        .iter()
        .map(|e| {
            let v: Value = serde_json::from_str(e).unwrap();
            (v["valid"] == true, v.get("error").is_some())
        })
        .collect();
    assert_eq!(
        kinds,
        [(true, false), (false, false), (false, true), (false, true)],
        "valid, refused, unreadable, not YAML"
    );
    assert_eq!(code, Some(1), "an entry that is not valid exits 1");
    let (code, _) = batch(&refs[..1]);
    assert_eq!(code, Some(0), "a batch of valid documents exits 0");
}

#[test]
fn an_entry_is_the_same_whatever_its_position_or_the_batch_size() {
    let paths = four("batch-order");
    let refs: Vec<&str> = paths.iter().map(String::as_str).collect();
    let (_, base) = batch(&refs);
    let mut orders: Vec<Vec<usize>> = (1..4)
        .map(|r| (0..4).map(|i| (i + r) % 4).collect())
        .collect();
    orders.push(vec![3, 2, 1, 0]);
    orders.push(vec![1, 3, 0, 2]);
    orders.extend((0..4).map(|i| vec![i]));
    orders.push(vec![2, 0]);
    orders.push(vec![0, 1, 2, 3, 3, 2, 1, 0]);
    for order in &orders {
        let picked: Vec<&str> = order.iter().map(|&i| refs[i]).collect();
        let (_, entries) = batch(&picked);
        assert_eq!(entries.len(), order.len(), "order {order:?}");
        for (entry, &i) in entries.iter().zip(order) {
            assert_eq!(entry, &base[i], "path {} in order {order:?}", refs[i]);
        }
    }
}

/// Every entry names the document's own `format` as read, right after `file`, so the keys after
/// it keep their bytes; null when the file has none (no mapping, no string) or could not be read.
/// A batch entry carries the same key as the single run of its path.
#[test]
fn every_entry_names_the_format_of_its_document_or_null() {
    let dir = scratch("batch-format");
    let other = dir.join("other.yaml");
    std::fs::write(&other, "format: cloudspec-unknown/9\n").unwrap();
    let list = dir.join("list.yaml");
    std::fs::write(&list, "- format: cloudspec-architecture/2\n").unwrap();
    let number = dir.join("number.yaml");
    std::fs::write(&number, "format: 2\n").unwrap();
    let path = |p: &std::path::Path| p.to_string_lossy().into_owned();
    let cases: [(String, Value); 9] = [
        (
            fx("architectures/minimal.yaml"),
            "cloudspec-architecture/2".into(),
        ),
        (
            fx("architectures/job_queue.contract.yaml"),
            "cloudspec-contract/1".into(),
        ),
        (
            fx("measured/journeys.measured/binding.yaml"),
            "cloudspec-kpi-binding/1".into(),
        ),
        (
            fx("measured/journeys.measured/2026-11-20T1700Z.yaml"),
            "cloudspec-measured/1".into(),
        ),
        (path(&dir.join("absent.yaml")), Value::Null),
        (path(&other), "cloudspec-unknown/9".into()),
        (path(&list), Value::Null),
        (path(&number), Value::Null),
        (
            fx("architectures/broken/unknown_link_parts.yaml"),
            "cloudspec-architecture/2".into(),
        ),
    ];
    let refs: Vec<&str> = cases.iter().map(|(p, _)| p.as_str()).collect();
    let (_, entries) = batch(&refs);
    assert_eq!(entries.len(), cases.len(), "{entries:#?}");
    for ((p, want), entry) in cases.iter().zip(&entries) {
        let (_, one) = single(p);
        let v: Value = serde_json::from_str(&one).unwrap();
        let lines: Vec<&str> = one.lines().collect();
        assert!(
            lines[1].starts_with("  \"file\": ") && lines[2].starts_with("  \"format\": "),
            "{p}: format is the key after file: {one}"
        );
        assert_eq!(&v["format"], want, "{p}: {one}");
        let b: Value = serde_json::from_str(entry).unwrap();
        assert_eq!(&b["format"], want, "{p} in the batch: {entry}");
        assert_eq!(
            entry, &one,
            "{p}: the batch entry differs from its single run"
        );
    }
}

#[test]
fn a_batch_without_paths_or_with_an_unknown_flag_exits_2_with_no_answer() {
    let valid = fx("architectures/minimal.yaml");
    let cases: [&[&str]; 4] = [
        &["check", "--json", "--batch"],
        &["check", "--json", "--batch", "--strict"],
        &["check", "--json", "--batch", "--frobnicate", &valid],
        &["check", "--batch", &valid],
    ];
    for args in cases {
        let out = run(args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(out.stdout.is_empty(), "{args:?} printed an answer");
        assert!(!out.stderr.is_empty(), "{args:?} printed no reason");
    }
}

#[test]
fn strict_applies_to_every_entry_of_a_batch() {
    let warned = fx("architectures/broken/single_point_of_failure.yaml");
    let (code, one) = single_with(&["--strict"], &warned);
    assert_eq!(code, Some(1), "the warning is a violation with --strict");
    let (code, entries) = batch_with(&["--strict"], &[&warned, &warned]);
    assert_eq!(code, Some(1));
    assert_eq!(entries, [one.clone(), one]);
}
