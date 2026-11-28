//! The constructs of a host and its scopes: a process workload (kind `process`, isolation `none`
//! with `run_as`, `upgrade`), a scope's `placement`, each accepted or refused by the architecture
//! check by name, and what `generate kubernetes` makes of it (golden:
//! `fixtures/kubernetes/host-services`).

use serde_json::Value;

use super::{beside, cloudspec, coverage, entry, files, fixtures, fx, ok, output, scratch, G};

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

/// `generate kubernetes` on one file: the exit code, the coverage report, the names of the files
/// written and the output directory.
fn generate(file: &str, name: &str) -> (Option<i32>, Value, Vec<String>, std::path::PathBuf) {
    let out = scratch(name).join("out");
    let run = cloudspec(&[
        "generate",
        "kubernetes",
        "--from",
        file,
        "--out",
        out.to_str().unwrap(),
    ]);
    let cov = coverage(&beside(&out));
    let names = files(&out).into_keys().collect();
    (run.status.code(), cov, names, out)
}

fn status_rule(e: &Value) -> (&str, Option<&str>) {
    (e["status"].as_str().unwrap(), e["rule"].as_str())
}

#[test]
fn a_process_daemon_under_isolation_none_runs_as_a_named_user_and_may_reload() {
    for (name, run_as, upgrade) in [
        (
            "deployer-reload",
            "{user: deployer}",
            "{reload: {signal: HUP}}",
        ),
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
        (
            "empty-user",
            "    isolation: none\n    run_as: {user: ''}\n",
        ),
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
    let (code, cov, written, _) = generate(&f, "host-generate-process-out");
    assert_eq!(code, Some(1));
    assert!(written.is_empty(), "no manifest on a refusal: {written:?}");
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
        (
            "lease-on-host",
            "{host: workstation, lease: {max_hours: 8}}",
        ),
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
    let from = fx("architectures/host-services.yaml");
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
    assert_eq!(output(&out), output(&golden));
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
    let cov = coverage(&beside(&golden));
    assert_eq!(
        entry(&cov, G, "parts.workstation.placement")["status"],
        "mapped_with_loss"
    );
    assert_eq!(
        entry(&cov, G, "parts.build-node.placement")["status"],
        "mapped"
    );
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
        (
            "same",
            "[{host_path: /srv/checkouts, mount: same, mode: rw}]",
        ),
        (
            "other",
            "[{host_path: /srv/checkouts, mount: /work, mode: ro}]",
        ),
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
        (
            "host",
            "[{host_path: srv/checkouts, mount: same, mode: rw}]",
        ),
        (
            "mount",
            "[{host_path: /srv/checkouts, mount: work, mode: rw}]",
        ),
        ("missing", "[{mount: same, mode: rw}]"),
    ] {
        let f = with_volumes(&format!("host-volume-bad-{name}"), v);
        refused(&f, "host_path_relative", "poold", "parts.poold.volumes[0]");
    }
    for (name, v) in [
        ("mode", "[{host_path: /srv, mount: same, mode: rwx}]"),
        (
            "key",
            "[{host_path: /srv, mount: same, mode: ro, size: 1Gi}]",
        ),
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
    let cov = coverage(&beside(&golden));
    for (part, at) in [("runner", "/srv/checkouts"), ("queue", "/data")] {
        let e = entry(&cov, G, &format!("parts.{part}.volumes[0]"));
        assert_eq!(e["status"], "mapped_with_loss", "{e}");
        let note = e["note"].as_str().unwrap();
        assert!(
            note.starts_with("node-local data") && note.contains(at),
            "{e}"
        );
    }
}

/// A daemon in `ws` serving a unix socket `jobs`, a fifo `slots` and TCP 9090 on loopback; a
/// second scope `node` with a process `remote`; a client `cli` placed by `client_in` (a YAML
/// line, or empty for no scope), and the links `links`.
fn sockets(name: &str, client_in: &str, links: &str) -> String {
    arch(
        name,
        &format!(
            "{}  node:
    block: scope
  remote:
    block: workloads
    kind: process
    shape: daemon
    in: node
    command: [remote]
    isolation: process_sandbox
  cli:
    block: actors
    kind: agent
    external: true
{client_in}links:
{links}",
            daemon(
                "    isolation: none
    run_as: {user: deployer}
    ports:
    - {name: jobs, unix: /run/poold/jobs.sock}
    - {name: slots, fifo: /run/poold/slots.fifo}
    - {name: web, tcp: 9090, bind: loopback, protocol: http}
"
            )
        ),
    )
}

#[test]
fn a_link_to_a_unix_or_fifo_port_from_its_own_scope_needs_no_protocol() {
    let f = sockets(
        "host-socket-same-scope",
        "    in: ws\n",
        "- {from: cli, to: poold, carries: job, to_port: jobs}
- {from: cli, to: poold, carries: slot, to_port: slots}
- {from: cli, to: poold, carries: view, protocol: http, to_port: web}
",
    );
    valid(&f);
}

#[test]
fn a_link_to_a_unix_or_fifo_port_from_another_scope_is_refused_as_socket_cross_scope() {
    for (name, client_in, link, subject) in [
        (
            "other-scope",
            "",
            "- {from: remote, to: poold, carries: job, to_port: jobs}\n",
            "remote->poold:job",
        ),
        (
            "no-scope",
            "",
            "- {from: cli, to: poold, carries: slot, to_port: slots}\n",
            "cli->poold:slot",
        ),
    ] {
        let f = sockets(&format!("host-socket-{name}"), client_in, link);
        refused(&f, "socket_cross_scope", subject, "links[0].to_port");
    }
    // A TCP port on loopback is not a socket port: this rule does not apply to it.
    valid(&sockets(
        "host-socket-tcp",
        "",
        "- {from: remote, to: poold, carries: view, protocol: http, to_port: web}\n",
    ));
}

#[test]
fn a_served_port_names_one_address_and_a_socket_an_absolute_path_without_bind() {
    for (name, port) in [
        ("two", "{name: x, tcp: 1, unix: /run/x.sock}"),
        ("relative", "{name: x, unix: run/x.sock}"),
        ("bind", "{name: x, fifo: /run/x.fifo, bind: all}"),
        ("none", "{name: x, bind: all}"),
    ] {
        let f = arch(
            &format!("host-port-{name}"),
            &daemon(&format!(
                "    isolation: none\n    run_as: {{user: deployer}}\n    ports:\n    - {port}\n"
            )),
        );
        refused(&f, "unknown_value", "poold", "parts.poold.ports[0]");
    }
}

/// A service in `ws` serving `ports` (a YAML flow list).
fn service(name: &str, ports: &str) -> String {
    arch(
        name,
        &format!(
            "  api:
    block: workloads
    kind: service
    in: ws
    replicas: 1
    image: registry.example/api@sha256:1111111111111111111111111111111111111111111111111111111111111111
    isolation: container
    ports: {ports}
"
        ),
    )
}

#[test]
fn generate_kubernetes_refuses_unix_and_fifo_ports_by_name_and_maps_the_tcp_form() {
    let f = service(
        "host-generate-sockets",
        "[{name: jobs, unix: /run/api/jobs.sock}, {name: slots, fifo: /run/api/slots.fifo}, {tcp: 8080}]",
    );
    let (code, cov, written, _) = generate(&f, "host-generate-sockets-out");
    assert_eq!(code, Some(1));
    assert!(written.is_empty(), "no manifest: {written:?}");
    for i in [0, 1] {
        let e = entry(&cov, G, &format!("parts.api.ports[{i}]"));
        assert_eq!(
            status_rule(e),
            ("refused", Some("socket_no_kubernetes_form"))
        );
    }
    let f = service("host-generate-tcp", "[{tcp: 8080, name: api}]");
    let (code, _, written, out) = generate(&f, "host-generate-tcp-out");
    assert_eq!(code, Some(0));
    assert!(
        written.contains(&"service-ws-api.yaml".to_owned()),
        "{written:?}"
    );
    let d = std::fs::read_to_string(out.join("deployment-ws-api.yaml")).unwrap();
    assert!(d.contains("containerPort: 8080"), "{d}");
}

/// Two scopes `ws` and `node`, a daemon in each, and the links `links` (YAML lines).
fn data_links(name: &str, links: &str) -> String {
    arch(
        name,
        &format!(
            "{}  node:
    block: scope
  sshd:
    block: workloads
    kind: process
    shape: daemon
    in: node
    command: [sshd]
    isolation: none
    run_as: {{user: builder}}
    ports:
    - {{name: ssh, tcp: 22}}
links:
{links}",
            daemon("    isolation: none\n    run_as: {user: deployer}\n")
        ),
    )
}

#[test]
fn a_link_over_ssh_may_push_pull_or_both_a_named_data_set() {
    let f = data_links(
        "host-data-links",
        "- {from: poold, to: sshd, carries: tree, protocol: ssh, data: push}
- {from: poold, to: sshd, carries: tree, protocol: ssh, data: pull}
- {from: poold, to: sshd, carries: cache, protocol: tcp, data: both}
- {from: poold, to: sshd, carries: job, protocol: ssh}
- {from: poold, to: sshd, carries: logs, protocol: http, data: pull}
- {from: poold, to: sshd, carries: state, protocol: grpc, data: push}
",
    );
    valid(&f);
}

#[test]
fn data_on_a_protocol_that_moves_none_is_refused_as_data_protocol() {
    for (name, link) in [
        (
            "udp",
            "{from: poold, to: sshd, carries: tree, protocol: udp, data: push}",
        ),
        (
            "schedule",
            "{from: poold, to: sshd, carries: tree, protocol: schedule, data: push}",
        ),
        (
            "a2a",
            "{from: poold, to: sshd, carries: tree, protocol: a2a, data: both}",
        ),
        ("none", "{from: poold, to: sshd, carries: tree, data: pull}"),
    ] {
        let f = data_links(&format!("host-data-{name}"), &format!("- {link}\n"));
        refused(&f, "data_protocol", "poold->sshd:tree", "links[0].data");
    }
    let f = data_links(
        "host-data-value",
        "- {from: poold, to: sshd, carries: tree, protocol: ssh, data: sideways}\n",
    );
    refused(&f, "unknown_value", "poold->sshd:tree", "links[0].data");
    let f = data_links(
        "host-data-rsync",
        "- {from: poold, to: sshd, carries: tree, protocol: rsync}\n",
    );
    refused(
        &f,
        "unknown_protocol",
        "poold->sshd:tree",
        "links[0].protocol",
    );
    let f = data_links(
        "host-data-twice",
        "- {from: poold, to: sshd, carries: tree, protocol: ssh, data: push}
- {from: poold, to: sshd, carries: tree, protocol: ssh, data: push}
",
    );
    refused(&f, "link_declared_twice", "poold->sshd:tree", "links[1]");
}

#[test]
fn two_data_links_between_the_same_scopes_with_opposite_data_both_appear_in_coverage() {
    let cov = coverage(&fixtures().join("kubernetes/host-services.coverage.json"));
    for (i, d, carries) in [(1, "push", "tree"), (2, "pull", "products")] {
        let e = entry(&cov, G, &format!("links[{i}]"));
        assert_eq!(e["status"], "mapped_with_loss", "{e}");
        assert_eq!(e["to"], "Service runner", "{e}");
        let note = e["note"].as_str().unwrap();
        assert!(
            note.starts_with(&format!(
                "a data link ({d} of {carries} over ssh, queue to runner)"
            )),
            "{e}"
        );
        assert_eq!(
            entry(&cov, G, &format!("links[{i}].network"))["status"],
            "mapped"
        );
    }
}

/// Scopes `ws` and `node`, a daemon in `ws`, and the top-level `parity` text.
fn with_parity(name: &str, parity: &str) -> String {
    arch(
        name,
        &format!(
            "{}  node:\n    block: scope\nparity: {parity}\n",
            daemon("    isolation: none\n    run_as: {user: deployer}\n")
        ),
    )
}

#[test]
fn a_parity_names_two_declared_scopes_and_the_facts_that_must_match() {
    for (name, p) in [
        ("map", "{scopes: [ws, node], facts: [rustc_commit, rust_targets]}"),
        ("list", "[{scopes: [ws, node], facts: [go_version]}, {scopes: [node, ws], facts: [node_version]}]"),
    ] {
        valid(&with_parity(&format!("host-parity-{name}"), p));
    }
}

#[test]
fn a_parity_naming_an_undeclared_scope_or_no_fact_is_refused_by_name() {
    let f = with_parity(
        "host-parity-unknown",
        "{scopes: [ws, depot], facts: [rustc_commit]}",
    );
    refused(&f, "unknown_parity_scope", "depot", "parity.scopes[1]");
    // A part that is no scope is no scope.
    let f = with_parity(
        "host-parity-part",
        "[{scopes: [ws, poold], facts: [rustc_commit]}]",
    );
    refused(&f, "unknown_parity_scope", "poold", "parity[0].scopes[1]");
    for (name, p) in [
        ("no-facts", "{scopes: [ws, node], facts: []}"),
        ("facts-absent", "{scopes: [ws, node]}"),
        ("one-scope", "{scopes: [ws], facts: [rustc_commit]}"),
        ("twice", "{scopes: [ws, ws], facts: [rustc_commit]}"),
        (
            "key",
            "{scopes: [ws, node], facts: [rustc_commit], strict: true}",
        ),
        ("empty-fact", "{scopes: [ws, node], facts: ['']}"),
    ] {
        let f = with_parity(&format!("host-parity-bad-{name}"), p);
        refused(&f, "parity_form", "host", "parity");
    }
}

#[test]
fn a_parity_is_mapped_with_loss_as_checked_by_the_runtime() {
    let cov = coverage(&fixtures().join("kubernetes/host-services.coverage.json"));
    let e = entry(&cov, G, "parity[0]");
    assert_eq!(e["status"], "mapped_with_loss");
    let note = e["note"].as_str().unwrap();
    assert!(note.starts_with("checked by the runtime"), "{e}");
    assert!(note.contains("rustc_commit, rust_targets"), "{e}");
}

#[test]
fn the_build_pool_daemon_is_valid_and_kubernetes_refuses_its_processes_by_name() {
    let from = fx("architectures/host-daemon.yaml");
    valid(&from);
    let (code, cov, written, out) = generate(&from, "host-daemon");
    assert_eq!(code, Some(1));
    let golden = fixtures().join("kubernetes/host-daemon");
    assert_eq!(
        output(&out),
        output(&golden),
        "coverage only, byte for byte"
    );
    assert!(written.is_empty(), "no manifest: {written:?}");
    let refused: Vec<(&str, &str)> = cov["steps"][0]["entries"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["status"] == "refused")
        .map(|e| (e["object"].as_str().unwrap(), e["rule"].as_str().unwrap()))
        .collect();
    assert_eq!(
        refused,
        [
            ("parts.pool-daemon", "process_no_kubernetes_form"),
            (
                "parts.pool-daemon.volumes[0].host_path",
                "deployer_path_no_kubernetes_form"
            ),
            (
                "parts.pool-daemon.volumes[1].host_path",
                "deployer_path_no_kubernetes_form"
            ),
            (
                "parts.pool-daemon.ports[0].unix",
                "deployer_path_no_kubernetes_form"
            ),
            (
                "parts.pool-daemon.ports[1].fifo",
                "deployer_path_no_kubernetes_form"
            ),
            ("parts.build-job", "process_no_kubernetes_form"),
            (
                "parts.build-job.volumes[0].host_path",
                "deployer_path_no_kubernetes_form"
            ),
            ("parts.node-daemon", "process_no_kubernetes_form"),
        ]
    );
    // What a cluster could hold is listed: the placed scopes, the data links, the parity.
    for (object, status) in [
        ("parts.workstation.placement", "mapped_with_loss"),
        ("parts.build-node.placement", "mapped"),
        ("parts.build-node.placement.lease", "mapped_with_loss"),
        ("links[4]", "mapped_with_loss"),
        ("links[5]", "mapped_with_loss"),
        ("parity", "mapped_with_loss"),
    ] {
        assert_eq!(entry(&cov, G, object)["status"], status, "{object}");
    }
    // A refused process is no unit: no Service, no network rule of its own.
    assert!(entry(&cov, G, "links[3]")["to"].is_null());
    let objects: Vec<&str> = cov["steps"][0]["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["object"].as_str().unwrap())
        .collect();
    assert!(
        !objects.iter().any(|o| o.starts_with("parts.node-daemon.")),
        "{objects:?}"
    );
}
