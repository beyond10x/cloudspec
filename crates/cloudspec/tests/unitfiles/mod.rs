//! A unit's secret files and scratch directories (`story:agenticspec-unit-files`), as agenticspec
//! d34ea91 writes them in a bundle: `config.secret_files: [{path, secret, key?}]` (its R120) and
//! `scratch: [{mount, size?}]` (its R118). The translator maps them field by field onto the
//! workload's `secret_files` and `scratch`, `generate kubernetes` mounts the secret files read-only
//! and the scratch directories read-write, and the coverage names each Secret the cluster must
//! hold. The bundle is `fixtures/agenticspec/unit-files/`, its goldens
//! `fixtures/cloudspec/unit-files/` and `fixtures/kubernetes/unit-files/`.

use serde_json::Value;

use super::{
    coverage, entry, fx, generate_with, status_rule, translate_variant, translate_yaml,
    variant_many, yaml_file, G, T,
};

const FILES: &str = "agenticspec/unit-files/unit-files.bundle.yaml";

fn note(e: &Value) -> &str {
    e["note"].as_str().unwrap_or_default()
}

fn y(text: &str) -> serde_norway::Value {
    serde_norway::from_str(text).unwrap()
}

#[test]
fn a_units_secret_files_map_onto_its_workloads_secret_files_field_by_field() {
    let (code, cov, arch) = translate_variant(&variant_many(FILES, "files-map", &[]));
    assert_eq!(code, Some(0), "{cov}");
    let arch = translate_yaml(arch);
    assert_eq!(
        arch["parts"]["relay"]["secret_files"],
        y("[{secret: relay-ca, path: /etc/relay/ca}, {secret: relay-token, key: token, path: /etc/relay/token}]"),
        "{arch:?}"
    );
    let ca = entry(&cov, T, "units.relay.config.secret_files[0]");
    assert_eq!(status_rule(ca), (Some("mapped"), None), "{ca}");
    assert_eq!(ca["to"], "parts.relay.secret_files[0]");
    assert!(
        note(ca).contains("Secret relay-ca") && note(ca).contains("every key it holds"),
        "{ca}"
    );
    let token = entry(&cov, T, "units.relay.config.secret_files[1]");
    assert_eq!(status_rule(token), (Some("mapped"), None), "{token}");
    assert_eq!(token["to"], "parts.relay.secret_files[1]");
    assert!(
        note(token).contains("Secret relay-token") && note(token).contains("key token"),
        "{token}"
    );
    let text = serde_json::to_string(&cov).unwrap();
    assert!(
        !text.contains("a config member this translator does not read"),
        "secret_files is read: {text}"
    );
}

#[test]
fn a_units_scratch_maps_onto_its_workloads_scratch_with_mount_as_path() {
    let (code, cov, arch) = translate_variant(&variant_many(FILES, "scratch-map", &[]));
    assert_eq!(code, Some(0), "{cov}");
    let arch = translate_yaml(arch);
    assert_eq!(
        arch["parts"]["relay"]["scratch"],
        y("[{path: /run/relay, size: 64Mi}, {path: /tmp}]"),
        "{arch:?}"
    );
    for (i, path) in [(0, "/run/relay"), (1, "/tmp")] {
        let e = entry(&cov, T, &format!("units.relay.scratch[{i}]"));
        assert_eq!(status_rule(e), (Some("mapped"), None), "{e}");
        assert_eq!(e["to"], format!("parts.relay.scratch[{i}]"));
        assert!(note(e).contains(path), "{e}");
    }
}

#[test]
fn generate_kubernetes_mounts_the_secret_files_read_only_and_the_scratch_read_write() {
    let (run, out) = generate_with(&fx(FILES), "files-generate", &[]);
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let d = yaml_file(&out.join("deployment-desk-relay.yaml"));
    let pod = &d["spec"]["template"]["spec"];
    let mounts = &pod["containers"][0]["volumeMounts"];
    let mount = |path: &str| {
        mounts
            .as_sequence()
            .unwrap()
            .iter()
            .find(|m| m["mountPath"].as_str() == Some(path))
            .unwrap_or_else(|| panic!("no mount at {path}: {mounts:?}"))
            .clone()
    };
    let volume = |name: &str| {
        pod["volumes"]
            .as_sequence()
            .unwrap()
            .iter()
            .find(|v| v["name"].as_str() == Some(name))
            .unwrap_or_else(|| panic!("no volume {name}"))
            .clone()
    };
    for path in ["/etc/relay/ca", "/etc/relay/token"] {
        let m = mount(path);
        assert_eq!(m["readOnly"].as_bool(), Some(true), "{m:?}");
        let v = volume(m["name"].as_str().unwrap());
        assert!(v["secret"].is_mapping(), "{v:?}");
    }
    assert_eq!(mount("/etc/relay/token")["subPath"].as_str(), Some("token"));
    for path in ["/run/relay", "/tmp"] {
        let m = mount(path);
        assert_ne!(m["readOnly"].as_bool(), Some(true), "{m:?}");
        let v = volume(m["name"].as_str().unwrap());
        assert!(v["emptyDir"].is_mapping(), "{v:?}");
    }
    let run_relay = volume(mount("/run/relay")["name"].as_str().unwrap());
    assert_eq!(run_relay["emptyDir"]["sizeLimit"].as_str(), Some("64Mi"));

    let cov = coverage(&out.with_file_name("out.coverage.json"));
    let text = serde_json::to_string(&cov).unwrap();
    for want in [
        "the cluster must hold Secret desk/relay-ca (every key it holds) before the roll",
        "the cluster must hold Secret desk/relay-token (key token) before the roll",
    ] {
        assert!(text.contains(want), "{want}: {text}");
    }
    let e = entry(&cov, G, "parts.relay.secret_files[1]");
    assert_eq!(status_rule(e), (Some("mapped"), None), "{e}");
}

#[test]
fn a_unit_secret_file_or_scratch_of_another_form_is_refused_by_name() {
    for (name, from, to, object, rule) in [
        (
            "files-value",
            "    - {path: /etc/relay/token, secret: relay-token, key: token}",
            "    - {path: /etc/relay/token, secret: relay-token, key: token, value: ZmFrZQ==}",
            "units.relay.config.secret_files[1]",
            "unit_config_form",
        ),
        (
            "files-no-path",
            "    - {path: /etc/relay/ca, secret: relay-ca}",
            "    - {secret: relay-ca}",
            "units.relay.config.secret_files[0]",
            "unit_config_form",
        ),
        (
            "files-not-a-list",
            "    secret_files:\n    - {path: /etc/relay/ca, secret: relay-ca}\n    - {path: /etc/relay/token, secret: relay-token, key: token}\n",
            "    secret_files: {path: /etc/relay/ca, secret: relay-ca}\n",
            "units.relay.config.secret_files",
            "unit_config_form",
        ),
        (
            "scratch-size",
            "  - {mount: /run/relay, size: 64Mi}",
            "  - {mount: /run/relay, size: 64M}",
            "units.relay.scratch[0]",
            "unit_scratch_form",
        ),
        (
            "scratch-key",
            "  - {mount: /tmp}",
            "  - {mount: /tmp, medium: memory}",
            "units.relay.scratch[1]",
            "unit_scratch_form",
        ),
        (
            "scratch-no-mount",
            "  - {mount: /tmp}",
            "  - {size: 1Gi}",
            "units.relay.scratch[1]",
            "unit_scratch_form",
        ),
        (
            "scratch-not-a-list",
            "  scratch:\n  - {mount: /run/relay, size: 64Mi}\n  - {mount: /tmp}\n",
            "  scratch: /run/relay\n",
            "units.relay.scratch",
            "unit_scratch_form",
        ),
    ] {
        let (code, cov, arch) = translate_variant(&variant_many(FILES, name, &[(from, to)]));
        assert_eq!(code, Some(1), "{name}: {cov}");
        assert!(arch.is_none(), "{name}: no architecture on a refusal");
        let refused: Vec<(String, String)> = cov["steps"][0]["entries"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["status"] == "refused")
            .map(|e| {
                (
                    e["object"].as_str().unwrap().to_owned(),
                    e["rule"].as_str().unwrap().to_owned(),
                )
            })
            .collect();
        assert_eq!(
            refused,
            [(object.to_owned(), rule.to_owned())],
            "{name}"
        );
        let text = serde_json::to_string(&cov).unwrap();
        assert!(!text.contains("ZmFrZQ=="), "{name}: no value is printed");
    }
}
