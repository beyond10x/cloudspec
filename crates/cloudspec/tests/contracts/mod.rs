//! Contract documents and packs (`docs/layers.md` § Contract documents): every pack document is
//! valid and built in, an architecture names a hosted contract from a sibling file, a part
//! provides it and another needs it, the check refuses each contract fault by name, and
//! `generate kubernetes` resolves a need to its providing part by name.

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{cloudspec, coverage, entry, fixtures, fx, generate, scratch, G};

const HOSTED: &str = "cloudspec/hosted-contract/architecture.yaml";

/// `cloudspec check --json` on the files: the exit code and the array it prints.
fn check(files: &[&str]) -> (Option<i32>, Vec<Value>) {
    let mut args = vec!["check", "--json"];
    args.extend(files);
    let run = cloudspec(&args);
    let out: Value = serde_json::from_slice(&run.stdout).unwrap_or_else(|e| {
        panic!(
            "{e}: {}{}",
            String::from_utf8_lossy(&run.stdout),
            String::from_utf8_lossy(&run.stderr)
        )
    });
    (run.status.code(), out.as_array().unwrap().clone())
}

/// Each violation of a report as `(rule, message)`.
fn violations(r: &Value) -> Vec<(String, String)> {
    r["violations"]
        .as_array()
        .unwrap_or_else(|| panic!("{r:#}"))
        .iter()
        .map(|v| {
            (
                v["rule"].as_str().unwrap().to_owned(),
                v["message"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

/// The hosted-contract fixture with its contract document, one text replacement made in the
/// architecture, in a scratch directory.
fn hosted_variant(name: &str, from: &str, to: &str) -> String {
    let src = fixtures().join("cloudspec/hosted-contract");
    let dir = scratch(name);
    std::fs::copy(
        src.join("job_queue.contract.yaml"),
        dir.join("job_queue.contract.yaml"),
    )
    .unwrap();
    let text = std::fs::read_to_string(src.join("architecture.yaml")).unwrap();
    assert!(text.contains(from), "{from}");
    let path = dir.join("architecture.yaml");
    std::fs::write(&path, text.replacen(from, to, 1)).unwrap();
    path.to_string_lossy().into_owned()
}

fn pack_documents() -> Vec<PathBuf> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../contracts");
    let mut out = Vec::new();
    for pack in std::fs::read_dir(&root).unwrap() {
        for f in std::fs::read_dir(pack.unwrap().path()).unwrap() {
            out.push(f.unwrap().path());
        }
    }
    out.sort();
    out
}

#[test]
fn every_pack_document_is_valid_and_named_after_its_file() {
    let docs = pack_documents();
    let names: Vec<String> = docs
        .iter()
        .map(|p| {
            let pack = p.parent().unwrap().file_name().unwrap().to_string_lossy();
            format!("{pack}/{}", p.file_stem().unwrap().to_string_lossy())
        })
        .collect();
    assert_eq!(
        names,
        [
            "ci/artifact_cache",
            "ci/compile_cache",
            "ci/job_runner",
            "core/artifact_store",
            "core/cluster_api",
            "core/container_registry",
            "core/graph_store",
            "core/key_value_store",
            "core/model_endpoint",
            "core/pubsub",
            "core/queue",
            "core/record_store",
            "core/semantic_store",
            "core/sip_outbound_proxy",
            "core/sip_registrar",
            "core/stream",
        ]
    );
    let files: Vec<String> = docs
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect();
    let refs: Vec<&str> = files.iter().map(String::as_str).collect();
    let (code, reports) = check(&refs);
    for (r, p) in reports.iter().zip(&docs) {
        assert_eq!(r["valid"], true, "{r:#}");
        assert_eq!(
            r["contract"].as_str(),
            Some(&*p.file_stem().unwrap().to_string_lossy())
        );
    }
    assert_eq!(code, Some(0));
}

#[test]
fn a_need_on_each_pack_contract_is_built_in() {
    let mut needs = String::new();
    for p in pack_documents() {
        let name = p.file_stem().unwrap().to_string_lossy().into_owned();
        needs.push_str(&format!("    - contract: {name}/1\n"));
    }
    let text = std::fs::read_to_string(fx("cloudspec/minimal.yaml"))
        .unwrap()
        .replacen(
            "    ports:\n",
            &format!("    needs:\n{needs}    ports:\n"),
            1,
        );
    let path = scratch("contracts-every-pack").join("architecture.yaml");
    std::fs::write(&path, text).unwrap();
    let (code, reports) = check(&[path.to_str().unwrap()]);
    assert_eq!(violations(&reports[0]), []);
    assert_eq!(code, Some(0));
}

#[test]
fn the_hosted_contract_is_named_from_a_sibling_file_provided_and_needed() {
    let (code, reports) = check(&[&fx(HOSTED)]);
    assert_eq!(violations(&reports[0]), []);
    assert_eq!(code, Some(0));
    let (code, reports) = check(&[&fx("cloudspec/hosted-contract/job_queue.contract.yaml")]);
    assert_eq!(code, Some(0));
    assert_eq!(reports[0]["contract"], "job_queue");
}

#[test]
fn generate_kubernetes_lists_a_need_resolved_to_its_providing_part_by_name() {
    let out = generate(&fx(HOSTED), "contracts-generate");
    let cov = coverage(&out.join("coverage.json"));
    let need = entry(&cov, G, "parts.worker.needs[0]");
    assert_eq!(need["status"], "mapped");
    assert_eq!(need["to"], "parts.queue.provides[0]");
    assert!(
        need["note"]
            .as_str()
            .unwrap()
            .contains("part queue on port jobs"),
        "{need}"
    );
    let left = entry(&cov, G, "parts.worker.needs[1]");
    assert_eq!(left["status"], "mapped_with_loss");
    assert!(left["note"].as_str().unwrap().contains("unbound"), "{left}");
    assert_eq!(
        entry(&cov, G, "parts.queue.provides[0]")["status"],
        "mapped"
    );
}

#[test]
fn of_several_providers_the_linked_one_resolves_and_none_linked_leaves_the_binding() {
    let second = "  worker:\n";
    let provider = "  spare:\n    block: workloads\n    kind: service\n    in: ci\n    replicas: 1\n    image: registry.example/spare@sha256:6666666666666666666666666666666666666666666666666666666666666666\n    isolation: container\n    provides:\n    - contract: job_queue\n";
    let linked = hosted_variant(
        "contracts-two-linked",
        second,
        &format!("{provider}{second}"),
    );
    let cov = coverage(&generate(&linked, "contracts-two-linked-out").join("coverage.json"));
    assert_eq!(
        entry(&cov, G, "parts.worker.needs[0]")["to"],
        "parts.queue.provides[0]"
    );

    let text = std::fs::read_to_string(&linked)
        .unwrap()
        .replacen("- {from: worker, to: queue, carries: job_queue.SubmitJob, protocol: http, to_port: jobs}\n", "[]\n", 1)
        .replacen("links:\n[]", "links: []", 1);
    std::fs::write(&linked, text).unwrap();
    let cov = coverage(&generate(&linked, "contracts-two-unlinked-out").join("coverage.json"));
    let need = entry(&cov, G, "parts.worker.needs[0]");
    assert_eq!(need["status"], "mapped_with_loss", "{need}");
    assert!(
        need["note"]
            .as_str()
            .unwrap()
            .contains("provided by queue, spare"),
        "{need}"
    );
}

#[test]
fn a_floor_or_guarantee_outside_the_contract_is_refused_by_name() {
    for (case, from, to, rule, field) in [
        (
            "contracts-floor-value",
            "floor: {order: fifo}",
            "floor: {order: lifo}",
            "guarantee_value",
            "parts.worker.needs[0].floor.order",
        ),
        (
            "contracts-floor-unknown",
            "floor: {order: fifo}",
            "floor: {priority: high}",
            "guarantee_unknown",
            "parts.worker.needs[0].floor.priority",
        ),
        (
            "contracts-need-version",
            "    - contract: job_queue/1\n      floor",
            "    - contract: job_queue/3\n      floor",
            "contract_version",
            "parts.worker.needs[0].contract",
        ),
        (
            "contracts-named-version",
            "version: 1, from",
            "version: 2, from",
            "contract_version",
            "contracts[0].version",
        ),
        (
            "contracts-named-pack",
            "- {name: job_queue, version: 1, from: job_queue.contract.yaml}",
            "- {name: job_queue, version: 1, from: job_queue.contract.yaml}\n- {name: queue, from: job_queue.contract.yaml}",
            "contract_form",
            "contracts[1].name",
        ),
        (
            "contracts-provides-port",
            "      port: jobs",
            "      port: work",
            "unknown_value",
            "parts.queue.provides[0].port",
        ),
    ] {
        let path = hosted_variant(case, from, to);
        let (code, reports) = check(&[&path]);
        let got = violations(&reports[0]);
        assert_eq!(code, Some(1), "{case}");
        assert_eq!(got.len(), 1, "{case}: {got:?}");
        assert_eq!(got[0].0, rule, "{case}: {got:?}");
        assert!(got[0].1.starts_with(&format!("{field}:")), "{case}: {got:?}");
    }
}

#[test]
fn a_named_contract_is_read_relative_to_the_architecture_file() {
    let path = hosted_variant(
        "contracts-missing-document",
        "from: job_queue.contract.yaml",
        "from: absent.contract.yaml",
    );
    let (_, reports) = check(&[&path]);
    let got = violations(&reports[0]);
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, "contract_form");
    assert!(
        got[0]
            .1
            .starts_with("contracts[0].from: absent.contract.yaml cannot be read"),
        "{got:?}"
    );
    assert!(!got[0]
        .1
        .contains(Path::new(&path).parent().unwrap().to_str().unwrap()));
}

#[test]
fn a_contract_document_fault_is_named_with_its_field() {
    let (_, reports) = check(&[&fx("cloudspec/broken/contract_form.yaml")]);
    let fields: Vec<String> = violations(&reports[0])
        .into_iter()
        .map(|(_, m)| {
            m.split(": ")
                .nth(2)
                .unwrap_or_else(|| panic!("{m}"))
                .to_owned()
        })
        .collect();
    assert_eq!(fields, ["owner", "guarantees.order", "kpis[0].event"]);
}

#[test]
fn the_reserved_remote_form_is_refused_by_name_and_counts_as_named() {
    let (_, reports) = check(&[&fx("cloudspec/broken/contract_remote_unsupported.yaml")]);
    let got = violations(&reports[0]);
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, "contract_remote_unsupported");
}
