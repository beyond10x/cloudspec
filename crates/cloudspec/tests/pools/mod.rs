//! Autoscaled node pools and failure domains in an architecture
//! (`story:node-pools-in-architecture`), on `architectures/node-pools.yaml`: a `node_pool` part
//! (`cloud.infrastructure.NodePool`) is autoscaled over instance families with limits, or fixed
//! with a machine type and sizes, with an arch, one or more zones and taints. A scope names its
//! pool by `placement.pool`, a workload by `node.pool`; the check refuses a pool of another form
//! (`node_pool_form`), a pool name no `node_pool` part declares (`unknown_node_pool`), an arch
//! (`node_arch_unmet`) or a taint (`node_taint_unmet`) a workload cannot meet; a toleration meets
//! a taint. The failure domains of a workload come from its pool's zones and its spread, for
//! `single_point_of_failure`.

use std::collections::BTreeMap;

use serde_json::{json, Value};

use super::{
    beside, cloudspec, coverage, entry, files, fixtures, fx, generate, output, variant_many,
    yaml_file, G,
};

const POOLS: &str = "architectures/node-pools.yaml";

/// `cloudspec check --json` with the given flags on one file: the exit code and the file's report.
fn check_with(flags: &[&str], file: &str) -> (Option<i32>, Value) {
    let mut args = vec!["check", "--json"];
    args.extend_from_slice(flags);
    args.push(file);
    let run = cloudspec(&args);
    let out: Value = serde_json::from_slice(&run.stdout).unwrap_or_else(|e| {
        panic!(
            "{e}: {}{}",
            String::from_utf8_lossy(&run.stdout),
            String::from_utf8_lossy(&run.stderr)
        )
    });
    (run.status.code(), out[0].clone())
}

fn rules(r: &Value) -> Vec<&str> {
    r["violations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["rule"].as_str().unwrap())
        .collect()
}

/// The findings of a report's warnings, each as (journey, part, reason), sorted.
fn findings(r: &Value) -> Vec<(String, String, String)> {
    let mut out: Vec<(String, String, String)> = r["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| {
            (
                w["journey"].as_str().unwrap().to_owned(),
                w["part"].as_str().unwrap().to_owned(),
                w["reason"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    out.sort();
    out
}

fn f(j: &str, p: &str, r: &str) -> (String, String, String) {
    (j.into(), p.into(), r.into())
}

/// The example with text replacements.
fn pools_with(name: &str, pairs: &[(&str, &str)]) -> String {
    variant_many(POOLS, name, pairs)
}

/// A variant of the example refused for one rule alone: every violation of that rule, each
/// message starting with `path`.
fn refused_for(name: &str, pairs: &[(&str, &str)], rule: &str, path: &str) -> Value {
    let arch = pools_with(name, pairs);
    let (code, r) = check_with(&[], &arch);
    assert_eq!(code, Some(1), "{name}: {r:#}");
    let got = rules(&r);
    assert!(
        !got.is_empty() && got.iter().all(|x| *x == rule),
        "{name}: {r:#}"
    );
    let m = r["violations"][0]["message"].as_str().unwrap();
    assert!(m.starts_with(path), "{name}: {m}");
    r
}

#[test]
fn the_node_pool_block_cites_each_field_of_the_entity() {
    let format: Value = serde_json::from_slice(
        &std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("format/format.json"))
            .unwrap(),
    )
    .unwrap();
    let block = &format["blocks"]["node_pool"];
    assert_eq!(block["from"], "cloud.infrastructure.NodePool", "{block:#}");
    for field in [
        "instance_families",
        "arch",
        "limits",
        "zones",
        "taints",
        "autoscaled",
        "machine_type",
        "min_size",
        "max_size",
        "desired_size",
    ] {
        assert_eq!(
            block["fields"][field]["from"],
            format!("cloud.infrastructure.NodePool.{field}"),
            "{field}: {block:#}"
        );
    }
    assert_eq!(block["fields"]["arch"]["values"], json!(["amd64", "arm64"]));
    assert_eq!(block["part"], json!(["block"]), "a pool sits in no scope");
}

#[test]
fn the_example_is_valid_and_finds_the_ledger_on_one_zone() {
    let (code, r) = check_with(&[], &fx(POOLS));
    assert_eq!(code, Some(0), "{r:#}");
    assert_eq!(r["violations"], json!([]));
    assert_eq!(
        findings(&r),
        [f("checkout", "ledger", "one_failure_domain")]
    );
    let m = r["warnings"][0]["message"].as_str().unwrap();
    assert!(m.contains("pool fixed") && m.contains("zone-a"), "{m}");
    let res = &r["resilience"];
    assert_eq!(
        res["judged"],
        json!([
            "instances",
            "spread",
            "exclusive_volume",
            "node_pool",
            "zone"
        ])
    );
    assert_eq!(res["not_judged"], json!([]));
}

#[test]
fn a_pool_of_another_form_is_node_pool_form() {
    let cases: [(&str, &str, &str, &str); 9] = [
        (
            "pools-no-zones",
            "    zones: [zone-a, zone-b, zone-c]\n",
            "",
            "parts.general.zones:",
        ),
        (
            "pools-empty-zones",
            "    zones: [zone-a, zone-b, zone-c]\n",
            "    zones: []\n",
            "parts.general.zones:",
        ),
        (
            "pools-zone-twice",
            "    zones: [zone-a, zone-b, zone-c]\n",
            "    zones: [zone-a, zone-a]\n",
            "parts.general.zones:",
        ),
        (
            "pools-no-families",
            "    instance_families: [standard, compute]\n",
            "",
            "parts.general.instance_families:",
        ),
        (
            "pools-autoscaled-machine",
            "    instance_families: [standard, compute]\n",
            "    instance_families: [standard, compute]\n    machine_type: standard-4\n",
            "parts.general.machine_type:",
        ),
        (
            "pools-fixed-no-machine",
            "    machine_type: standard-8\n",
            "",
            "parts.fixed.machine_type:",
        ),
        (
            "pools-fixed-sizes",
            "    desired_size: 2\n",
            "    desired_size: 3\n",
            "parts.fixed.desired_size:",
        ),
        (
            "pools-limits-form",
            "limits: {cpu: 64, memory: 256}",
            "limits: {cpu: 0, disk: 5}",
            "parts.general.limits:",
        ),
        (
            "pools-taint-effect",
            "effect: no_schedule}\n  fixed:",
            "effect: evict}\n  fixed:",
            "parts.arm.taints[0]:",
        ),
    ];
    for (name, from, to, path) in cases {
        refused_for(name, &[(from, to)], "node_pool_form", path);
    }
    // A pool's arch outside cloud.shared.CpuArch is unknown_value, from the format table.
    let arch = pools_with(
        "pools-arch-value",
        &[(
            "    arch: amd64\n    limits",
            "    arch: riscv64\n    limits",
        )],
    );
    let (code, r) = check_with(&[], &arch);
    assert_eq!((code, rules(&r)), (Some(1), vec!["unknown_value"]), "{r:#}");
}

#[test]
fn a_pool_name_no_node_pool_part_declares_is_unknown_node_pool() {
    refused_for(
        "pools-unknown-workload",
        &[("node: {pool: general}", "node: {pool: gpu}")],
        "unknown_node_pool",
        "parts.gateway.node.pool:",
    );
    refused_for(
        "pools-unknown-scope",
        &[("placement: {pool: fixed}", "placement: {pool: batch}")],
        "unknown_node_pool",
        "parts.books.placement.pool:",
    );
}

#[test]
fn the_check_refuses_an_arch_a_workload_cannot_meet() {
    // On the pool it names.
    let r = refused_for(
        "pools-arch-named",
        &[(
            "node: {arch: arm64, pool: arm}",
            "node: {arch: amd64, pool: arm}",
        )],
        "node_arch_unmet",
        "parts.search.node.arch:",
    );
    let m = r["violations"][0]["message"].as_str().unwrap();
    assert!(
        m.contains("amd64") && m.contains("arm64") && m.contains("pool arm"),
        "{m}"
    );
    // On the pool of its scope's placement.
    refused_for(
        "pools-arch-scope",
        &[(
            "    in: books\n",
            "    in: books\n    node: {arch: arm64}\n",
        )],
        "node_arch_unmet",
        "parts.ledger.node.arch:",
    );
}

#[test]
fn the_check_refuses_a_taint_a_workload_does_not_tolerate() {
    let r = refused_for(
        "pools-taint-untolerated",
        &[(
            "    tolerations:\n    - {key: cloudspec/arch, value: arm64, effect: no_schedule}\n",
            "",
        )],
        "node_taint_unmet",
        "parts.search.tolerations:",
    );
    let m = r["violations"][0]["message"].as_str().unwrap();
    assert!(
        m.contains("cloudspec/arch=arm64:no_schedule") && m.contains("pool arm"),
        "{m}"
    );
    // Another value tolerates nothing.
    refused_for(
        "pools-taint-other-value",
        &[(
            "- {key: cloudspec/arch, value: arm64, effect: no_schedule}\n    image: registry.example/search",
            "- {key: cloudspec/arch, value: amd64, effect: no_schedule}\n    image: registry.example/search",
        )],
        "node_taint_unmet",
        "parts.search.tolerations:",
    );
}

#[test]
fn a_toleration_meets_a_taint_and_a_preferred_taint_needs_none() {
    for (name, pairs) in [
        (
            "pools-toleration-key",
            vec![(
                "- {key: cloudspec/arch, value: arm64, effect: no_schedule}\n    image: registry.example/search",
                "- {key: cloudspec/arch}\n    image: registry.example/search",
            )],
        ),
        (
            "pools-taint-preferred",
            vec![
                (
                    "effect: no_schedule}\n  fixed:",
                    "effect: prefer_no_schedule}\n  fixed:",
                ),
                (
                    "    tolerations:\n    - {key: cloudspec/arch, value: arm64, effect: no_schedule}\n",
                    "",
                ),
            ],
        ),
    ] {
        let arch = pools_with(name, &pairs);
        let (code, r) = check_with(&[], &arch);
        assert_eq!(code, Some(0), "{name}: {r:#}");
        assert_eq!(r["violations"], json!([]), "{name}");
    }
    // Tolerations of another form.
    let arch = pools_with(
        "pools-toleration-form",
        &[(
            "- {key: cloudspec/arch, value: arm64, effect: no_schedule}\n    image: registry.example/search",
            "- {value: arm64}\n    image: registry.example/search",
        )],
    );
    let (code, r) = check_with(&[], &arch);
    assert_eq!(code, Some(1));
    assert!(rules(&r).contains(&"unknown_value"), "{r:#}");
}

/// The findings of a variant of the example, which stays valid.
fn found(name: &str, pairs: &[(&str, &str)]) -> Vec<(String, String, String)> {
    let arch = pools_with(name, pairs);
    let (code, r) = check_with(&[], &arch);
    assert_eq!(code, Some(0), "{name}: {r:#}");
    findings(&r)
}

#[test]
fn failure_domains_come_from_the_pool_zones_and_the_spread() {
    // A pool of one zone: one failure domain even when spread over zones.
    let got = found(
        "pools-one-zone-spread-zone",
        &[(
            "    spread: {over: node, required: true}\n    image: registry.example/ledger",
            "    spread: {over: zone, required: true}\n    image: registry.example/ledger",
        )],
    );
    assert!(
        got.contains(&f("checkout", "ledger", "one_failure_domain")),
        "{got:?}"
    );
    // The gateway's pool of one zone: the same, by its node.pool.
    let got = found(
        "pools-gateway-one-zone",
        &[(
            "    zones: [zone-a, zone-b, zone-c]\n",
            "    zones: [zone-b]\n",
        )],
    );
    assert!(
        got.contains(&f("browse", "gateway", "one_failure_domain")),
        "{got:?}"
    );
    assert!(
        got.contains(&f("checkout", "gateway", "one_failure_domain")),
        "{got:?}"
    );
    // Several zones and a required spread over nodes: the nodes may share one zone.
    let got = found(
        "pools-gateway-node-spread",
        &[(
            "    replicas: 3\n    spread: {over: zone, required: true}\n",
            "    replicas: 3\n    spread: {over: node, required: true}\n",
        )],
    );
    assert!(
        got.contains(&f("browse", "gateway", "one_failure_domain")),
        "{got:?}"
    );
    // The fixed pool in two zones and the ledger spread over them: no finding on it.
    let got = found(
        "pools-fixed-two-zones",
        &[
            ("    zones: [zone-a]\n", "    zones: [zone-a, zone-b]\n"),
            (
                "    spread: {over: node, required: true}\n    image: registry.example/ledger",
                "    spread: {over: zone, required: true}\n    image: registry.example/ledger",
            ),
        ],
    );
    assert_eq!(got, Vec::<(String, String, String)>::new());
}

#[test]
fn a_document_without_pools_judges_no_pool_and_no_zone() {
    let (_, r) = check_with(&[], &fx("architectures/journeys.yaml"));
    assert_eq!(r["resilience"]["not_judged"], json!(["node_pool", "zone"]));
}

#[test]
fn generate_writes_the_tolerations_and_lists_each_pool_with_loss() {
    let out = generate(&fx(POOLS), "pools-generate");
    let set = yaml_file(&out.join("deployment-shop-search.yaml"));
    let pod = &set["spec"]["template"]["spec"];
    assert_eq!(
        pod["tolerations"],
        serde_norway::from_str::<serde_norway::Value>(
            "[{key: cloudspec/arch, operator: Equal, value: arm64, effect: NoSchedule}]"
        )
        .unwrap()
    );
    assert_eq!(
        pod["nodeSelector"],
        serde_norway::from_str::<serde_norway::Value>("{kubernetes.io/arch: arm64}").unwrap()
    );
    let cov = coverage(&beside(&out));
    let e = entry(&cov, G, "parts.search.tolerations");
    assert_eq!(e["status"], "mapped", "{e}");
    for pool in ["general", "arm", "fixed"] {
        let e = entry(&cov, G, &format!("parts.{pool}"));
        assert_eq!(e["status"], "mapped_with_loss", "{e}");
        assert!(
            e["note"]
                .as_str()
                .unwrap()
                .contains(&format!("cloudspec/pool: {pool}")),
            "{e}"
        );
    }
    // A key alone tolerates every value: operator Exists.
    let arch = pools_with(
        "pools-generate-exists",
        &[(
            "- {key: cloudspec/arch, value: arm64, effect: no_schedule}\n    image: registry.example/search",
            "- {key: cloudspec/arch}\n    image: registry.example/search",
        )],
    );
    let out = generate(&arch, "pools-generate-exists-out");
    let set = yaml_file(&out.join("deployment-shop-search.yaml"));
    assert_eq!(
        set["spec"]["template"]["spec"]["tolerations"],
        serde_norway::from_str::<serde_norway::Value>("[{key: cloudspec/arch, operator: Exists}]")
            .unwrap()
    );
}

#[test]
fn the_example_generates_the_golden_manifests() {
    let out = generate(&fx(POOLS), "pools-golden");
    let got: BTreeMap<String, Vec<u8>> = output(&out);
    assert_eq!(got, output(&fixtures().join("kubernetes/node-pools")));
    assert!(files(&out).contains_key("deployment-shop-gateway.yaml"));
}
