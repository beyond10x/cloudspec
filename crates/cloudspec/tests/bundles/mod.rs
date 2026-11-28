//! The bundles agenticspec writes at 277e0e5 (`fixtures/agenticspec/{split,operator-ui,jobs}/`):
//! each translates and generates with its binding under `fixtures/cloudspec/`; a static UI unit is
//! a frontend served by the image an `image_build` provider built; a scheduled unit carries its
//! cron rule; and an image resolves through the registry the target declares
//! (`architectures/registry.yaml`, hand-written).

use std::path::Path;

use serde_json::Value;

use super::{
    coverage, entry, files, fixtures, fx, generate_with, ok, scratch, status_rule,
    translate_variant, translate_yaml, variant_of, yaml_file, G, T,
};

/// The case directory, the bundle's file stem and the binding it generates with.
const BUNDLES: [(&str, &str, &str); 3] = [
    ("split", "workstation.split", "split.registry"),
    ("operator-ui", "workstation.operator-ui", "operator-ui"),
    ("jobs", "scheduled-loops.jobs", "jobs"),
];
const SPLIT: &str = "agenticspec/split/workstation.split.yaml";
const UI: &str = "agenticspec/operator-ui/workstation.operator-ui.yaml";
const JOBS: &str = "agenticspec/jobs/scheduled-loops.jobs.yaml";
const AGENT: &str = "agenticspec/agent/agent.bundle.yaml";
const REGISTRY_ARCH: &str = "architectures/registry.yaml";
const REGISTRY_BINDING: &str = "architectures/registry.binding.yaml";
const UI_DIGEST: &str = "sha256:6c4d036789da7ae83303d773e60b6b84aebea56e969c6ec689654fa88eb47202";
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
fn the_277e0e5_bundles_translate_and_generate_and_match_their_golden_files() {
    for (case, stem, b) in BUNDLES {
        let dir = scratch(&format!("translate-277e0e5-{case}"));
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
            &format!("generate-277e0e5-{case}"),
            &["--binding", &binding(b)],
        );
        assert_eq!(
            run.status.code(),
            Some(0),
            "{case}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        assert_eq!(
            files(&out),
            files(&fixtures().join(format!("kubernetes/{case}"))),
            "{case}"
        );
        assert_eq!(refusals(&coverage(&out.join("coverage.json"))), vec![]);
    }
}

#[test]
fn a_unit_configuration_is_listed_as_a_loss_never_dropped_silently() {
    for case in ["split", "operator-ui"] {
        let stem = BUNDLES.iter().find(|b| b.0 == case).unwrap().1;
        let cov = coverage(&fixtures().join(format!("cloudspec/{case}/{stem}.coverage.json")));
        let e = entry(&cov, T, "units.gateway.config");
        assert_eq!(status_rule(e), (Some("mapped_with_loss"), None), "{case}");
        let note = e["note"].as_str().unwrap();
        for word in ["env", "args", "secret"] {
            assert!(note.contains(word), "{case}: the note names {word}: {note}");
        }
    }
    let cov = coverage(&fixtures().join("cloudspec/jobs/scheduled-loops.jobs.coverage.json"));
    let configured = cov["steps"][0]["entries"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["object"].as_str().unwrap().ends_with(".config"))
        .count();
    assert_eq!(configured, 0, "a unit without config has no entry");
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
    let cov = coverage(&out.join("coverage.json"));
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
    assert_eq!(files(&out).len(), 1, "only coverage.json is written");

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
    let cov = coverage(&out.join("coverage.json"));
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
    let cov = coverage(&fixtures().join("kubernetes/jobs/coverage.json"));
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
            "202\n    size: 323072",
            "203\n    size: 323072",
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
    let cov = coverage(&out.join("coverage.json"));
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
    let cov = coverage(&o.join("coverage.json"));
    assert_eq!(
        refusals(&cov),
        vec![(
            "parts.api.needs[0]".to_owned(),
            "registry_unbound".to_owned()
        )]
    );
    let n = note(&cov, G, "parts.api.needs[0]");
    assert!(n.contains("workload api") && n.contains("needs[0]"), "{n}");
    assert_eq!(files(&o).len(), 1);
}

#[test]
fn a_bundle_image_with_a_registry_host_is_mapped_with_loss_and_the_host_dropped() {
    let out = fixtures().join("kubernetes/split");
    assert_eq!(
        image(&out, "deployment-split-core.yaml"),
        "registry.example:5000/workstation/agenticspec-core@sha256:0000000000000000000000000000000000000000000000000000000000000001"
    );
    let cov = coverage(&out.join("coverage.json"));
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
    let gen = coverage(&fixtures().join("kubernetes/operator-ui/coverage.json"));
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
