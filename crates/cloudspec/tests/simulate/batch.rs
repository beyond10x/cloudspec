//! `cloudspec simulate --load <profile> --seed <n> --batch <architecture>...`
//! (`story:simulate-batch`): one line `{"results": [...]}` with one entry per path, in argument
//! order, each entry the bytes a single run of that path prints; a refused document is an
//! `{"error"}` entry and the others are still answered; an entry does not depend on its position
//! or the batch size; exit 0 when every entry is an answer, 1 otherwise, 2 and no answer on a
//! usage error.

use serde_json::Value;

use super::{simulate, JOURNEYS, PROFILE};
use crate::{fx, scratch};

/// The single run of one path: its exit code and its line without the newline.
fn single(profile: &str, path: &str) -> (Option<i32>, String) {
    let (code, out, err) = simulate(&["--load", profile, "--seed", "7", path]);
    assert_eq!(out.lines().count(), 1, "{path}: one line: {out}{err}");
    (code, out.trim_end_matches('\n').to_owned())
}

/// The batch run of the paths: its exit code and its stdout.
fn batch(profile: &str, paths: &[&str]) -> (Option<i32>, String) {
    let mut args = vec!["--load", profile, "--seed", "7", "--batch"];
    args.extend_from_slice(paths);
    let (code, out, err) = simulate(&args);
    assert!(err.is_empty(), "nothing on stderr: {err}");
    (code, out)
}

/// The bytes of a batch answer made of these entries.
fn joined(entries: &[&str]) -> String {
    format!("{{\"results\":[{}]}}\n", entries.join(","))
}

/// Five documents: the journeys, the journeys with search doubled (another answer), an
/// architecture the profile refuses, a path that does not exist, a file that is not YAML.
fn five(name: &str) -> Vec<String> {
    let dir = scratch(name);
    let text = std::fs::read_to_string(fx(JOURNEYS)).unwrap();
    let mut doc: serde_norway::Value = serde_norway::from_str(&text).unwrap();
    doc["parts"]["search"]["replicas"] = serde_norway::Value::from(6u64);
    let doubled = dir.join("journeys-doubled.yaml");
    std::fs::write(&doubled, serde_norway::to_string(&doc).unwrap()).unwrap();
    let not_yaml = dir.join("notes.yaml");
    std::fs::write(&not_yaml, "not: [yaml\n").unwrap();
    vec![
        fx(JOURNEYS),
        doubled.to_string_lossy().into_owned(),
        fx("architectures/minimal.yaml"),
        dir.join("absent.yaml").to_string_lossy().into_owned(),
        not_yaml.to_string_lossy().into_owned(),
    ]
}

#[test]
fn a_batch_answers_each_path_byte_for_byte_as_its_single_run() {
    let paths = five("simulate-batch-five");
    let refs: Vec<&str> = paths.iter().map(String::as_str).collect();
    let profile = fx(PROFILE);
    let singles: Vec<(Option<i32>, String)> = refs.iter().map(|p| single(&profile, p)).collect();
    let lines: Vec<&str> = singles.iter().map(|(_, l)| l.as_str()).collect();
    let codes: Vec<Option<i32>> = singles.iter().map(|(c, _)| *c).collect();
    assert_eq!(codes, [Some(0), Some(0), Some(1), Some(1), Some(1)]);
    assert_ne!(lines[0], lines[1], "doubled search gives another answer");
    let (code, out) = batch(&profile, &refs);
    assert_eq!(out, joined(&lines), "the batch is the single runs in order");
    assert_eq!(code, Some(1), "an error entry exits 1");
    let answer: Value = serde_json::from_str(&out).unwrap();
    let kinds: Vec<bool> = answer["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e.get("error").is_some())
        .collect();
    assert_eq!(kinds, [false, false, true, true, true]);
    let (code, out) = batch(&profile, &refs[..2]);
    assert_eq!(out, joined(&lines[..2]));
    assert_eq!(code, Some(0), "a batch of answers exits 0");
}

#[test]
fn a_refused_profile_gives_each_entry_the_error_of_its_single_run() {
    let profile = fx("architectures/broken/load_unknown_journey.load.yaml");
    let paths = [fx(JOURNEYS), fx("architectures/minimal.yaml")];
    let refs: Vec<&str> = paths.iter().map(String::as_str).collect();
    let singles: Vec<String> = refs.iter().map(|p| single(&profile, p).1).collect();
    let lines: Vec<&str> = singles.iter().map(String::as_str).collect();
    let (code, out) = batch(&profile, &refs);
    assert_eq!(out, joined(&lines));
    assert_eq!(code, Some(1));
    assert!(
        lines.iter().all(|l| l.starts_with("{\"error\":")),
        "{lines:?}"
    );
}

#[test]
fn an_entry_is_the_same_whatever_its_position_or_the_batch_size() {
    let paths = five("simulate-batch-order");
    let refs: Vec<&str> = paths.iter().map(String::as_str).collect();
    let profile = fx(PROFILE);
    let (_, out) = batch(&profile, &refs);
    let base: Vec<String> = serde_json::from_str::<Value>(&out).unwrap()["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| serde_json::to_string(e).unwrap())
        .collect();
    assert_eq!(
        out,
        joined(&base.iter().map(String::as_str).collect::<Vec<_>>())
    );
    let mut orders: Vec<Vec<usize>> = (1..5)
        .map(|r| (0..5).map(|i| (i + r) % 5).collect())
        .collect();
    orders.push(vec![4, 3, 2, 1, 0]);
    orders.push(vec![1, 3, 0, 4, 2]);
    orders.extend((0..5).map(|i| vec![i]));
    orders.push(vec![1, 0]);
    orders.push(vec![0, 1, 2, 3, 4, 4, 3, 2, 1, 0, 0, 1]);
    for order in &orders {
        let picked: Vec<&str> = order.iter().map(|&i| refs[i]).collect();
        let want: Vec<&str> = order.iter().map(|&i| base[i].as_str()).collect();
        let (_, out) = batch(&profile, &picked);
        assert_eq!(out, joined(&want), "order {order:?}");
    }
}

#[test]
fn a_batch_usage_error_exits_2_without_an_answer() {
    let (p, a) = (fx(PROFILE), fx(JOURNEYS));
    for args in [
        vec!["--load", p.as_str(), "--seed", "1", "--batch"],
        vec![
            "--load",
            p.as_str(),
            "--seed",
            "1",
            "--batch",
            "--fast",
            a.as_str(),
        ],
        vec!["--seed", "1", "--batch", a.as_str()],
        vec!["--load", p.as_str(), "--batch", a.as_str()],
    ] {
        let (code, out, err) = simulate(&args);
        assert_eq!(code, Some(2), "{args:?}: {out}{err}");
        assert!(out.is_empty(), "{args:?}: no answer: {out}");
        assert!(!err.is_empty(), "{args:?}: a reason");
    }
}
