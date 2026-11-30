//! Workloads that must not share a node (`story:workload-node-separation`): `node: {apart:
//! [<class>]}` on a service, an agent or a frontend. Two workloads that name a common class never
//! run on one node, and neither do two instances of one of them. The check refuses a class of
//! another form (`unknown_value`) and warns when the host or pool a class runs on holds fewer
//! nodes than the class has instances (`node_apart_unmet`); `generate kubernetes` writes a label
//! per class on the pod template and a required pod anti-affinity on the host name against it,
//! `translate kubernetes` reads such an anti-affinity back, and `generate systemd` and `generate
//! weft` record the class as a loss on one host.

use std::path::Path;

use serde_json::Value;

use super::{
    beside, cloudspec, coverage, entry, fx, generate_with, scratch, variant_many, yaml_file, G,
};

const MINIMAL: &str = "architectures/minimal.yaml";
const SCRATCH: &str = "architectures/workload-scratch.yaml";
const SCRATCH_BINDING: &str = "architectures/workload-scratch.binding.yaml";

/// The pod label of a class and the host-name label the anti-affinity is on.
const LABEL: &str = "cloudspec/apart-cpu-heavy";
const HOST: &str = "kubernetes.io/hostname";

fn y(text: &str) -> serde_norway::Value {
    serde_norway::from_str(text).unwrap()
}

/// `cloudspec check --json` with the given flags on one file: the exit code, the rules of its
/// violations, the rules of its warnings and the file's report.
fn check(flags: &[&str], file: &str) -> (Option<i32>, Vec<String>, Vec<String>, Value) {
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
    let r = out[0].clone();
    let rules = |k: &str| -> Vec<String> {
        r[k].as_array()
            .map(|a| {
                a.iter()
                    .map(|v| v["rule"].as_str().unwrap().to_owned())
                    .collect()
            })
            .unwrap_or_default()
    };
    (run.status.code(), rules("violations"), rules("warnings"), r)
}

/// workload-scratch.yaml (a service, an agent and a frontend in one scope) with the node
/// requirement of each, none when empty.
fn three(name: &str, api: &str, assistant: &str, web: &str) -> String {
    let mut pairs: Vec<(&str, String)> = Vec::new();
    for (anchor, node) in [
        ("    replicas: 1\n    image: registry.example/api", api),
        ("    replicas: 1\n    package:\n      agent:", assistant),
        ("    replicas: 1\n    package:\n      kind: web_bundle", web),
    ] {
        if !node.is_empty() {
            let (head, tail) = anchor.split_once('\n').unwrap();
            pairs.push((anchor, format!("{head}\n    node: {node}\n{tail}")));
        }
    }
    let pairs: Vec<(&str, &str)> = pairs.iter().map(|(a, b)| (*a, b.as_str())).collect();
    variant_many(SCRATCH, name, &pairs)
}

/// minimal.yaml with the scope `shop` placed as given (none when empty), the service `api` at
/// `replicas` with the node requirement `api`, and a second service `worker` with `worker` (no
/// such service when empty), each of one instance unless `replicas` says otherwise; `more` is
/// put before the customer (a node pool).
fn two(name: &str, placement: &str, replicas: u32, api: &str, worker: &str, more: &str) -> String {
    let mut pairs: Vec<(&str, String)> = Vec::new();
    if !placement.is_empty() {
        pairs.push((
            "  shop:\n    kind: scope\n",
            format!("  shop:\n    kind: scope\n    placement: {placement}\n"),
        ));
    }
    let mut with = format!("    replicas: {replicas}\n");
    if !api.is_empty() {
        with.push_str(&format!("    node: {api}\n"));
    }
    pairs.push(("    replicas: 1\n", with));
    let mut before = String::from(more);
    if !worker.is_empty() {
        before.push_str(&format!(
            "  worker:\n    kind: service\n    in: shop\n    replicas: 1\n    node: {worker}\n    image: registry.example/worker@sha256:2222222222222222222222222222222222222222222222222222222222222222\n    claims:\n      cpu_millis: 100\n      memory_mib: 64\n    isolation: container\n"
        ));
    }
    before.push_str("  customer:\n");
    pairs.push(("  customer:\n", before));
    let pairs: Vec<(&str, &str)> = pairs.iter().map(|(a, b)| (*a, b.as_str())).collect();
    variant_many(MINIMAL, name, &pairs)
}

/// A fixed node pool part of `size` nodes.
fn fixed_pool(name: &str, size: u32) -> String {
    format!("  {name}:\n    kind: node_pool\n    arch: amd64\n    zones: [zone-a]\n    machine_type: standard-4\n    desired_size: {size}\n")
}

#[test]
fn a_service_an_agent_and_a_frontend_accept_node_apart() {
    for (name, api, assistant, web) in [
        (
            "apart-three",
            "{apart: [cpu-heavy]}",
            "{apart: [cpu-heavy]}",
            "{apart: [cpu-heavy]}",
        ),
        (
            "apart-beside",
            "{arch: amd64, apart: [cpu-heavy, io-heavy]}",
            "{apart: [io-heavy]}",
            "",
        ),
        (
            "apart-long",
            &format!("{{apart: [{}]}}", "a".repeat(57)),
            "",
            "",
        ),
    ] {
        let arch = three(name, api, assistant, web);
        let (code, rules, warnings, r) = check(&[], &arch);
        assert_eq!(rules, Vec::<String>::new(), "{name}: {r:#}");
        assert_eq!(warnings, Vec::<String>::new(), "{name}: {r:#}");
        assert_eq!(code, Some(0), "{name}");
    }
}

#[test]
fn a_class_of_another_form_is_unknown_value() {
    let long = format!("{{apart: [{}]}}", "a".repeat(58));
    for (name, node) in [
        ("apart-form-case", "{apart: [Cpu_Heavy]}"),
        ("apart-form-empty", "{apart: []}"),
        ("apart-form-scalar", "{apart: cpu-heavy}"),
        ("apart-form-twice", "{apart: [cpu-heavy, cpu-heavy]}"),
        ("apart-form-number", "{apart: [3]}"),
        ("apart-form-dash", "{apart: [-heavy]}"),
        ("apart-form-dot", "{apart: [cpu.heavy]}"),
        ("apart-form-long", long.as_str()),
    ] {
        let arch = two(name, "", 1, node, "", "");
        let (code, rules, _, r) = check(&[], &arch);
        assert_eq!(rules, ["unknown_value"], "{name}: {r:#}");
        assert_eq!(code, Some(1), "{name}");
        let v = &r["violations"][0];
        assert_eq!(v["subject"], "api", "{v}");
        let m = v["message"].as_str().unwrap();
        assert!(m.starts_with("parts.api.node.apart:"), "{name}: {m}");
        assert!(m.contains("1 to 57"), "{name}: {m}");
    }
    // The rest of the requirement is still held to its form.
    let arch = two(
        "apart-form-arch",
        "",
        1,
        "{arch: riscv64, apart: [cpu-heavy]}",
        "",
        "",
    );
    let (_, rules, _, r) = check(&[], &arch);
    assert_eq!(rules, ["unknown_value"], "{r:#}");
    let m = r["violations"][0]["message"].as_str().unwrap();
    assert!(m.starts_with("parts.api.node:"), "{m}");
    assert!(m.contains("apart?: [<class>, ...]"), "{m}");
}

#[test]
fn fewer_nodes_than_instances_of_a_class_is_a_warning() {
    let pool = |size| fixed_pool("general", size);
    let autoscaled = |max: &str| {
        format!("  general:\n    kind: node_pool\n    autoscaled: true\n    instance_families: [standard]\n    arch: amd64\n    zones: [zone-a]\n{max}")
    };
    let cases: Vec<(&str, String, Option<&str>)> = vec![
        // One host is one node: two workloads of one class on it.
        (
            "apart-host",
            two(
                "apart-host",
                "{host: build-1}",
                1,
                "{apart: [cpu-heavy]}",
                "{apart: [cpu-heavy]}",
                "",
            ),
            Some("class cpu-heavy has 2 instances on host build-1"),
        ),
        // Three instances on a fixed pool of two nodes.
        (
            "apart-pool-short",
            two(
                "apart-pool-short",
                "{pool: general}",
                2,
                "{apart: [cpu-heavy]}",
                "{apart: [cpu-heavy]}",
                &pool(2),
            ),
            Some("class cpu-heavy has 3 instances on pool general"),
        ),
        (
            "apart-pool-enough",
            two(
                "apart-pool-enough",
                "{pool: general}",
                2,
                "{apart: [cpu-heavy]}",
                "{apart: [cpu-heavy]}",
                &pool(3),
            ),
            None,
        ),
        // An autoscaled pool holds at most max_size nodes; without one it states no count.
        (
            "apart-autoscaled-short",
            two(
                "apart-autoscaled-short",
                "{pool: general}",
                2,
                "{apart: [cpu-heavy]}",
                "{apart: [cpu-heavy]}",
                &autoscaled("    max_size: 2\n"),
            ),
            Some("class cpu-heavy has 3 instances on pool general"),
        ),
        (
            "apart-autoscaled-open",
            two(
                "apart-autoscaled-open",
                "{pool: general}",
                2,
                "{apart: [cpu-heavy]}",
                "{apart: [cpu-heavy]}",
                &autoscaled(""),
            ),
            None,
        ),
        // Two classes are counted apart; a scope with no placement states no node count.
        (
            "apart-two-classes",
            two(
                "apart-two-classes",
                "{host: build-1}",
                1,
                "{apart: [cpu-heavy]}",
                "{apart: [io-heavy]}",
                "",
            ),
            None,
        ),
        (
            "apart-unplaced",
            two(
                "apart-unplaced",
                "",
                5,
                "{apart: [cpu-heavy]}",
                "{apart: [cpu-heavy]}",
                "",
            ),
            None,
        ),
    ];
    for (name, arch, want) in cases {
        let (code, rules, warnings, r) = check(&[], &arch);
        assert_eq!(rules, Vec::<String>::new(), "{name}: {r:#}");
        assert_eq!(code, Some(0), "{name}");
        match want {
            None => assert_eq!(warnings, Vec::<String>::new(), "{name}: {r:#}"),
            Some(text) => {
                assert_eq!(warnings, ["node_apart_unmet"], "{name}: {r:#}");
                let w = &r["warnings"][0];
                assert_eq!(w["gate"], false, "{w}");
                assert_eq!(w["subject"], "api", "{w}");
                let m = w["message"].as_str().unwrap();
                assert!(m.starts_with("parts.api.node.apart:"), "{m}");
                assert!(m.contains(text), "{name}: {m}");
                assert_eq!(r["kpis"]["node_apart_unmet"], 1, "{name}");
                // A refusal with --strict.
                let (code, rules, _, _) = check(&["--strict"], &arch);
                assert_eq!(rules, ["node_apart_unmet"], "{name}");
                assert_eq!(code, Some(1), "{name}");
            }
        }
    }
}

/// Generate an architecture with the binding given (none when empty): the run's output
/// directory, after asserting it succeeded.
fn generated(arch: &str, name: &str, binding: &str) -> std::path::PathBuf {
    let b = fx(binding);
    let extra: Vec<&str> = if binding.is_empty() {
        vec![]
    } else {
        vec!["--binding", &b]
    };
    let (run, out) = generate_with(arch, name, &extra);
    assert!(
        run.status.success(),
        "{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    out
}

/// The pod template of a workload object.
fn template(out: &Path, file: &str) -> serde_norway::Value {
    let doc = yaml_file(&out.join(file));
    let spec = &doc["spec"];
    match spec.get("jobTemplate") {
        Some(j) => j["spec"]["template"].clone(),
        None => spec["template"].clone(),
    }
}

/// The required anti-affinity term against one class.
fn term(class: &str) -> serde_norway::Value {
    y(&format!(
        "{{labelSelector: {{matchLabels: {{cloudspec/apart-{class}: {class}}}}}, namespaceSelector: {{}}, topologyKey: {HOST}}}"
    ))
}

#[test]
fn generate_writes_a_label_per_class_and_a_required_anti_affinity_on_the_host_name() {
    let arch = three(
        "apart-gen",
        "{apart: [cpu-heavy, io-heavy]}",
        "{apart: [cpu-heavy]}",
        "{apart: [cpu-heavy]}",
    );
    let out = generated(&arch, "apart-gen-out", SCRATCH_BINDING);
    let cov = coverage(&beside(&out));
    for (file, part, classes) in [
        (
            "deployment-shop-api.yaml",
            "api",
            &["cpu-heavy", "io-heavy"][..],
        ),
        ("job-shop-assistant.yaml", "assistant", &["cpu-heavy"][..]),
        ("deployment-shop-web.yaml", "web", &["cpu-heavy"][..]),
    ] {
        let t = template(&out, file);
        for c in classes {
            assert_eq!(
                t["metadata"]["labels"][format!("cloudspec/apart-{c}").as_str()],
                y(c),
                "{file}: {t:?}"
            );
        }
        assert_eq!(t["metadata"]["labels"]["app.kubernetes.io/name"], y(part));
        let terms: Vec<serde_norway::Value> = classes.iter().map(|c| term(c)).collect();
        assert_eq!(
            t["spec"]["affinity"]["podAntiAffinity"]
                ["requiredDuringSchedulingIgnoredDuringExecution"],
            serde_norway::Value::Sequence(terms),
            "{file}"
        );
        for (i, c) in classes.iter().enumerate() {
            let e = entry(&cov, G, &format!("parts.{part}.node.apart[{i}]"));
            assert_eq!(e["status"], "mapped", "{e}");
            let to = e["to"].as_str().unwrap();
            assert!(to.contains(&format!("cloudspec/apart-{c}: {c}")), "{e}");
            assert!(to.contains(HOST), "{e}");
        }
    }
    // The workload object's selector is not widened by the class label.
    let doc = yaml_file(&out.join("deployment-shop-api.yaml"));
    assert_eq!(
        doc["spec"]["selector"],
        y("{matchLabels: {app.kubernetes.io/name: api}}")
    );
}

#[test]
fn a_class_sits_beside_a_spread_and_the_pool_of_the_scope() {
    let arch = variant_many(
        MINIMAL,
        "apart-gen-spread",
        &[
            (
                "  shop:\n    kind: scope\n",
                "  shop:\n    kind: scope\n    placement: {pool: general}\n",
            ),
            (
                "    replicas: 1\n",
                "    replicas: 2\n    spread: {over: node, required: true}\n    node: {apart: [cpu-heavy]}\n",
            ),
        ],
    );
    let out = generated(&arch, "apart-gen-spread-out", "");
    let pod = &template(&out, "statefulset-shop-api.yaml")["spec"];
    let affinity = &pod["affinity"];
    assert!(affinity.get("nodeAffinity").is_some(), "{pod:?}");
    let spread = y(&format!(
        "{{labelSelector: {{matchLabels: {{app.kubernetes.io/name: api}}}}, topologyKey: {HOST}}}"
    ));
    assert_eq!(
        affinity["podAntiAffinity"]["requiredDuringSchedulingIgnoredDuringExecution"],
        serde_norway::Value::Sequence(vec![spread, term("cpu-heavy")])
    );
    // A preferred spread keeps its side; the class is required.
    let arch = variant_many(
        MINIMAL,
        "apart-gen-preferred",
        &[(
            "    replicas: 1\n",
            "    replicas: 2\n    spread: {over: node}\n    node: {apart: [cpu-heavy]}\n",
        )],
    );
    let out = generated(&arch, "apart-gen-preferred-out", "");
    let anti = &template(&out, "statefulset-shop-api.yaml")["spec"]["affinity"]["podAntiAffinity"];
    assert_eq!(
        anti["requiredDuringSchedulingIgnoredDuringExecution"],
        serde_norway::Value::Sequence(vec![term("cpu-heavy")])
    );
    assert!(
        anti.get("preferredDuringSchedulingIgnoredDuringExecution")
            .is_some(),
        "{anti:?}"
    );
    assert_eq!(
        template(&out, "statefulset-shop-api.yaml")["metadata"]["labels"][LABEL],
        y("cpu-heavy")
    );
}

/// `translate kubernetes` of a directory: the architecture and the coverage.
fn translate(from: &Path, name: &str) -> (serde_norway::Value, Value, std::path::PathBuf) {
    let out = scratch(name).join("arch.yaml");
    let run = cloudspec(&[
        "translate",
        "kubernetes",
        "--from",
        from.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert!(
        run.status.success(),
        "{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    (
        yaml_file(&out),
        coverage(&out.with_file_name("arch.coverage.json")),
        out,
    )
}

/// The entry of the translation's coverage for an object.
fn translated<'a>(cov: &'a Value, object: &str) -> &'a Value {
    entry(cov, "translate kubernetes", object)
}

#[test]
fn translate_reads_the_anti_affinity_generate_writes_back_to_node_apart() {
    let arch = two(
        "apart-round",
        "",
        2,
        "{apart: [cpu-heavy]}",
        "{arch: amd64, apart: [cpu-heavy, io-heavy]}",
        "",
    );
    let out = generated(&arch, "apart-round-out", "");
    let (a, cov, back) = translate(&out, "apart-round-back");
    assert_eq!(a["parts"]["api"]["node"], y("{apart: [cpu-heavy]}"));
    assert_eq!(
        a["parts"]["worker"]["node"],
        y("{arch: amd64, apart: [cpu-heavy, io-heavy]}")
    );
    // A class is no spread of the workload's own pods.
    assert!(a["parts"]["api"].get("spread").is_none(), "{a:?}");
    let e = translated(
        &cov,
        "StatefulSet shop/api: affinity.podAntiAffinity.requiredDuringSchedulingIgnoredDuringExecution[0]",
    );
    assert_eq!(e["status"], "mapped", "{e}");
    assert_eq!(e["to"], "parts.api.node.apart[0]", "{e}");
    // The architecture read back generates the same anti-affinity.
    let again = generated(back.to_str().unwrap(), "apart-round-again", "");
    assert_eq!(
        template(&again, "deployment-shop-worker.yaml")["spec"]["affinity"],
        template(&out, "deployment-shop-worker.yaml")["spec"]["affinity"]
    );
}

/// A Deployment of one instance in namespace `shop` whose pods carry `labels` and whose pod spec
/// has the `affinity` given.
fn deployment(name: &str, labels: &str, affinity: &str) -> String {
    format!(
        "apiVersion: apps/v1\nkind: Deployment\nmetadata:\n  name: {name}\n  namespace: shop\nspec:\n  replicas: 1\n  selector:\n    matchLabels:\n      app.kubernetes.io/name: {name}\n  template:\n    metadata:\n      labels:\n        app.kubernetes.io/name: {name}\n{labels}    spec:\n      affinity:\n{affinity}      containers:\n      - name: {name}\n        image: registry.example/{name}@sha256:3333333333333333333333333333333333333333333333333333333333333333\n"
    )
}

#[test]
fn an_anti_affinity_on_a_label_other_workloads_share_reads_as_node_apart() {
    let dir = scratch("apart-shared-in").join("in");
    std::fs::create_dir_all(&dir).unwrap();
    let class = "        workload-class: cpu-heavy\n";
    let by_labels = "        podAntiAffinity:\n          requiredDuringSchedulingIgnoredDuringExecution:\n          - labelSelector:\n              matchLabels:\n                workload-class: cpu-heavy\n            topologyKey: kubernetes.io/hostname\n";
    let by_expression = "        podAntiAffinity:\n          requiredDuringSchedulingIgnoredDuringExecution:\n          - labelSelector:\n              matchExpressions:\n              - {key: workload-class, operator: In, values: [cpu-heavy]}\n            topologyKey: kubernetes.io/hostname\n";
    let own = "        podAntiAffinity:\n          requiredDuringSchedulingIgnoredDuringExecution:\n          - labelSelector:\n              matchLabels:\n                app.kubernetes.io/name: solo\n            topologyKey: kubernetes.io/hostname\n";
    std::fs::write(dir.join("a.yaml"), deployment("encoder", class, by_labels)).unwrap();
    std::fs::write(
        dir.join("b.yaml"),
        deployment("indexer", class, by_expression),
    )
    .unwrap();
    std::fs::write(dir.join("c.yaml"), deployment("renderer", class, by_labels)).unwrap();
    // Its own pods alone: a spread, as before (the check refuses it on one instance, so it is a
    // loss here; it is no class).
    std::fs::write(dir.join("d.yaml"), deployment("solo", "", own)).unwrap();
    let (a, cov, _) = translate(&dir, "apart-shared-out");
    for part in ["encoder", "indexer", "renderer"] {
        assert_eq!(
            a["parts"][part]["node"],
            y("{apart: [cpu-heavy]}"),
            "{part}: {a:?}"
        );
        assert!(a["parts"][part].get("spread").is_none(), "{part}");
    }
    assert!(a["parts"]["solo"].get("node").is_none(), "{a:?}");
    let e = translated(
        &cov,
        "Deployment shop/indexer: affinity.podAntiAffinity.requiredDuringSchedulingIgnoredDuringExecution[0]",
    );
    assert_eq!(e["status"], "mapped", "{e}");
    assert_eq!(e["to"], "parts.indexer.node.apart[0]", "{e}");
    assert!(e["note"].as_str().unwrap().contains("encoder"), "{e}");
    let e = translated(
        &cov,
        "Deployment shop/solo: affinity.podAntiAffinity.requiredDuringSchedulingIgnoredDuringExecution[0]",
    );
    assert_eq!(e["status"], "mapped_with_loss", "{e}");
    assert!(
        e["note"]
            .as_str()
            .unwrap()
            .contains("spread_single_instance"),
        "{e}"
    );
}

#[test]
fn systemd_and_weft_record_a_class_on_one_host_as_a_loss() {
    let arch = two(
        "apart-one-host",
        "{host: build-1}",
        1,
        "{apart: [cpu-heavy]}",
        "",
        "",
    );
    // systemd: the units of a scope are installed on one host.
    let out = scratch("apart-systemd").join("out");
    let run = cloudspec(&[
        "generate",
        "systemd",
        "--from",
        &arch,
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(
        run.status.code(),
        Some(1),
        "the service has no systemd form"
    );
    let cov = coverage(&beside(&out));
    let e = entry(&cov, "generate systemd", "parts.api.node.apart");
    assert_eq!(e["status"], "mapped_with_loss", "{e}");
    assert!(e["note"].as_str().unwrap().contains("cpu-heavy"), "{e}");
    // weft: a scope placed on a host.
    let file = scratch("apart-weft").join("submission.json");
    let run = cloudspec(&[
        "generate",
        "weft",
        "--from",
        &arch,
        "--out",
        file.to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(1), "weft runs no service yet");
    let doc: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    let e = entry(&doc["coverage"], "generate weft", "parts.api.node.apart");
    assert_eq!(e["status"], "mapped_with_loss", "{e}");
    assert!(e["note"].as_str().unwrap().contains("cpu-heavy"), "{e}");
}
