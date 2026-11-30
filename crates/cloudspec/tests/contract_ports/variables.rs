//! The address a linked caller gets (`docs/layers/composition.md` § Addresses of contract ports):
//! `<PORT>_ADDRESS=<host>:<port>` on the caller, `PORT` the link's `from_port` upper-cased with
//! `-` as `_`, for a contract in port of a part of the architecture, an `ess_system`'s in port
//! and an external part reached at an address; refused by name when the name is no variable
//! name or two ports give one, and when the part declares the variable itself
//! (`environment_reserved`). `check kubernetes --declared` holds the set: the variable is a text
//! of the generator, no secret, and the far port's Service is an object the architecture needs.

use std::path::Path;

use serde_norway::Value as Y;

use super::{entries, refused, run, yaml, ARCH};
use crate::{cloudspec, fx, scratch};

/// The environment of the one container of the Deployment of `part` in scope `shop`, as
/// `(name, value)`; a variable from a secret as its secret's name.
fn env(out: &Path, part: &str) -> Vec<(String, String)> {
    let d = yaml(&out.join(format!("deployment-shop-{part}.yaml")));
    env_of(&d)
}

fn env_of(d: &Y) -> Vec<(String, String)> {
    d["spec"]["template"]["spec"]["containers"][0]["env"]
        .as_sequence()
        .map(|s| {
            s.iter()
                .map(|e| {
                    (
                        e["name"].as_str().unwrap_or_default().to_owned(),
                        e["value"].as_str().unwrap_or_default().to_owned(),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

/// `ARCH` with the back's port on 9000, and the extra out ports and parts of each test.
fn arch(back: &str, front_ports: &str, parts: &str, links: &str) -> String {
    ARCH.replace("BACK_PORT", back)
        .replace(
            "    - {name: models, direction: out, kind: use, contract: model_endpoint/1}\n",
            &format!(
                "    - {{name: models, direction: out, kind: use, contract: model_endpoint/1}}\n{front_ports}"
            ),
        )
        .replace("links:\n", &format!("{parts}links:\n{links}"))
}

fn notes(cov: &serde_json::Value, object: &str) -> Vec<String> {
    entries(cov, object)
        .iter()
        .map(|e| {
            format!(
                "{} {}",
                e["status"].as_str().unwrap_or_default(),
                e["note"].as_str().unwrap_or_default()
            )
        })
        .collect()
}

#[test]
fn a_linked_caller_gets_the_address_of_the_far_port_as_a_variable() {
    let (r, out, cov) = run("linked", &arch(", tcp: 9000", "", "", ""), None);
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    assert!(
        env(&out, "front").contains(&("MODELS_ADDRESS".into(), "back.shop.svc:9000".into())),
        "{:?}",
        env(&out, "front")
    );
    let n = notes(&cov, "parts.front.ports[1]");
    assert!(
        n.iter()
            .any(|x| x.starts_with("mapped") && x.contains("MODELS_ADDRESS=back.shop.svc:9000")),
        "{n:?}"
    );
    // The far part gets no variable of its own: it links to nothing.
    assert!(env(&out, "back").is_empty(), "{:?}", env(&out, "back"));
}

#[test]
fn the_address_names_the_published_number_callers_name() {
    let (r, out, _) = run(
        "published",
        &arch(", tcp: 9000, published: 80", "", "", ""),
        None,
    );
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    assert!(env(&out, "front").contains(&("MODELS_ADDRESS".into(), "back.shop.svc:80".into())));
    let svc = yaml(&out.join("service-shop-back.yaml"));
    assert_eq!(svc["spec"]["ports"][0]["port"].as_u64(), Some(80));
    assert_eq!(svc["spec"]["ports"][0]["targetPort"].as_u64(), Some(9000));
}

#[test]
fn a_caller_of_an_ess_system_gets_the_port_its_runtime_serves() {
    let out = scratch("ess").join("out");
    let r = cloudspec(&[
        "generate",
        "kubernetes",
        "--from",
        &fx("architectures/ess-system.yaml"),
        "--binding",
        &fx("ess/directory.binding.yaml"),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let d = yaml(&out.join("deployment-ci-worker.yaml"));
    assert!(
        env_of(&d).contains(&("JOBS_ADDRESS".into(), "pool.ci.svc:8080".into())),
        "{:?}",
        env_of(&d)
    );
}

/// The parts and links of an out port `hosted` of the front to an external `provider` reached
/// as `reach`.
fn external(reach: &str) -> String {
    arch(
        ", tcp: 9000",
        "    - {name: hosted, direction: out, kind: need, contract: model_endpoint/1}\n",
        &format!("  provider:\n    kind: model_endpoint\n    external: true\n{reach}"),
        "- {from: front, to: provider, carries: model_endpoint.invoke, from_port: hosted}\n",
    )
}

#[test]
fn an_out_port_to_an_external_part_gets_the_address_its_reach_writes() {
    let (r, out, _) = run(
        "reach",
        &external("    reach: {address: 'models.provider.example:443'}\n"),
        None,
    );
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    assert!(
        env(&out, "front").contains(&(
            "HOSTED_ADDRESS".into(),
            "models.provider.example:443".into()
        )),
        "{:?}",
        env(&out, "front")
    );
}

#[test]
fn an_external_part_with_no_single_address_gives_no_variable_with_loss() {
    for (name, reach, why) in [
        ("none", "", "has no reach"),
        (
            "cidr",
            "    reach: {address: 198.51.100.0/24}\n",
            "no single host",
        ),
    ] {
        let (r, out, cov) = run(name, &external(reach), None);
        assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
        assert!(
            env(&out, "front")
                .iter()
                .all(|(k, _)| k != "HOSTED_ADDRESS"),
            "{name}: {:?}",
            env(&out, "front")
        );
        let n = notes(&cov, "parts.front.ports[2]");
        assert!(
            n.iter()
                .any(|x| x.starts_with("mapped_with_loss") && x.contains(why)),
            "{name}: {n:?}"
        );
    }
}

#[test]
fn a_declared_variable_of_the_address_name_is_refused_by_name() {
    let text = arch(", tcp: 9000", "", "", "").replace(
        "    isolation: container\n    ports:\n    - {name: api,",
        "    isolation: container\n    environment: {MODELS_ADDRESS: elsewhere}\n    ports:\n    - {name: api,",
    );
    assert!(text.contains("MODELS_ADDRESS: elsewhere"));
    let (r, _, cov) = run("declared", &text, None);
    assert_eq!(r.status.code(), Some(1));
    let refused = refused(&cov);
    assert!(
        refused.contains(&(
            "parts.front.environment.MODELS_ADDRESS".into(),
            "environment_reserved".into()
        )),
        "{refused:?}"
    );
}

#[test]
fn an_out_port_whose_name_makes_no_variable_name_is_refused_by_name() {
    // `models.v1` makes no variable name; `up-stream` and `up_stream` make one name twice.
    let text = arch(
        ", tcp: 9000",
        "    - {name: models.v1, direction: out, kind: use, contract: model_endpoint/1}\n    - {name: up-stream, direction: out, kind: use, contract: model_endpoint/1}\n    - {name: up_stream, direction: out, kind: use, contract: model_endpoint/1}\n",
        "",
        "- {from: front, to: back, carries: model_endpoint/1, from_port: models.v1, to_port: models}\n- {from: front, to: back, carries: model_endpoint/1, from_port: up-stream, to_port: models}\n- {from: front, to: back, carries: model_endpoint/1, from_port: up_stream, to_port: models}\n",
    );
    let (r, _, cov) = run("names", &text, None);
    assert_eq!(r.status.code(), Some(1));
    let refused = refused(&cov);
    for obj in ["parts.front.ports[2]", "parts.front.ports[4]"] {
        assert!(
            refused.contains(&(obj.into(), "address_variable_form".into())),
            "{obj}: {refused:?}"
        );
    }
    assert!(
        !refused.contains(&(
            "parts.front.ports[3]".into(),
            "address_variable_form".into()
        )),
        "{refused:?}"
    );
}

#[test]
fn check_kubernetes_declared_holds_the_set_and_needs_the_far_ports_service() {
    let dir = scratch("declared-check");
    let arch_file = dir.join("ports.yaml");
    std::fs::write(&arch_file, arch(", tcp: 9000", "", "", "")).unwrap();
    let (r, out, _) = run("declared-check-gen", &arch(", tcp: 9000", "", "", ""), None);
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let check = |d: &Path| {
        cloudspec(&[
            "check",
            "kubernetes",
            "--dir",
            d.to_str().unwrap(),
            "--declared",
            arch_file.to_str().unwrap(),
        ])
    };
    let ok = check(&out);
    assert!(
        ok.status.success(),
        "{}{}",
        String::from_utf8_lossy(&ok.stdout),
        String::from_utf8_lossy(&ok.stderr)
    );
    std::fs::remove_file(out.join("service-shop-back.yaml")).unwrap();
    let missing = check(&out);
    assert_eq!(missing.status.code(), Some(1));
    let report: serde_json::Value = serde_json::from_slice(&missing.stdout).unwrap();
    let found = report["violations"].as_array().is_some_and(|v| {
        v.iter()
            .any(|x| x["rule"] == "object_missing" && x["part"] == "back" && x["kind"] == "Service")
    });
    assert!(found, "{report}");
}
