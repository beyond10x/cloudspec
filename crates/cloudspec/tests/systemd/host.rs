//! The host settings of a process (`story:systemd-unit-fidelity`): `limits`, `priority`, `stop`,
//! `prestart`, `restart`, `environment_files`, `upgrade.reload.new_pid` and `per` (a template
//! unit with `${instance}` as `%i`), their check rules, and their refusals by name in Kubernetes;
//! and the settings a binding passes through (`binding.systemd`), listed as unmodelled.

use serde_json::Value;

use super::{arch, refused, systemd, text, tree, violations, S};
use crate::{cloudspec, coverage, entry, fixtures, fx, scratch};

/// A scope `ws`, a scope `node` and a process run as the user `builder`, with every host
/// setting; and a refresh job per `node` naming its instance.
pub const HOST: &str = r#"format: cloudspec-architecture/1
architecture: host
parts:
  ws:
    block: scope
  node:
    block: scope
  d:
    block: workloads
    kind: process
    in: ws
    command: [/usr/bin/d, serve]
    isolation: none
    run_as: {user: builder}
    claims: {cpu_millis: 500, memory_mib: 256}
    limits: {cpu_millis: 2500, memory_mib: 1024, open_files: 65536}
    priority: {cpu: background}
    stop: {grace: 2h, kill: mixed}
    upgrade: {reload: {signal: HUP}}
    prestart:
    - {command: [/usr/bin/d, prepare], privileged: true}
    - {command: [/usr/bin/d, check]}
    restart: {policy: always, delay: 10s, keep_down_on_exit: [2, 3]}
    environment_files:
    - {path: /etc/d/env}
    - {path: /etc/d/local.env, optional: true}
    volumes:
    - {host_path: /srv/d, mount: same, mode: rw}
    - {host_path: /etc/d, mount: same, mode: ro}
  refresh:
    block: workloads
    kind: process
    shape: job
    in: ws
    per: node
    command: [/usr/bin/d, refresh, '${instance}', '60']
    environment:
      NODE: '${instance}'
    environment_files:
    - {path: '/etc/d/${instance}.env', optional: true}
    isolation: none
    run_as: {user: builder}
"#;

#[test]
fn each_host_setting_of_a_process_is_its_directive_and_claims_are_no_ceiling() {
    let from = arch("host-settings", HOST);
    let (code, err, out) = systemd(&from, "host-settings-out", &[]);
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(
        tree(&out).into_keys().collect::<Vec<_>>(),
        [
            "coverage.json",
            "system/d.service",
            "system/refresh@.service"
        ]
    );
    let d = text(&out.join("system/d.service"));
    let service = service_lines(&d);
    assert_eq!(
        service,
        [
            "Type=exec",
            "ExecStartPre=+/usr/bin/d prepare",
            "ExecStartPre=/usr/bin/d check",
            "ExecStart=/usr/bin/d serve",
            "ExecReload=/bin/kill -HUP $MAINPID",
            "Restart=always",
            "RestartSec=10s",
            "RestartPreventExitStatus=2 3",
            "TimeoutStopSec=2h",
            "KillMode=mixed",
            "User=builder",
            "EnvironmentFile=/etc/d/env",
            "EnvironmentFile=-/etc/d/local.env",
            "CPUQuota=250%",
            "MemoryMax=1024M",
            "LimitNOFILE=65536",
            "CPUWeight=20",
            "ReadOnlyPaths=/etc/d",
        ],
        "{d}"
    );
    let cov = coverage(&out.join("coverage.json"));
    let claims = entry(&cov, S, "parts.d.claims");
    assert_eq!(claims["status"], "mapped_with_loss");
    assert!(claims["to"].is_null(), "{claims}");
    assert!(
        claims["note"]
            .as_str()
            .unwrap()
            .starts_with("claims are a reservation"),
        "{claims}"
    );
    for (object, status) in [
        ("parts.d.limits", "mapped"),
        ("parts.d.priority", "mapped"),
        ("parts.d.stop.grace", "mapped"),
        ("parts.d.stop.kill", "mapped"),
        ("parts.d.upgrade", "mapped"),
        ("parts.d.prestart[0]", "mapped"),
        ("parts.d.prestart[1]", "mapped"),
        ("parts.d.restart", "mapped"),
        ("parts.d.environment_files[1]", "mapped"),
        ("parts.d.volumes[0]", "mapped"),
        ("parts.refresh.per", "mapped_with_loss"),
    ] {
        assert_eq!(entry(&cov, S, object)["status"], status, "{object}");
    }
    assert!(entry(&cov, S, "parts.d.volumes[0]")["note"]
        .as_str()
        .unwrap()
        .contains("no ReadWritePaths="));

    let r = text(&out.join("system/refresh@.service"));
    for line in [
        "Type=oneshot",
        "ExecStart=/usr/bin/d refresh %i 60",
        "Environment=NODE=%i",
        "EnvironmentFile=-/etc/d/%i.env",
        "User=builder",
    ] {
        assert!(r.lines().any(|l| l == line), "{line} in\n{r}");
    }
    assert!(!r.contains("[Install]") && !r.contains("Restart="), "{r}");
}

/// [`HOST`] with `from` replaced by `to`, under the scratch directory of `name`.
fn host_with(name: &str, from: &str, to: &str) -> String {
    assert!(HOST.contains(from), "{from}");
    arch(name, &HOST.replacen(from, to, 1))
}

#[test]
fn a_reload_keeps_the_main_process_unless_it_continues_under_a_new_pid() {
    let from = host_with(
        "host-new-pid",
        "upgrade: {reload: {signal: HUP}}",
        "upgrade: {reload: {signal: HUP, new_pid: true}}",
    );
    let (code, err, out) = systemd(&from, "host-new-pid-out", &[]);
    assert_eq!(code, Some(0), "{err}");
    let d = text(&out.join("system/d.service"));
    assert!(d.lines().any(|l| l == "KillMode=process"), "{d}");
    assert!(!d.contains("KillMode=mixed"), "{d}");
    let cov = coverage(&out.join("coverage.json"));
    assert_eq!(
        entry(&cov, S, "parts.d.upgrade")["status"],
        "mapped_with_loss"
    );
    let kill = entry(&cov, S, "parts.d.stop.kill");
    assert_eq!(kill["status"], "mapped_with_loss", "{kill}");
    assert_eq!(kill["to"], "KillMode=process");

    // The default kill (group) writes no line; new_pid: false is a reload in place.
    let from = host_with(
        "host-in-place",
        "stop: {grace: 2h, kill: mixed}",
        "stop: {grace: 2h}",
    );
    let body = std::fs::read_to_string(&from)
        .unwrap()
        .replace("signal: HUP}", "signal: HUP, new_pid: false}");
    std::fs::write(&from, body).unwrap();
    let (code, err, out) = systemd(&from, "host-in-place-out", &[]);
    assert_eq!(code, Some(0), "{err}");
    let d = text(&out.join("system/d.service"));
    assert!(!d.contains("KillMode="), "{d}");
}

#[test]
fn a_restart_always_on_a_job_and_a_socket_per_instance_are_refused_by_name() {
    // The refresh job is the last part of HOST.
    let from = arch(
        "host-job-always",
        &format!("{HOST}    restart: {{policy: always}}\n    ports:\n    - {{name: s, unix: /run/refresh.sock, activation: socket}}\n"),
    );
    let (code, err, out) = systemd(&from, "host-job-always-out", &[]);
    assert_eq!(code, Some(1), "{err}");
    assert_eq!(
        refused(&coverage(&out.join("coverage.json"))),
        [
            (
                "parts.refresh.restart".to_owned(),
                "restart_no_systemd_form".to_owned()
            ),
            (
                "parts.refresh.ports[0]".to_owned(),
                "socket_per_instance_no_systemd_form".to_owned()
            ),
        ]
    );
}

#[test]
fn a_malformed_host_setting_is_refused_by_the_check_with_its_form() {
    for (name, from, to, path) in [
        (
            "limits-zero",
            "open_files: 65536",
            "open_files: 0",
            "parts.d.limits",
        ),
        (
            "limits-unknown",
            "open_files: 65536",
            "files: 9",
            "parts.d.limits",
        ),
        (
            "priority",
            "cpu: background",
            "cpu: idle",
            "parts.d.priority",
        ),
        ("grace", "grace: 2h", "grace: 2 hours", "parts.d.stop"),
        ("kill", "kill: mixed", "kill: all", "parts.d.stop"),
        (
            "new-pid",
            "signal: HUP}",
            "signal: HUP, new_pid: yes please}",
            "parts.d.upgrade",
        ),
        (
            "prestart",
            "command: [/usr/bin/d, check]",
            "command: []",
            "parts.d.prestart",
        ),
        (
            "privileged",
            "privileged: true",
            "privileged: root",
            "parts.d.prestart",
        ),
        (
            "policy",
            "policy: always",
            "policy: sometimes",
            "parts.d.restart",
        ),
        ("delay", "delay: 10s", "delay: 10", "parts.d.restart"),
        (
            "exit-code",
            "keep_down_on_exit: [2, 3]",
            "keep_down_on_exit: [256]",
            "parts.d.restart",
        ),
        (
            "env-file",
            "{path: /etc/d/env}",
            "{path: etc/d/env}",
            "parts.d.environment_files",
        ),
        ("per", "per: node", "per: d", "parts.refresh.per"),
    ] {
        let f = host_with(&format!("host-bad-{name}"), from, to);
        assert_eq!(
            violations(&f),
            (Some(1), vec![("unknown_value".into(), path.into())]),
            "{name}"
        );
    }
}

#[test]
fn kubernetes_refuses_each_host_setting_of_a_process_by_name() {
    let from = arch("host-k8s", HOST);
    let body = std::fs::read_to_string(&from)
        .unwrap()
        .replace("signal: HUP}", "signal: HUP, new_pid: true}");
    std::fs::write(&from, body).unwrap();
    let out = scratch("host-k8s-out").join("out");
    let run = cloudspec(&[
        "generate",
        "kubernetes",
        "--from",
        &from,
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(1));
    let cov: Value = coverage(&out.join("coverage.json"));
    let g = "generate kubernetes";
    for (object, rule) in [
        ("parts.d.limits", "limits_no_kubernetes_form"),
        ("parts.d.priority", "priority_no_kubernetes_form"),
        ("parts.d.stop", "stop_no_kubernetes_form"),
        ("parts.d.prestart", "prestart_no_kubernetes_form"),
        ("parts.d.restart", "restart_no_kubernetes_form"),
        (
            "parts.d.environment_files",
            "environment_files_no_kubernetes_form",
        ),
        (
            "parts.d.upgrade.reload.new_pid",
            "new_pid_no_kubernetes_form",
        ),
        ("parts.refresh.per", "per_process_no_kubernetes_form"),
        ("parts.refresh.command[2]", "instance_no_kubernetes_form"),
        (
            "parts.refresh.environment.NODE",
            "instance_no_kubernetes_form",
        ),
        (
            "parts.refresh.environment_files[0].path",
            "instance_no_kubernetes_form",
        ),
    ] {
        let e = entry(&cov, g, object);
        assert_eq!(
            (e["status"].as_str(), e["rule"].as_str()),
            (Some("refused"), Some(rule)),
            "{object}"
        );
    }
}

/// A binding of [`HOST`] passing settings through: unmodelled ones written, a protection setting
/// that brings `ReadWritePaths=`, a modelled key, a key that is no name, a unit not written.
const BINDING: &str = "binding: host-a
architecture: host
systemd:
  d.service:
    Unit:
      After: network-online.target
    Service:
      ProtectSystem: strict
      Nice: 5
      KillMode: process
      Bad Key: x
  refresh@.service:
    Service:
      Slice: builds.slice
  nope.service:
    Service:
      Nice: 1
";

#[test]
fn a_binding_passes_settings_through_listed_as_unmodelled_and_never_a_modelled_key() {
    let dir = scratch("host-binding");
    let from = arch("host-binding-arch", HOST);
    let binding = dir.join("host.binding.yaml");
    std::fs::write(&binding, BINDING).unwrap();
    let (code, err, out) = systemd(
        &from,
        "host-binding-out",
        &["--binding", binding.to_str().unwrap()],
    );
    assert_eq!(code, Some(1), "{err}");
    let d = text(&out.join("system/d.service"));
    for line in [
        "After=network-online.target",
        "ProtectSystem=strict",
        "Nice=5",
        "ReadWritePaths=/srv/d",
        "KillMode=mixed",
    ] {
        assert!(d.lines().any(|l| l == line), "{line} in\n{d}");
    }
    assert!(
        !d.contains("KillMode=process") && !d.contains("Bad Key"),
        "{d}"
    );
    let r = text(&out.join("system/refresh@.service"));
    assert!(r.lines().any(|l| l == "Slice=builds.slice"), "{r}");

    let cov = coverage(&out.join("coverage.json"));
    for object in [
        "binding.systemd.d.service.Unit.After",
        "binding.systemd.d.service.Service.ProtectSystem",
        "binding.systemd.d.service.Service.Nice",
        "binding.systemd.refresh@.service.Service.Slice",
    ] {
        let e = entry(&cov, S, object);
        assert_eq!(e["status"], "mapped", "{object}");
        assert!(e["note"].as_str().unwrap().starts_with("unmodelled"), "{e}");
    }
    assert_eq!(
        refused(&cov),
        [
            (
                "binding.systemd.d.service.Service.KillMode".to_owned(),
                "systemd_setting_modelled".to_owned()
            ),
            (
                "binding.systemd.d.service.Service.Bad Key".to_owned(),
                "systemd_setting_invalid".to_owned()
            ),
            (
                "binding.systemd.nope.service".to_owned(),
                "systemd_unit_unknown".to_owned()
            ),
        ]
    );

    // Kubernetes writes no unit: each passed unit is mapped with loss.
    let k8s = dir.join("k8s");
    cloudspec(&[
        "generate",
        "kubernetes",
        "--from",
        &from,
        "--binding",
        binding.to_str().unwrap(),
        "--out",
        k8s.to_str().unwrap(),
    ]);
    let cov = coverage(&k8s.join("coverage.json"));
    let e = entry(&cov, "generate kubernetes", "binding.systemd.d.service");
    assert_eq!(e["status"], "mapped_with_loss", "{e}");
}

/// The lines of the `[Service]` section of a unit file.
fn service_lines(unit: &str) -> Vec<&str> {
    unit.split("[Service]\n")
        .nth(1)
        .unwrap()
        .split("\n\n")
        .next()
        .unwrap()
        .lines()
        .collect()
}

#[test]
fn the_hand_written_units_of_a_host_daemon_are_reproduced_from_a_neutral_fixture() {
    let from = fx("architectures/host-pool.yaml");
    let binding = fx("architectures/host-pool.binding.yaml");
    for scope in ["workstation", "build-node"] {
        let (code, err, out) = systemd(
            &from,
            &format!("host-pool-{scope}"),
            &["--scope", scope, "--binding", &binding],
        );
        assert_eq!(code, Some(0), "{scope}: {err}");
        let golden = fixtures().join("systemd/host-pool").join(scope);
        assert_eq!(tree(&out), tree(&golden), "{scope}: byte for byte");
    }
    let ws = fixtures().join("systemd/host-pool/workstation");
    assert_eq!(
        service_lines(&text(&ws.join("user/pool-daemon.service"))),
        [
            "Type=exec",
            "ExecStart=%h/.local/bin/poold serve --slots 40",
            "ExecReload=/bin/kill -HUP $MAINPID",
            "Restart=on-failure",
            "TimeoutStopSec=2h",
            "KillMode=mixed",
            "Environment=PATH=%h/.cargo/bin:%h/.local/bin:/usr/local/bin:/usr/bin:/bin",
            "CPUWeight=20",
        ]
    );
    assert_eq!(
        service_lines(&text(&ws.join("user/node-refresh@.service"))),
        [
            "Type=exec",
            "ExecStart=sh %h/.local/share/poold/refresh.sh %i 60",
            "Restart=always",
            "RestartSec=10s",
            "RestartPreventExitStatus=2",
            "EnvironmentFile=-%h/.config/poold/nodes/%i.env",
            "Nice=10",
        ]
    );
    let node = text(&fixtures().join("systemd/host-pool/build-node/system/node-daemon.service"));
    assert_eq!(
        service_lines(&node),
        [
            "Type=exec",
            "ExecStartPre=+/usr/local/libexec/poold-prepare /srv/pool",
            "ExecStart=/usr/local/bin/poold node",
            "ExecReload=/bin/kill -HUP $MAINPID",
            "Restart=on-failure",
            "KillMode=control-group",
            "User=builder",
            "LimitNOFILE=65536",
        ]
    );
    assert!(node.contains("\nAfter=network-online.target\n"), "{node}");

    let cov = coverage(&ws.join("coverage.json"));
    for (object, status) in [
        ("parts.pool-daemon.claims", "mapped_with_loss"),
        ("parts.pool-daemon.upgrade", "mapped"),
        ("parts.pool-daemon.volumes[0]", "mapped"),
        ("parts.node-refresh.per", "mapped_with_loss"),
        (
            "binding.systemd.node-refresh@.service.Service.Nice",
            "mapped",
        ),
        ("binding.systemd.node-daemon.service", "mapped"),
    ] {
        assert_eq!(entry(&cov, S, object)["status"], status, "{object}");
    }
    let other = entry(&cov, S, "binding.systemd.node-daemon.service")["note"]
        .as_str()
        .unwrap();
    assert!(other.contains("not selected"), "{other}");
}
