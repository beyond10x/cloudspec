//! Node requirements per workload (`story:workload-node-requirements`): `node: {arch?: amd64 |
//! arm64, pool?: <name>}` on a service, an agent or a frontend narrows the placement of its scope.
//! The check refuses a pool the scope does not allow (`node_pool_outside_scope`: a scope placed on
//! a host, or on another pool) and a node requirement of another form (`unknown_value`);
//! `generate kubernetes` writes a node selector on the node's architecture and a required node
//! affinity on the pool. The architecture is `architectures/minimal.yaml` with one change.

use serde_json::Value;

use super::{beside, cloudspec, coverage, entry, generate_with, variant_many, yaml_file, G};

const MINIMAL: &str = "architectures/minimal.yaml";

/// minimal.yaml with the scope `shop` placed as given (none when empty) and the service `api`
/// with the given node requirement (none when empty), written to the scratch directory.
fn node_arch(name: &str, placement: &str, node: &str) -> String {
    let mut pairs: Vec<(&str, String)> = Vec::new();
    if !placement.is_empty() {
        pairs.push((
            "  shop:\n    block: scope\n",
            format!("  shop:\n    block: scope\n    placement: {placement}\n"),
        ));
    }
    if !node.is_empty() {
        pairs.push((
            "    replicas: 1\n",
            format!("    replicas: 1\n    node: {node}\n"),
        ));
    }
    let pairs: Vec<(&str, &str)> = pairs.iter().map(|(a, b)| (*a, b.as_str())).collect();
    variant_many(MINIMAL, name, &pairs)
}

/// `cloudspec check --json` on one file: the exit code, the rules of its violations and the
/// file's report.
fn check_rules(file: &str) -> (Option<i32>, Vec<String>, Value) {
    let run = cloudspec(&["check", "--json", file]);
    let out: Value = serde_json::from_slice(&run.stdout).unwrap_or_else(|e| {
        panic!(
            "{e}: {}{}",
            String::from_utf8_lossy(&run.stdout),
            String::from_utf8_lossy(&run.stderr)
        )
    });
    let r = out[0].clone();
    let rules = r["violations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["rule"].as_str().unwrap().to_owned())
        .collect();
    (run.status.code(), rules, r)
}

/// Generate the variant: the pod spec of `api` (a StatefulSet: its volume is `per` it) and the
/// coverage report.
fn pod_of(arch: &str, name: &str) -> (serde_norway::Value, Value) {
    let (run, out) = generate_with(arch, name, &[]);
    assert!(
        run.status.success(),
        "{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    let set = yaml_file(&out.join("statefulset-shop-api.yaml"));
    (
        set["spec"]["template"]["spec"].clone(),
        coverage(&beside(&out)),
    )
}

fn y(text: &str) -> serde_norway::Value {
    serde_norway::from_str(text).unwrap()
}

/// The required node affinity on the pool label for one pool.
fn pool_affinity(pool: &str) -> serde_norway::Value {
    y(&format!(
        "nodeAffinity: {{requiredDuringSchedulingIgnoredDuringExecution: {{nodeSelectorTerms: [{{matchExpressions: [{{key: cloudspec/pool, operator: In, values: [{pool}]}}]}}]}}}}"
    ))
}

#[test]
fn a_workload_accepts_a_node_architecture_and_a_pool() {
    for (name, placement, node) in [
        ("node-arch-arm", "", "{arch: arm64}"),
        ("node-arch-amd", "", "{arch: amd64}"),
        ("node-pool-free", "", "{pool: arm-workers}"),
        ("node-both", "", "{arch: arm64, pool: arm-workers}"),
        (
            "node-same-pool",
            "{pool: arm-workers}",
            "{arch: arm64, pool: arm-workers}",
        ),
        ("node-arch-on-host", "{host: build-1}", "{arch: amd64}"),
    ] {
        let arch = node_arch(name, placement, node);
        let (code, rules, r) = check_rules(&arch);
        assert_eq!(rules, Vec::<String>::new(), "{name}: {r:#}");
        assert_eq!(code, Some(0), "{name}");
    }
}

#[test]
fn a_node_requirement_of_another_form_is_unknown_value() {
    for (name, node) in [
        ("node-form-arch", "{arch: riscv64}"),
        ("node-form-key", "{arch: arm64, zone: a}"),
        ("node-form-empty", "{}"),
        ("node-form-pool", "{pool: 3}"),
        ("node-form-scalar", "arm64"),
    ] {
        let arch = node_arch(name, "", node);
        let (code, rules, r) = check_rules(&arch);
        assert_eq!(rules, ["unknown_value"], "{name}: {r:#}");
        assert_eq!(code, Some(1), "{name}");
        let m = r["violations"][0]["message"].as_str().unwrap();
        assert!(m.starts_with("parts.api.node:"), "{m}");
        assert!(m.contains("arch?: amd64 | arm64"), "{m}");
    }
}

#[test]
fn a_process_takes_no_node_requirement() {
    let arch = variant_many(
        "architectures/host-daemon.yaml",
        "node-process",
        &[(
            "    kind: process\n    shape: daemon\n",
            "    kind: process\n    shape: daemon\n    node: {arch: arm64}\n",
        )],
    );
    let (code, rules, r) = check_rules(&arch);
    assert_eq!(code, Some(1));
    assert_eq!(rules, ["unknown_field"], "{r:#}");
    assert!(
        r["violations"][0]["message"]
            .as_str()
            .unwrap()
            .starts_with("parts.pool-daemon.node:"),
        "{r:#}"
    );
}

#[test]
fn the_check_refuses_a_pool_its_scope_does_not_allow() {
    for (name, placement, node, why) in [
        (
            "node-other-pool",
            "{pool: build}",
            "{pool: arm-workers}",
            "placed on pool build",
        ),
        (
            "node-pool-on-host",
            "{host: build-1}",
            "{arch: arm64, pool: arm-workers}",
            "placed on host build-1",
        ),
    ] {
        let arch = node_arch(name, placement, node);
        let (code, rules, r) = check_rules(&arch);
        assert_eq!(rules, ["node_pool_outside_scope"], "{name}: {r:#}");
        assert_eq!(code, Some(1), "{name}");
        let v = &r["violations"][0];
        assert_eq!(v["subject"], "api", "{v}");
        let m = v["message"].as_str().unwrap();
        assert!(m.starts_with("parts.api.node.pool:"), "{m}");
        assert!(m.contains("arm-workers") && m.contains(why), "{m}");
    }
}

#[test]
fn generate_writes_a_node_selector_on_the_architecture() {
    let arch = node_arch("node-gen-arch", "", "{arch: arm64}");
    let (pod, cov) = pod_of(&arch, "node-gen-arch-out");
    assert_eq!(pod["nodeSelector"], y("{kubernetes.io/arch: arm64}"));
    assert!(pod.get("affinity").is_none(), "{pod:?}");
    let e = entry(&cov, G, "parts.api.node.arch");
    assert_eq!(e["status"], "mapped", "{e}");
    assert!(
        e["to"]
            .as_str()
            .unwrap()
            .contains("nodeSelector kubernetes.io/arch: arm64"),
        "{e}"
    );
}

#[test]
fn generate_writes_a_required_node_affinity_on_the_pool() {
    let arch = node_arch("node-gen-pool", "", "{pool: arm-workers}");
    let (pod, cov) = pod_of(&arch, "node-gen-pool-out");
    assert_eq!(pod["affinity"], pool_affinity("arm-workers"));
    assert!(pod.get("nodeSelector").is_none(), "{pod:?}");
    let e = entry(&cov, G, "parts.api.node.pool");
    assert_eq!(e["status"], "mapped", "{e}");
    assert!(
        e["to"]
            .as_str()
            .unwrap()
            .contains("nodeAffinity cloudspec/pool In [arm-workers]"),
        "{e}"
    );
}

#[test]
fn a_node_requirement_narrows_the_placement_of_its_scope() {
    // A host placement: the host's node selector and the architecture's, one selector.
    let arch = node_arch("node-gen-host", "{host: build-1}", "{arch: amd64}");
    let (pod, _) = pod_of(&arch, "node-gen-host-out");
    assert_eq!(
        pod["nodeSelector"],
        y("{kubernetes.io/hostname: build-1, kubernetes.io/arch: amd64}")
    );
    // The scope's pool: one affinity on it, the architecture beside it, and the spread after it.
    let arch = variant_many(
        MINIMAL,
        "node-gen-scope-pool",
        &[
            (
                "  shop:\n    block: scope\n",
                "  shop:\n    block: scope\n    placement: {pool: arm-workers}\n",
            ),
            (
                "    replicas: 1\n",
                "    replicas: 2\n    spread: {over: node, required: true}\n    node: {arch: arm64, pool: arm-workers}\n",
            ),
        ],
    );
    let (pod, _) = pod_of(&arch, "node-gen-scope-pool-out");
    assert_eq!(pod["nodeSelector"], y("{kubernetes.io/arch: arm64}"));
    let affinity = pod["affinity"].as_mapping().unwrap();
    let keys: Vec<&str> = affinity.keys().map(|k| k.as_str().unwrap()).collect();
    assert_eq!(keys, ["nodeAffinity", "podAntiAffinity"], "{pod:?}");
    assert_eq!(
        pod["affinity"]["nodeAffinity"],
        pool_affinity("arm-workers")["nodeAffinity"]
    );
}

#[test]
fn without_a_node_requirement_no_selector_and_no_coverage_entry_is_written() {
    let arch = node_arch("node-none", "", "");
    let (pod, cov) = pod_of(&arch, "node-none-out");
    assert!(pod.get("nodeSelector").is_none(), "{pod:?}");
    assert!(pod.get("affinity").is_none(), "{pod:?}");
    let text = cov.to_string();
    assert!(!text.contains("parts.api.node"), "{text}");
}
