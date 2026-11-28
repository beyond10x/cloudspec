//! The bundles agenticspec writes at 033f7f9 (`fixtures/agenticspec/{split,operator-ui,jobs,
//! served-names}/`): each translates and generates with its binding under `fixtures/cloudspec/`; a
//! unit's Interface ports are the served ports of its exports; a static UI unit is a frontend
//! served by the image an `image_build` provider built; a scheduled unit carries its cron rule; and
//! an image resolves through the registry the target declares (`architectures/registry.yaml`,
//! hand-written).

use std::path::Path;

use serde_json::Value;

use super::{
    beside, coverage, entry, files, fixtures, fx, generate_with, ok, output, scratch, status_rule,
    translate_variant, translate_yaml, variant_of, yaml_file, G, T,
};

/// The case directory, the bundle's file stem and the binding it generates with.
const BUNDLES: [(&str, &str, &str); 4] = [
    ("split", "workstation.split", "split.registry"),
    ("operator-ui", "workstation.operator-ui", "operator-ui"),
    ("jobs", "scheduled-loops.jobs", "jobs"),
    ("served-names", "workstation.served-names", "served-names"),
];
const SPLIT: &str = "agenticspec/split/workstation.split.yaml";
const UI: &str = "agenticspec/operator-ui/workstation.operator-ui.yaml";
const JOBS: &str = "agenticspec/jobs/scheduled-loops.jobs.yaml";
const SERVED: &str = "agenticspec/served-names/workstation.served-names.yaml";
const AGENT: &str = "agenticspec/agent/agent.bundle.yaml";
const REGISTRY_ARCH: &str = "architectures/registry.yaml";
const REGISTRY_BINDING: &str = "architectures/registry.binding.yaml";
const UI_DIGEST: &str = "sha256:cb944f6b19359b7f896e358a36d7c55ae8c72dc0da8166b02d0c2f9831fb4746";
const BUILT: &str = "registry.example/operator-ui@sha256:0000000000000000000000000000000000000000000000000000000000000003";
const NS: &str = "workstation-operator-ui";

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

fn binding(name: &str) -> String {
    fx(&format!("cloudspec/{name}.binding.yaml"))
}

/// A binding file with `text`, in the scratch directory.
fn binding_file(name: &str, text: &str) -> String {
    let path = scratch(name).join("binding.yaml");
    std::fs::write(&path, text).unwrap();
    path.to_string_lossy().into_owned()
}

fn note(cov: &Value, step: &str, object: &str) -> String {
    entry(cov, step, object)["note"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn image(out: &Path, file: &str) -> String {
    let d = yaml_file(&out.join(file));
    let spec = &d["spec"];
    let pod = if spec.get("jobTemplate").is_some() {
        &spec["jobTemplate"]["spec"]["template"]["spec"]
    } else {
        &spec["template"]["spec"]
    };
    pod["containers"][0]["image"].as_str().unwrap().to_owned()
}

#[test]
fn the_033f7f9_bundles_translate_and_generate_and_match_their_golden_files() {
    for (case, stem, b) in BUNDLES {
        let dir = scratch(&format!("translate-033f7f9-{case}"));
        let out = dir.join(format!("{stem}.yaml"));
        let from = fx(&format!("agenticspec/{case}/{stem}.yaml"));
        ok(&[
            "translate",
            "agenticspec",
            "--from",
            &from,
            "--out",
            out.to_str().unwrap(),
        ]);
        assert_eq!(
            files(&dir),
            files(&fixtures().join(format!("cloudspec/{case}"))),
            "{case}"
        );
        let (run, out) = generate_with(
            &from,
            &format!("generate-033f7f9-{case}"),
            &["--binding", &binding(b)],
        );
        assert_eq!(
            run.status.code(),
            Some(0),
            "{case}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        assert_eq!(
            output(&out),
            output(&fixtures().join(format!("kubernetes/{case}"))),
            "{case}"
        );
        assert_eq!(refusals(&coverage(&beside(&out))), vec![]);
    }
}

#[test]
fn a_static_ui_unit_is_a_frontend_with_a_route_a_forward_and_a_use_port() {
    let arch = yaml_file(&fixtures().join("cloudspec/operator-ui/workstation.operator-ui.yaml"));
    // The binding's name is a unit's name too: the scope is <architecture>-<binding>.
    assert_eq!(arch["parts"][NS]["block"].as_str(), Some("scope"));
    let ui = &arch["parts"]["operator-ui"];
    assert_eq!(ui["kind"].as_str(), Some("frontend"));
    assert_eq!(ui["package"]["kind"].as_str(), Some("web_bundle"));
    assert_eq!(ui["package"]["digest"].as_str(), Some(UI_DIGEST));
    assert_eq!(ui["package"]["archive"].as_str(), Some("operator-ui.tar"));
    assert!(ui.get("image").is_none());
    let route = &ui["route"];
    assert_eq!(
        (
            route["port"].as_u64(),
            route["bind"].as_str(),
            route["path"].as_str()
        ),
        (Some(8080), Some("all"), Some("/"))
    );
    let fwd = &ui["forward"][0];
    assert_eq!(
        (
            fwd["path"].as_str(),
            fwd["to"].as_str(),
            fwd["port"].as_u64()
        ),
        (Some("/api/"), Some("core"), Some(8080))
    );
    let port = &ui["ports"][0];
    assert_eq!(
        (
            port["direction"].as_str(),
            port["kind"].as_str(),
            port["to"].as_str(),
            port["exposed_by"].as_str()
        ),
        (Some("out"), Some("use"), Some("core"), Some("forward"))
    );
    let cov =
        coverage(&fixtures().join("cloudspec/operator-ui/workstation.operator-ui.coverage.json"));
    assert_eq!(
        entry(&cov, T, "units.operator-ui.roles[0]")["to"],
        "parts.operator-ui.kind"
    );
    assert_eq!(
        entry(&cov, T, "ingress[3]")["to"],
        "parts.operator-ui.route"
    );
    assert_eq!(
        entry(&cov, T, "files.operator-ui.tar")["to"],
        "parts.operator-ui.package.digest"
    );
}

#[test]
fn the_ui_unit_with_a_built_digest_writes_its_deployment_service_and_forward() {
    let (run, out) = generate_with(&fx(UI), "ui-built", &["--binding", &binding("operator-ui")]);
    assert_eq!(run.status.code(), Some(0));
    let golden = fixtures().join("kubernetes/operator-ui");
    for f in [
        format!("deployment-{NS}-operator-ui.yaml"),
        format!("service-{NS}-operator-ui.yaml"),
        format!("ingress-{NS}-operator-ui.yaml"),
    ] {
        assert_eq!(
            std::fs::read(out.join(&f)).unwrap(),
            std::fs::read(golden.join(&f)).unwrap(),
            "{f}"
        );
    }
    assert_eq!(
        image(&out, &format!("deployment-{NS}-operator-ui.yaml")),
        BUILT
    );
    let d = yaml_file(&out.join(format!("deployment-{NS}-operator-ui.yaml")));
    let a = &d["spec"]["template"]["metadata"]["annotations"];
    assert_eq!(a["cloudspec/package-digest"].as_str(), Some(UI_DIGEST));
    assert_eq!(
        a["cloudspec/image-build-provider"].as_str(),
        Some("static-builds")
    );
    let ing = yaml_file(&out.join(format!("ingress-{NS}-operator-ui.yaml")));
    let paths = ing["spec"]["rules"][0]["http"]["paths"]
        .as_sequence()
        .unwrap();
    let got: Vec<(&str, &str, u64)> = paths
        .iter()
        .map(|p| {
            (
                p["path"].as_str().unwrap(),
                p["backend"]["service"]["name"].as_str().unwrap(),
                p["backend"]["service"]["port"]["number"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(got, [("/api/", "core", 8080), ("/", "operator-ui", 8080)]);
    let svc = yaml_file(&out.join(format!("service-{NS}-operator-ui.yaml")));
    assert_eq!(svc["spec"]["ports"][0]["port"].as_u64(), Some(8080));
}

#[test]
fn image_build_unprovided_names_the_unit_without_a_built_image() {
    // The workstation binding binds the agent runtime and names no image_build provider.
    let (run, out) = generate_with(
        &fx(UI),
        "ui-unbuilt",
        &["--binding", &fx("cloudspec/workstation.binding.yaml")],
    );
    assert_eq!(run.status.code(), Some(1));
    let cov = coverage(&beside(&out));
    assert_eq!(
        refusals(&cov),
        ["operator-ui", "control-plane-ui", "console"]
            .map(|u| (
                format!("parts.{u}.package"),
                "image_build_unprovided".to_owned()
            ))
            .to_vec()
    );
    assert!(note(&cov, G, "parts.operator-ui.package").contains("workload operator-ui"));
    assert!(files(&out).is_empty(), "no manifest is written");

    // A build_context package without a built image is refused the same way.
    let b = binding_file(
        "build-context-unbuilt",
        "binding: registry\narchitecture: shop\ntarget:\n  registry: registry.example:5000/shop\n",
    );
    let (run, out) = generate_with(
        &fx(REGISTRY_ARCH),
        "build-context-unbuilt-out",
        &["--binding", &b],
    );
    assert_eq!(run.status.code(), Some(1));
    let cov = coverage(&beside(&out));
    assert_eq!(
        refusals(&cov),
        vec![(
            "parts.worker.package".to_owned(),
            "image_build_unprovided".to_owned()
        )]
    );
    assert!(note(&cov, G, "parts.worker.package").contains("workload worker"));
}

#[test]
fn a_scheduled_unit_carries_its_cron_rule_and_schedule_not_cron_names_one_without() {
    let arch = yaml_file(&fixtures().join("cloudspec/jobs/scheduled-loops.jobs.yaml"));
    let sweeper = &arch["parts"]["sweeper"];
    assert_eq!(sweeper["shape"].as_str(), Some("schedule"));
    assert_eq!(sweeper["calendar"].as_str(), Some("0 2 * * *"));
    let cron = yaml_file(&fixtures().join("kubernetes/jobs/cronjob-jobs-sweeper.yaml"));
    assert_eq!(cron["spec"]["schedule"].as_str(), Some("0 2 * * *"));
    let cov = coverage(&fixtures().join("kubernetes/jobs.coverage.json"));
    assert_eq!(
        entry(&cov, T, "units.sweeper.clock")["status"],
        "mapped_with_loss"
    );

    let unit = "  - agent-runtime\n  schedule: 0 2 * * *\n";
    for (name, to, says) in [
        ("no-cron", "  - agent-runtime\n", "no `schedule`"),
        (
            "not-cron",
            "  - agent-runtime\n  schedule: every 24h\n",
            "not a cron rule",
        ),
    ] {
        let b = variant_of(JOBS, &format!("schedule-{name}"), unit, to);
        let (code, cov, arch) = translate_variant(&b);
        assert_eq!(code, Some(1), "{name}");
        assert!(arch.is_none());
        assert_eq!(
            refusals(&cov),
            vec![(
                "units.sweeper.schedule".to_owned(),
                "schedule_not_cron".to_owned()
            )],
            "{name}"
        );
        let n = note(&cov, T, "units.sweeper.schedule");
        assert!(
            n.contains("unit sweeper") && n.contains(says),
            "{name}: {n}"
        );
    }
}

#[test]
fn the_older_runtimes_agent_key_is_refused_by_name() {
    let top = "runtimes:\n  agent-runtime:\n";
    let b = variant_of(AGENT, "runtimes-agent-top", top, "runtimes:\n  agent:\n");
    let (code, cov, arch) = translate_variant(&b);
    assert_eq!(code, Some(1));
    assert!(arch.is_none());
    assert_eq!(
        refusals(&cov),
        vec![(
            "runtimes.agent".to_owned(),
            "runtime_role_renamed".to_owned()
        )]
    );
    assert!(note(&cov, T, "runtimes.agent").contains("runtimes.agent-runtime"));

    let b = variant_of(
        AGENT,
        "runtimes-agent-binding",
        "    runtimes:\n      agent-runtime:\n",
        "    runtimes:\n      agent:\n",
    );
    let (code, cov, _) = translate_variant(&b);
    assert_eq!(code, Some(1));
    assert_eq!(
        refusals(&cov),
        vec![(
            "binding.document.runtimes.agent".to_owned(),
            "runtime_role_renamed".to_owned()
        )]
    );
}

#[test]
fn a_frontend_with_an_unknown_upstream_or_code_kind_or_archive_digest_is_refused() {
    for (name, from, to, object, rule) in [
        (
            "upstream-unknown",
            "    port: 8080\n    unit: core\n",
            "    port: 8080\n    unit: nowhere\n",
            "units.operator-ui.upstream",
            "upstream_unknown",
        ),
        (
            "code-kind",
            "    kind: static\n",
            "    kind: wasm\n",
            "units.operator-ui.code.kind",
            "code_kind",
        ),
        (
            "archive-digest",
            "746\n    size: 325120",
            "747\n    size: 325120",
            "files.operator-ui.tar",
            "archive_digest_mismatch",
        ),
    ] {
        let b = variant_of(UI, name, from, to);
        let (code, cov, _) = translate_variant(&b);
        assert_eq!(code, Some(1), "{name}");
        assert!(
            refusals(&cov).contains(&(object.to_owned(), rule.to_owned())),
            "{name}: {:?}",
            refusals(&cov)
        );
    }
}

#[test]
fn an_image_need_resolves_through_the_target_registry_or_the_local_form() {
    let out = fixtures().join("kubernetes/registry");
    assert_eq!(
        image(&out, "deployment-shop-api.yaml"),
        "registry.example:5000/shop/shop-api@sha256:1111111111111111111111111111111111111111111111111111111111111111"
    );
    assert_eq!(
        image(&out, "deployment-shop-worker.yaml"),
        "registry.example:5000/shop/shop-worker@sha256:3333333333333333333333333333333333333333333333333333333333333333"
    );
    let cov = coverage(&beside(&out));
    assert_eq!(
        status_rule(entry(&cov, G, "parts.api.needs[0]")),
        (Some("mapped"), None)
    );

    // The same fixture with target.images: local writes the local form, name:tag.
    let text = std::fs::read_to_string(fx(REGISTRY_BINDING)).unwrap();
    let local = binding_file(
        "registry-local",
        &text.replace(
            "  registry: registry.example:5000/shop\n",
            "  images: local\n",
        ),
    );
    let (run, o) = generate_with(
        &fx(REGISTRY_ARCH),
        "registry-local-out",
        &["--binding", &local],
    );
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(image(&o, "deployment-shop-api.yaml"), "shop-api:1.0");
    let d = yaml_file(&o.join("deployment-shop-api.yaml"));
    assert_eq!(
        d["spec"]["template"]["spec"]["containers"][0]["imagePullPolicy"].as_str(),
        Some("Never")
    );

    // With neither a registry nor the local form the need is unbound.
    let none = binding_file(
        "registry-none",
        &text.replace("target:\n  registry: registry.example:5000/shop\n", ""),
    );
    let (run, o) = generate_with(
        &fx(REGISTRY_ARCH),
        "registry-none-out",
        &["--binding", &none],
    );
    assert_eq!(run.status.code(), Some(1));
    let cov = coverage(&beside(&o));
    assert_eq!(
        refusals(&cov),
        vec![(
            "parts.api.needs[0]".to_owned(),
            "registry_unbound".to_owned()
        )]
    );
    let n = note(&cov, G, "parts.api.needs[0]");
    assert!(n.contains("workload api") && n.contains("needs[0]"), "{n}");
    assert!(files(&o).is_empty(), "no manifest");
}

#[test]
fn a_bundle_image_with_a_registry_host_is_mapped_with_loss_and_the_host_dropped() {
    let out = fixtures().join("kubernetes/split");
    assert_eq!(
        image(&out, "deployment-split-core.yaml"),
        "registry.example:5000/workstation/agenticspec-core@sha256:0000000000000000000000000000000000000000000000000000000000000001"
    );
    let cov = coverage(&beside(&out));
    let e = entry(&cov, G, "parts.core.image");
    assert_eq!(e["status"], "mapped_with_loss");
    assert!(e["note"]
        .as_str()
        .unwrap()
        .starts_with("registry host registry.example dropped"));

    // The same bundle with target.images: local keeps the local name:tag form.
    let local = binding_file(
        "split-local",
        &std::fs::read_to_string(binding("split.registry"))
            .unwrap()
            .replace(
                "  registry: registry.example:5000/workstation\n",
                "  images: local\n",
            ),
    );
    let (run, o) = generate_with(
        &fx(SPLIT),
        "split-local-out",
        &["--binding", &local, "--image-tag", "core=dev"],
    );
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(
        image(&o, "deployment-split-core.yaml"),
        "registry.example/agenticspec-core:dev"
    );
}

#[test]
fn the_control_plane_ui_and_a_consumer_ui_are_frontends_on_the_ports_the_binding_gives() {
    let arch = yaml_file(&fixtures().join("cloudspec/operator-ui/workstation.operator-ui.yaml"));
    let cov =
        coverage(&fixtures().join("cloudspec/operator-ui/workstation.operator-ui.coverage.json"));
    for (unit, key, port, archive) in [
        (
            "control-plane-ui",
            "control-plane",
            8090,
            "control-plane-ui.tar",
        ),
        ("console", "console", 8091, "console.tar"),
    ] {
        let ui = &arch["parts"][unit];
        assert_eq!(ui["kind"].as_str(), Some("frontend"), "{unit}");
        assert_eq!(ui["package"]["archive"].as_str(), Some(archive), "{unit}");
        let route = &ui["route"];
        assert_eq!(
            (
                route["port"].as_u64(),
                route["bind"].as_str(),
                route["protocol"].as_str()
            ),
            (Some(port), Some("loopback"), Some("ui")),
            "{unit}: the port of binding.document.ui.{key}, loopback by agenticspec's default"
        );
        assert_eq!(ui["forward"][0]["to"].as_str(), Some("core"), "{unit}");
        assert_eq!(
            entry(&cov, T, &format!("binding.document.ui.{key}.port"))["to"],
            format!("parts.{unit}.route")
        );
        assert_eq!(
            entry(&cov, T, &format!("units.{unit}.roles[0]"))["to"],
            format!("parts.{unit}.kind")
        );
    }
    let gen = coverage(&fixtures().join("kubernetes/operator-ui.coverage.json"));
    assert_eq!(
        status_rule(entry(&gen, G, "parts.console.route")),
        (Some("mapped_with_loss"), None),
        "a loopback route has no Ingress"
    );

    // Without the binding's port a UI that serves no export has no route.
    let b = variant_of(
        UI,
        "ui-no-port",
        "      control-plane:\n        port: 8090\n",
        "      control-plane: {}\n",
    );
    let (code, cov, _) = translate_variant(&b);
    assert_eq!(code, Some(1));
    assert_eq!(
        refusals(&cov),
        vec![(
            "units.control-plane-ui.ingress".to_owned(),
            "route_form".to_owned()
        )]
    );
}

#[test]
fn a_unit_image_of_the_binding_is_the_image_of_its_workload() {
    let own = "sha256:00000000000000000000000000000000000000000000000000000000000000aa";
    let one = "sha256:0000000000000000000000000000000000000000000000000000000000000001";
    let text = std::fs::read_to_string(fx(SPLIT)).unwrap();
    // The gateway's part names an image of its own, and the gateway unit runs it.
    let gw_part = format!(
        "          to: model\n        env:\n          ALLOWED_HOSTS: gateway.agents.svc,localhost\n          MODEL_CREDENTIAL:\n            secret: model-api-key\n          PORT: 8081\n        image:\n          digest: {one}\n"
    );
    assert!(
        text.contains(&gw_part),
        "the split bundle names the gateway's image"
    );
    let gw_unit = format!("  code:\n    runtime: registry.example/agenticspec-core@{one}\n  config:\n    args:\n    - --log-format");
    assert!(text.contains(&gw_unit), "the gateway unit's code.runtime");
    let changed = text
        .replace(&gw_part, &gw_part.replace(one, own))
        .replace(&gw_unit, &gw_unit.replace(one, own));
    let path = scratch("unit-image-own").join("bundle.yaml");
    std::fs::write(&path, &changed).unwrap();
    let (code, cov, arch) = translate_variant(path.to_str().unwrap());
    assert_eq!(code, Some(0), "{:?}", refusals(&cov));
    let arch = translate_yaml(arch);
    let parts = &arch["parts"];
    assert_eq!(
        parts["gateway"]["image"].as_str(),
        Some(format!("registry.example/agenticspec-core@{own}").as_str())
    );
    assert_eq!(
        parts["core"]["image"].as_str(),
        Some(format!("registry.example/agenticspec-core@{one}").as_str()),
        "the core unit keeps its own image"
    );
    assert_eq!(
        entry(&cov, T, "binding.document.parts.gateway.image")["to"],
        "parts.gateway.image"
    );

    // The binding names another image than the unit runs: refused by name.
    let mismatch = text.replace(&gw_part, &gw_part.replace(one, own));
    let path = scratch("unit-image-mismatch").join("bundle.yaml");
    std::fs::write(&path, &mismatch).unwrap();
    let (code, cov, _) = translate_variant(path.to_str().unwrap());
    assert_eq!(code, Some(1));
    assert_eq!(
        refusals(&cov),
        vec![(
            "binding.document.parts.gateway.image".to_owned(),
            "unit_image_mismatch".to_owned()
        )]
    );
}

fn seq_of(v: &serde_norway::Value) -> impl Iterator<Item = &serde_norway::Value> {
    v.as_sequence().into_iter().flatten()
}

/// The Interface port `architecture.read` of the core unit as agenticspec 033f7f9 writes it.
const READ_PORT: &str = "  - instances: 1\n    part: control\n    port: architecture.read\n    settings:\n      ingress: operator\n      protocol: http\n";

#[test]
fn an_interface_port_is_the_served_port_of_the_export_it_names() {
    // The jobs bundle binds its exports to loopback with no port: nothing is served.
    for (case, stem, first, on_port) in [
        ("split", "workstation.split", 1, true),
        ("operator-ui", "workstation.operator-ui", 1, true),
        ("jobs", "scheduled-loops.jobs", 2, false),
    ] {
        let dir = scratch(&format!("interface-{case}"));
        let out = dir.join("a.yaml");
        ok(&[
            "translate",
            "agenticspec",
            "--from",
            &fx(&format!("agenticspec/{case}/{stem}.yaml")),
            "--out",
            out.to_str().unwrap(),
        ]);
        let arch = yaml_file(&out);
        let served = &arch["parts"]["core"]["ports"];
        let k = seq_of(served).position(|p| p["port"].as_u64() == Some(8080));
        assert_eq!(k.is_some(), on_port, "{case}");
        if let Some(k) = k {
            assert_eq!(served[k]["name"].as_str(), Some("operator"), "{case}");
        }
        let cov = coverage(&dir.join("a.coverage.json"));
        for (i, (port, protocol)) in [
            ("architecture.actions", "http"),
            ("architecture.command", "http"),
            ("architecture.describe", "http"),
            ("architecture.feed", "event_stream"),
            ("architecture.read", "http"),
        ]
        .into_iter()
        .enumerate()
        {
            let obj = format!("units.core.ports[{}]", first + i);
            let e = entry(&cov, T, &obj);
            let n = e["note"].as_str().unwrap();
            assert!(
                n.starts_with(port) && n.contains(&format!("export operator.{protocol}")),
                "{case} {obj}: {n}"
            );
            match k {
                Some(k) => {
                    assert_eq!(status_rule(e), (Some("mapped"), None), "{case} {obj}");
                    assert_eq!(e["to"], format!("parts.core.ports[{k}]"), "{case} {obj}");
                }
                None => {
                    assert_eq!(
                        status_rule(e),
                        (Some("mapped_with_loss"), None),
                        "{case} {obj}"
                    );
                    assert!(n.contains("loopback with no port"), "{case} {obj}: {n}");
                }
            }
        }
        // A port of another kind stays a protocol port of the package.
        assert_eq!(
            entry(&cov, T, &format!("units.core.ports[{}]", first - 1))["status"],
            "mapped_with_loss",
            "{case}"
        );
    }
}

#[test]
fn unit_ports_that_disagree_with_the_ingress_entries_are_refused_by_name() {
    let lacks = (
        "units.core.ports".to_owned(),
        "unit_ports_mismatch".to_owned(),
    );
    let gains = (
        "units.core.ports[5]".to_owned(),
        "unit_ports_mismatch".to_owned(),
    );
    for (name, to, want, says) in [
        // The port names an export of another ingress, of another part, of another protocol.
        (
            "other-ingress",
            READ_PORT.replace("ingress: operator", "ingress: metrics"),
            vec![gains.clone(), lacks.clone()],
            "export metrics.http",
        ),
        (
            "other-part",
            READ_PORT.replace("part: control", "part: chat"),
            vec![gains.clone(), lacks.clone()],
            "part chat",
        ),
        (
            "other-protocol",
            READ_PORT.replace("protocol: http", "protocol: ui"),
            vec![gains.clone(), lacks.clone()],
            "export operator.ui",
        ),
        // The port its ingress entry gives is not listed.
        (
            "lost",
            String::new(),
            vec![lacks.clone()],
            "lacks the Interface port architecture.read",
        ),
    ] {
        let b = variant_of(UI, &format!("ports-{name}"), READ_PORT, &to);
        let (code, cov, arch) = translate_variant(&b);
        assert_eq!(code, Some(1), "{name}");
        assert!(arch.is_none(), "{name}");
        assert_eq!(refusals(&cov), want, "{name}");
        let notes: Vec<String> = cov["steps"][0]["entries"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["rule"] == "unit_ports_mismatch")
            .map(|e| e["note"].as_str().unwrap().to_owned())
            .collect();
        assert!(notes.iter().any(|n| n.contains(says)), "{name}: {notes:?}");
        assert!(
            notes.iter().all(|n| n.contains("unit core")),
            "{name}: {notes:?}"
        );
    }

    // A bundle that lists no Interface port at all is of an older agenticspec: its ingress
    // entries give none, and it translates as before.
    let text = std::fs::read_to_string(fx(UI)).unwrap();
    let mut older = text.clone();
    for port in ["actions", "command", "describe", "feed", "read"] {
        let protocol = if port == "feed" {
            "event_stream"
        } else {
            "http"
        };
        let block = format!(
            "  - instances: 1\n    part: control\n    port: architecture.{port}\n    settings:\n      ingress: operator\n      protocol: {protocol}\n"
        );
        assert!(older.contains(&block), "{port}");
        older = older.replacen(&block, "", 1);
    }
    let path = scratch("ports-older").join("bundle.yaml");
    std::fs::write(&path, older).unwrap();
    let (code, cov, _) = translate_variant(path.to_str().unwrap());
    assert_eq!(code, Some(0), "{:?}", refusals(&cov));
}

#[test]
fn an_upstream_secret_is_refused_and_another_upstream_member_listed_as_not_read() {
    let up = "  upstream:\n    path: /api/\n    port: 8080\n    unit: core\n";
    let b = variant_of(
        UI,
        "upstream-secret",
        up,
        "  upstream:\n    path: /api/\n    port: 8080\n    secret: ui-token\n    unit: core\n",
    );
    let (code, cov, arch) = translate_variant(&b);
    assert_eq!(code, Some(1));
    assert!(arch.is_none());
    assert_eq!(
        refusals(&cov),
        vec![(
            "units.operator-ui.upstream.secret".to_owned(),
            "upstream_secret_unsupported".to_owned()
        )]
    );
    let n = note(&cov, T, "units.operator-ui.upstream.secret");
    assert!(
        n.contains("ui-token") && n.contains("core") && n.contains("forward"),
        "{n}"
    );

    let b = variant_of(
        UI,
        "upstream-other",
        up,
        "  upstream:\n    mode: proxy\n    path: /api/\n    port: 8080\n    unit: core\n",
    );
    let (code, cov, _) = translate_variant(&b);
    assert_eq!(code, Some(0), "{:?}", refusals(&cov));
    assert_eq!(
        status_rule(entry(&cov, T, "units.operator-ui.upstream.mode")),
        (Some("mapped_with_loss"), None)
    );
}

#[test]
fn a_served_names_value_is_the_text_agenticspec_filled_in() {
    let names = "core:8080,core:9090";
    let bundle = yaml_file(Path::new(&fx(SERVED)));
    assert_eq!(
        bundle["binding"]["document"]["parts"]["chat"]["env"]["ALLOWED_HOSTS"]["served_names"]
            .as_str(),
        Some("host_port"),
        "the binding asks for the served names"
    );
    let core = seq_of(&bundle["units"])
        .find(|u| u["name"].as_str() == Some("core"))
        .unwrap();
    assert_eq!(
        core["config"]["env"]["ALLOWED_HOSTS"].as_str(),
        Some(names),
        "agenticspec filled them in"
    );
    let dir = scratch("served-names");
    let out = dir.join("a.yaml");
    ok(&[
        "translate",
        "agenticspec",
        "--from",
        &fx(SERVED),
        "--out",
        out.to_str().unwrap(),
    ]);
    let arch = yaml_file(&out);
    assert_eq!(
        arch["parts"]["core"]["environment"]["ALLOWED_HOSTS"].as_str(),
        Some(names)
    );
    let cov = coverage(&dir.join("a.coverage.json"));
    let e = entry(&cov, T, "units.core.config.env.ALLOWED_HOSTS");
    assert_eq!(status_rule(e), (Some("mapped"), None));
    assert_eq!(e["to"], "parts.core.environment.ALLOWED_HOSTS");
    let n = e["note"].as_str().unwrap();
    assert!(
        n.contains("{served_names: host_port}")
            && n.contains("binding.document.parts.chat.env.ALLOWED_HOSTS"),
        "{n}"
    );
    // A text the binding gives as it is keeps the plain note.
    assert_eq!(
        entry(&cov, T, "units.gateway.config.env.ALLOWED_HOSTS")["note"],
        "a text"
    );
    let d =
        yaml_file(&fixtures().join("kubernetes/served-names/deployment-served-names-core.yaml"));
    let env = seq_of(&d["spec"]["template"]["spec"]["containers"][0]["env"])
        .find(|v| v["name"].as_str() == Some("ALLOWED_HOSTS"))
        .expect("ALLOWED_HOSTS");
    assert_eq!(env["value"].as_str(), Some(names));
}
