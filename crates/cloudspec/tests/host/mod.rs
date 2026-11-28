//! The constructs of a host and its scopes: a process workload (kind `process`, isolation `none`
//! with `run_as`, `upgrade`), a scope's `placement`, each accepted or refused by the architecture
//! check by name, and what `generate kubernetes` makes of it (golden:
//! `fixtures/kubernetes/host-services`).

use serde_json::Value;

use super::{cloudspec, coverage, entry, files, fixtures, fx, ok, scratch, G};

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

/// An architecture whose scope `ws` has the placement `p`.
fn placed(name: &str, p: &str) -> String {
    let path = scratch(name).join("arch.yaml");
    let text = format!("{HEAD}    placement: {p}\n");
    std::fs::write(&path, text).unwrap();
    path.to_string_lossy().into_owned()
}

#[test]
fn a_scope_is_placed_on_a_host_or_on_a_leased_pool() {
    for (name, p) in [
        ("host", "{host: workstation}"),
        ("pool", "{pool: build}"),
        ("lease", "{pool: build, lease: {max_hours: 8}}"),
    ] {
        valid(&placed(&format!("host-placement-{name}"), p));
    }
}

#[test]
fn a_placement_of_another_form_is_refused_as_placement_form() {
    for (name, p) in [
        ("both", "{host: workstation, pool: build}"),
        ("neither", "{}"),
        ("lease-on-host", "{host: workstation, lease: {max_hours: 8}}"),
        ("zero-hours", "{pool: build, lease: {max_hours: 0}}"),
        ("lease-form", "{pool: build, lease: {hours: 8}}"),
        ("unknown-key", "{pool: build, zone: a}"),
        ("empty-host", "{host: ''}"),
        ("scalar", "workstation"),
    ] {
        let f = placed(&format!("host-placement-bad-{name}"), p);
        refused(&f, "placement_form", "ws", "parts.ws.placement");
    }
}

#[test]
fn a_host_placement_is_a_node_selector_with_loss_and_a_pool_a_node_affinity() {
    let from = fx("cloudspec/host-services.yaml");
    let out = scratch("host-services").join("out");
    ok(&[
        "generate",
        "kubernetes",
        "--from",
        &from,
        "--out",
        out.to_str().unwrap(),
    ]);
    let golden = fixtures().join("kubernetes/host-services");
    assert_eq!(files(&out), files(&golden));
    let read = |f: &str| -> serde_norway::Value {
        serde_norway::from_slice(&std::fs::read(golden.join(f)).unwrap()).unwrap()
    };
    let queue = read("deployment-workstation-queue.yaml");
    let pod = &queue["spec"]["template"]["spec"];
    assert_eq!(
        pod["nodeSelector"]["kubernetes.io/hostname"].as_str(),
        Some("workstation")
    );
    assert!(pod.get("affinity").is_none());
    let runner = read("deployment-build-node-runner.yaml");
    let pod = &runner["spec"]["template"]["spec"];
    let expr = &pod["affinity"]["nodeAffinity"]["requiredDuringSchedulingIgnoredDuringExecution"]
        ["nodeSelectorTerms"][0]["matchExpressions"][0];
    assert_eq!(expr["key"].as_str(), Some("cloudspec/pool"));
    assert_eq!(expr["operator"].as_str(), Some("In"));
    assert_eq!(expr["values"][0].as_str(), Some("build"));
    assert!(pod.get("nodeSelector").is_none());
    let cov = coverage(&golden.join("coverage.json"));
    assert_eq!(
        entry(&cov, G, "parts.workstation.placement")["status"],
        "mapped_with_loss"
    );
    assert_eq!(entry(&cov, G, "parts.build-node.placement")["status"], "mapped");
    let lease = entry(&cov, G, "parts.build-node.placement.lease");
    assert_eq!(lease["status"], "mapped_with_loss");
    assert!(lease["note"].as_str().unwrap().contains("8 h"), "{lease}");
}

/// A process daemon under isolation none with the host directories `v` (a YAML flow list).
fn with_volumes(name: &str, v: &str) -> String {
    arch(
        name,
        &daemon(&format!(
            "    isolation: none\n    run_as: {{user: deployer}}\n    volumes: {v}\n"
        )),
    )
}

#[test]
fn a_host_directory_is_mounted_at_its_own_path_or_an_absolute_one() {
    for (name, v) in [
        ("same", "[{host_path: /srv/checkouts, mount: same, mode: rw}]"),
        ("other", "[{host_path: /srv/checkouts, mount: /work, mode: ro}]"),
        (
            "two",
            "[{host_path: /a, mount: same, mode: ro}, {host_path: /b, mount: /c, mode: rw}]",
        ),
    ] {
        valid(&with_volumes(&format!("host-volume-{name}"), v));
    }
}

#[test]
fn a_relative_host_path_or_mount_is_refused_as_host_path_relative() {
    for (name, v) in [
        ("host", "[{host_path: srv/checkouts, mount: same, mode: rw}]"),
        ("mount", "[{host_path: /srv/checkouts, mount: work, mode: rw}]"),
        ("missing", "[{mount: same, mode: rw}]"),
    ] {
        let f = with_volumes(&format!("host-volume-bad-{name}"), v);
        refused(&f, "host_path_relative", "poold", "parts.poold.volumes[0]");
    }
    for (name, v) in [
        ("mode", "[{host_path: /srv, mount: same, mode: rwx}]"),
        ("key", "[{host_path: /srv, mount: same, mode: ro, size: 1Gi}]"),
        ("scalar", "[/srv]"),
    ] {
        let f = with_volumes(&format!("host-volume-form-{name}"), v);
        refused(&f, "unknown_value", "poold", "parts.poold.volumes[0]");
    }
    let f = with_volumes("host-volume-not-list", "/srv");
    refused(&f, "unknown_value", "poold", "parts.poold.volumes");
}

#[test]
fn a_host_directory_is_a_host_path_volume_mapped_with_loss() {
    let golden = fixtures().join("kubernetes/host-services");
    let runner: serde_norway::Value = serde_norway::from_slice(
        &std::fs::read(golden.join("deployment-build-node-runner.yaml")).unwrap(),
    )
    .unwrap();
    let pod = &runner["spec"]["template"]["spec"];
    let vol = &pod["volumes"][0];
    assert_eq!(vol["hostPath"]["path"].as_str(), Some("/srv/checkouts"));
    assert_eq!(vol["hostPath"]["type"].as_str(), Some("Directory"));
    let mount = &pod["containers"][0]["volumeMounts"][0];
    assert_eq!(mount["name"], vol["name"]);
    assert_eq!(mount["mountPath"].as_str(), Some("/srv/checkouts"));
    assert_eq!(mount["readOnly"].as_bool(), Some(true));
    let cov = coverage(&golden.join("coverage.json"));
    for (part, at) in [("runner", "/srv/checkouts"), ("queue", "/data")] {
        let e = entry(&cov, G, &format!("parts.{part}.volumes[0]"));
        assert_eq!(e["status"], "mapped_with_loss", "{e}");
        let note = e["note"].as_str().unwrap();
        assert!(note.starts_with("node-local data") && note.contains(at), "{e}");
    }
}
