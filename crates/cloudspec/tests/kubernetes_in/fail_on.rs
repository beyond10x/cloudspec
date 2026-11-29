//! `translate kubernetes --fail-on <rule>` (`story:translate-fail-on`): a gate fails on the
//! refusals its owner asked to be strict about without reading the coverage. A refusal of a named
//! rule exits 3, after the run wrote what it writes without the flag; `--strict-pools` names
//! `pool_undeclared`; every other refusal still exits 1. A rule translate never emits is a usage
//! error before the run, with the list of the rules it can emit. The inputs are the synthetic
//! `fixtures/kubernetes-in/pools` with its pools, and a copy of it with a custom resource added.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Output;

use super::{copy_dir, entries};
use crate::{cloudspec, coverage, files, fixtures, scratch};

const POOLS_IN: &str = "kubernetes-in/pools";
const POOLS_FILE: &str = "kubernetes-in/pools.pools.yaml";
const GOLDEN_STRICT: &str = "cloudspec/kubernetes-pools-strict";
const GROUP: &str = "pool.example/group";
const TIER: &str = "node.example/tier";

/// A custom resource: refused as `foreign` by every run that reads it.
const WIDGET: &str = "apiVersion: example.org/v1\nkind: Widget\nmetadata:\n  name: blue\n  namespace: shop\nspec:\n  size: 3\n";

fn said(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

/// The pools fixture with a custom resource beside it, under the scratch directory of `name`.
fn with_widget(name: &str) -> PathBuf {
    let dir = scratch(name).join("pools");
    copy_dir(&fixtures().join(POOLS_IN), &dir);
    std::fs::write(dir.join("widget.yaml"), WIDGET).unwrap();
    dir
}

/// `translate kubernetes --from <from> --out <scratch>/pools.yaml` with both pool labels, the
/// pools file and `extra`: the run and the output path.
fn run(from: &Path, name: &str, extra: &[&str]) -> (Output, PathBuf) {
    let out = scratch(name).join("pools.yaml");
    let pools = fixtures().join(POOLS_FILE);
    let mut args = vec![
        "translate",
        "kubernetes",
        "--from",
        from.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
        "--node-group-label",
        GROUP,
        "--node-group-label",
        TIER,
        "--pools",
        pools.to_str().unwrap(),
    ];
    args.extend_from_slice(extra);
    (cloudspec(&args), out)
}

fn refused_rules(out: &Path) -> BTreeSet<String> {
    let cov = coverage(&out.with_file_name("pools.coverage.json"));
    entries(&cov)
        .into_iter()
        .filter(|e| e["status"] == "refused")
        .map(|e| e["rule"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn an_undeclared_selector_under_strict_pools_exits_3_after_writing_what_it_writes() {
    let (o, out) = run(&fixtures().join(POOLS_IN), "strict", &["--strict-pools"]);
    assert_eq!(o.status.code(), Some(3), "{}", said(&o));
    assert_eq!(
        files(out.parent().unwrap()),
        files(&fixtures().join(GOLDEN_STRICT)),
        "the architecture and the coverage are the ones a run without exit 3 writes"
    );
}

#[test]
fn the_same_input_with_only_foreign_refusals_exits_1() {
    let dir = with_widget("foreign-in");
    let (o, out) = run(&dir, "foreign", &[]);
    assert_eq!(o.status.code(), Some(1), "{}", said(&o));
    assert_eq!(refused_rules(&out), BTreeSet::from(["foreign".to_owned()]));
    assert!(out.is_file(), "the rest is written");
    // A rule the run does not hit leaves the exit at 1.
    let (o, _) = run(&dir, "foreign-other", &["--fail-on", "part_name_form"]);
    assert_eq!(o.status.code(), Some(1), "{}", said(&o));
}

#[test]
fn exit_3_wins_over_exit_1_and_fail_on_is_repeatable() {
    let dir = with_widget("both-in");
    let (o, out) = run(&dir, "both", &["--strict-pools"]);
    assert_eq!(o.status.code(), Some(3), "{}", said(&o));
    assert_eq!(
        refused_rules(&out),
        BTreeSet::from(["foreign".to_owned(), "pool_undeclared".to_owned()])
    );
    let (o, _) = run(
        &dir,
        "repeated",
        &["--fail-on", "part_name_form", "--fail-on", "foreign"],
    );
    assert_eq!(o.status.code(), Some(3), "{}", said(&o));
    let (o, _) = run(
        &dir,
        "named-pool",
        &["--strict-pools", "--fail-on", "pool_undeclared"],
    );
    assert_eq!(o.status.code(), Some(3), "{}", said(&o));
}

#[test]
fn fail_on_a_rule_of_the_check_exits_3_when_the_check_refuses_the_whole() {
    let dir = scratch("whole").join("in");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("app.yaml"),
        "apiVersion: apps/v1\nkind: Deployment\nmetadata:\n  name: web\n  namespace: apps\nspec:\n  selector:\n    matchLabels: {app: web}\n  template:\n    metadata:\n      labels: {app: web}\n    spec:\n      containers:\n      - name: web\n        image: registry.example/web@sha256:b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1\n        env:\n        - name: TOKEN\n          valueFrom:\n            secretKeyRef: {name: token, key: bad/key}\n",
    )
    .unwrap();
    let (o, out) = run(&dir, "whole-plain", &[]);
    assert_eq!(o.status.code(), Some(1), "{}", said(&o));
    let (o, out3) = run(&dir, "whole-strict", &["--fail-on", "secret_key_form"]);
    assert_eq!(o.status.code(), Some(3), "{}", said(&o));
    assert!(
        !out.exists() && !out3.exists(),
        "no architecture either way"
    );
    assert_eq!(
        refused_rules(&out3),
        BTreeSet::from(["secret_key_form".to_owned()])
    );
}

/// The rules `src/translate/kubernetes.rs` refuses with: the rule of each `refuse(` call that
/// names one as a literal, and each `rule: "<name>"` of a refusal decided before.
fn source_rules() -> BTreeSet<String> {
    let src = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/translate/kubernetes.rs"),
    )
    .unwrap();
    let rule = |x: &str| {
        !x.is_empty() && x.chars().all(|c| c.is_ascii_lowercase() || c == '_') && x != "_"
    };
    let mut found = BTreeSet::new();
    for (i, _) in src.match_indices(".refuse(") {
        let call = &src[i..];
        let call = &call[..call.find(");").unwrap()];
        if let Some(lit) = call.split('"').skip(1).step_by(2).find(|x| rule(x)) {
            found.insert(lit.to_owned());
        }
    }
    for (i, _) in src.match_indices("rule: \"") {
        let rest = &src[i + 7..];
        found.insert(rest[..rest.find('"').unwrap()].to_owned());
    }
    found
}

#[test]
fn a_rule_translate_never_emits_is_refused_before_the_run_with_the_rules_it_can_emit() {
    let (o, out) = run(
        &fixtures().join(POOLS_IN),
        "unknown",
        &["--fail-on", "foreign", "--fail-on", "pool_undeclare"],
    );
    assert_eq!(o.status.code(), Some(2), "{}", said(&o));
    assert!(!out.exists(), "nothing is written");
    assert!(
        !out.with_file_name("pools.coverage.json").exists(),
        "no coverage either"
    );
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.contains("--fail-on pool_undeclare"), "{err}");
    let listed: BTreeSet<String> = err
        .lines()
        .find_map(|l| l.strip_prefix("rules it can emit: "))
        .unwrap_or_else(|| panic!("no list of rules: {err}"))
        .split(", ")
        .map(str::to_owned)
        .collect();
    let source = source_rules();
    assert!(
        source.len() >= 9 && source.contains("pool_undeclared") && source.contains("foreign"),
        "{source:?}"
    );
    let missing: Vec<&String> = source.difference(&listed).collect();
    assert!(
        missing.is_empty(),
        "translate refuses with rules --fail-on does not accept: {missing:?}"
    );
    // A violation of the check is a refusal of the translation too, by its rule.
    assert!(listed.contains("secret_key_form"), "{listed:?}");
    assert!(!listed.contains("pool_undeclare"), "{listed:?}");
}

#[test]
fn fail_on_without_a_rule_is_a_usage_error() {
    let (o, out) = run(&fixtures().join(POOLS_IN), "bare", &["--fail-on"]);
    assert_eq!(o.status.code(), Some(2), "{}", said(&o));
    assert!(!out.exists());
    let usage = String::from_utf8_lossy(&cloudspec(&[]).stderr).into_owned();
    assert!(usage.contains("[--fail-on <rule>]..."), "{usage}");
}

#[test]
fn the_command_page_states_the_exit_codes_of_translate_kubernetes_in_one_table() {
    let page = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/cli.md"),
    )
    .unwrap();
    let section = page
        .split("\n## translate kubernetes\n")
        .nth(1)
        .expect("docs/cli.md has a section translate kubernetes");
    let section = section.split("\n## ").next().unwrap();
    assert!(section.contains("[--fail-on <rule>]..."), "{section}");
    let heads: Vec<&str> = section
        .lines()
        .filter(|l| l.starts_with("| exit |"))
        .collect();
    assert_eq!(heads.len(), 1, "one table of exit codes: {section}");
    let codes: Vec<&str> = section
        .lines()
        .filter_map(|l| l.strip_prefix("| "))
        .filter_map(|l| l.split(" |").next())
        .filter(|c| c.len() == 1 && c.chars().all(|x| x.is_ascii_digit()))
        .collect();
    assert_eq!(codes, vec!["0", "1", "2", "3"], "{section}");
    for rule in source_rules() {
        assert!(
            section.contains(&format!("`{rule}`")),
            "the page names the translator's rule {rule}"
        );
    }
}
