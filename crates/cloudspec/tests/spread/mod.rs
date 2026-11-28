//! A workload's spread over nodes or zones (`story:workload-spread`): `spread: {over: node |
//! zone, required?: bool}` on a service, an agent or a frontend. `generate kubernetes` writes pod
//! anti-affinity on the node's host name for `node` (required or preferred) and a topology spread
//! constraint on the zone for `zone` (`DoNotSchedule` or `ScheduleAnyway`), beside a pool's node
//! affinity; the check refuses a required spread on a workload of one instance
//! (`spread_single_instance`) and a spread of another form (`unknown_value`). The architecture is
//! `architectures/minimal.yaml` with one change.

use serde_json::Value;

use super::{cloudspec, coverage, entry, generate_with, variant_many, yaml_file, G};

const MINIMAL: &str = "architectures/minimal.yaml";

/// minimal.yaml with the service `api` at `replicas` instances and the given spread (none when
/// empty), written to the scratch directory.
fn spread_arch(name: &str, replicas: &str, spread: &str) -> String {
    let mut with = format!("    replicas: {replicas}\n");
    if !spread.is_empty() {
        with.push_str(&format!("    spread: {spread}\n"));
    }
    variant_many(MINIMAL, name, &[("    replicas: 1\n", &with)])
}

/// `cloudspec check --json` on one file: the exit code and the rules of its violations.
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

/// Generate the variant; the pod spec of `api` (a StatefulSet: its volume is `per` it) and the
/// coverage entry of `parts.api.spread`.
fn pod_of(arch: &str, name: &str) -> (serde_norway::Value, Value) {
    let (run, out) = generate_with(arch, name, &[]);
    assert!(
        run.status.success(),
        "{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    let set = yaml_file(&out.join("statefulset-shop-api.yaml"));
    let cov = coverage(&out.join("coverage.json"));
    (
        set["spec"]["template"]["spec"].clone(),
        entry(&cov, G, "parts.api.spread").clone(),
    )
}

fn y(text: &str) -> serde_norway::Value {
    serde_norway::from_str(text).unwrap()
}

/// The label selector of the pods of `api`, as every generated selector names them.
const TERM: &str = "{labelSelector: {matchLabels: {app.kubernetes.io/name: api}}, topologyKey: kubernetes.io/hostname}";

#[test]
fn a_required_node_spread_is_required_pod_anti_affinity_on_the_host_name() {
    let arch = spread_arch("spread-node-required", "2", "{over: node, required: true}");
    let (pod, e) = pod_of(&arch, "spread-node-required-out");
    assert_eq!(
        pod["affinity"],
        y(&format!(
            "podAntiAffinity: {{requiredDuringSchedulingIgnoredDuringExecution: [{TERM}]}}"
        ))
    );
    assert!(pod.get("topologySpreadConstraints").is_none(), "{pod:?}");
    assert_eq!(e["status"], "mapped", "{e}");
    assert!(
        e["to"]
            .as_str()
            .unwrap()
            .contains("podAntiAffinity.requiredDuringSchedulingIgnoredDuringExecution"),
        "{e}"
    );
}

#[test]
fn a_preferred_node_spread_is_preferred_pod_anti_affinity() {
    for (name, spread) in [
        ("spread-node-preferred", "{over: node, required: false}"),
        ("spread-node-default", "{over: node}"),
    ] {
        let arch = spread_arch(name, "2", spread);
        let (pod, e) = pod_of(&arch, &format!("{name}-out"));
        assert_eq!(
            pod["affinity"],
            y(&format!(
                "podAntiAffinity: {{preferredDuringSchedulingIgnoredDuringExecution: [{{weight: 100, podAffinityTerm: {TERM}}}]}}"
            )),
            "{spread}"
        );
        assert_eq!(e["status"], "mapped", "{e}");
        assert!(
            e["to"]
                .as_str()
                .unwrap()
                .contains("preferredDuringSchedulingIgnoredDuringExecution"),
            "{e}"
        );
    }
}

#[test]
fn a_zone_spread_is_a_topology_spread_constraint_required_or_preferred() {
    for (name, required, when) in [
        ("spread-zone-required", "true", "DoNotSchedule"),
        ("spread-zone-preferred", "false", "ScheduleAnyway"),
    ] {
        let arch = spread_arch(name, "3", &format!("{{over: zone, required: {required}}}"));
        let (pod, e) = pod_of(&arch, &format!("{name}-out"));
        assert_eq!(
            pod["topologySpreadConstraints"],
            y(&format!(
                "[{{maxSkew: 1, topologyKey: topology.kubernetes.io/zone, whenUnsatisfiable: {when}, labelSelector: {{matchLabels: {{app.kubernetes.io/name: api}}}}}}]"
            ))
        );
        assert!(pod.get("affinity").is_none(), "{pod:?}");
        assert_eq!(e["status"], "mapped", "{e}");
        assert!(
            e["to"].as_str().unwrap().contains(when),
            "{e}: names {when}"
        );
    }
}

#[test]
fn a_spread_in_a_pool_scope_keeps_the_node_affinity_beside_the_anti_affinity() {
    let arch = variant_many(
        MINIMAL,
        "spread-pool",
        &[
            (
                "  shop:\n    block: scope\n",
                "  shop:\n    block: scope\n    placement: {pool: build}\n",
            ),
            (
                "    replicas: 1\n",
                "    replicas: 2\n    spread: {over: node, required: true}\n",
            ),
        ],
    );
    let (pod, _) = pod_of(&arch, "spread-pool-out");
    let affinity = pod["affinity"].as_mapping().unwrap();
    let keys: Vec<&str> = affinity.keys().map(|k| k.as_str().unwrap()).collect();
    assert_eq!(keys, ["nodeAffinity", "podAntiAffinity"], "{pod:?}");
    assert_eq!(
        pod["affinity"]["podAntiAffinity"],
        y(&format!(
            "{{requiredDuringSchedulingIgnoredDuringExecution: [{TERM}]}}"
        ))
    );
}

#[test]
fn without_spread_no_affinity_and_no_coverage_entry_is_written() {
    let arch = spread_arch("spread-none", "2", "");
    let (run, out) = generate_with(&arch, "spread-none-out", &[]);
    assert!(run.status.success());
    let set = yaml_file(&out.join("statefulset-shop-api.yaml"));
    let pod = &set["spec"]["template"]["spec"];
    assert!(pod.get("affinity").is_none(), "{pod:?}");
    assert!(pod.get("topologySpreadConstraints").is_none(), "{pod:?}");
    let cov = coverage(&out.join("coverage.json"));
    let text = cov.to_string();
    assert!(!text.contains("parts.api.spread"), "{text}");
}

#[test]
fn the_check_refuses_a_required_spread_on_a_workload_of_one_instance() {
    for (name, replicas, spread, want) in [
        (
            "spread-one-required",
            "1",
            "{over: node, required: true}",
            vec!["spread_single_instance"],
        ),
        (
            "spread-one-zone",
            "1",
            "{over: zone, required: true}",
            vec!["spread_single_instance"],
        ),
        (
            "spread-one-preferred",
            "1",
            "{over: node, required: false}",
            vec![],
        ),
        (
            "spread-two-required",
            "2",
            "{over: node, required: true}",
            vec![],
        ),
        (
            "spread-vary-required",
            "{value: 1, vary: [1, 2]}",
            "{over: node, required: true}",
            vec!["spread_single_instance"],
        ),
    ] {
        let arch = spread_arch(name, replicas, spread);
        let (code, rules, r) = check_rules(&arch);
        assert_eq!(rules, want, "{name}: {r:#}");
        assert_eq!(code, Some(if want.is_empty() { 0 } else { 1 }), "{name}");
        for v in r["violations"].as_array().unwrap() {
            assert_eq!(v["subject"], "api");
            assert!(
                v["message"]
                    .as_str()
                    .unwrap()
                    .starts_with("parts.api.spread:"),
                "{v}"
            );
        }
    }
    // No `replicas` at all is one instance.
    let arch = variant_many(
        MINIMAL,
        "spread-no-replicas",
        &[(
            "    replicas: 1\n",
            "    spread: {over: node, required: true}\n",
        )],
    );
    let (code, rules, _) = check_rules(&arch);
    assert_eq!(
        (code, rules),
        (Some(1), vec!["spread_single_instance".to_owned()])
    );
}

#[test]
fn a_spread_of_another_form_is_unknown_value() {
    for (name, spread) in [
        ("spread-form-over", "{over: rack, required: true}"),
        ("spread-form-required", "{over: node, required: \"yes\"}"),
        ("spread-form-key", "{over: node, required: true, weight: 5}"),
        ("spread-form-missing", "{required: true}"),
        ("spread-form-scalar", "node"),
    ] {
        let arch = spread_arch(name, "2", spread);
        let (code, rules, r) = check_rules(&arch);
        assert_eq!(rules, ["unknown_value"], "{name}: {r:#}");
        assert_eq!(code, Some(1));
        let m = r["violations"][0]["message"].as_str().unwrap();
        assert!(m.starts_with("parts.api.spread:"), "{m}");
        assert!(m.contains("over: node | zone"), "{m}");
    }
}

#[test]
fn a_process_takes_no_spread() {
    let arch = variant_many(
        "architectures/host-daemon.yaml",
        "spread-process",
        &[(
            "    kind: process\n    shape: daemon\n",
            "    kind: process\n    shape: daemon\n    spread: {over: node, required: false}\n",
        )],
    );
    let (code, rules, r) = check_rules(&arch);
    assert_eq!(code, Some(1));
    assert_eq!(rules, ["unknown_field"], "{r:#}");
    assert!(
        r["violations"][0]["message"]
            .as_str()
            .unwrap()
            .starts_with("parts.pool-daemon.spread:"),
        "{r:#}"
    );
}
