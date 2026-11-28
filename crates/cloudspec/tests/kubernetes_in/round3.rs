//! `translate kubernetes` on a production render without pre-processing
//! (`story:translate-kubernetes-round-3`, the consumer's gaps N12 and N14 to N18, and the core
//! kinds Pod, PodDisruptionBudget and StorageClass). The input is `fixtures/kubernetes-in/prod`,
//! synthetic: its objects name no namespace.

use std::path::Path;
use std::process::Output;

use serde_json::Value as Json;
use serde_norway::Value;

use super::{copy_dir, entries, y};
use crate::{cloudspec, coverage, fixtures, scratch};

const PROD: &str = "kubernetes-in/prod";

/// `translate kubernetes` of `from` with `extra` arguments: the run, the architecture (when
/// written) and the coverage.
fn run(from: &Path, name: &str, extra: &[&str]) -> (Output, Option<Value>, Json) {
    let out = scratch(name).join("arch.yaml");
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
        .then(|| serde_norway::from_slice(&std::fs::read(&out).unwrap()).unwrap());
    let cov = coverage(&out.with_file_name("arch.coverage.json"));
    (o, arch, cov)
}

/// The run on the fixture as it is, which refuses nothing.
fn prod(name: &str, extra: &[&str]) -> (Value, Json) {
    let (o, arch, cov) = run(&fixtures().join(PROD), name, extra);
    assert!(
        o.status.success(),
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    (arch.unwrap(), cov)
}

fn entry<'a>(cov: &'a Json, object: &str) -> &'a Json {
    entries(cov)
        .into_iter()
        .find(|e| e["object"] == object)
        .unwrap_or_else(|| panic!("{object} is not in the coverage"))
}

#[test]
fn n12_a_node_group_label_named_on_the_command_line_reads_back_to_node_pool() {
    let (a, cov) = prod("r3-group", &["--node-group-label", "pool.example/group"]);
    assert_eq!(a["parts"]["relay"]["node"], y("{pool: blue}"));
    assert_eq!(a["parts"]["cache"]["node"], y("{pool: green}"));
    let e = entry(
        &cov,
        "Deployment default/relay: nodeSelector.pool.example/group",
    );
    assert_eq!(e["status"], "mapped", "{e}");
    let (b, cov) = prod("r3-group-none", &[]);
    assert!(b["parts"]["relay"].get("node").is_none());
    let e = entry(
        &cov,
        "Deployment default/relay: nodeSelector.pool.example/group",
    );
    assert_eq!(e["status"], "mapped_with_loss", "{e}");
    assert!(
        e["note"].as_str().unwrap().contains("--node-group-label"),
        "{e}"
    );
}

#[test]
fn n14_a_topology_spread_on_the_host_name_reads_back_to_a_spread_over_nodes() {
    let (a, _) = prod("r3-spread", &[]);
    assert_eq!(
        a["parts"]["relay"]["spread"],
        y("{over: node, required: true}")
    );
    assert_eq!(
        a["parts"]["cache"]["spread"],
        y("{over: node, required: false}")
    );
}

#[test]
fn n15_a_duplicate_key_keeps_the_last_value_and_is_a_loss() {
    let (a, cov) = prod("r3-dup", &[]);
    assert_eq!(a["parts"]["relay"]["replicas"], y("2"));
    let e = entry(&cov, "Deployment default/relay: spec.replicas");
    assert_eq!(e["status"], "mapped_with_loss", "{e}");
    assert!(e["note"].as_str().unwrap().contains("twice"), "{e}");
}

#[test]
fn n16_namespace_sets_the_scope_of_objects_without_one() {
    let (a, _) = prod("r3-ns", &["--namespace", "edge"]);
    assert_eq!(a["parts"]["edge"]["block"], y("scope"));
    assert_eq!(a["parts"]["relay"]["in"], y("edge"));
    assert!(a["parts"].get("default").is_none());
    let (b, _) = prod("r3-ns-default", &[]);
    assert_eq!(b["parts"]["relay"]["in"], y("default"));
}

#[test]
fn n17_a_refused_object_is_left_out_the_architecture_is_written_and_the_run_exits_1() {
    let dir = scratch("r3-refused").join("in");
    copy_dir(&fixtures().join(PROD), &dir);
    std::fs::write(
        dir.join("widget.yaml"),
        "apiVersion: example.org/v1\nkind: Widget\nmetadata:\n  name: blue\n",
    )
    .unwrap();
    let (o, arch, cov) = run(&dir, "r3-refused-out", &[]);
    assert_eq!(o.status.code(), Some(1), "a refusal still exits 1");
    let a = arch.expect("the architecture is written without the refused object");
    assert!(a["parts"].get("blue").is_none());
    assert_eq!(a["parts"]["relay"]["block"], y("workloads"));
    let e = entry(&cov, "Widget blue");
    assert_eq!(
        (e["status"].as_str(), e["rule"].as_str()),
        (Some("refused"), Some("foreign"))
    );
}

#[test]
fn n17_a_claim_named_like_the_workload_that_mounts_it_becomes_workload_dash_claim() {
    let (a, cov) = prod("r3-claim", &[]);
    assert_eq!(a["parts"]["cache"]["block"], y("workloads"));
    assert_eq!(a["parts"]["cache-cache"]["block"], y("resources"));
    assert_eq!(a["parts"]["cache-cache"]["mount"], y("/var/lib/cache"));
    let e = entry(&cov, "PersistentVolumeClaim default/cache");
    assert_eq!(e["to"], "parts.cache-cache", "{e}");
}

#[test]
fn n18_a_null_probe_is_absent_not_a_loss() {
    let (a, cov) = prod("r3-null", &[]);
    assert!(a["parts"]["relay"]["checks"].get("ready").is_none());
    assert_eq!(a["parts"]["relay"]["checks"]["alive"]["kind"], y("tcp"));
    assert!(
        !entries(&cov)
            .into_iter()
            .any(|e| e["object"].as_str().unwrap().contains("readinessProbe")),
        "a null probe is not listed"
    );
}

#[test]
fn pod_poddisruptionbudget_and_storageclass_have_rows_and_none_is_foreign() {
    let (a, cov) = prod("r3-kinds", &[]);
    assert!(
        !entries(&cov).into_iter().any(|e| e["rule"] == "foreign"),
        "nothing is foreign"
    );
    let pod = &a["parts"]["debug"];
    assert_eq!(pod["block"], y("workloads"));
    assert_eq!(pod["replicas"], y("1"));
    let e = entry(&cov, "Pod default/debug");
    assert_eq!(e["status"], "mapped_with_loss", "{e}");
    assert!(e["note"].as_str().unwrap().contains("controller"), "{e}");
    for id in ["PodDisruptionBudget default/relay", "StorageClass fast"] {
        let e = entry(&cov, id);
        assert_eq!(e["status"], "mapped", "{e}");
        assert!(e["note"].as_str().unwrap().starts_with("ignored: "), "{e}");
    }
}
