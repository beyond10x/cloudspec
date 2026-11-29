//! `translate kubernetes` with node pools read by more than one label and checked strictly
//! (`story:translate-strict-pools`): `--node-group-label` given more than once, a workload in the
//! pool whose label and value match first in the order given; a value no pool of `--pools`
//! declares a loss, or under `--strict-pools` a refusal (`pool_undeclared`) naming the workload,
//! the label and the value; and a file an earlier run left at `--out` never outlives a result the
//! check refuses as a whole. The input is `fixtures/kubernetes-in/pools`, synthetic, with the pools
//! of `fixtures/kubernetes-in/pools.pools.yaml`.

use std::path::{Path, PathBuf};
use std::process::Output;

use serde_json::Value as Json;
use serde_norway::Value;

use super::{entries, y};
use crate::{cloudspec, coverage, files, fixtures, scratch};

const POOLS_IN: &str = "kubernetes-in/pools";
const POOLS_FILE: &str = "kubernetes-in/pools.pools.yaml";
const GOLDEN: &str = "cloudspec/kubernetes-pools";
const GOLDEN_STRICT: &str = "cloudspec/kubernetes-pools-strict";

const GROUP: &str = "pool.example/group";
const TIER: &str = "node.example/tier";

/// The refused or lost selector entries of the fixture: object, workload, label, value.
const UNDECLARED: [(&str, &str, &str, &str); 2] = [
    (
        "Deployment batch/mixed: affinity.nodeAffinity.requiredDuringSchedulingIgnoredDuringExecution.nodeSelectorTerms[0].matchExpressions[0]",
        "mixed",
        TIER,
        "slow",
    ),
    (
        "Deployment batch/typo: nodeSelector.pool.example/group",
        "typo",
        GROUP,
        "genral",
    ),
];

/// `translate kubernetes --from <from> --out <scratch>/pools.yaml` with `extra`: the run, the
/// output path, the architecture when written and the coverage when written.
fn run(from: &Path, name: &str, extra: &[&str]) -> (Output, PathBuf, Option<Value>, Option<Json>) {
    let out = scratch(name).join("pools.yaml");
    run_to(from, &out, extra)
}

fn run_to(
    from: &Path,
    out: &Path,
    extra: &[&str],
) -> (Output, PathBuf, Option<Value>, Option<Json>) {
    let mut args = vec![
        "translate",
        "kubernetes",
        "--from",
        from.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ];
    args.extend_from_slice(extra);
    let o = cloudspec(&args);
    let arch = out
        .is_file()
        .then(|| serde_norway::from_slice(&std::fs::read(out).unwrap()).unwrap());
    let cov_path = out.with_file_name(format!(
        "{}.coverage.json",
        out.file_stem().unwrap().to_str().unwrap()
    ));
    let cov = cov_path.is_file().then(|| coverage(&cov_path));
    (o, out.to_path_buf(), arch, cov)
}

fn pools_file() -> String {
    fixtures().join(POOLS_FILE).to_string_lossy().into_owned()
}

/// The flags of the golden runs: both labels, the group label first, and the pools file.
fn flags(pools: &str, strict: bool) -> Vec<&str> {
    let mut v = vec![
        "--node-group-label",
        GROUP,
        "--node-group-label",
        TIER,
        "--pools",
        pools,
    ];
    if strict {
        v.push("--strict-pools");
    }
    v
}

fn said(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

fn entry<'a>(cov: &'a Json, object: &str) -> &'a Json {
    entries(cov)
        .into_iter()
        .find(|e| e["object"] == object)
        .unwrap_or_else(|| panic!("{object} is not in the coverage: {cov:#}"))
}

#[test]
fn both_runs_match_the_golden_architecture_and_coverage() {
    let pools = pools_file();
    for (golden, strict, code) in [(GOLDEN, false, 0), (GOLDEN_STRICT, true, 3)] {
        let (o, out, _, _) = run(
            &fixtures().join(POOLS_IN),
            &format!("golden-{strict}"),
            &flags(&pools, strict),
        );
        assert_eq!(o.status.code(), Some(code), "{golden}: {}", said(&o));
        assert_eq!(
            files(out.parent().unwrap()),
            files(&fixtures().join(golden)),
            "{golden}"
        );
    }
}

#[test]
fn a_second_label_is_read_and_the_first_label_given_decides() {
    let pools = pools_file();
    let (o, _, a, cov) = run(&fixtures().join(POOLS_IN), "order", &flags(&pools, false));
    assert!(o.status.success(), "{}", said(&o));
    let (a, cov) = (a.unwrap(), cov.unwrap());
    assert_eq!(a["parts"]["api"]["node"], y("{pool: general}"));
    assert_eq!(
        a["parts"]["worker"]["node"],
        y("{pool: fast}"),
        "the second label names a pool too"
    );
    assert_eq!(
        a["parts"]["indexer"]["node"],
        y("{pool: general}"),
        "{GROUP} is given first, though {TIER} comes first in the manifest"
    );
    let e = entry(
        &cov,
        "Deployment shop/indexer: nodeSelector.node.example/tier",
    );
    assert_eq!(e["status"], "mapped_with_loss", "{e}");
    assert!(
        e["note"].as_str().unwrap().contains("--node-group-label"),
        "{e}"
    );
    assert_eq!(a["parts"]["mixed"]["node"], y("{pool: batch}"));
    // The other order of the flags puts the indexer on the pool of the tier label.
    let (_, _, a, _) = run(
        &fixtures().join(POOLS_IN),
        "order-swapped",
        &[
            "--node-group-label",
            TIER,
            "--node-group-label",
            GROUP,
            "--pools",
            &pools,
        ],
    );
    assert_eq!(a.unwrap()["parts"]["indexer"]["node"], y("{pool: fast}"));
}

#[test]
fn without_strict_pools_an_undeclared_value_stays_a_loss() {
    let pools = pools_file();
    let (o, _, a, cov) = run(&fixtures().join(POOLS_IN), "loss", &flags(&pools, false));
    assert_eq!(o.status.code(), Some(0), "{}", said(&o));
    let (a, cov) = (a.unwrap(), cov.unwrap());
    assert!(a["parts"]["typo"].get("node").is_none(), "{a:?}");
    for (object, _, _, value) in UNDECLARED {
        let e = entry(&cov, object);
        assert_eq!(e["status"], "mapped_with_loss", "{e}");
        assert!(e["note"].as_str().unwrap().contains(value), "{e}");
    }
    assert!(
        entries(&cov).iter().all(|e| e["status"] != "refused"),
        "{cov:#}"
    );
}

#[test]
fn strict_pools_refuses_an_undeclared_value_naming_workload_label_and_value() {
    let pools = pools_file();
    let (o, _, a, cov) = run(&fixtures().join(POOLS_IN), "strict", &flags(&pools, true));
    assert_eq!(o.status.code(), Some(3), "{}", said(&o));
    let (a, cov) = (
        a.unwrap_or_else(|| panic!("the rest is written: {}", said(&o))),
        cov.unwrap(),
    );
    let refused: Vec<&Json> = entries(&cov)
        .into_iter()
        .filter(|e| e["status"] == "refused")
        .collect();
    assert_eq!(refused.len(), UNDECLARED.len(), "{refused:#?}");
    let stderr = String::from_utf8_lossy(&o.stderr);
    for (object, workload, label, value) in UNDECLARED {
        let e = entry(&cov, object);
        assert_eq!(e["status"], "refused", "{e}");
        assert_eq!(e["rule"], "pool_undeclared", "{e}");
        let note = e["note"].as_str().unwrap();
        for x in [
            format!("workload {workload}"),
            format!("label {label}"),
            format!("value {value}"),
            "--strict-pools".into(),
        ] {
            assert!(note.contains(&x), "{x} in {e}");
        }
        assert!(
            stderr.contains(&format!("refused: {object} [pool_undeclared]")),
            "{stderr}"
        );
    }
    // The workload stays, without the pool its selector names; a declared label keeps its pool.
    assert!(a["parts"]["typo"]["kind"] == y("service"), "{a:?}");
    assert!(a["parts"]["typo"].get("node").is_none(), "{a:?}");
    assert_eq!(a["parts"]["mixed"]["node"], y("{pool: batch}"));
    assert_eq!(a["parts"]["api"]["node"], y("{pool: general}"));
}

#[test]
fn strict_pools_without_pools_is_a_usage_error() {
    let (o, out, a, cov) = run(
        &fixtures().join(POOLS_IN),
        "strict-alone",
        &["--node-group-label", GROUP, "--strict-pools"],
    );
    assert_eq!(o.status.code(), Some(2), "{}", said(&o));
    assert!(a.is_none() && cov.is_none(), "nothing is written: {out:?}");
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(
        err.contains("--strict-pools") && err.contains("--pools"),
        "{err}"
    );
    let usage = String::from_utf8_lossy(&cloudspec(&[]).stderr).into_owned();
    assert!(usage.contains("[--strict-pools]"), "{usage}");
}

#[test]
fn a_file_an_earlier_run_left_is_removed_when_the_check_refuses_the_whole() {
    let dir = scratch("stale").join("in");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("app.yaml"),
        "apiVersion: apps/v1\nkind: Deployment\nmetadata:\n  name: web\n  namespace: apps\nspec:\n  selector:\n    matchLabels: {app: web}\n  template:\n    metadata:\n      labels: {app: web}\n    spec:\n      containers:\n      - name: web\n        image: registry.example/web@sha256:b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1\n        env:\n        - name: TOKEN\n          valueFrom:\n            secretKeyRef: {name: token, key: bad/key}\n",
    )
    .unwrap();
    // An earlier run wrote a valid architecture at the same path.
    let out = scratch("stale-out").join("pools.yaml");
    let pools = pools_file();
    let (o, _, a, _) = run_to(&fixtures().join(POOLS_IN), &out, &flags(&pools, false));
    assert!(o.status.success() && a.is_some(), "{}", said(&o));
    let (o, _, a, cov) = run_to(&dir, &out, &[]);
    assert_eq!(o.status.code(), Some(1), "{}", said(&o));
    assert!(
        a.is_none() && !out.exists(),
        "the earlier architecture is not left as the answer"
    );
    let stderr = String::from_utf8_lossy(&o.stderr);
    for x in [
        format!(
            "no architecture written: the check refuses the translated architecture as a whole ({})",
            out.display()
        ),
        format!(
            "removed the architecture an earlier run left at {}",
            out.display()
        ),
    ] {
        assert!(stderr.contains(&x), "{x} in {stderr}");
    }
    let cov = cov.unwrap();
    let rules: Vec<&str> = entries(&cov)
        .into_iter()
        .filter(|e| e["status"] == "refused")
        .filter_map(|e| e["rule"].as_str())
        .collect();
    assert_eq!(rules, vec!["secret_key_form"]);
}
