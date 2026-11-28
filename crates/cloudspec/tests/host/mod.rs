//! The constructs of a host and its scopes: a process workload (kind `process`, isolation `none`
//! with `run_as`, `upgrade`), each accepted or refused by the architecture check by name, and
//! what `generate kubernetes` makes of it.

use serde_json::Value;

use super::{cloudspec, coverage, entry, files, scratch, G};

/// The head of every architecture of these tests: one scope `ws`.
const HEAD: &str = "format: cloudspec-architecture/1
architecture: host
parts:
  ws:
    block: scope
";

/// A process daemon in `ws`; `extra` is appended to its fields (four spaces in).
fn daemon(extra: &str) -> String {
    format!(
        "  poold:
    block: workloads
    kind: process
    shape: daemon
    in: ws
    command: [poold, serve]
{extra}"
    )
}

/// An architecture file under the scratch directory of `name`.
fn arch(name: &str, body: &str) -> String {
    let path = scratch(name).join("arch.yaml");
    std::fs::write(&path, format!("{HEAD}{body}")).unwrap();
    path.to_string_lossy().into_owned()
}

/// `cloudspec check --json` on one file: the exit code and each violation as (rule, subject,
/// the path of its message).
fn violations(file: &str) -> (Option<i32>, Vec<(String, String, String)>) {
    let run = cloudspec(&["check", "--json", file]);
    let out: Value = serde_json::from_slice(&run.stdout).unwrap();
    let v = out[0]["violations"]
        .as_array()
        .unwrap_or_else(|| panic!("{out:#}"))
        .iter()
        .map(|v| {
            let m = v["message"].as_str().unwrap();
            (
                v["rule"].as_str().unwrap().to_owned(),
                v["subject"].as_str().unwrap().to_owned(),
                m.split(':').next().unwrap().to_owned(),
            )
        })
        .collect();
    (run.status.code(), v)
}

fn valid(file: &str) {
    let (code, v) = violations(file);
    assert_eq!((code, v), (Some(0), vec![]), "{file}");
}

fn refused(file: &str, rule: &str, subject: &str, path: &str) {
    let (code, v) = violations(file);
    assert_eq!(code, Some(1), "{file}");
    assert_eq!(
        v,
        vec![(rule.to_owned(), subject.to_owned(), path.to_owned())],
        "{file}"
    );
}

/// `generate kubernetes` on one file: the exit code, the coverage report and the names of the
/// files written.
fn generate(file: &str, name: &str) -> (Option<i32>, Value, Vec<String>) {
    let out = scratch(name).join("out");
    let run = cloudspec(&[
        "generate",
        "kubernetes",
        "--from",
        file,
        "--out",
        out.to_str().unwrap(),
    ]);
    let cov = coverage(&out.join("coverage.json"));
    (run.status.code(), cov, files(&out).into_keys().collect())
}

fn status_rule(e: &Value) -> (&str, Option<&str>) {
    (e["status"].as_str().unwrap(), e["rule"].as_str())
}

#[test]
fn a_process_daemon_under_isolation_none_runs_as_a_named_user_and_may_reload() {
    for (name, run_as, upgrade) in [
        ("deployer-reload", "{user: deployer}", "{reload: {signal: HUP}}"),
        ("named-restart", "{user: builder}", "restart"),
        ("named-usr2", "{user: builder}", "{reload: {signal: USR2}}"),
    ] {
        let f = arch(
            &format!("host-process-{name}"),
            &daemon(&format!(
                "    isolation: none\n    run_as: {run_as}\n    upgrade: {upgrade}\n"
            )),
        );
        valid(&f);
    }
    // A sandboxed process needs no user; no upgrade is restart.
    valid(&arch(
        "host-process-sandboxed",
        &daemon("    isolation: process_sandbox\n"),
    ));
}

#[test]
fn isolation_none_without_a_user_is_refused_as_run_as_missing() {
    for (name, extra) in [
        ("absent", "    isolation: none\n"),
        ("no-user", "    isolation: none\n    run_as: {}\n"),
        ("empty-user", "    isolation: none\n    run_as: {user: ''}\n"),
        ("vary", "    isolation: {value: none, vary: [container]}\n"),
    ] {
        let f = arch(&format!("host-run-as-{name}"), &daemon(extra));
        refused(&f, "run_as_missing", "poold", "parts.poold.run_as");
    }
}

#[test]
fn an_upgrade_other_than_restart_or_reload_with_a_signal_is_an_unknown_value() {
    for (name, upgrade) in [
        ("bare-reload", "reload"),
        ("no-signal", "{reload: {}}"),
        ("lower-case", "{reload: {signal: hup}}"),
        ("prefixed", "{reload: {signal: SIGHUP}}"),
        ("both", "{reload: {signal: HUP}, restart: {}}"),
        ("unknown", "replace"),
    ] {
        let f = arch(
            &format!("host-upgrade-{name}"),
            &daemon(&format!(
                "    isolation: none\n    run_as: {{user: deployer}}\n    upgrade: {upgrade}\n"
            )),
        );
        refused(&f, "unknown_value", "poold", "parts.poold.upgrade");
    }
}

#[test]
fn generate_kubernetes_refuses_a_process_workload_by_name_and_writes_no_manifest() {
    let f = arch(
        "host-generate-process",
        &daemon("    isolation: none\n    run_as: {user: deployer}\n    upgrade: {reload: {signal: HUP}}\n"),
    );
    let (code, cov, written) = generate(&f, "host-generate-process-out");
    assert_eq!(code, Some(1));
    assert_eq!(written, ["coverage.json"], "no manifest on a refusal");
    let e = entry(&cov, G, "parts.poold");
    assert_eq!(
        status_rule(e),
        ("refused", Some("process_no_kubernetes_form"))
    );
    assert!(e["note"].as_str().unwrap().contains("poold"), "{e}");
    let refusals: Vec<&str> = cov["steps"][0]["entries"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|e| e["rule"].as_str())
        .collect();
    assert_eq!(refusals, ["process_no_kubernetes_form"]);
}
