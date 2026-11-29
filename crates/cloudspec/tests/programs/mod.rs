//! The programs of a binding (`programs: {<part>: {command, environment_files?}}`,
//! `docs/layers/hosts.md` § Programs): `check --binding` refuses a program for a part the
//! architecture lacks (`binding_unknown_part`), for a part that is no process or snippet
//! (`program_part_kind`), an empty command (`program_command_empty`), a relative environment file
//! (`program_file_relative`) and a field given both in the architecture and in the binding
//! (`program_given_twice`); `generate weft --binding` and `generate systemd --binding` give each
//! named part its program, and the coverage names the binding as the source of each field.

use std::path::Path;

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
    // Every process gets its program; what weft still refuses is the gateway's two upstream
    // needs (contract ports weft does not read) and the link to the hosted provider outside.
    assert_eq!(
        run.status.code(),
        Some(1),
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
        "parts.local-models.command",
    ] {
        let e = weft_entry(&doc, object);
        assert_eq!(e["status"], "mapped", "{object}: {e:#}");
        assert_eq!(e["source"], "binding", "{object}: {e:#}");
    }
    let own = weft_entry(&doc, "parts.gateway.environment_files[0]");
    assert!(own.get("source").is_none(), "{own:#}");
    for part in ["parts.pool", "parts.local-models"] {
        assert_eq!(weft_entry(&doc, part)["status"], "mapped", "{part}");
    }
    assert_eq!(
        weft_entry(&doc, "parts.gateway")["status"],
        "mapped_with_loss",
        "the gateway runs without its upstream need ports"
    );
    let refused: Vec<(&str, &str)> = doc["coverage"]["steps"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| s["entries"].as_array().unwrap())
        .filter(|e| e["status"] == "refused")
        .map(|e| (e["object"].as_str().unwrap(), e["rule"].as_str().unwrap()))
        .collect();
    assert_eq!(
        refused,
        [
            ("parts.gateway.ports[1]", "weft_network_unsupported"),
            ("parts.gateway.ports[2]", "weft_network_unsupported"),
            ("links[2]", "weft_link_port_not_served"),
        ]
    );
}

#[test]
fn without_a_program_each_process_without_a_command_is_still_refused() {
    let (run, bytes) = weft("bare", None);
    assert_eq!(run.status.code(), Some(1));
    let doc: Value = serde_json::from_slice(&bytes.unwrap()).unwrap();
    for part in ["parts.gateway", "parts.pool", "parts.local-models"] {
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
    assert_eq!(
        weft_entry(&doc, "parts.gateway")["status"],
        "mapped_with_loss",
        "given its program, the gateway runs, without its upstream need ports"
    );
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
}
