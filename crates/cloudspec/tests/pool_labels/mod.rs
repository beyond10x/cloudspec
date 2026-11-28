//! The node-label value of a node pool (`story:pool-label-value`): a `node_pool` part may carry
//! `label_value`, the value of the provider's node-group label that selects its nodes, its name
//! when left out. `generate kubernetes` writes it in the pool affinity where it wrote the pool's
//! name; `translate kubernetes --pools <architecture>` maps a value of a pool label
//! (`cloudspec/pool` or a `--node-group-label <key>`) to the node pool of that architecture
//! whose `label_value` it is, and a value no pool declares stays a loss naming the value.

use serde_json::{json, Value as Json};
use serde_norway::Value;

use super::{beside, cloudspec, coverage, entry, fixtures, fx, generate, scratch, variant_many, G};

const POOLS: &str = "architectures/scope-pools.yaml";
const PROD: &str = "kubernetes-in/prod";

/// scope-pools.yaml with the pool arm selected by the label value `arm64-workers`.
fn labelled(name: &str) -> String {
    variant_many(
        POOLS,
        name,
        &[(
            "    arch: arm64\n",
            "    arch: arm64\n    label_value: arm64-workers\n",
        )],
    )
}

/// `cloudspec check --json` on one file: the exit code and the file's report.
fn check(file: &str) -> (Option<i32>, Json) {
    let run = cloudspec(&["check", "--json", file]);
    let out: Json = serde_json::from_slice(&run.stdout).unwrap_or_else(|e| {
        panic!(
            "{e}: {}{}",
            String::from_utf8_lossy(&run.stdout),
            String::from_utf8_lossy(&run.stderr)
        )
    });
    (run.status.code(), out[0].clone())
}

fn rules(r: &Json) -> Vec<&str> {
    r["violations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["rule"].as_str().unwrap())
        .collect()
}

/// The values of the pool affinity of a generated workload's pod.
fn pool_values(out: &std::path::Path, w: &str) -> Value {
    let doc: Value = serde_norway::from_slice(
        &std::fs::read(out.join(format!("deployment-shop-{w}.yaml"))).unwrap(),
    )
    .unwrap();
    doc["spec"]["template"]["spec"]["affinity"]["nodeAffinity"]
        ["requiredDuringSchedulingIgnoredDuringExecution"]["nodeSelectorTerms"][0]
        ["matchExpressions"][0]["values"]
        .clone()
}

fn y(text: &str) -> Value {
    serde_norway::from_str(text).unwrap()
}

/// An architecture holding only the given node pools, written to the scratch directory of
/// `name`: what `--pools` reads.
fn pools_file(name: &str, pools: &str) -> String {
    let path = scratch(name).join("pools.yaml");
    std::fs::write(
        &path,
        format!("format: cloudspec-architecture/1\narchitecture: pools\nparts:\n{pools}"),
    )
    .unwrap();
    path.to_string_lossy().into_owned()
}

fn pool(name: &str, label: Option<&str>) -> String {
    let label = label
        .map(|l| format!("    label_value: {l}\n"))
        .unwrap_or_default();
    format!(
        "  {name}:\n    block: node_pool\n    machine_type: standard-4\n    desired_size: 2\n    arch: amd64\n    zones: [zone-a]\n{label}"
    )
}

/// `translate kubernetes` of `from` with `extra` arguments: the run, the architecture when
/// written, and the coverage when written.
fn translate(
    from: &std::path::Path,
    name: &str,
    extra: &[&str],
) -> (std::process::Output, Option<Value>, Option<Json>) {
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
    let run = cloudspec(&args);
    let arch = out
        .is_file()
        .then(|| serde_norway::from_slice(&std::fs::read(&out).unwrap()).unwrap());
    let cov_path = out.with_file_name("arch.coverage.json");
    let cov = cov_path.is_file().then(|| coverage(&cov_path));
    (run, arch, cov)
}

/// The translation coverage entry of an object.
fn t_entry<'a>(cov: &'a Json, object: &str) -> &'a Json {
    entry(cov, "translate kubernetes", object)
}

#[test]
fn a_node_pool_accepts_a_label_value_and_the_format_cites_it() {
    let format: Json = serde_json::from_slice(
        &std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("format/format.json"))
            .unwrap(),
    )
    .unwrap();
    assert_eq!(
        format["blocks"]["node_pool"]["fields"]["label_value"]["from"],
        "cloud.infrastructure.NodePool.label_value"
    );
    let (code, r) = check(&labelled("labels-valid"));
    assert_eq!(
        (code, r["violations"].clone()),
        (Some(0), json!([])),
        "{r:#}"
    );
}

#[test]
fn a_label_value_of_another_form_or_shared_by_two_pools_is_node_pool_form() {
    for (name, to, path) in [
        (
            "labels-blank",
            "    label_value: ''\n",
            "parts.arm.label_value:",
        ),
        (
            "labels-list",
            "    label_value: [a, b]\n",
            "parts.arm.label_value:",
        ),
        (
            "labels-taken",
            "    label_value: general\n",
            "parts.arm.label_value:",
        ),
    ] {
        let arch = variant_many(
            POOLS,
            name,
            &[("    arch: arm64\n", &format!("    arch: arm64\n{to}"))],
        );
        let (code, r) = check(&arch);
        assert_eq!(
            (code, rules(&r)),
            (Some(1), vec!["node_pool_form"]),
            "{name}: {r:#}"
        );
        let m = r["violations"][0]["message"].as_str().unwrap();
        assert!(m.starts_with(path), "{name}: {m}");
    }
}

#[test]
fn generate_writes_the_label_value_in_the_pool_affinity() {
    let out = generate(&labelled("labels-generate"), "labels-generate-out");
    assert_eq!(pool_values(&out, "gateway"), y("[general]"));
    assert_eq!(pool_values(&out, "search"), y("[arm64-workers]"));
    assert_eq!(pool_values(&out, "indexer"), y("[arm64-workers]"));
    let cov = coverage(&beside(&out));
    let e = entry(&cov, G, "parts.arm");
    assert!(
        e["note"]
            .as_str()
            .unwrap()
            .contains("cloudspec/pool: arm64-workers"),
        "{e}"
    );
    let e = entry(&cov, G, "parts.indexer.node.pool");
    assert_eq!(
        e["to"], "nodeAffinity cloudspec/pool In [arm64-workers]",
        "{e}"
    );
    // Without a label value the name is written, as before.
    let out = generate(&fx(POOLS), "labels-generate-plain");
    assert_eq!(pool_values(&out, "indexer"), y("[arm]"));
}

#[test]
fn translate_maps_a_label_value_to_the_pool_that_declares_it() {
    let pools = pools_file(
        "labels-prod-pools",
        &format!(
            "{}{}",
            pool("prod-blue", Some("blue")),
            pool("prod-green", Some("green"))
        ),
    );
    let (run, a, cov) = translate(
        &fixtures().join(PROD),
        "labels-prod",
        &[
            "--node-group-label",
            "pool.example/group",
            "--pools",
            &pools,
        ],
    );
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let (a, cov) = (a.unwrap(), cov.unwrap());
    assert_eq!(a["parts"]["relay"]["node"], y("{pool: prod-blue}"));
    assert_eq!(a["parts"]["cache"]["node"], y("{pool: prod-green}"));
    let e = t_entry(
        &cov,
        "Deployment default/relay: nodeSelector.pool.example/group",
    );
    assert_eq!(e["status"], "mapped", "{e}");
    assert_eq!(e["to"], "parts.relay.node.pool", "{e}");
    assert!(
        e["note"].as_str().unwrap().contains("label value blue"),
        "{e}"
    );
}

#[test]
fn a_label_value_no_pool_declares_stays_a_loss_naming_the_value() {
    let pools = pools_file("labels-prod-blue", &pool("prod-blue", Some("blue")));
    let (run, a, cov) = translate(
        &fixtures().join(PROD),
        "labels-prod-one",
        &[
            "--node-group-label",
            "pool.example/group",
            "--pools",
            &pools,
        ],
    );
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let (a, cov) = (a.unwrap(), cov.unwrap());
    assert_eq!(a["parts"]["relay"]["node"], y("{pool: prod-blue}"));
    assert!(a["parts"]["cache"].get("node").is_none(), "{a:?}");
    let losses: Vec<&Json> = cov["steps"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| s["entries"].as_array().unwrap())
        .filter(|e| {
            e["object"]
                .as_str()
                .unwrap()
                .starts_with("Deployment default/cache: ")
                && e["note"].as_str().unwrap().contains("green")
        })
        .collect();
    assert!(!losses.is_empty(), "{cov:#}");
    for e in losses {
        assert_eq!(e["status"], "mapped_with_loss", "{e}");
        assert!(e["note"].as_str().unwrap().contains("--pools"), "{e}");
    }
    // A pool without a label value is selected by its name.
    let pools = pools_file(
        "labels-prod-names",
        &format!("{}{}", pool("blue", None), pool("green", None)),
    );
    let (_, a, _) = translate(
        &fixtures().join(PROD),
        "labels-prod-names-out",
        &[
            "--node-group-label",
            "pool.example/group",
            "--pools",
            &pools,
        ],
    );
    assert_eq!(a.unwrap()["parts"]["cache"]["node"], y("{pool: green}"));
}

#[test]
fn generate_then_translate_with_the_pools_gives_back_the_pool_names() {
    let arch = labelled("labels-round");
    let out = generate(&arch, "labels-round-out");
    let (_, a, _) = translate(&out, "labels-round-back", &["--pools", &arch]);
    let a = a.unwrap();
    for (w, p) in [
        ("gateway", "general"),
        ("search", "arm"),
        ("indexer", "arm"),
    ] {
        assert_eq!(
            a["parts"][w]["node"]["pool"].as_str(),
            Some(p),
            "{w}: {a:?}"
        );
    }
    assert_eq!(
        a["parts"]["shop"]["placement"],
        y("{pools: [general, arm]}")
    );
    // Without --pools the label value itself is the pool.
    let (_, a, _) = translate(&out, "labels-round-plain", &[]);
    assert_eq!(
        a.unwrap()["parts"]["indexer"]["node"]["pool"].as_str(),
        Some("arm64-workers")
    );
}

#[test]
fn a_pools_file_that_is_no_valid_architecture_is_a_usage_error() {
    let pools = pools_file(
        "labels-bad-pools",
        "  blue:\n    block: node_pool\n    zones: []\n",
    );
    let (run, a, _) = translate(
        &fixtures().join(PROD),
        "labels-bad-out",
        &[
            "--node-group-label",
            "pool.example/group",
            "--pools",
            &pools,
        ],
    );
    assert_eq!(run.status.code(), Some(2));
    assert!(a.is_none());
    let err = String::from_utf8_lossy(&run.stderr);
    assert!(
        err.contains("--pools") && err.contains("node_pool_form"),
        "{err}"
    );
    let usage = String::from_utf8_lossy(&cloudspec(&[]).stderr).into_owned();
    assert!(usage.contains("[--pools <architecture>]"), "{usage}");
}
