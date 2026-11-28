//! Agent units and roles: agenticspec's batch-2 workstation bundle translates and generates, an
//! agent unit stays an agent workload, roles are decided by `translation/accepts.yaml`, an agent
//! workload with no `agent-runtime` binding is refused, and a model route is a contract need.

mod bundle;

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{
    cloudspec, coverage, entry, files, fixtures, fx, generate_with, ok, scratch, status_rule,
    translate_variant, translate_yaml, variant_many, variant_of, yaml_file, G, T,
};

/// A bundle of the newer format written by agenticspec's own tool (batch 2).
const WORKSTATION: &str = "agenticspec/workstation/workstation.split.yaml";
const BINDING: &str = "cloudspec/workstation.binding.yaml";
const RUNTIME: &str = "registry.example/agent-runtime@sha256:0000000000000000000000000000000000000000000000000000000000000002";
const OPERATOR_AGENT: &str =
    "sha256:d8c0e5fc773801390e7d63d84585821ee37748788f2c44c3f77df1517331f04a";

fn bound(from: &str, name: &str) -> (std::process::Output, PathBuf) {
    generate_with(from, name, &["--binding", &fx(BINDING)])
}

/// A binding file in the scratch directory: the workstation binding plus `extra` lines.
fn binding_with(name: &str, extra: &str) -> String {
    let text = std::fs::read_to_string(fx(BINDING)).unwrap() + extra;
    let path = scratch(name).join("binding.yaml");
    std::fs::write(&path, text).unwrap();
    path.to_string_lossy().into_owned()
}

fn refusals(cov: &Value) -> Vec<(String, String)> {
    cov["steps"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| s["entries"].as_array().unwrap())
        .filter(|e| e["status"] == "refused")
        .map(|e| {
            (
                e["object"].as_str().unwrap().to_owned(),
                e["rule"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

#[test]
fn the_workstation_bundle_translates_and_generates_and_matches_its_golden_files() {
    let dir = scratch("translate-workstation");
    let out = dir.join("workstation.yaml");
    ok(&[
        "translate",
        "agenticspec",
        "--from",
        &fx(WORKSTATION),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(
        files(&dir),
        files(&fixtures().join("cloudspec/workstation"))
    );
    let (run, out) = bound(&fx(WORKSTATION), "generate-workstation");
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(
        files(&out),
        files(&fixtures().join("kubernetes/workstation"))
    );

    let cov = coverage(&out.join("coverage.json"));
    assert_eq!(refusals(&cov), Vec::<(String, String)>::new());
    // The core unit, named after no part, is a workload; the control part's ingress is its.
    assert_eq!(entry(&cov, T, "units.core")["to"], "parts.core");
    for i in 0..4 {
        assert_eq!(
            entry(&cov, T, &format!("ingress[{i}]"))["to"],
            "parts.core.ports"
        );
    }
    let tool = entry(&cov, T, "ingress[4]");
    assert_eq!(tool["status"], "mapped_with_loss");
    assert!(tool["note"]
        .as_str()
        .unwrap()
        .starts_with("bound to loopback with no port"));
    assert_eq!(
        status_rule(entry(&cov, T, "architecture.document.parts.chat")),
        (Some("mapped_with_loss"), None)
    );
    for (i, part) in [(0, "model"), (1, "owner")] {
        let e = entry(&cov, T, &format!("packing.document.external[{i}]"));
        assert_eq!(e["status"], "mapped");
        assert_eq!(e["to"], format!("parts.{part}.reach"));
    }
}

#[test]
fn an_agent_unit_becomes_an_agent_workload_run_by_the_bound_runtime() {
    let arch = yaml_file(&fixtures().join("cloudspec/workstation/workstation.yaml"));
    for (pn, digest) in [
        ("operator", OPERATOR_AGENT),
        (
            "worker",
            "sha256:f07e1a0c10934468d5ba578a33346e221576eea5adba211e0d0da8cd5d0704fd",
        ),
    ] {
        let p = &arch["parts"][pn];
        assert_eq!(p["kind"].as_str(), Some("agent"), "{pn}");
        assert_eq!(p["shape"].as_str(), Some("service"), "{pn}");
        assert_eq!(p["package"]["agent"]["digest"].as_str(), Some(digest));
        assert!(p["package"]["agent"]["document"]["agent"].is_mapping());
        assert_eq!(
            p["package"]["runtime"]["role"].as_str(),
            Some("agent-runtime")
        );
        assert!(
            p.get("image").is_none(),
            "an agent workload has no image of its own"
        );
        assert_eq!(p["checks"]["startup"]["kind"].as_str(), Some("role"));
    }

    let out = fixtures().join("kubernetes/workstation");
    let d = yaml_file(&out.join("deployment-split-operator.yaml"));
    let pod = &d["spec"]["template"]["spec"];
    assert_eq!(pod["containers"][0]["image"].as_str(), Some(RUNTIME));
    assert_eq!(
        d["spec"]["template"]["metadata"]["annotations"]["cloudspec/agent-digest"].as_str(),
        Some(OPERATOR_AGENT)
    );
    let mount = &pod["containers"][0]["volumeMounts"][0];
    assert_eq!(mount["mountPath"].as_str(), Some("/etc/cloudspec/agent"));
    assert_eq!(mount["readOnly"].as_bool(), Some(true));
    assert_eq!(
        pod["volumes"][0]["configMap"]["name"].as_str(),
        Some("operator-agent")
    );
    let cm = yaml_file(&out.join("configmap-split-operator-agent.yaml"));
    assert_eq!(
        cm["metadata"]["annotations"]["cloudspec/agent-digest"].as_str(),
        Some(OPERATOR_AGENT)
    );
    assert!(cm["data"]["agent.yaml"]
        .as_str()
        .unwrap()
        .contains("id: operator"));
    // The worker keeps its volume per instance: a StatefulSet of the same runtime.
    let ss = yaml_file(&out.join("statefulset-split-worker.yaml"));
    assert_eq!(
        ss["spec"]["template"]["spec"]["containers"][0]["image"].as_str(),
        Some(RUNTIME)
    );

    let cov = coverage(&out.join("coverage.json"));
    let e = entry(&cov, G, "parts.operator");
    assert_eq!(e["status"], "mapped_with_loss");
    assert_eq!(e["to"], "Deployment split/operator");
    assert_eq!(
        entry(&cov, T, &format!("agents.{OPERATOR_AGENT}"))["to"],
        "parts.operator.package.agent"
    );
    // The role check: the bound runtime declares no check, so no probe is written.
    assert!(pod["containers"][0].get("startupProbe").is_none());
    assert_eq!(
        status_rule(entry(&cov, G, "parts.operator.checks.startup")),
        (Some("mapped_with_loss"), None)
    );
}

#[test]
fn a_role_check_is_the_probe_the_bound_runtime_declares() {
    let b = binding_with(
        "role-check-binding",
        "    checks:\n      check: {kind: exec, command: [agent-runtime, check]}\n",
    );
    let (run, out) = generate_with(&fx(WORKSTATION), "role-check", &["--binding", &b]);
    assert_eq!(run.status.code(), Some(0));
    let d = yaml_file(&out.join("deployment-split-operator.yaml"));
    let probe = &d["spec"]["template"]["spec"]["containers"][0]["startupProbe"];
    assert_eq!(probe["exec"]["command"][1].as_str(), Some("check"));
    let cov = coverage(&out.join("coverage.json"));
    assert_eq!(
        status_rule(entry(&cov, G, "parts.operator.checks.startup")),
        (Some("mapped"), None)
    );
}

#[test]
fn role_unknown_still_refuses_a_role_not_on_the_accepted_list() {
    let b = variant_of(
        WORKSTATION,
        "role-unknown",
        "  - model-route:frontier",
        "  - billing-admin",
    );
    let (code, cov, arch) = translate_variant(&b);
    assert_eq!(code, Some(1));
    assert!(arch.is_none());
    assert_eq!(
        refusals(&cov),
        vec![(
            "units.gateway.roles[0]".to_owned(),
            "role_unknown".to_owned()
        )]
    );
    // A listed role on a workload kind it is not for is refused by its own name.
    let b = variant_of(
        WORKSTATION,
        "role-kind",
        "  - model-route:frontier",
        "  - agent-runtime",
    );
    let (code, cov, _) = translate_variant(&b);
    assert_eq!(code, Some(1));
    assert_eq!(
        refusals(&cov),
        vec![("units.gateway.roles[0]".to_owned(), "role_kind".to_owned())]
    );
}

#[test]
fn an_agent_workload_without_an_agent_runtime_binding_is_refused_naming_the_unit() {
    let (run, out) = generate_with(&fx(WORKSTATION), "runtime-unbound", &[]);
    assert_eq!(run.status.code(), Some(1));
    let cov = coverage(&out.join("coverage.json"));
    assert_eq!(
        refusals(&cov),
        vec![
            (
                "parts.operator.package.runtime".to_owned(),
                "agent_runtime_unbound".to_owned()
            ),
            (
                "parts.worker.package.runtime".to_owned(),
                "agent_runtime_unbound".to_owned()
            ),
        ]
    );
    for unit in ["operator", "worker"] {
        let note = entry(&cov, G, &format!("parts.{unit}.package.runtime"))["note"]
            .as_str()
            .unwrap();
        assert!(note.contains(&format!("agent workload {unit}")), "{note}");
    }
    assert_eq!(files(&out).len(), 1, "only coverage.json is written");
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert!(stderr.contains("agent_runtime_unbound"), "{stderr}");
}

#[test]
fn a_model_route_is_a_model_endpoint_need_unbound_unless_the_binding_names_an_engine() {
    let arch = yaml_file(&fixtures().join("cloudspec/workstation/workstation.yaml"));
    let need = &arch["parts"]["gateway"]["needs"][0];
    assert_eq!(need["contract"].as_str(), Some("model_endpoint"));
    assert_eq!(need["route"].as_str(), Some("frontier"));
    let cov = coverage(&fixtures().join("kubernetes/workstation/coverage.json"));
    let e = entry(&cov, T, "units.gateway.roles[0]");
    assert_eq!(status_rule(e), (Some("mapped"), None));
    assert_eq!(e["to"], "parts.gateway.needs[0]");
    let e = entry(&cov, G, "parts.gateway.needs[0]");
    assert_eq!(status_rule(e), (Some("mapped_with_loss"), None));
    assert!(e["note"]
        .as_str()
        .unwrap()
        .starts_with("model_endpoint route frontier: unbound"));

    let b = binding_with(
        "need-bound-binding",
        "needs:\n  model_endpoint:\n    frontier: {engine: hosted-models}\n",
    );
    let (run, out) = generate_with(&fx(WORKSTATION), "need-bound", &["--binding", &b]);
    assert_eq!(run.status.code(), Some(0));
    let cov = coverage(&out.join("coverage.json"));
    let note = entry(&cov, G, "parts.gateway.needs[0]")["note"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(note.contains("bound to engine hosted-models"), "{note}");
}

#[test]
fn the_workstation_gives_the_same_bytes_twice() {
    let (_, a) = bound(&fx(WORKSTATION), "ws-determinism-a");
    let (_, b) = bound(&fx(WORKSTATION), "ws-determinism-b");
    assert_eq!(files(&a), files(&b));
    let dir = scratch("ws-determinism-translate");
    let (x, y) = (dir.join("x.yaml"), dir.join("y.yaml"));
    for p in [&x, &y] {
        ok(&[
            "translate",
            "agenticspec",
            "--from",
            &fx(WORKSTATION),
            "--out",
            p.to_str().unwrap(),
        ]);
    }
    assert_eq!(std::fs::read(&x).unwrap(), std::fs::read(&y).unwrap());
}

fn workload_file(out: &Path, prefix: &str) -> serde_norway::Value {
    let name = files(out)
        .into_keys()
        .find(|f| f.starts_with(prefix))
        .unwrap_or_else(|| panic!("no {prefix} file"));
    yaml_file(&out.join(name))
}

#[test]
fn the_shapes_job_and_schedule_lower_to_a_job_and_a_cronjob() {
    let unit = "  kind: agent\n  name: operator\n";
    let b = variant_many(
        WORKSTATION,
        "shape-job",
        &[(unit, "  kind: agent\n  name: operator\n  shape: job\n")],
    );
    let (run, out) = bound(&b, "shape-job-out");
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let job = workload_file(&out, "job-split-operator");
    assert_eq!(job["apiVersion"].as_str(), Some("batch/v1"));
    assert_eq!(
        job["spec"]["template"]["spec"]["restartPolicy"].as_str(),
        Some("Never")
    );
    assert!(!files(&out).contains_key("deployment-split-operator.yaml"));

    let b = variant_many(
        WORKSTATION,
        "shape-schedule",
        &[(
            unit,
            "  kind: agent\n  name: operator\n  schedule: '*/15 * * * *'\n",
        )],
    );
    let (run, out) = bound(&b, "shape-schedule-out");
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let cron = workload_file(&out, "cronjob-split-operator");
    assert_eq!(cron["spec"]["schedule"].as_str(), Some("*/15 * * * *"));
    assert_eq!(
        cron["spec"]["jobTemplate"]["spec"]["template"]["spec"]["containers"][0]["image"].as_str(),
        Some(RUNTIME)
    );
    // A schedule on a unit that is no agent stays refused.
    let b = variant_many(
        WORKSTATION,
        "schedule-service",
        &[(
            "  kind: service\n  name: builds\n",
            "  kind: service\n  name: builds\n  schedule: '@daily'\n",
        )],
    );
    let (code, cov, _) = translate_variant(&b);
    assert_eq!(code, Some(1));
    assert_eq!(
        refusals(&cov),
        vec![(
            "units.builds.schedule".to_owned(),
            "schedule_unsupported".to_owned()
        )]
    );
}

#[test]
fn the_accepted_list_names_the_kinds_and_roles_the_translator_decides_by() {
    let list: serde_norway::Value = serde_norway::from_slice(
        &std::fs::read(fixtures().join("../translation/accepts.yaml")).unwrap(),
    )
    .unwrap();
    assert_eq!(list["format"].as_str(), Some("cloudspec-accepts/1"));
    for role in [
        "agent-runtime",
        "model-route:<name>",
        "operator-ui",
        "control-plane-ui",
        "ui",
    ] {
        assert!(list["roles"][role]["grants"].is_string(), "{role}");
    }
    let kinds = &list["translators"]["agenticspec"]["unit_kinds"];
    for (k, to) in [
        ("core", "service"),
        ("service", "service"),
        ("agent", "agent"),
    ] {
        assert_eq!(kinds[k]["to"].as_str(), Some(to), "{k}");
    }
    // A unit kind the list refuses is refused by the name the list gives.
    for k in ["job", "scheduled"] {
        assert_eq!(kinds[k]["refused"].as_str(), Some("unit_kind"), "{k}");
        let b = variant_of(
            WORKSTATION,
            &format!("unit-kind-{k}"),
            "  kind: service\n  name: builds\n",
            &format!("  kind: {k}\n  name: builds\n"),
        );
        let (code, cov, _) = translate_variant(&b);
        assert_eq!(code, Some(1));
        assert_eq!(
            refusals(&cov),
            vec![("units.builds".to_owned(), "unit_kind".to_owned())]
        );
    }
    // Every role the workstation bundle asks for is on the list: no unit role is refused.
    let out = scratch("roles-listed").join("a.yaml");
    let run = cloudspec(&[
        "translate",
        "agenticspec",
        "--from",
        &fx(WORKSTATION),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(0));
    let arch = translate_yaml(std::fs::read_to_string(&out).ok());
    assert_eq!(
        arch["parts"]["gateway"]["needs"][0]["route"].as_str(),
        Some("frontier")
    );
}
