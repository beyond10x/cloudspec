//! A workload's environment, arguments and secret files (`story:workload-config-env-args`): the
//! translator maps a unit's `config.env` and `config.args` with no loss, the check accepts each
//! form and refuses a malformed one by name, `generate kubernetes` writes them by reference only
//! and lists each Secret and key the cluster must hold, systemd writes a text variable and refuses
//! each secret form by name, and weft grants a variable of a host process from a secret and
//! refuses each other form by name. The architectures are
//! `architectures/workload-config.yaml` (Kubernetes golden with its binding
//! `architectures/workload-config.binding.yaml`) and `architectures/workload-config-host.yaml`, their
//! goldens `fixtures/kubernetes/workload-config/` and `fixtures/systemd/workload-config/`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{
    beside, cloudspec, coverage, entry, files, fixtures, fx, ok, output, scratch, status_rule,
    with_coverage, yaml_file, G, T,
};

const CONFIG: &str = "architectures/workload-config.yaml";
/// The binding of `CONFIG`: one variable of the service from the binding (`programs`).
const CONFIG_BINDING: &str = "architectures/workload-config.binding.yaml";
const HOST: &str = "architectures/workload-config-host.yaml";
const S: &str = "generate systemd";
const W: &str = "generate weft";

/// The 033f7f9 bundles whose gateway unit has a `config`: the case and the bundle's file stem.
const CONFIGURED: [(&str, &str); 2] = [
    ("split", "workstation.split"),
    ("operator-ui", "workstation.operator-ui"),
];

/// Every file under a directory, by its path below it, with its bytes.
fn tree(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(root, &p, out);
            } else {
                let rel = p.strip_prefix(root).unwrap().to_string_lossy().into_owned();
                out.insert(rel, std::fs::read(&p).unwrap());
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(dir, dir, &mut out);
    out
}

/// The entries of one step of a coverage report.
fn step_entries<'a>(cov: &'a Value, step: &str) -> Vec<&'a Value> {
    cov["steps"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["step"] == step)
        .flat_map(|s| s["entries"].as_array().unwrap())
        .collect()
}

/// The refused entries of one step, as (object, rule), in report order.
fn refused(cov: &Value, step: &str) -> Vec<(String, String)> {
    step_entries(cov, step)
        .into_iter()
        .filter(|e| e["status"] == "refused")
        .map(|e| {
            (
                e["object"].as_str().unwrap().to_owned(),
                e["rule"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

fn note<'a>(cov: &'a Value, step: &str, object: &str) -> &'a str {
    entry(cov, step, object)["note"].as_str().unwrap()
}

/// `cloudspec check --json` on one file: the exit code and the file's report.
fn check(file: &str) -> (Option<i32>, Value) {
    let run = cloudspec(&["check", "--json", file]);
    let out: Value = serde_json::from_slice(&run.stdout).unwrap();
    (run.status.code(), out[0].clone())
}

/// A copy of an architecture of `architectures/` with one text replaced, in the scratch
/// directory of `name`.
fn arch_variant(src: &str, name: &str, from: &str, to: &str) -> String {
    let text = std::fs::read_to_string(fx(src)).unwrap();
    assert!(text.contains(from), "{from}");
    let path = scratch(name).join("arch.yaml");
    std::fs::write(&path, text.replacen(from, to, 1)).unwrap();
    path.to_string_lossy().into_owned()
}

/// The pod spec of a workload object (Deployment, StatefulSet, Job or CronJob).
fn pod(doc: &serde_norway::Value) -> &serde_norway::Value {
    let spec = &doc["spec"];
    if spec.get("jobTemplate").is_some() {
        &spec["jobTemplate"]["spec"]["template"]["spec"]
    } else {
        &spec["template"]["spec"]
    }
}

fn json(v: &serde_norway::Value) -> Value {
    serde_json::to_value(v).unwrap()
}

/// `generate systemd --scope build-node` on the host architecture: the exit code and the output.
fn systemd(name: &str) -> (Option<i32>, PathBuf) {
    let out = scratch(name).join("out");
    let run = cloudspec(&[
        "generate",
        "systemd",
        "--from",
        &fx(HOST),
        "--scope",
        "build-node",
        "--out",
        out.to_str().unwrap(),
    ]);
    (run.status.code(), out)
}

/// `generate weft` on an architecture: the exit code and the coverage of the submission.
fn weft(from: &str, name: &str) -> (Option<i32>, Value) {
    let out = scratch(name).join("submission.json");
    let run = cloudspec(&[
        "generate",
        "weft",
        "--from",
        from,
        "--out",
        out.to_str().unwrap(),
    ]);
    let doc: Value = serde_json::from_slice(&std::fs::read(&out).unwrap()).unwrap();
    (run.status.code(), doc["coverage"].clone())
}

#[test]
fn a_units_env_and_args_reach_its_workload_with_no_loss() {
    for (case, stem) in CONFIGURED {
        let dir = scratch(&format!("config-translate-{case}"));
        let out = dir.join(format!("{stem}.yaml"));
        ok(&[
            "translate",
            "agenticspec",
            "--from",
            &fx(&format!("agenticspec/{case}/{stem}.yaml")),
            "--out",
            out.to_str().unwrap(),
        ]);
        let gw = json(&yaml_file(&out)["parts"]["gateway"]);
        assert_eq!(
            gw["environment"],
            serde_json::json!({
                "ALLOWED_HOSTS": "gateway.agents.svc,localhost",
                "MODEL_CREDENTIAL": {"secret": "model-api-key"},
                "PORT": "8081",
            }),
            "{case}"
        );
        let order: Vec<&str> = gw["environment"]
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(
            order,
            ["ALLOWED_HOSTS", "MODEL_CREDENTIAL", "PORT"],
            "{case}"
        );
        assert_eq!(
            gw["args"],
            serde_json::json!(["--log-format", "json"]),
            "{case}"
        );

        let cov = coverage(&dir.join(format!("{stem}.coverage.json")));
        let config: Vec<&Value> = step_entries(&cov, T)
            .into_iter()
            .filter(|e| {
                e["object"]
                    .as_str()
                    .unwrap()
                    .starts_with("units.gateway.config")
            })
            .collect();
        assert!(!config.is_empty(), "{case}");
        for e in &config {
            assert_eq!(status_rule(e), (Some("mapped"), None), "{case}: {e:#}");
        }
        let e = entry(&cov, T, "units.gateway.config.env.MODEL_CREDENTIAL");
        assert_eq!(e["to"], "parts.gateway.environment.MODEL_CREDENTIAL");
        let n = e["note"].as_str().unwrap();
        assert!(
            n.contains("Secret model-api-key") && n.contains("key MODEL_CREDENTIAL"),
            "{n}"
        );
        assert_eq!(
            entry(&cov, T, "units.gateway.config.env.PORT")["to"],
            "parts.gateway.environment.PORT"
        );
        assert_eq!(
            entry(&cov, T, "units.gateway.config.args")["to"],
            "parts.gateway.args"
        );
    }
    let cov = coverage(&fixtures().join("cloudspec/jobs/scheduled-loops.jobs.coverage.json"));
    let configured = step_entries(&cov, T)
        .into_iter()
        .filter(|e| e["object"].as_str().unwrap().contains(".config"))
        .count();
    assert_eq!(configured, 0, "a unit without config has no entry");
}

#[test]
fn a_unit_config_of_another_form_is_refused_by_name() {
    let src = "agenticspec/operator-ui/workstation.operator-ui.yaml";
    for (name, from, to, object) in [
        (
            "config-form-env",
            "      PORT: '8081'",
            "      PORT: ['8081']",
            "units.gateway.config.env.PORT",
        ),
        (
            "config-form-secret",
            "      MODEL_CREDENTIAL:\n        secret: model-api-key\n",
            "      MODEL_CREDENTIAL:\n        secret: model-api-key\n        value: ZmFrZQ==\n",
            "units.gateway.config.env.MODEL_CREDENTIAL",
        ),
        (
            "config-form-args",
            "  config:\n    args:\n    - --log-format\n",
            "  config:\n    args:\n    - {flag: --log-format}\n",
            "units.gateway.config.args",
        ),
    ] {
        let b = super::variant_of(src, name, from, to);
        let (code, cov, arch) = super::translate_variant(&b);
        assert_eq!(code, Some(1), "{name}");
        assert!(arch.is_none(), "{name}: no architecture on a refusal");
        assert_eq!(
            refused(&cov, T),
            [(object.to_owned(), "unit_config_form".to_owned())],
            "{name}"
        );
        let all = serde_json::to_string(&cov).unwrap();
        assert!(!all.contains("ZmFrZQ=="), "{name}: no value is printed");
    }
}

#[test]
fn the_check_accepts_each_form_and_refuses_a_malformed_one_by_name() {
    for f in [CONFIG, HOST] {
        let (code, r) = check(&fx(f));
        assert_eq!(code, Some(0), "{f}: {r:#}");
    }
    for (src, name, from, to, rule, path) in [
        (
            CONFIG,
            "check-env-name",
            "      DEBUG: false",
            "      1DEBUG: false",
            "unknown_value",
            "parts.api.environment",
        ),
        (
            CONFIG,
            "check-env-value",
            "      API_TOKEN: {secret: api-token}",
            "      API_TOKEN: {secret: api-token, value: ZmFrZQ==}",
            "unknown_value",
            "parts.api.environment",
        ),
        (
            CONFIG,
            "check-env-list",
            "      LOG_LEVEL: info",
            "      LOG_LEVEL: [info]",
            "unknown_value",
            "parts.assistant.environment",
        ),
        (
            CONFIG,
            "check-args",
            "    args: [--log-format, json]",
            "    args: [--log-format, {a: b}]",
            "unknown_value",
            "parts.api.args",
        ),
        (
            CONFIG,
            "check-secret-file",
            "    - {secret: tls, path: /etc/api/tls}",
            "    - {secret: tls}",
            "unknown_value",
            "parts.api.secret_files[0]",
        ),
        (
            HOST,
            "check-process-secret",
            "      POOLD_TOKEN: {secret: pool-token}",
            "      POOLD_TOKEN: {secret: pool-token, key: [a]}",
            "unknown_value",
            "parts.poold.environment",
        ),
        (
            HOST,
            "check-process-args",
            "    command: [poold, serve]",
            "    command: [poold, serve]\n    args: [--verbose]",
            "unknown_field",
            "parts.poold.args",
        ),
    ] {
        let file = arch_variant(src, name, from, to);
        let (code, r) = check(&file);
        assert_eq!(code, Some(1), "{name}");
        let got: Vec<(&str, &str)> = r["violations"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| {
                let m = v["message"].as_str().unwrap();
                (v["rule"].as_str().unwrap(), m.split(": ").next().unwrap())
            })
            .collect();
        assert_eq!(got, [(rule, path)], "{name}: {r:#}");
        assert!(
            !r.to_string().contains("ZmFrZQ=="),
            "{name}: no value is printed"
        );
    }
}

#[test]
fn generate_kubernetes_writes_env_args_and_secret_files_by_reference_only() {
    let out = scratch("config-kubernetes").join("out");
    ok(&[
        "generate",
        "kubernetes",
        "--from",
        &fx(CONFIG),
        "--out",
        out.to_str().unwrap(),
    ]);
    let api = yaml_file(&out.join("deployment-shop-api.yaml"));
    let p = json(pod(&api));
    let c = &p["containers"][0];
    assert_eq!(
        c["env"],
        serde_json::json!([
            {"name": "ALLOWED_HOSTS", "value": "api.shop.svc,localhost"},
            {"name": "PORT", "value": "8080"},
            {"name": "DEBUG", "value": "false"},
            {"name": "API_TOKEN", "valueFrom": {"secretKeyRef": {"name": "api-token", "key": "API_TOKEN"}}},
            {"name": "DATABASE_URL", "valueFrom": {"secretKeyRef": {"name": "database", "key": "url"}}},
        ])
    );
    assert_eq!(c["args"], serde_json::json!(["--log-format", "json"]));
    assert_eq!(
        c["volumeMounts"],
        serde_json::json!([
            {"name": "secret-file-0", "mountPath": "/etc/api/tls", "readOnly": true},
            {"name": "secret-file-1", "mountPath": "/etc/api/signing/private.pem", "subPath": "private.pem", "readOnly": true},
        ])
    );
    assert_eq!(
        p["volumes"],
        serde_json::json!([
            {"name": "secret-file-0", "secret": {"secretName": "tls"}},
            {"name": "secret-file-1", "secret": {"secretName": "signing", "items": [{"key": "private.pem", "path": "private.pem"}]}},
        ])
    );

    let job = yaml_file(&out.join("job-shop-assistant.yaml"));
    let p = json(pod(&job));
    let c = &p["containers"][0];
    let names: Vec<&str> = c["env"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "CLOUDSPEC_AGENT_DOCUMENT",
            "CLOUDSPEC_AGENT_DIGEST",
            "LOG_LEVEL",
            "MODEL_KEY"
        ]
    );
    assert_eq!(
        c["env"][3]["valueFrom"]["secretKeyRef"],
        serde_json::json!({"name": "model-api-key", "key": "token"})
    );
    assert_eq!(c["args"], serde_json::json!(["--once"]));

    for (name, bytes) in files(&out) {
        let text = String::from_utf8(bytes).unwrap();
        assert!(
            !text.contains("kind: Secret"),
            "{name}: no Secret is written"
        );
    }

    let cov = coverage(&beside(&out));
    for (object, to, words) in [
        (
            "parts.api.environment.API_TOKEN",
            "env[API_TOKEN].valueFrom.secretKeyRef",
            &["Secret shop/api-token", "key API_TOKEN", "before the roll"][..],
        ),
        (
            "parts.api.environment.DATABASE_URL",
            "env[DATABASE_URL].valueFrom.secretKeyRef",
            &["Secret shop/database", "key url", "before the roll"][..],
        ),
        (
            "parts.api.secret_files[0]",
            "volumes.secret-file-0 (secret)",
            &[
                "Secret shop/tls",
                "every key",
                "before the roll",
                "/etc/api/tls",
            ][..],
        ),
        (
            "parts.api.secret_files[1]",
            "volumes.secret-file-1 (secret)",
            &["Secret shop/signing", "key private.pem", "before the roll"][..],
        ),
        (
            "parts.assistant.environment.MODEL_KEY",
            "env[MODEL_KEY].valueFrom.secretKeyRef",
            &["Secret shop/model-api-key", "key token", "before the roll"][..],
        ),
        ("parts.api.environment", "env", &["3"][..]),
        ("parts.api.args", "args", &["2"][..]),
    ] {
        let e = entry(&cov, G, object);
        assert_eq!(status_rule(e), (Some("mapped"), None), "{object}");
        assert_eq!(e["to"], to, "{object}");
        let n = e["note"].as_str().unwrap();
        for w in words {
            assert!(n.contains(w), "{object}: {w} in {n}");
        }
    }
    ok(&[
        "check",
        "kubernetes",
        "--dir",
        out.to_str().unwrap(),
        "--declared",
        &fx(CONFIG),
    ]);
}

#[test]
fn the_workload_config_architectures_give_their_golden_files_twice_alike() {
    let mut runs = Vec::new();
    for i in 0..2 {
        let out = scratch(&format!("config-golden-kubernetes-{i}")).join("out");
        ok(&[
            "generate",
            "kubernetes",
            "--from",
            &fx(CONFIG),
            "--binding",
            &fx(CONFIG_BINDING),
            "--out",
            out.to_str().unwrap(),
        ]);
        runs.push(output(&out));
    }
    assert_eq!(runs[0], runs[1], "two runs give the same bytes");
    assert_eq!(
        runs[0],
        output(&fixtures().join("kubernetes/workload-config")),
        "the golden manifests"
    );

    let mut units = Vec::new();
    for i in 0..2 {
        let (code, out) = systemd(&format!("config-golden-systemd-{i}"));
        assert_eq!(
            code,
            Some(1),
            "the secret forms and the service are refused"
        );
        units.push(with_coverage(&out, tree(&out)));
    }
    assert_eq!(units[0], units[1], "two runs give the same bytes");
    assert_eq!(
        units[0],
        {
            let golden = fixtures().join("systemd/workload-config/build-node");
            with_coverage(&golden, tree(&golden))
        },
        "the golden units"
    );
}

#[test]
fn systemd_writes_text_environment_and_refuses_each_secret_form_and_the_service_by_name() {
    let (code, out) = systemd("config-systemd");
    assert_eq!(code, Some(1));
    let unit = std::fs::read_to_string(out.join("user/poold.service")).unwrap();
    assert!(unit.contains("\nEnvironment=POOLD_LOG=info\n"), "{unit}");
    for word in [
        "POOLD_TOKEN",
        "POOLD_SIGNING",
        "pool-token",
        "LoadCredential",
    ] {
        assert!(!unit.contains(word), "{word} in {unit}");
    }
    let cov = coverage(&beside(&out));
    assert_eq!(
        entry(&cov, S, "parts.poold.environment")["to"],
        "Environment="
    );
    assert_eq!(
        refused(&cov, S),
        [
            (
                "parts.poold.environment.POOLD_TOKEN".to_owned(),
                "environment_secret_no_systemd_form".to_owned()
            ),
            (
                "parts.poold.environment.POOLD_SIGNING".to_owned(),
                "environment_secret_no_systemd_form".to_owned()
            ),
            (
                "parts.poold.secret_files[0]".to_owned(),
                "secret_file_no_systemd_form".to_owned()
            ),
            (
                "parts.api".to_owned(),
                "container_no_systemd_form".to_owned()
            ),
            // The runtime ports systemd does not serve (story:runtime-ports).
            ("parts.api.image".to_owned(), "port_not_served".to_owned()),
        ]
    );
    let n = note(&cov, S, "parts.poold.environment.POOLD_SIGNING");
    assert!(
        n.contains("pool-signing") && n.contains("key private"),
        "{n}"
    );
}

#[test]
fn weft_maps_text_environment_and_args_and_refuses_each_secret_form_by_name() {
    let (code, cov) = weft(&fx(CONFIG), "config-weft");
    assert_eq!(code, Some(1));
    let got = refused(&cov, W);
    for (object, rule) in [
        ("parts.api", "weft_service_unsupported"),
        (
            "parts.api.environment.API_TOKEN",
            "weft_secret_variable_unsupported",
        ),
        (
            "parts.api.environment.DATABASE_URL",
            "weft_secret_variable_unsupported",
        ),
        ("parts.api.secret_files[0]", "weft_secret_file_unsupported"),
        ("parts.api.secret_files[1]", "weft_secret_file_unsupported"),
        ("parts.assistant", "weft_kind_unsupported"),
        (
            "parts.assistant.environment.MODEL_KEY",
            "weft_secret_variable_unsupported",
        ),
        (
            "parts.assistant.secret_files[0]",
            "weft_secret_file_unsupported",
        ),
    ] {
        assert!(
            got.contains(&(object.to_owned(), rule.to_owned())),
            "{object} {rule}: {got:?}"
        );
    }
    for object in [
        "parts.api.environment",
        "parts.api.args",
        "parts.assistant.environment",
        "parts.assistant.args",
    ] {
        assert_eq!(
            status_rule(entry(&cov, W, object)),
            (Some("mapped"), None),
            "{object}"
        );
    }
    let (code, cov) = weft(&fx(HOST), "config-weft-host");
    assert_eq!(code, Some(1));
    let got = refused(&cov, W);
    for (object, rule) in [
        ("parts.poold", "weft_process_secret_unsupported"),
        (
            "parts.poold.secret_files[0]",
            "weft_secret_file_unsupported",
        ),
    ] {
        assert!(
            got.contains(&(object.to_owned(), rule.to_owned())),
            "{object} {rule}: {got:?}"
        );
    }
    for (object, status) in [
        ("parts.poold.environment", "mapped"),
        ("parts.poold.environment.POOLD_TOKEN", "mapped"),
        ("parts.poold.environment.POOLD_SIGNING", "mapped_with_loss"),
    ] {
        assert_eq!(
            status_rule(entry(&cov, W, object)),
            (Some(status), None),
            "{object}: the text variable POOLD_LOG, a grant of pool-token and one of pool-signing"
        );
    }
}
