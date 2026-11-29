//! The programs of a binding (`programs: {<part>: {command, environment?, environment_files?}}`,
//! `docs/layers/hosts.md` § Programs): `check --binding` refuses a program for a part the
//! architecture lacks (`binding_unknown_part`), for a part that is no process or snippet
//! (`program_part_kind`), an empty command (`program_command_empty`), a variable name outside the
//! POSIX form or a value that is no string (`program_environment_name`), a relative environment
//! file (`program_file_relative`) and a field or a variable given both in the architecture and in
//! the binding (`program_given_twice`); `generate weft --binding` and `generate systemd
//! --binding` give each named part its program, and the coverage names the binding as the source
//! of each field and variable.

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{beside, cloudspec, coverage, entry, fx, scratch};

const HOST: &str = "architectures/model-gateway-host.yaml";
const PROGRAMS: &str = "weft/model-gateway-host.binding.yaml";
const GOLDEN: &str = "weft/model-gateway-host.submission.json";

fn write(dir: &Path, name: &str, text: &str) -> String {
    let path = dir.join(name);
    std::fs::write(&path, text).unwrap();
    path.to_string_lossy().into_owned()
}

/// `check --json [--binding <binding>] <arch>`: the exit code and the one report.
fn check(arch: &str, binding: Option<&str>) -> (Option<i32>, Value) {
    let mut args = vec!["check", "--json"];
    if let Some(b) = binding {
        args.extend(["--binding", b]);
    }
    args.push(arch);
    let run = cloudspec(&args);
    let out: Value = serde_json::from_slice(&run.stdout).unwrap_or_else(|e| {
        panic!(
            "{e}: {}{}",
            String::from_utf8_lossy(&run.stdout),
            String::from_utf8_lossy(&run.stderr)
        )
    });
    (run.status.code(), out[0].clone())
}

/// The rule and subject of each violation.
fn found(r: &Value) -> Vec<(String, String)> {
    r["violations"]
        .as_array()
        .unwrap_or_else(|| panic!("{r:#}"))
        .iter()
        .map(|v| {
            (
                v["rule"].as_str().unwrap().to_owned(),
                v["subject"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

fn pairs(want: &[(&str, &str)]) -> Vec<(String, String)> {
    want.iter()
        .map(|(r, s)| ((*r).to_owned(), (*s).to_owned()))
        .collect()
}

#[test]
fn the_programs_of_the_fixture_binding_pass_the_check() {
    let (code, r) = check(&fx(HOST), Some(&fx(PROGRAMS)));
    assert_eq!(found(&r), pairs(&[]), "{r:#}");
    assert_eq!(code, Some(0), "{r:#}");
    for rule in [
        "program_part_kind",
        "program_command_empty",
        "program_environment_name",
        "program_file_relative",
        "program_given_twice",
    ] {
        assert_eq!(r["kpis"][rule], 0, "{rule}: {r:#}");
    }
}

#[test]
fn each_fault_of_a_program_is_refused_by_its_rule() {
    let dir = scratch("faults");
    let b = write(
        &dir,
        "b.yaml",
        "binding: a\narchitecture: model-gateway-host\nprograms:\n  ghost: {command: [/usr/bin/true]}\n  workstation: {command: [/usr/bin/true]}\n  session: {command: [/usr/bin/true]}\n  gateway: {command: [], environment_files: [/etc/example/gateway.env]}\n  pool: {command: [/usr/bin/true], environment_files: [relative.env, /etc/example/pool.env]}\n",
    );
    let (code, r) = check(&fx(HOST), Some(&b));
    assert_eq!(code, Some(1), "{r:#}");
    assert_eq!(
        found(&r),
        pairs(&[
            ("binding_unknown_part", "ghost"),
            ("program_part_kind", "workstation"),
            ("program_part_kind", "session"),
            ("program_command_empty", "gateway"),
            ("program_given_twice", "gateway"),
            ("program_file_relative", "pool"),
        ]),
        "{r:#}"
    );
    let messages: Vec<&str> = r["violations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["message"].as_str().unwrap())
        .collect();
    assert!(
        messages[0].starts_with("binding.programs.ghost: "),
        "{}",
        messages[0]
    );
    assert!(
        messages[3].contains("binding.programs.gateway.command"),
        "{}",
        messages[3]
    );
    assert!(
        messages[4].contains("environment_files"),
        "the field given twice: {}",
        messages[4]
    );
    assert!(messages[5].contains("relative.env"), "{}", messages[5]);
}

#[test]
fn a_command_given_in_the_architecture_and_the_binding_is_refused() {
    let dir = scratch("twice");
    let text = std::fs::read_to_string(fx(HOST)).unwrap();
    let from = "  pool:\n    kind: process\n";
    assert!(text.contains(from));
    let arch_text = text.replacen(
        from,
        "  pool:\n    kind: process\n    command: [/usr/bin/true]\n",
        1,
    );
    std::fs::copy(
        fx("architectures/credential_pool.contract.yaml"),
        dir.join("credential_pool.contract.yaml"),
    )
    .unwrap();
    let arch = write(&dir, "arch.yaml", &arch_text);
    let (code, r) = check(&arch, Some(&fx(PROGRAMS)));
    assert_eq!(code, Some(1), "{r:#}");
    assert_eq!(
        found(&r),
        pairs(&[("program_given_twice", "pool")]),
        "{r:#}"
    );
}

/// The architecture of the host variant with `environment` on the part `pool`, in a scratch
/// directory beside the contract it names.
fn host_with_pool_environment(name: &str, environment: &str) -> String {
    let dir = scratch(name);
    let text = std::fs::read_to_string(fx(HOST)).unwrap();
    let from = "  pool:\n    kind: process\n";
    assert!(text.contains(from));
    let arch_text = text.replacen(
        from,
        &format!("  pool:\n    kind: process\n    environment: {environment}\n"),
        1,
    );
    std::fs::copy(
        fx("architectures/credential_pool.contract.yaml"),
        dir.join("credential_pool.contract.yaml"),
    )
    .unwrap();
    write(&dir, "arch.yaml", &arch_text)
}

#[test]
fn an_environment_name_outside_the_posix_form_or_a_value_that_is_no_string_is_refused() {
    let dir = scratch("env-name");
    let b = write(
        &dir,
        "b.yaml",
        "binding: a\narchitecture: model-gateway-host\nprograms:\n  gateway: {command: [/usr/bin/true], environment: {GATEWAY_LOG: info, _X1: a}}\n  pool: {command: [/usr/bin/true], environment: {log-level: info, 1ST: a, lower: b, POOL_PORT: 8401, POOL_KEY: {secret: pool}}}\n  local-models: {command: [/usr/bin/true], environment: [MODELS_DIR]}\n",
    );
    let (code, r) = check(&fx(HOST), Some(&b));
    assert_eq!(code, Some(1), "{r:#}");
    assert_eq!(
        found(&r),
        pairs(&[
            ("program_environment_name", "pool"),
            ("program_environment_name", "pool"),
            ("program_environment_name", "pool"),
            ("program_environment_name", "pool"),
            ("program_environment_name", "pool"),
            ("program_environment_name", "local-models"),
        ]),
        "{r:#}"
    );
    assert_eq!(r["kpis"]["program_environment_name"], 6, "{r:#}");
    let messages: Vec<&str> = r["violations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["message"].as_str().unwrap())
        .collect();
    for (i, at) in [
        "binding.programs.pool.environment.log-level",
        "binding.programs.pool.environment.1ST",
        "binding.programs.pool.environment.lower",
        "binding.programs.pool.environment.POOL_PORT",
        "binding.programs.pool.environment.POOL_KEY",
        "binding.programs.local-models.environment",
    ]
    .iter()
    .enumerate()
    {
        assert!(
            messages[i].starts_with(&format!("{at}: ")),
            "{}",
            messages[i]
        );
    }
}

#[test]
fn an_environment_name_the_architecture_sets_is_given_twice() {
    let arch = host_with_pool_environment("env-twice", "{POOL_LOG: info, POOL_MODE: a}");
    let dir = scratch("env-twice-binding");
    let b = write(
        &dir,
        "b.yaml",
        "binding: a\narchitecture: model-gateway-host\nprograms:\n  gateway: {command: [/usr/bin/true]}\n  pool: {command: [/usr/bin/true], environment: {POOL_DIR: /srv/example/pool, POOL_LOG: debug}}\n",
    );
    let (code, r) = check(&arch, Some(&b));
    assert_eq!(code, Some(1), "{r:#}");
    assert_eq!(
        found(&r),
        pairs(&[("program_given_twice", "pool")]),
        "{r:#}"
    );
    let message = r["violations"][0]["message"].as_str().unwrap();
    assert!(
        message.starts_with("binding.programs.pool.environment.POOL_LOG: "),
        "{message}"
    );
    assert!(
        message.contains("parts.pool.environment.POOL_LOG"),
        "{message}"
    );
}

#[test]
fn the_broken_examples_of_the_environment_refuse_each_name() {
    let (code, r) = check(
        &fx("architectures/broken/program_given_twice.yaml"),
        Some(&fx("architectures/broken/program_given_twice.binding.yaml")),
    );
    assert_eq!(code, Some(1), "{r:#}");
    let at: Vec<&str> = r["violations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["message"].as_str().unwrap().split(": ").next().unwrap())
        .collect();
    assert_eq!(
        at,
        [
            "binding.programs.indexer.command",
            "binding.programs.indexer.environment.INDEXER_LOG",
        ],
        "{r:#}"
    );
    let (code, r) = check(
        &fx("architectures/broken/program_environment_name.yaml"),
        Some(&fx(
            "architectures/broken/program_environment_name.binding.yaml",
        )),
    );
    assert_eq!(code, Some(1), "{r:#}");
    assert_eq!(
        found(&r),
        pairs(&[("program_environment_name", "indexer")]),
        "{r:#}"
    );
}

#[test]
fn generate_weft_merges_the_environment_of_the_binding_with_the_parts_own() {
    let arch = host_with_pool_environment("env-merge", "{POOL_LOG: info}");
    let dir = scratch("env-merge-binding");
    let b = write(
        &dir,
        "b.yaml",
        "binding: a\narchitecture: model-gateway-host\nprograms:\n  gateway: {command: [/usr/bin/true]}\n  pool: {command: [/usr/bin/true], environment: {POOL_DIR: /srv/example/pool}}\n  local-models: {command: [/usr/bin/true]}\n",
    );
    let out = dir.join("submission.json");
    let run = cloudspec(&[
        "generate",
        "weft",
        "--from",
        &arch,
        "--binding",
        &b,
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    let doc: Value = serde_json::from_slice(&std::fs::read(&out).unwrap()).unwrap();
    assert_eq!(
        doc["architecture"]["parts"]["pool"]["environment"],
        serde_json::json!({"POOL_LOG": "info", "POOL_DIR": "/srv/example/pool"})
    );
    let given = weft_entry(&doc, "parts.pool.environment.POOL_DIR");
    assert_eq!(given["status"], "mapped", "{given:#}");
    assert_eq!(given["source"], "binding", "{given:#}");
    let own = weft_entry(&doc, "parts.pool.environment");
    assert_eq!(own["status"], "mapped", "{own:#}");
    assert!(own.get("source").is_none(), "{own:#}");
    let names: Vec<&str> = doc["coverage"]["steps"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| s["entries"].as_array().unwrap())
        .filter_map(|e| e["object"].as_str())
        .filter(|o| o.starts_with("parts.pool.environment."))
        .collect();
    assert_eq!(names, ["parts.pool.environment.POOL_DIR"]);
}

#[test]
fn a_snippet_takes_a_command_and_no_environment_file() {
    let dir = scratch("snippet");
    let text = std::fs::read_to_string(fx("weft/snippet.yaml")).unwrap();
    let from = "    command:\n    - sh\n    - -c\n    - echo hello\n";
    assert!(text.contains(from));
    let arch = write(&dir, "snippet.yaml", &text.replacen(from, "", 1));
    let ok = write(
        &dir,
        "ok.yaml",
        "binding: a\narchitecture: hello\nprograms:\n  hello: {command: [/usr/bin/true]}\n",
    );
    let (code, r) = check(&arch, Some(&ok));
    assert_eq!(found(&r), pairs(&[]), "{r:#}");
    assert_eq!(code, Some(0));
    let files = write(
        &dir,
        "files.yaml",
        "binding: a\narchitecture: hello\nprograms:\n  hello: {command: [/usr/bin/true], environment_files: [/etc/example/hello.env]}\n",
    );
    let (code, r) = check(&arch, Some(&files));
    assert_eq!(code, Some(1));
    assert_eq!(found(&r), pairs(&[("program_part_kind", "hello")]), "{r:#}");
    let env = write(
        &dir,
        "env.yaml",
        "binding: a\narchitecture: hello\nprograms:\n  hello: {command: [/usr/bin/true], environment: {HELLO_NAME: world}}\n",
    );
    let (code, r) = check(&arch, Some(&env));
    assert_eq!(
        found(&r),
        pairs(&[]),
        "a snippet reads an environment: {r:#}"
    );
    assert_eq!(code, Some(0));
}

/// `generate weft --from <HOST> [--binding <b>]` into a fresh file: the run and the file's bytes,
/// if one was written.
fn weft(name: &str, binding: Option<&str>) -> (std::process::Output, Option<Vec<u8>>) {
    let out = scratch(name).join("submission.json");
    let host = fx(HOST);
    let mut args = vec!["generate", "weft", "--from", host.as_str()];
    if let Some(b) = binding {
        args.extend(["--binding", b]);
    }
    args.extend(["--out", out.to_str().unwrap()]);
    let run = cloudspec(&args);
    (run, std::fs::read(&out).ok())
}

fn weft_entry<'a>(doc: &'a Value, object: &str) -> &'a Value {
    entry(&doc["coverage"], "generate weft", object)
}

#[test]
fn generate_weft_gives_each_process_the_program_of_the_binding_and_the_golden_submission() {
    let (run, bytes) = weft("host", Some(&fx(PROGRAMS)));
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let bytes = bytes.expect("a submission is written");
    let golden = std::fs::read(fx(GOLDEN)).unwrap_or_default();
    assert!(bytes == golden, "differs from fixtures/{GOLDEN}");
    let doc: Value = serde_json::from_slice(&bytes).unwrap();
    let parts = &doc["architecture"]["parts"];
    assert_eq!(
        parts["gateway"]["command"],
        serde_json::json!(["/usr/bin/true", "--listen", "127.0.0.1:8400"])
    );
    assert_eq!(
        parts["pool"]["command"],
        serde_json::json!(["/usr/bin/true", "--listen", "127.0.0.1:8401"])
    );
    assert_eq!(
        parts["pool"]["environment_files"],
        serde_json::json!([{"path": "/etc/example/pool.env"}])
    );
    assert_eq!(
        parts["gateway"]["environment_files"],
        serde_json::json!([{"path": "${home}/.config/model-gateway/credentials.env"}]),
        "the architecture's own file stays as written"
    );
    assert_eq!(
        doc["binding"]["programs"]["pool"]["command"][0], "/usr/bin/true",
        "the binding goes in as read"
    );
    for object in [
        "parts.gateway.command",
        "parts.pool.command",
        "parts.pool.environment_files[0]",
    ] {
        let e = weft_entry(&doc, object);
        assert_eq!(e["status"], "mapped", "{object}: {e:#}");
        assert_eq!(e["source"], "binding", "{object}: {e:#}");
    }
    let own = weft_entry(&doc, "parts.gateway.environment_files[0]");
    assert!(own.get("source").is_none(), "{own:#}");
    assert_eq!(
        parts["local-models"]["environment"],
        serde_json::json!({"MODELS_DIR": "/srv/example/models"}),
        "the binding's environment goes in on the part"
    );
    let env = weft_entry(&doc, "parts.local-models.environment");
    assert_eq!(env["status"], "mapped", "{env:#}");
    let given = weft_entry(&doc, "parts.local-models.environment.MODELS_DIR");
    assert_eq!(given["status"], "mapped", "{given:#}");
    assert_eq!(given["source"], "binding", "{given:#}");
    let counts = &doc["coverage"]["steps"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["step"] == "generate weft")
        .unwrap()["counts"];
    assert_eq!(counts["refused"], 0, "{counts:#}");
    for part in ["parts.gateway", "parts.pool", "parts.local-models"] {
        assert_eq!(weft_entry(&doc, part)["status"], "mapped", "{part}");
    }
}

#[test]
fn without_a_program_each_process_without_a_command_is_still_refused() {
    let (run, bytes) = weft("bare", None);
    assert_eq!(run.status.code(), Some(1));
    let doc: Value = serde_json::from_slice(&bytes.unwrap()).unwrap();
    for part in ["parts.gateway", "parts.pool"] {
        let e = weft_entry(&doc, part);
        assert_eq!(e["rule"], "weft_process_command", "{part}: {e:#}");
    }
    let dir = scratch("other");
    let b = write(
        &dir,
        "b.yaml",
        "binding: a\narchitecture: model-gateway-host\nprograms:\n  gateway: {command: [/usr/bin/true]}\n",
    );
    let (run, bytes) = weft("one", Some(&b));
    assert_eq!(run.status.code(), Some(1));
    let doc: Value = serde_json::from_slice(&bytes.unwrap()).unwrap();
    assert_eq!(weft_entry(&doc, "parts.gateway")["status"], "mapped");
    assert_eq!(
        weft_entry(&doc, "parts.pool")["rule"],
        "weft_process_command"
    );
}

#[test]
fn a_binding_whose_programs_the_check_refuses_writes_no_submission() {
    let dir = scratch("refused");
    let b = write(
        &dir,
        "b.yaml",
        "binding: a\narchitecture: model-gateway-host\nprograms:\n  gateway: {command: []}\n  pool: {command: [/usr/bin/true]}\n",
    );
    let (run, bytes) = weft("refused-run", Some(&b));
    assert_eq!(run.status.code(), Some(1));
    assert!(bytes.is_none(), "no submission is written");
    let report: Value = serde_json::from_slice(&run.stdout).unwrap();
    assert_eq!(report[0]["violations"][0]["rule"], "program_command_empty");
}

#[test]
fn generate_systemd_writes_the_program_of_the_binding_as_exec_start_and_environment_file() {
    let out = scratch("units").join("out");
    let host = fx(HOST);
    let programs = fx(PROGRAMS);
    let run = cloudspec(&[
        "generate",
        "systemd",
        "--from",
        &host,
        "--binding",
        &programs,
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let unit = |n: &str| std::fs::read_to_string(out.join("user").join(n)).unwrap();
    let pool = unit("pool.service");
    assert!(
        pool.lines()
            .any(|l| l == "ExecStart=/usr/bin/true --listen 127.0.0.1:8401"),
        "{pool}"
    );
    assert!(
        pool.lines()
            .any(|l| l == "EnvironmentFile=/etc/example/pool.env"),
        "{pool}"
    );
    let gateway = unit("gateway.service");
    assert!(
        gateway
            .lines()
            .any(|l| l == "ExecStart=/usr/bin/true --listen 127.0.0.1:8400"),
        "{gateway}"
    );
    let cov = coverage(&beside(&out));
    for object in [
        "parts.gateway.command",
        "parts.pool.command",
        "parts.pool.environment_files[0]",
    ] {
        let e = entry(&cov, "generate systemd", object);
        assert_eq!(e["status"], "mapped", "{object}: {e:#}");
        assert_eq!(e["source"], "binding", "{object}: {e:#}");
    }
    let own = entry(
        &cov,
        "generate systemd",
        "parts.gateway.environment_files[0]",
    );
    assert!(own.get("source").is_none(), "{own:#}");
    let local = unit("local-models.service");
    assert!(
        local
            .lines()
            .any(|l| l == "Environment=MODELS_DIR=/srv/example/models"),
        "{local}"
    );
    let given = entry(
        &cov,
        "generate systemd",
        "parts.local-models.environment.MODELS_DIR",
    );
    assert_eq!(given["status"], "mapped", "{given:#}");
    assert_eq!(given["source"], "binding", "{given:#}");
}

/// A service and an agent with environment, arguments and secret files, rendered to Kubernetes.
const CONFIG: &str = "architectures/workload-config.yaml";
/// A process and a service on one build node, rendered to systemd.
const CONFIG_HOST: &str = "architectures/workload-config-host.yaml";

/// `generate kubernetes --from <arch> --binding <b>` into a fresh directory: the run and the
/// output directory.
fn kubernetes(name: &str, arch: &str, binding: &str) -> (std::process::Output, PathBuf) {
    let out = scratch(name).join("out");
    let run = cloudspec(&[
        "generate",
        "kubernetes",
        "--from",
        arch,
        "--binding",
        binding,
        "--out",
        out.to_str().unwrap(),
    ]);
    (run, out)
}

/// The `env` of the first container of the pod template of a written manifest: each name with
/// its `value`, or `secret <name>/<key>` for a `secretKeyRef`.
fn container_env(out: &Path, file: &str) -> Vec<(String, String)> {
    let doc: serde_norway::Value =
        serde_norway::from_slice(&std::fs::read(out.join(file)).unwrap()).unwrap();
    let spec = &doc["spec"]["template"]["spec"];
    spec["containers"][0]["env"]
        .as_sequence()
        .unwrap_or_else(|| panic!("{file}: no env"))
        .iter()
        .map(|e| {
            let name = e["name"].as_str().unwrap().to_owned();
            let value = match e["value"].as_str() {
                Some(v) => v.to_owned(),
                None => {
                    let r = &e["valueFrom"]["secretKeyRef"];
                    format!(
                        "secret {}/{}",
                        r["name"].as_str().unwrap(),
                        r["key"].as_str().unwrap()
                    )
                }
            };
            (name, value)
        })
        .collect()
}

#[test]
fn a_service_or_an_agent_takes_an_environment_alone_from_the_binding() {
    let dir = scratch("workload-env");
    let ok = write(
        &dir,
        "ok.yaml",
        "binding: a\narchitecture: workload-config\nprograms:\n  api: {environment: {REGION: example-region}}\n  assistant: {environment: {TEAM: shop}}\n",
    );
    let (code, r) = check(&fx(CONFIG), Some(&ok));
    assert_eq!(found(&r), pairs(&[]), "{r:#}");
    assert_eq!(code, Some(0), "{r:#}");
    let faults = write(
        &dir,
        "faults.yaml",
        "binding: a\narchitecture: workload-config\nprograms:\n  api: {command: [/usr/bin/true], environment_files: [/etc/example/api.env], environment: {REGION: example-region}}\n  assistant: {environment: {LOG_LEVEL: debug, region: a, WORKERS: 2}}\n",
    );
    let (code, r) = check(&fx(CONFIG), Some(&faults));
    assert_eq!(code, Some(1), "{r:#}");
    assert_eq!(
        found(&r),
        pairs(&[
            ("program_part_kind", "api"),
            ("program_part_kind", "api"),
            ("program_environment_name", "assistant"),
            ("program_environment_name", "assistant"),
            ("program_given_twice", "assistant"),
        ]),
        "{r:#}"
    );
    let at: Vec<&str> = r["violations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["message"].as_str().unwrap().split(": ").next().unwrap())
        .collect();
    assert_eq!(
        at,
        [
            "binding.programs.api.command",
            "binding.programs.api.environment_files",
            "binding.programs.assistant.environment.region",
            "binding.programs.assistant.environment.WORKERS",
            "binding.programs.assistant.environment.LOG_LEVEL",
        ],
        "{r:#}"
    );
    assert_eq!(r["kpis"]["program_command_empty"], 0, "{r:#}");
}

#[test]
fn generate_kubernetes_writes_the_environment_of_the_binding_after_the_architectures_in_name_order()
{
    let dir = scratch("kubernetes-env-binding");
    let b = write(
        &dir,
        "b.yaml",
        "binding: a\narchitecture: workload-config\nprograms:\n  api: {environment: {ZONE: example-zone, REGION: example-region}}\n  assistant: {environment: {TEAM: shop}}\n",
    );
    let (run, out) = kubernetes("kubernetes-env", &fx(CONFIG), &b);
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(
        container_env(&out, "deployment-shop-api.yaml"),
        pairs(&[
            ("ALLOWED_HOSTS", "api.shop.svc,localhost"),
            ("PORT", "8080"),
            ("DEBUG", "false"),
            ("API_TOKEN", "secret api-token/API_TOKEN"),
            ("DATABASE_URL", "secret database/url"),
            ("REGION", "example-region"),
            ("ZONE", "example-zone"),
        ])
    );
    let job: Vec<String> = container_env(&out, "job-shop-assistant.yaml")
        .into_iter()
        .map(|(n, _)| n)
        .collect();
    assert_eq!(
        job,
        [
            "CLOUDSPEC_AGENT_DOCUMENT",
            "CLOUDSPEC_AGENT_DIGEST",
            "LOG_LEVEL",
            "MODEL_KEY",
            "TEAM"
        ]
    );
    let cov = coverage(&beside(&out));
    for object in [
        "parts.api.environment.REGION",
        "parts.api.environment.ZONE",
        "parts.assistant.environment.TEAM",
    ] {
        let e = entry(&cov, "generate kubernetes", object);
        assert_eq!(e["status"], "mapped", "{object}: {e:#}");
        assert_eq!(e["source"], "binding", "{object}: {e:#}");
    }
    let given: Vec<&str> = cov["steps"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| s["entries"].as_array().unwrap())
        .filter(|e| e["source"] == "binding")
        .filter_map(|e| e["object"].as_str())
        .collect();
    assert_eq!(
        given,
        [
            "parts.api.environment.REGION",
            "parts.api.environment.ZONE",
            "parts.assistant.environment.TEAM",
        ]
    );
}

#[test]
fn generate_kubernetes_refuses_a_program_the_check_refuses_and_writes_no_manifest() {
    let dir = scratch("kubernetes-refused-binding");
    for (name, program, rule) in [
        (
            "command",
            "api: {command: [/usr/bin/true]}",
            "program_part_kind",
        ),
        (
            "twice",
            "api: {environment: {PORT: '9090'}}",
            "program_given_twice",
        ),
        (
            "name",
            "api: {environment: {region: a}}",
            "program_environment_name",
        ),
    ] {
        let b = write(
            &dir,
            &format!("{name}.yaml"),
            &format!("binding: a\narchitecture: workload-config\nprograms:\n  {program}\n"),
        );
        let (run, out) = kubernetes(&format!("kubernetes-refused-{name}"), &fx(CONFIG), &b);
        assert_eq!(run.status.code(), Some(1), "{name}");
        let written = std::fs::read_dir(&out)
            .map(|d| d.count())
            .unwrap_or_default();
        assert_eq!(written, 0, "{name}: no manifest is written");
        let report: Value = serde_json::from_slice(&run.stdout)
            .unwrap_or_else(|e| panic!("{name}: {e}: {}", String::from_utf8_lossy(&run.stdout)));
        assert_eq!(
            report[0]["violations"][0]["rule"], rule,
            "{name}: {report:#}"
        );
    }
}

#[test]
fn systemd_refuses_the_service_the_binding_gives_an_environment_and_weft_carries_it() {
    let dir = scratch("other-targets");
    let host = write(
        &dir,
        "host.yaml",
        "binding: a\narchitecture: workload-config-host\nprograms:\n  api: {environment: {REGION: example-region}}\n",
    );
    let out = dir.join("units");
    let run = cloudspec(&[
        "generate",
        "systemd",
        "--from",
        &fx(CONFIG_HOST),
        "--binding",
        &host,
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(
        run.status.code(),
        Some(1),
        "the secret forms and the service are refused: {}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(out.join("user/poold.service").is_file(), "the process unit");
    let cov = coverage(&beside(&out));
    let api = entry(&cov, "generate systemd", "parts.api");
    assert_eq!(api["status"], "refused", "{api:#}");
    assert_eq!(api["rule"], "container_no_systemd_form", "{api:#}");
    let mapped: Vec<&str> = cov["steps"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| s["entries"].as_array().unwrap())
        .filter(|e| e["status"] != "refused")
        .filter_map(|e| e["object"].as_str())
        .filter(|o| o.starts_with("parts.api"))
        .collect();
    assert_eq!(
        mapped,
        Vec::<&str>::new(),
        "the variable is inside the refused service"
    );

    let b = write(
        &dir,
        "config.yaml",
        "binding: a\narchitecture: workload-config\nprograms:\n  api: {environment: {REGION: example-region}}\n",
    );
    let sub = dir.join("submission.json");
    let run = cloudspec(&[
        "generate",
        "weft",
        "--from",
        &fx(CONFIG),
        "--binding",
        &b,
        "--out",
        sub.to_str().unwrap(),
    ]);
    assert_eq!(
        run.status.code(),
        Some(1),
        "the service is refused as without the binding: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    let doc: Value = serde_json::from_slice(&std::fs::read(&sub).unwrap()).unwrap();
    assert_eq!(
        doc["architecture"]["parts"]["api"]["environment"]["REGION"],
        "example-region"
    );
    let given = weft_entry(&doc, "parts.api.environment.REGION");
    assert_eq!(given["status"], "mapped", "{given:#}");
    assert_eq!(given["source"], "binding", "{given:#}");
}
