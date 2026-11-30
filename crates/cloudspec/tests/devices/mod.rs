//! Devices and the local model runtime (`docs/layers/workloads.md` § Devices, `docs/layers/hosts.md`
//! § A local model runtime): a service or a process may ask for devices of its node,
//! `devices: [{kind: gpu | accelerator, count: <n>, memory?: <size>, optional?: false}]`
//! (`cloud.inventory.Device`); the format table names the need `devices`; the check refuses an
//! unknown kind (`device_kind_unknown`) and a count below 1 (`device_count_invalid`);
//! `generate kubernetes` writes a device as a resource limit named by the binding
//! (`devices.<kind>.resource`, `device_resource_unbound` without one), `generate systemd` refuses
//! it by the port it does not serve (`port_not_served`, port `devices`) and `generate weft` passes
//! it through. `architectures/model-gateway-host.yaml` runs a local model runtime `local-models`
//! beside the hosted provider, each an upstream need of the gateway with its routes. `translate
//! agenticspec` writes a unit's `claims.accelerators` as `devices: [{kind: accelerator, count}]`
//! on its service (`fixtures/agenticspec/accelerator/`, a model unit, end to end).

use serde_json::Value;

use super::{
    beside, cloudspec, coverage, entry, files, fixtures, fx, generate_with, ok, output, scratch,
    translate_variant, variant_many, variant_of, yaml_file, G, T,
};

const MINIMAL: &str = "architectures/minimal.yaml";
const HOST: &str = "architectures/model-gateway-host.yaml";
const TARGET: &str = "architectures/model-gateway.yaml";
const PROGRAMS: &str = "weft/model-gateway-host.binding.yaml";
const CONTRACT: &str = "credential_pool.contract.yaml";
const API_PORTS: &str = "    ports:\n    - 8080\n";
const ACCELERATOR: &str = "agenticspec/accelerator/accelerator.bundle.yaml";
const ACCELERATOR_BINDING: &str = "cloudspec/accelerator.binding.yaml";
const CLAIMED: &str = "units.model.claims.accelerators";
const SEVENS: &str = "sha256:7777777777777777777777777777777777777777777777777777777777777777";
/// The image the accelerator bundle binds to role model-server (a local image by tag and digest).
const SERVER_IMAGE: &str =
    "model:dev@sha256:7777777777777777777777777777777777777777777777777777777777777777";

/// The refused entries of a coverage report, as (object, rule).
fn refusals(cov: &Value) -> Vec<(String, String)> {
    cov["steps"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| s["entries"].as_array().unwrap())
        .filter(|e| e["status"] == "refused")
        .map(|e| {
            (
                e["object"].as_str().unwrap().into(),
                e["rule"].as_str().unwrap().into(),
            )
        })
        .collect()
}

/// `cloudspec check --json` on one file: the exit code and its one report.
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

/// Each violation of a report as `(rule, path)`, the path read off the front of its message.
fn violations(r: &Value) -> Vec<(String, String)> {
    r["violations"]
        .as_array()
        .unwrap_or_else(|| panic!("{r:#}"))
        .iter()
        .map(|v| {
            let m = v["message"].as_str().unwrap();
            (
                v["rule"].as_str().unwrap().to_owned(),
                m.split(": ").next().unwrap().to_owned(),
            )
        })
        .collect()
}

/// `minimal.yaml` with `devices` (the YAML of its value, indented under the field) on the service
/// `api`, in the scratch directory of `name`.
fn with_devices(name: &str, devices: &str) -> String {
    let text = std::fs::read_to_string(fx(MINIMAL)).unwrap();
    assert!(text.contains(API_PORTS));
    let to = format!("    devices:\n{devices}{API_PORTS}");
    let path = scratch(name).join("arch.yaml");
    std::fs::write(&path, text.replacen(API_PORTS, &to, 1)).unwrap();
    path.to_string_lossy().into_owned()
}

fn yaml(path: &str) -> serde_norway::Value {
    serde_norway::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

#[test]
fn the_format_table_names_the_need_devices_on_a_service_and_a_process() {
    let format: Value = serde_json::from_slice(
        &std::fs::read(fx("../crates/cloudspec/format/format.json")).unwrap(),
    )
    .unwrap();
    for kind in ["service", "process"] {
        let d = &format["blocks"]["workloads"]["kinds"][kind]["fields"]["devices"];
        assert_eq!(d["needs"], serde_json::json!(["devices"]), "{kind}: {d:#}");
        assert_eq!(d["from"], "cloud.inventory.Device", "{kind}: {d:#}");
        assert!(d["note"].is_string(), "{kind}: {d:#}");
    }
}

#[test]
fn a_device_of_a_known_kind_and_a_count_of_at_least_one_passes_the_check() {
    let file = with_devices(
        "devices-ok",
        "    - {kind: gpu, count: 2, memory: 16Gi}\n    - {kind: accelerator, count: 1, optional: true}\n",
    );
    let (code, r) = check(&file);
    assert_eq!(violations(&r), Vec::<(String, String)>::new(), "{r:#}");
    assert_eq!(code, Some(0), "{r:#}");
    for rule in ["device_kind_unknown", "device_count_invalid"] {
        assert_eq!(r["kpis"][rule], 0, "{rule}: {r:#}");
    }
}

#[test]
fn an_unknown_kind_and_a_count_below_one_are_refused_by_name() {
    let cases: [(&str, &str, &str, &str); 9] = [
        (
            "kind",
            "    - {kind: fpga, count: 1}\n",
            "device_kind_unknown",
            "parts.api.devices[0].kind",
        ),
        (
            "no-kind",
            "    - {count: 1}\n",
            "device_kind_unknown",
            "parts.api.devices[0].kind",
        ),
        (
            "zero",
            "    - {kind: gpu, count: 0}\n",
            "device_count_invalid",
            "parts.api.devices[0].count",
        ),
        (
            "negative",
            "    - {kind: gpu, count: -1}\n",
            "device_count_invalid",
            "parts.api.devices[0].count",
        ),
        (
            "no-count",
            "    - {kind: gpu}\n",
            "device_count_invalid",
            "parts.api.devices[0].count",
        ),
        (
            "text-count",
            "    - {kind: gpu, count: two}\n",
            "device_count_invalid",
            "parts.api.devices[0].count",
        ),
        (
            "field",
            "    - {kind: gpu, count: 1, vendor: any}\n",
            "unknown_value",
            "parts.api.devices[0]",
        ),
        (
            "memory",
            "    - {kind: gpu, count: 1, memory: lots}\n",
            "unknown_value",
            "parts.api.devices[0].memory",
        ),
        (
            "list",
            "      kind: gpu\n",
            "unknown_value",
            "parts.api.devices",
        ),
    ];
    for (name, devices, rule, at) in cases {
        let file = with_devices(&format!("devices-{name}"), devices);
        let (code, r) = check(&file);
        assert_eq!(
            violations(&r),
            [(rule.to_owned(), at.to_owned())],
            "{name}: {r:#}"
        );
        assert_eq!(code, Some(1), "{name}");
        assert_eq!(r["violations"][0]["subject"], "api", "{name}");
    }
}

/// The local model runtime of a document: a part `local-models` that provides `model_endpoint` on
/// a port it declares, with one optional GPU. Returns the name of that port.
fn local_models(doc: &serde_norway::Value, kind: &str) -> String {
    let local = &doc["parts"]["local-models"];
    assert_eq!(local["kind"].as_str(), Some(kind), "{local:?}");
    assert_eq!(local["in"].as_str(), Some("llm"));
    assert_eq!(
        local["devices"],
        yaml_value("[{kind: gpu, count: 1, optional: true}]")
    );
    assert_eq!(
        local["provides"][0]["contract"].as_str(),
        Some("model_endpoint/1")
    );
    let port = local["provides"][0]["port"].as_str().unwrap().to_owned();
    assert!(
        local["ports"]
            .as_sequence()
            .unwrap()
            .iter()
            .any(|p| p["name"].as_str() == Some(port.as_str())),
        "{local:?}"
    );
    port
}

fn yaml_value(text: &str) -> serde_norway::Value {
    serde_norway::from_str(text).unwrap()
}

/// No part of a document names a program or a product.
fn no_program(doc: &serde_norway::Value) {
    for (n, p) in doc["parts"].as_mapping().unwrap() {
        for k in ["image", "command", "args"] {
            assert!(p.get(k).is_none(), "{n:?} names a program in {k}");
        }
    }
}

/// The names of a part's out ports of kind `need` on `model_endpoint`.
fn model_needs(p: &serde_norway::Value) -> Vec<&str> {
    p["ports"]
        .as_sequence()
        .map(Vec::as_slice)
        .unwrap_or_default()
        .iter()
        .filter(|q| {
            q["direction"].as_str() == Some("out")
                && q["kind"].as_str() == Some("need")
                && q["contract"].as_str() == Some("model_endpoint/1")
        })
        .map(|q| q["name"].as_str().unwrap())
        .collect()
}

fn seq_of(v: &serde_norway::Value) -> Vec<serde_norway::Value> {
    v.as_sequence().cloned().unwrap_or_default()
}

/// The host variant: `local-models` is a process daemon serving a TCP port, reached from the
/// gateway by a plain link to that port; the gateway names no need port and no route there (which
/// model goes where is its program's configuration from the binding), and the hosted provider is
/// reached through the egress alone.
#[test]
fn the_host_variant_runs_a_local_model_runtime_reached_by_a_plain_link_to_its_port() {
    let (code, r) = check(&fx(HOST));
    assert_eq!(violations(&r), Vec::<(String, String)>::new(), "{r:#}");
    assert_eq!(code, Some(0), "{r:#}");
    let doc = yaml(&fx(HOST));
    let port = local_models(&doc, "process");
    let local = &doc["parts"]["local-models"];
    assert_eq!(local["shape"].as_str(), Some("daemon"));
    assert!(
        local.get("command").is_none(),
        "the binding gives the program"
    );
    assert!(
        seq_of(&local["ports"])
            .iter()
            .any(|p| p["name"].as_str() == Some(port.as_str()) && p["tcp"].as_u64().is_some()),
        "a served TCP port weft carries a link on"
    );
    let gateway = &doc["parts"]["gateway"];
    assert_eq!(model_needs(gateway), Vec::<&str>::new());
    assert!(gateway.get("routes").is_none(), "{gateway:?}");
    assert_eq!(
        gateway["egress"],
        yaml_value("[{name: 'models.provider.example:443'}]")
    );
    assert!(doc["parts"].get("provider").is_none());
    let links: Vec<serde_norway::Value> = seq_of(&doc["links"])
        .into_iter()
        .filter(|l| l["to"].as_str() == Some("local-models"))
        .collect();
    assert_eq!(links.len(), 1, "{links:?}");
    assert_eq!(links[0]["from"].as_str(), Some("gateway"));
    assert_eq!(links[0]["to_port"].as_str(), Some(port.as_str()));
    assert!(links[0].get("from_port").is_none(), "{links:?}");
    no_program(&doc);
}

/// The target model: the gateway has two upstream needs, `hosted` and `local`, each linked, and
/// routes `chat` and `embed` to `hosted`, `local-chat` to `local`.
#[test]
fn the_target_model_routes_local_model_names_to_the_local_model_runtime() {
    let (code, r) = check(&fx(TARGET));
    assert_eq!(violations(&r), Vec::<(String, String)>::new(), "{r:#}");
    assert_eq!(code, Some(0), "{r:#}");
    let doc = yaml(&fx(TARGET));
    let port = local_models(&doc, "service");
    let gateway = &doc["parts"]["gateway"];
    assert_eq!(model_needs(gateway), ["hosted", "local"]);
    let routes: Vec<(String, String)> = seq_of(&gateway["routes"])
        .iter()
        .map(|r| {
            (
                r["model"].as_str().unwrap().to_owned(),
                r["upstream"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    let want: Vec<(String, String)> = [
        ("chat", "hosted"),
        ("embed", "hosted"),
        ("local-chat", "local"),
    ]
    .iter()
    .map(|(m, u)| ((*m).to_owned(), (*u).to_owned()))
    .collect();
    assert_eq!(routes, want);
    let link = seq_of(&doc["links"])
        .into_iter()
        .find(|l| l["from_port"].as_str() == Some("local"))
        .unwrap();
    assert_eq!(link["from"].as_str(), Some("gateway"));
    assert_eq!(link["to"].as_str(), Some("local-models"));
    assert_eq!(link["to_port"].as_str(), Some(port.as_str()));
    no_program(&doc);
}

#[test]
fn cloudspec_ports_lists_devices_for_the_local_model_runtime_on_both_architectures() {
    for arch in [HOST, TARGET] {
        let run = cloudspec(&["ports", "--json", &fx(arch)]);
        assert_eq!(run.status.code(), Some(0), "{arch}: {run:?}");
        let answer: Value = serde_json::from_slice(&run.stdout).unwrap();
        let devices = answer["ports"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["port"] == "devices")
            .unwrap_or_else(|| panic!("{arch}: no devices: {answer:#}"));
        assert_eq!(devices["id"], "N7");
        assert_eq!(
            devices["needed_by"],
            serde_json::json!([{"part": "local-models", "field": "devices"}]),
            "{arch}"
        );
    }
}

/// `generate kubernetes` of `arch`, with `binding` when given: the exit code, the output directory
/// and the coverage report.
fn kubernetes(name: &str, arch: &str, binding: Option<&str>) -> (Option<i32>, String, Value) {
    let dir = scratch(name);
    let out = dir.join("out");
    let mut args = vec!["generate", "kubernetes", "--from", arch];
    let b;
    if let Some(text) = binding {
        b = dir.join("binding.yaml");
        std::fs::write(&b, text).unwrap();
        args.extend(["--binding", b.to_str().unwrap()]);
    }
    args.extend(["--out", out.to_str().unwrap()]);
    let run = cloudspec(&args);
    let cov = coverage(&beside(&out));
    (run.status.code(), out.to_string_lossy().into_owned(), cov)
}

#[test]
fn generate_kubernetes_writes_a_device_as_the_resource_limit_the_binding_names() {
    let arch = with_devices(
        "devices-kubernetes",
        "    - {kind: gpu, count: 2, memory: 16Gi, optional: true}\n",
    );
    let binding =
        "binding: a\narchitecture: minimal\ndevices:\n  gpu: {resource: example.com/gpu}\n";
    let (code, out, cov) = kubernetes("devices-kubernetes-out", &arch, Some(binding));
    assert_eq!(code, Some(0), "{cov:#}");
    // A volume per instance makes the service a StatefulSet.
    let set = yaml(&format!("{out}/statefulset-shop-api.yaml"));
    let limits = &set["spec"]["template"]["spec"]["containers"][0]["resources"]["limits"];
    assert_eq!(limits["example.com/gpu"].as_str(), Some("2"), "{limits:?}");
    assert_eq!(limits["cpu"].as_str(), Some("100m"), "{limits:?}");
    let g = "generate kubernetes";
    let e = entry(&cov, g, "parts.api.devices[0]");
    assert_eq!(e["status"], "mapped", "{e:#}");
    assert_eq!(e["to"], "resources.limits.example.com/gpu", "{e:#}");
    for member in ["memory", "optional"] {
        let e = entry(&cov, g, &format!("parts.api.devices[0].{member}"));
        assert_eq!(e["status"], "mapped_with_loss", "{member}: {e:#}");
    }
    assert_eq!(entry(&cov, g, "binding.devices.gpu")["status"], "mapped");
}

#[test]
fn generate_kubernetes_refuses_a_device_whose_kind_the_binding_names_no_resource_for() {
    let arch = with_devices("devices-unbound", "    - {kind: accelerator, count: 1}\n");
    let binding =
        "binding: a\narchitecture: minimal\ndevices:\n  gpu: {resource: example.com/gpu}\n";
    for (name, b) in [("bound-other", Some(binding)), ("no-binding", None)] {
        let (code, _, cov) = kubernetes(&format!("devices-unbound-{name}"), &arch, b);
        assert_eq!(code, Some(1), "{name}: {cov:#}");
        let e = entry(&cov, "generate kubernetes", "parts.api.devices[0]");
        assert_eq!(e["status"], "refused", "{name}: {e:#}");
        assert_eq!(e["rule"], "device_resource_unbound", "{name}: {e:#}");
        assert!(
            e["note"]
                .as_str()
                .unwrap()
                .contains("devices.accelerator.resource"),
            "{name}: {e:#}"
        );
    }
}

/// A scratch copy of the host variant beside its contract document and the fixture binding.
/// A scratch copy of the host variant with each `(from, to)` replaced once, beside its contract
/// document.
fn host_copy(name: &str, edits: &[(&str, &str)]) -> String {
    let dir = scratch(name);
    std::fs::copy(fx(&format!("architectures/{CONTRACT}")), dir.join(CONTRACT)).unwrap();
    let mut text = std::fs::read_to_string(fx(HOST)).unwrap();
    for (from, to) in edits {
        assert!(text.contains(from), "{name}: {from}");
        text = text.replacen(from, to, 1);
    }
    let path = dir.join("arch.yaml");
    std::fs::write(&path, text).unwrap();
    path.to_string_lossy().into_owned()
}

/// `generate systemd --binding <programs> --scope workstation` of `arch`: the exit code, the
/// output directory and the coverage report.
fn systemd(name: &str, arch: &str) -> (Option<i32>, std::path::PathBuf, Value) {
    let out = scratch(name).join("out");
    let programs = fx(PROGRAMS);
    let run = cloudspec(&[
        "generate",
        "systemd",
        "--from",
        arch,
        "--binding",
        &programs,
        "--scope",
        "workstation",
        "--out",
        out.to_str().unwrap(),
    ]);
    let cov = coverage(&beside(&out));
    (run.status.code(), out, cov)
}

#[test]
fn generate_systemd_maps_an_optional_device_with_loss_and_refuses_a_required_one_by_its_port() {
    let (code, out, cov) = systemd("devices-systemd-optional", &fx(HOST));
    let s = "generate systemd";
    assert_eq!(code, Some(0), "{cov:#}");
    let e = entry(&cov, s, "parts.local-models.devices[0]");
    assert_eq!(e["status"], "mapped_with_loss", "{e:#}");
    assert!(
        std::fs::read_to_string(out.join("user/local-models.service")).is_ok(),
        "the unit is written"
    );

    let required = host_copy(
        "devices-systemd-required",
        &[(
            "{kind: gpu, count: 1, optional: true}",
            "{kind: gpu, count: 1}",
        )],
    );
    let (code, out, cov) = systemd("devices-systemd-required-out", &required);
    assert_eq!(code, Some(1), "{cov:#}");
    let e = entry(&cov, s, "parts.local-models.devices");
    assert_eq!(e["status"], "refused", "{e:#}");
    assert_eq!(e["rule"], "port_not_served", "{e:#}");
    assert_eq!(e["port"], "devices", "{e:#}");
    assert!(
        std::fs::read_to_string(out.join("user/local-models.service")).is_ok(),
        "the unit is written beside the refusal"
    );
}

#[test]
fn generate_weft_maps_the_host_variant_with_its_device_passed_through() {
    let out = scratch("devices-weft").join("host.submission.json");
    let run = cloudspec(&[
        "generate",
        "weft",
        "--from",
        &fx(HOST),
        "--binding",
        &fx(PROGRAMS),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let doc: Value = serde_json::from_slice(&std::fs::read(&out).unwrap()).unwrap();
    let counts = &doc["coverage"]["steps"][0]["counts"];
    assert_eq!(counts["refused"], 0, "{counts}");
    assert_eq!(counts["mapped_with_loss"], 0, "{counts}");
    for object in ["parts.local-models", "parts.local-models.ports[0]"] {
        let e = entry(&doc["coverage"], "generate weft", object);
        assert_eq!(e["status"], "mapped", "{object}: {e:#}");
    }
    let links = doc["architecture"]["links"].as_array().unwrap();
    let i = links
        .iter()
        .position(|l| l["to"] == "local-models")
        .expect("a link to the local model runtime");
    let e = entry(&doc["coverage"], "generate weft", &format!("links[{i}]"));
    assert_eq!(e["status"], "mapped", "{e:#}");
    assert_eq!(
        doc["architecture"]["parts"]["local-models"]["devices"],
        serde_json::json!([{"kind": "gpu", "count": 1, "optional": true}])
    );
    let e = entry(
        &doc["coverage"],
        "generate weft",
        "parts.local-models.devices[0]",
    );
    assert_eq!(e["status"], "mapped", "{e:#}");
    assert_eq!(e["to"], "cloud.inventory.Device", "{e:#}");
    assert_eq!(
        entry(
            &doc["coverage"],
            "generate weft",
            "parts.local-models.command"
        )["source"],
        "binding"
    );
}

#[test]
fn a_unit_that_claims_accelerators_translates_to_a_service_asking_for_accelerator_devices() {
    for (n, bundle) in [
        (1, fx(ACCELERATOR)),
        (
            3,
            variant_of(
                ACCELERATOR,
                "bundle-3",
                "accelerators: 1",
                "accelerators: 3",
            ),
        ),
    ] {
        let dir = scratch(&format!("accelerators-{n}"));
        let out = dir.join("accelerator.yaml");
        ok(&[
            "translate",
            "agenticspec",
            "--from",
            &bundle,
            "--out",
            out.to_str().unwrap(),
        ]);
        // The shape agenticspec writes: code by role, no code.runtime, a role ready check.
        let unit = &yaml_file(std::path::Path::new(&bundle))["units"][0];
        assert_eq!(unit["kind"].as_str(), Some("model"), "{unit:?}");
        assert_eq!(unit["code"], yaml_value("{role: model-server}"), "{unit:?}");
        let arch = yaml_file(&out);
        let model = &arch["parts"]["model"];
        assert_eq!(model["kind"].as_str(), Some("service"), "{model:?}");
        assert_eq!(model["image"].as_str(), Some(SERVER_IMAGE), "{model:?}");
        assert!(model.get("shape").is_none(), "shape service: {model:?}");
        assert_eq!(
            model["devices"],
            yaml_value(&format!("[{{kind: accelerator, count: {n}}}]")),
            "{model:?}"
        );
        // Stateless: no volume of its own, nothing mounted.
        assert!(model.get("volumes").is_none(), "{model:?}");
        assert_eq!(arch["parts"].as_mapping().unwrap().len(), 2, "{arch:?}");
        // Its readiness is the unit's `ready` check.
        assert_eq!(model["checks"], unit["checks"], "{model:?}");
        let cov = coverage(&dir.join("accelerator.coverage.json"));
        let e = entry(&cov, T, "units.model");
        assert_eq!(e["status"], "mapped", "{e:#}");
        assert_eq!(
            e["note"], "a unit of kind model: a workload of kind service",
            "{e:#}"
        );
        let e = entry(&cov, T, "units.model.roles[0]");
        assert_eq!(e["status"], "mapped", "{e:#}");
        assert_eq!(e["to"], "parts.model.image", "{e:#}");
        let e = entry(&cov, T, "units.model.code.role");
        assert_eq!(e["status"], "mapped", "{e:#}");
        assert_eq!(e["to"], "parts.model.image", "{e:#}");
        let e = entry(&cov, T, CLAIMED);
        assert_eq!(e["status"], "mapped", "{e:#}");
        assert_eq!(e["to"], "parts.model.devices", "{e:#}");
        assert!(e.get("reason").is_none(), "{e:#}");
        let (code, r) = check(out.to_str().unwrap());
        assert_eq!(violations(&r), Vec::<(String, String)>::new(), "{r:#}");
        assert_eq!(code, Some(0), "{r:#}");
        if n == 1 {
            assert_eq!(
                files(&dir),
                files(&fixtures().join("cloudspec/accelerator")),
                "the golden translation"
            );
        }
    }
}

#[test]
fn a_model_unit_with_an_explicit_code_runtime_runs_that_image_and_its_own_ready_check() {
    let bundle = variant_many(
        ACCELERATOR,
        "explicit-runtime",
        &[
            (
                "code: {role: model-server}",
                &format!("code: {{runtime: \"{SEVENS}\"}}"),
            ),
            (
                "ready: {kind: role, role: model-server, step: ready}",
                "ready: {kind: http, path: /ready, port: 8080}",
            ),
        ],
    );
    let (code, cov, arch) = translate_variant(&bundle);
    assert_eq!(refusals(&cov), Vec::<(String, String)>::new());
    assert_eq!(code, Some(0));
    let arch: serde_norway::Value = serde_norway::from_str(&arch.unwrap()).unwrap();
    let model = &arch["parts"]["model"];
    assert_eq!(model["image"].as_str(), Some(SERVER_IMAGE), "{model:?}");
    assert_eq!(
        model["checks"],
        yaml_value("{ready: {kind: http, path: /ready, port: 8080}}"),
        "{model:?}"
    );
    assert_eq!(
        entry(&cov, T, "units.model.code.runtime")["to"],
        "parts.model.image"
    );
}

#[test]
fn a_model_unit_whose_role_no_runtime_binds_is_refused_by_name() {
    let bundle = variant_of(
        ACCELERATOR,
        "unbound",
        &format!(
            "    runtimes:\n      model-server: {{image: model, tag: dev, digest: \"{SEVENS}\"}}\n"
        ),
        "",
    );
    let (code, cov, arch) = translate_variant(&bundle);
    assert_eq!(code, Some(1));
    assert!(arch.is_none());
    assert_eq!(
        refusals(&cov),
        vec![(
            "units.model.code.role".to_owned(),
            "role_runtime_unbound".to_owned()
        )]
    );
}

#[test]
fn generate_kubernetes_writes_no_readiness_probe_when_no_binding_gives_the_roles_ready_check() {
    let binding = scratch("no-role-checks").join("binding.yaml");
    std::fs::write(
        &binding,
        "binding: local\narchitecture: inference\ndevices:\n  accelerator: {resource: example.com/accelerator}\n",
    )
    .unwrap();
    let (run, out) = generate_with(
        &fx(ACCELERATOR),
        "no-role-checks-out",
        &["--binding", binding.to_str().unwrap()],
    );
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let cov = coverage(&beside(&out));
    let e = entry(&cov, G, "parts.model.checks.ready");
    assert_eq!(e["status"], "mapped_with_loss", "{e:#}");
}

#[test]
fn generate_kubernetes_of_a_model_unit_requests_its_accelerator_as_a_resource_limit() {
    let (run, out) = generate_with(
        &fx(ACCELERATOR),
        "accelerator-kubernetes",
        &["--binding", &fx(ACCELERATOR_BINDING)],
    );
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let cov = coverage(&beside(&out));
    assert_eq!(entry(&cov, T, CLAIMED)["status"], "mapped");
    let e = entry(&cov, G, "parts.model.devices[0]");
    assert_eq!(e["status"], "mapped", "{e:#}");
    assert_eq!(e["to"], "resources.limits.example.com/accelerator", "{e:#}");
    assert_eq!(
        entry(&cov, G, "binding.devices.accelerator")["status"],
        "mapped"
    );
    let workloads: Vec<serde_norway::Value> = std::fs::read_dir(&out)
        .unwrap()
        .map(|f| f.unwrap().path())
        .filter(|p| {
            p.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with("deployment-"))
        })
        .map(|p| yaml_file(&p))
        .collect();
    assert_eq!(workloads.len(), 1, "one workload");
    let limits = &workloads[0]["spec"]["template"]["spec"]["containers"][0]["resources"]["limits"];
    assert_eq!(
        limits["example.com/accelerator"].as_str(),
        Some("1"),
        "{limits:?}"
    );
    let container = &workloads[0]["spec"]["template"]["spec"]["containers"][0];
    // A local target runs it by name and tag, its digest in the annotation.
    assert_eq!(container["image"].as_str(), Some("model:dev"));
    assert_eq!(
        workloads[0]["spec"]["template"]["metadata"]["annotations"]["cloudspec/image-digest"]
            .as_str(),
        Some(SEVENS)
    );
    assert_eq!(
        container["readinessProbe"],
        yaml_value("{httpGet: {path: /ready, port: 8080}}"),
        "the ready check the binding gives role model-server: {container:?}"
    );
    let e = entry(&cov, G, "parts.model.checks.ready");
    assert_eq!(e["status"], "mapped", "{e:#}");
    assert_eq!(e["to"], "readinessProbe", "{e:#}");
    let e = entry(&cov, G, "binding.roles.model-server");
    assert_eq!(e["status"], "mapped", "{e:#}");
    assert_eq!(
        output(&out),
        output(&fixtures().join("kubernetes/accelerator")),
        "the golden manifests"
    );
}
