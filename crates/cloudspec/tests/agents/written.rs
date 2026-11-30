//! An agent workload written by hand (`story:agent-workload-kind`): `architectures/agents.yaml`
//! holds one agent in each shape `translation/accepts.yaml` accepts for the kind, and the check
//! accepts it with no translator run; the check refuses an agent workload without the digest of
//! its agent document or of its runtime (`agent_digest_missing`), naming the missing setting.

use std::collections::BTreeSet;

use serde_json::Value;

use super::super::{cloudspec, fixtures, fx, scratch, yaml_file};

const AGENTS: &str = "architectures/agents.yaml";

/// The head of every architecture of these tests: one scope `desk`.
const HEAD: &str = "format: cloudspec-architecture/2
architecture: agents
parts:
  desk:
    kind: scope
";

const DOCUMENT: &str = "sha256:2222222222222222222222222222222222222222222222222222222222222222";
const RUNTIME: &str = "registry.example/agent-runtime@sha256:3333333333333333333333333333333333333333333333333333333333333333";

/// `cloudspec check --json` on one file: the exit code and the parsed report.
fn check(file: &str) -> (Option<i32>, Value) {
    let run = cloudspec(&["check", "--json", file]);
    let report = serde_json::from_slice(&run.stdout).unwrap_or_else(|e| {
        panic!(
            "{e}: {}{}",
            String::from_utf8_lossy(&run.stdout),
            String::from_utf8_lossy(&run.stderr)
        )
    });
    (run.status.code(), report)
}

/// An architecture under the scratch directory of `name`: the scope and one agent `helper` of
/// shape job whose package is `package` (a YAML flow value).
fn helper(name: &str, package: &str) -> String {
    let path = scratch(name).join("arch.yaml");
    std::fs::write(
        &path,
        format!(
            "{HEAD}  helper:
    kind: agent
    shape: job
    in: desk
    replicas: 1
    package: {package}
"
        ),
    )
    .unwrap();
    path.to_string_lossy().into_owned()
}

/// Each violation of a report as (rule, subject, message).
fn violations(report: &Value) -> Vec<(String, String, String)> {
    report["violations"]
        .as_array()
        .map(|v| {
            v.iter()
                .map(|x| {
                    (
                        x["rule"].as_str().unwrap().to_owned(),
                        x["subject"].as_str().unwrap().to_owned(),
                        x["message"].as_str().unwrap().to_owned(),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

fn sha256_form(d: &str) -> bool {
    d.strip_prefix("sha256:")
        .is_some_and(|h| h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()))
}

#[test]
fn the_hand_written_example_has_an_agent_in_each_accepted_shape_and_checks_valid() {
    let accepts = yaml_file(&fixtures().join("../translation/accepts.yaml"));
    let want: BTreeSet<String> = accepts["workload_kinds"]["agent"]["shapes"]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|s| s.as_str().unwrap().to_owned())
        .collect();
    assert!(want.len() >= 3, "{want:?}");

    let arch = yaml_file(&std::path::PathBuf::from(fx(AGENTS)));
    assert!(
        arch.get("source").is_none(),
        "written by hand, no translator"
    );
    let mut shapes = BTreeSet::new();
    for (pn, p) in arch["parts"].as_mapping().unwrap() {
        if p["kind"].as_str() != Some("agent") {
            continue;
        }
        let pn = pn.as_str().unwrap();
        assert!(p.get("source").is_none(), "{pn}: no translator wrote it");
        let shape = p["shape"].as_str().unwrap_or("service").to_owned();
        assert!(shapes.insert(shape.clone()), "{pn}: one agent per shape");
        assert!(
            p["package"]["agent"]["digest"]
                .as_str()
                .is_some_and(sha256_form),
            "{pn}: the agent document by its sha256 digest"
        );
        let runtime = p["package"]["runtime"]["image"].as_str().unwrap_or("");
        assert!(
            runtime
                .rsplit_once('@')
                .is_some_and(|(_, d)| sha256_form(d)),
            "{pn}: the runtime image by its sha256 digest: {runtime}"
        );
    }
    assert_eq!(shapes, want, "one agent in each shape the kind accepts");

    let (code, report) = check(&fx(AGENTS));
    assert_eq!(code, Some(0), "{report}");
    assert_eq!(report[0]["valid"], true, "{report}");
    assert_eq!(report[0]["kpis"]["agent_digest_missing"], 0, "{report}");
}

#[test]
fn an_agent_without_the_digest_of_its_document_or_its_runtime_is_refused_naming_the_setting() {
    let runtime = format!("{{image: {RUNTIME}}}");
    for (name, package, setting) in [
        (
            "no-document",
            format!("{{runtime: {runtime}}}"),
            "parts.helper.package.agent.digest",
        ),
        (
            "document-without-digest",
            format!("{{agent: {{document: {{agent: {{id: helper}}}}}}, runtime: {runtime}}}"),
            "parts.helper.package.agent.digest",
        ),
        (
            "document-digest-by-tag",
            format!("{{agent: {{digest: latest}}, runtime: {runtime}}}"),
            "parts.helper.package.agent.digest",
        ),
        (
            "no-runtime",
            format!("{{agent: {{digest: {DOCUMENT}}}}}"),
            "parts.helper.package.runtime",
        ),
        (
            "runtime-without-image-or-role",
            format!("{{agent: {{digest: {DOCUMENT}}}, runtime: {{}}}}"),
            "parts.helper.package.runtime",
        ),
    ] {
        let (code, report) = check(&helper(&format!("agent-digest-{name}"), &package));
        assert_eq!(code, Some(1), "{name}: {report}");
        let v = violations(&report[0]);
        assert_eq!(v.len(), 1, "{name}: the rule alone: {v:?}");
        let (rule, subject, message) = &v[0];
        assert_eq!(rule, "agent_digest_missing", "{name}");
        assert_eq!(subject, "helper", "{name}");
        assert!(
            message.starts_with(&format!("{setting}:")),
            "{name}: the message names {setting}: {message}"
        );
        assert_eq!(report[0]["kpis"]["agent_digest_missing"], 1, "{name}");
    }

    // Both missing: one finding for each setting.
    let (code, report) = check(&helper("agent-digest-both", "{}"));
    assert_eq!(code, Some(1));
    let named: Vec<String> = violations(&report[0])
        .into_iter()
        .map(|(r, _, m)| format!("{r} {}", m.split(':').next().unwrap()))
        .collect();
    assert_eq!(
        named,
        [
            "agent_digest_missing parts.helper.package.agent.digest",
            "agent_digest_missing parts.helper.package.runtime",
        ]
    );

    // A runtime image by tag is refused by the rule of every workload image, which names it.
    let (code, report) = check(&helper(
        "agent-digest-runtime-tag",
        &format!("{{agent: {{digest: {DOCUMENT}}}, runtime: {{image: registry.example/agent-runtime:1.4}}}}"),
    ));
    assert_eq!(code, Some(1));
    let v = violations(&report[0]);
    assert_eq!(v.len(), 1, "{v:?}");
    assert_eq!(v[0].0, "image_digest_missing");
    assert!(
        v[0].2.starts_with("parts.helper.package.runtime.image:"),
        "{}",
        v[0].2
    );

    // A runtime by role is the binding's to name by digest: the architecture is valid.
    let (code, report) = check(&helper(
        "agent-digest-runtime-role",
        &format!("{{agent: {{digest: {DOCUMENT}}}, runtime: {{role: agent-runtime}}}}"),
    ));
    assert_eq!(code, Some(0), "{report}");

    // An external agent is never deployed: it names no package.
    let path = scratch("agent-digest-external").join("arch.yaml");
    std::fs::write(
        &path,
        format!("{HEAD}  helper:\n    kind: agent\n    external: true\n"),
    )
    .unwrap();
    let (code, report) = check(path.to_str().unwrap());
    assert_eq!(code, Some(0), "{report}");
}

/// `cloudspec check --json --binding <binding>` on one file: the exit code and the parsed report.
fn check_bound(file: &str, binding: &str) -> (Option<i32>, Value) {
    let run = cloudspec(&["check", "--json", "--binding", binding, file]);
    let report = serde_json::from_slice(&run.stdout).unwrap_or_else(|e| {
        panic!(
            "{e}: {}{}",
            String::from_utf8_lossy(&run.stdout),
            String::from_utf8_lossy(&run.stderr)
        )
    });
    (run.status.code(), report)
}

/// `story:agent-coverage-follow-ups`: with a binding, the check refuses an agent whose runtime,
/// given by role, the binding maps to an image without a digest (`runtime_digest_missing`, the
/// rule generation refuses it by), naming the part and the role; with a digest it passes, and
/// without `--binding` the check is as before.
#[test]
fn the_check_with_a_binding_refuses_a_runtime_role_bound_to_an_image_without_a_digest() {
    let arch = helper(
        "runtime-role-arch",
        &format!("{{agent: {{digest: {DOCUMENT}}}, runtime: {{role: agent-runtime}}}}"),
    );
    let dir = scratch("runtime-role-bindings");
    let bind = |name: &str, image: &str| {
        let path = dir.join(format!("{name}.binding.yaml"));
        std::fs::write(
            &path,
            format!("binding: desk\narchitecture: agents\nroles:\n  agent-runtime:\n    image: {image}\n"),
        )
        .unwrap();
        path.to_string_lossy().into_owned()
    };

    for (name, image) in [
        ("by-tag", "registry.example/agent-runtime:1.4"),
        ("bare", "registry.example/agent-runtime"),
        ("short-digest", "registry.example/agent-runtime@sha256:abc"),
    ] {
        let (code, report) = check_bound(&arch, &bind(name, image));
        assert_eq!(code, Some(1), "{name}: {report}");
        assert_eq!(report[0]["valid"], false, "{name}");
        let v = violations(&report[0]);
        assert_eq!(v.len(), 1, "{name}: the rule alone: {v:?}");
        let (rule, subject, message) = &v[0];
        assert_eq!(rule, "runtime_digest_missing", "{name}");
        assert_eq!(subject, "helper", "{name}: the part");
        assert!(
            message.starts_with("parts.helper.package.runtime.role:")
                && message.contains("role agent-runtime")
                && message.contains(image),
            "{name}: the message names the setting, the role and the image: {message}"
        );
        assert_eq!(report[0]["kpis"]["runtime_digest_missing"], 1, "{name}");
    }

    // With the digest, the binding passes.
    let (code, report) = check_bound(&arch, &bind("digest", RUNTIME));
    assert_eq!(code, Some(0), "{report}");
    assert_eq!(report[0]["valid"], true, "{report}");
    assert_eq!(report[0]["kpis"]["runtime_digest_missing"], 0, "{report}");

    // A role the binding does not map is none of this rule's: generation names it.
    let other = dir.join("other.binding.yaml");
    std::fs::write(&other, "binding: desk\narchitecture: agents\n").unwrap();
    let (code, report) = check_bound(&arch, other.to_str().unwrap());
    assert_eq!(code, Some(0), "{report}");

    // Without --binding the check is as before: valid, the rule not run.
    let (code, report) = check(&arch);
    assert_eq!(code, Some(0), "{report}");
    assert_eq!(report[0]["valid"], true, "{report}");
    assert!(
        report[0]["not_run"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r == "runtime_digest_missing"),
        "{report}"
    );
}
