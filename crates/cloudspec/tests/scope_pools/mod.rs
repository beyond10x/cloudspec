//! A scope that allows several node pools (`story:scope-node-pools`), on
//! `architectures/scope-pools.yaml`: `placement: {pools: [<pool>, ...]}` beside the single
//! `placement.pool`, the first entry the default. A workload's `node.pool` is one of them
//! (`node_pool_outside_scope` otherwise); a workload without one runs on the default, or with a
//! `node.arch` on the first allowed pool of that arch (`node_arch_unmet` only when none is).
//! Failure domains and `generate kubernetes` follow the chosen pool; `translate kubernetes`
//! reads the pools of one namespace's workloads back to the scope's `pools`. `pool` and `pools`
//! on one scope are `placement_form`. `generate systemd` notes the default pool; `generate weft`
//! refuses a scope with `pools` (`weft_scope_pools_unsupported`).

use std::collections::BTreeMap;

use serde_json::{json, Value};

use super::{
    beside, cloudspec, coverage, entry, fixtures, fx, generate, ok, output, scratch, variant_many,
    yaml_file, G,
};

const POOLS: &str = "architectures/scope-pools.yaml";
const MINIMAL: &str = "architectures/minimal.yaml";

/// `cloudspec check --json` on one file: the exit code and the file's report.
fn check(file: &str) -> (Option<i32>, Value) {
    let run = cloudspec(&["check", "--json", file]);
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
                w["journey"].as_str().unwrap_or("").to_owned(),
                w["part"].as_str().unwrap_or("").to_owned(),
                w["reason"].as_str().unwrap_or("").to_owned(),
            )
        })
        .collect();
    out.sort();
    out
}

/// minimal.yaml with the scope `shop` placed as given and the service `api` with the given node
/// requirement (none when empty).
fn minimal(name: &str, placement: &str, node: &str) -> String {
    let place = format!("  shop:\n    kind: scope\n    placement: {placement}\n");
    let need = format!("    replicas: 1\n    node: {node}\n");
    let mut pairs = vec![("  shop:\n    kind: scope\n", place.as_str())];
    if !node.is_empty() {
        pairs.push(("    replicas: 1\n", need.as_str()));
    }
    variant_many(MINIMAL, name, &pairs)
}

fn y(text: &str) -> serde_norway::Value {
    serde_norway::from_str(text).unwrap()
}

/// The required node affinity on one pool, as `generate kubernetes` writes it.
fn pool_affinity(pool: &str) -> serde_norway::Value {
    y(&format!(
        "{{nodeAffinity: {{requiredDuringSchedulingIgnoredDuringExecution: {{nodeSelectorTerms: [{{matchExpressions: [{{key: cloudspec/pool, operator: In, values: [{pool}]}}]}}]}}}}}}"
    ))
}

#[test]
fn a_scope_accepts_several_pools_beside_the_single_pool() {
    let (code, r) = check(&fx(POOLS));
    assert_eq!(
        (code, r["violations"].clone()),
        (Some(0), json!([])),
        "{r:#}"
    );
    for (name, placement) in [
        ("scope-pools-two", "{pools: [general, arm]}"),
        ("scope-pools-one", "{pools: [general]}"),
        (
            "scope-pools-lease",
            "{pools: [general, arm], lease: {max_hours: 8}}",
        ),
        ("scope-pools-single", "{pool: general}"),
    ] {
        let (code, r) = check(&minimal(name, placement, ""));
        assert_eq!(code, Some(0), "{name}: {r:#}");
    }
}

#[test]
fn pool_and_pools_on_one_scope_and_pools_of_another_form_are_placement_form() {
    for (name, placement, says) in [
        (
            "scope-pools-both",
            "{pool: general, pools: [general, arm]}",
            "pool and pools",
        ),
        (
            "scope-pools-host",
            "{host: build-1, pools: [general]}",
            "host",
        ),
        ("scope-pools-empty", "{pools: []}", "pools"),
        ("scope-pools-twice", "{pools: [general, general]}", "pools"),
        ("scope-pools-scalar", "{pools: general}", "pools"),
        ("scope-pools-blank", "{pools: [general, '']}", "pools"),
    ] {
        let (code, r) = check(&minimal(name, placement, ""));
        assert_eq!(
            (code, rules(&r)),
            (Some(1), vec!["placement_form"]),
            "{name}: {r:#}"
        );
        let m = r["violations"][0]["message"].as_str().unwrap();
        assert!(
            m.starts_with("parts.shop.placement:") && m.contains(says),
            "{name}: {m}"
        );
    }
}

#[test]
fn a_workload_pool_is_one_of_the_scope_pools() {
    let (code, r) = check(&minimal(
        "scope-pools-node-in",
        "{pools: [general, arm]}",
        "{pool: arm}",
    ));
    assert_eq!(code, Some(0), "{r:#}");
    let (code, r) = check(&minimal(
        "scope-pools-node-out",
        "{pools: [general, arm]}",
        "{pool: gpu}",
    ));
    assert_eq!(
        (code, rules(&r)),
        (Some(1), vec!["node_pool_outside_scope"]),
        "{r:#}"
    );
    let m = r["violations"][0]["message"].as_str().unwrap();
    assert!(
        m.starts_with("parts.api.node.pool:") && m.contains("gpu") && m.contains("general, arm"),
        "{m}"
    );
    // In a document that declares its pools, each entry of pools names a node_pool part.
    let arch = variant_many(
        POOLS,
        "scope-pools-unknown",
        &[(
            "placement: {pools: [general, arm]}",
            "placement: {pools: [general, arm, gpu]}",
        )],
    );
    let (code, r) = check(&arch);
    assert_eq!(
        (code, rules(&r)),
        (Some(1), vec!["unknown_node_pool"]),
        "{r:#}"
    );
    let m = r["violations"][0]["message"].as_str().unwrap();
    assert!(m.starts_with("parts.shop.placement.pools[2]:"), "{m}");
}

#[test]
fn a_workload_without_a_pool_runs_on_the_default_and_with_an_arch_on_the_first_pool_of_it() {
    let out = generate(&fx(POOLS), "scope-pools-generate");
    let pod = |w: &str| {
        yaml_file(&out.join(format!("deployment-shop-{w}.yaml")))["spec"]["template"]["spec"]
            .clone()
    };
    let gateway = pod("gateway");
    assert_eq!(
        gateway["affinity"]["nodeAffinity"],
        pool_affinity("general")["nodeAffinity"]
    );
    assert!(gateway.get("nodeSelector").is_none(), "{gateway:?}");
    let search = pod("search");
    assert_eq!(
        search["affinity"]["nodeAffinity"],
        pool_affinity("arm")["nodeAffinity"]
    );
    assert_eq!(search["nodeSelector"], y("{kubernetes.io/arch: arm64}"));
    let indexer = pod("indexer");
    assert_eq!(indexer["affinity"], pool_affinity("arm"));
    let cov = coverage(&beside(&out));
    let e = entry(&cov, G, "parts.shop.placement");
    assert_eq!(e["status"], "mapped", "{e}");
    let note = e["note"].as_str().unwrap();
    assert!(note.contains("general") && note.contains("default"), "{e}");
    let e = entry(&cov, G, "parts.search.node.arch");
    assert!(e["note"].as_str().unwrap().contains("pool arm"), "{e}");
    // The pools in the other order: the default is arm, and the gateway runs there.
    let arch = variant_many(
        POOLS,
        "scope-pools-arm-first",
        &[(
            "placement: {pools: [general, arm]}",
            "placement: {pools: [arm, general]}",
        )],
    );
    let out = generate(&arch, "scope-pools-arm-first-out");
    let gateway = yaml_file(&out.join("deployment-shop-gateway.yaml"));
    assert_eq!(
        gateway["spec"]["template"]["spec"]["affinity"]["nodeAffinity"],
        pool_affinity("arm")["nodeAffinity"]
    );
}

#[test]
fn node_arch_unmet_only_when_no_allowed_pool_has_the_arch() {
    // arm of amd64 nodes: no allowed pool makes arm64 nodes.
    let arch = variant_many(
        POOLS,
        "scope-pools-no-arm",
        &[("    arch: arm64\n", "    arch: amd64\n")],
    );
    let (code, r) = check(&arch);
    assert_eq!(
        (code, rules(&r)),
        (Some(1), vec!["node_arch_unmet"]),
        "{r:#}"
    );
    let m = r["violations"][0]["message"].as_str().unwrap();
    assert!(
        m.starts_with("parts.search.node.arch:")
            && m.contains("arm64")
            && m.contains("general, arm"),
        "{m}"
    );
}

#[test]
fn failure_domains_follow_the_chosen_pool() {
    let (_, r) = check(&fx(POOLS));
    assert_eq!(
        findings(&r),
        [(
            "browse".to_owned(),
            "search".to_owned(),
            "one_failure_domain".to_owned()
        )]
    );
    let m = r["warnings"][0]["message"].as_str().unwrap();
    assert!(m.contains("pool arm") && m.contains("zone-a"), "{m}");
    // arm in two zones: search spread over them, no finding.
    let arch = variant_many(
        POOLS,
        "scope-pools-arm-two-zones",
        &[("    zones: [zone-a]\n", "    zones: [zone-a, zone-b]\n")],
    );
    let (code, r) = check(&arch);
    assert_eq!(code, Some(0), "{r:#}");
    assert_eq!(findings(&r), Vec::<(String, String, String)>::new());
    // The default of one zone: the gateway on it is found.
    let arch = variant_many(
        POOLS,
        "scope-pools-default-one-zone",
        &[(
            "    zones: [zone-a, zone-b, zone-c]\n",
            "    zones: [zone-b]\n",
        )],
    );
    let (_, r) = check(&arch);
    let got = findings(&r);
    assert!(
        got.contains(&(
            "browse".into(),
            "gateway".into(),
            "one_failure_domain".into()
        )),
        "{got:?}"
    );
}

#[test]
fn the_example_generates_the_golden_manifests() {
    let out = generate(&fx(POOLS), "scope-pools-golden");
    let got: BTreeMap<String, Vec<u8>> = output(&out);
    assert_eq!(got, output(&fixtures().join("kubernetes/scope-pools")));
}

/// `translate kubernetes` of a directory of manifests: the file it writes and the architecture.
fn translated(from: &std::path::Path, name: &str) -> (String, serde_norway::Value) {
    let out = scratch(name).join("arch.yaml");
    ok(&[
        "translate",
        "kubernetes",
        "--from",
        from.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ]);
    let arch = yaml_file(&out);
    (out.to_string_lossy().into_owned(), arch)
}

#[test]
fn translate_reads_the_pools_of_one_namespace_back_to_the_scope() {
    let out = generate(&fx(POOLS), "scope-pools-round");
    let (file, back) = translated(&out, "scope-pools-round-back");
    assert_eq!(
        back["parts"]["shop"]["placement"],
        y("{pools: [general, arm]}"),
        "{back:?}"
    );
    for (w, pool) in [
        ("gateway", "general"),
        ("search", "arm"),
        ("indexer", "arm"),
    ] {
        assert_eq!(back["parts"][w]["node"]["pool"].as_str(), Some(pool), "{w}");
    }
    let (code, r) = check(&file);
    assert_eq!(code, Some(0), "{r:#}");
    let cov = coverage(&std::path::Path::new(&file).with_file_name("arch.coverage.json"));
    // The pools are said on the namespace's one entry (`story:coverage-rename-one-entry`).
    let found: Vec<&Value> = cov["steps"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| s["entries"].as_array().unwrap())
        .filter(|e| {
            e["note"]
                .as_str()
                .is_some_and(|n| n.contains("the scope allows those pools"))
        })
        .collect();
    assert_eq!(found.len(), 1, "{cov:#}");
    assert_eq!(found[0]["object"], "Namespace shop", "{}", found[0]);
    assert_eq!(found[0]["to"], "parts.shop", "{}", found[0]);
    assert_eq!(found[0]["status"], "mapped", "{}", found[0]);
    let note = found[0]["note"].as_str().unwrap();
    assert!(note.contains("pools, general, arm,"), "{note}");
    // A namespace one of whose workloads names no pool gets no placement: a placement would put
    // that workload on a pool its manifest does not name.
    let media = yaml_file(&fixtures().join("cloudspec/kubernetes-media/media.yaml"));
    assert_eq!(
        media["parts"]["worker"]["node"]["pool"].as_str(),
        Some("batch")
    );
    assert!(
        media["parts"]["media"].get("placement").is_none(),
        "{media:?}"
    );
}

#[test]
fn generate_systemd_notes_the_default_pool_of_a_scope_with_pools() {
    let arch = variant_many(
        "architectures/host-pool.yaml",
        "scope-pools-systemd",
        &[(
            "placement: {pool: build, lease: {max_hours: 12}}",
            "placement: {pools: [build, build-arm], lease: {max_hours: 12}}",
        )],
    );
    let binding = fx("architectures/host-pool.binding.yaml");
    let out = scratch("scope-pools-systemd-out").join("out");
    ok(&[
        "generate",
        "systemd",
        "--from",
        &arch,
        "--binding",
        &binding,
        "--scope",
        "build-node",
        "--out",
        out.to_str().unwrap(),
    ]);
    let golden = fixtures().join("systemd/host-pool/build-node");
    let units = |d: &std::path::Path| {
        let mut v: Vec<(String, String)> = Vec::new();
        let mut stack = vec![d.to_path_buf()];
        while let Some(p) = stack.pop() {
            for e in std::fs::read_dir(&p).unwrap() {
                let e = e.unwrap().path();
                if e.is_dir() {
                    stack.push(e);
                } else {
                    // The source line names the digest of the architecture, which differs.
                    let text: String = std::fs::read_to_string(&e)
                        .unwrap()
                        .lines()
                        .filter(|l| !l.starts_with("X-Cloudspec-Source="))
                        .map(|l| format!("{l}\n"))
                        .collect();
                    v.push((
                        e.strip_prefix(d).unwrap().to_string_lossy().into_owned(),
                        text,
                    ));
                }
            }
        }
        v.sort();
        v
    };
    assert_eq!(units(&out), units(&golden), "the units do not change");
    let cov = coverage(&beside(&out));
    let e = entry(&cov, "generate systemd", "parts.build-node.placement");
    assert_eq!(e["status"], "mapped_with_loss", "{e}");
    let note = e["note"].as_str().unwrap();
    assert!(
        note.contains("pool build") && note.contains("default") && note.contains("build-arm"),
        "{e}"
    );
}

#[test]
fn generate_weft_refuses_a_scope_with_pools_by_name() {
    let arch = variant_many(
        "weft/every.yaml",
        "scope-pools-weft",
        &[(
            "placement: {pool: build, lease: {max_hours: 8}}",
            "placement: {pools: [build, build-arm]}",
        )],
    );
    let out = scratch("scope-pools-weft-out").join("submission.json");
    let run = cloudspec(&[
        "generate",
        "weft",
        "--from",
        &arch,
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(1));
    let doc: Value = serde_json::from_slice(&std::fs::read(&out).unwrap()).unwrap();
    let e = entry(&doc["coverage"], "generate weft", "parts.leased.placement");
    assert_eq!(
        (e["status"].as_str(), e["rule"].as_str()),
        (Some("refused"), Some("weft_scope_pools_unsupported")),
        "{e}"
    );
}
