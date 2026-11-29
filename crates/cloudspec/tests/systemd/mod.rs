//! `generate systemd` (`story:generate-out-systemd`): the units of one scope (golden:
//! `fixtures/systemd/host-daemon/<scope>`), socket activation, quoting, the refusals by name with
//! the units still written, the architecture check first, and the check rules on paths relative to
//! the deploying user, socket activation and a process's environment.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{beside, cloudspec, coverage, entry, fixtures, fx, scratch, with_coverage};

mod host;

const S: &str = "generate systemd";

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

/// [`tree`] of an output directory with the coverage report beside it.
fn tree_out(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    with_coverage(dir, tree(dir))
}

/// `generate systemd` on one file with extra arguments: the exit code, the stderr and the output
/// directory.
fn systemd(from: &str, name: &str, extra: &[&str]) -> (Option<i32>, String, PathBuf) {
    let out = scratch(name).join("out");
    let mut args = vec![
        "generate",
        "systemd",
        "--from",
        from,
        "--out",
        out.to_str().unwrap(),
    ];
    args.extend_from_slice(extra);
    let run = cloudspec(&args);
    (
        run.status.code(),
        String::from_utf8_lossy(&run.stderr).into_owned(),
        out,
    )
}

fn text(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// An architecture file under the scratch directory of `name`.
fn arch(name: &str, body: &str) -> String {
    let path = scratch(name).join("arch.yaml");
    std::fs::write(&path, body).unwrap();
    path.to_string_lossy().into_owned()
}

/// The refused entries of the systemd step, as (object, rule).
fn refused(cov: &Value) -> Vec<(String, String)> {
    cov["steps"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["step"] == S)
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

#[test]
fn generate_systemd_writes_its_coverage_beside_the_output_directory_or_where_named() {
    let from = fx("weft/snippet.yaml");
    let (code, err, out) = systemd(&from, "systemd-coverage-default", &[]);
    assert_eq!(code, Some(0), "{err}");
    assert!(
        tree(&out).keys().all(|k| k.ends_with(".service")),
        "units only: {:?}",
        tree(&out).into_keys().collect::<Vec<_>>()
    );
    assert_eq!(coverage(&beside(&out))["format"], "cloudspec-coverage/1");

    let named = scratch("systemd-coverage-named").join("reports/snippet.json");
    let (code, err, out) = systemd(
        &from,
        "systemd-coverage-flag",
        &["--coverage", named.to_str().unwrap()],
    );
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(coverage(&named)["format"], "cloudspec-coverage/1");
    assert!(!beside(&out).exists());
    assert!(!out.join("coverage.json").exists());
}

#[test]
fn each_scope_of_the_build_pool_daemon_gives_its_golden_units() {
    let from = fx("architectures/host-daemon.yaml");
    for scope in ["workstation", "build-node"] {
        let (code, err, out) = systemd(
            &from,
            &format!("systemd-golden-{scope}"),
            &["--scope", scope],
        );
        assert_eq!(code, Some(0), "{err}");
        let golden = fixtures().join("systemd/host-daemon").join(scope);
        assert_eq!(tree_out(&out), tree_out(&golden), "{scope}: byte for byte");
    }
    let ws = fixtures().join("systemd/host-daemon/workstation");
    assert_eq!(
        tree(&ws).into_keys().collect::<Vec<_>>(),
        ["user/build-job.service", "user/pool-daemon.service"]
    );
    let daemon = text(&ws.join("user/pool-daemon.service"));
    for line in [
        "Type=exec",
        "ExecStart=poold serve --web 127.0.0.1:9090",
        "ExecReload=/bin/kill -HUP $MAINPID",
        "Restart=on-failure",
        "Environment=POOLD_LOG=info",
        "Environment=POOLD_SLOTS=8",
        "WantedBy=default.target",
    ] {
        assert!(daemon.lines().any(|l| l == line), "{line} in\n{daemon}");
    }
    // A reload in place keeps the main process; claims are no ceiling; with no protection
    // setting a read-write host directory needs no directive.
    for word in ["KillMode=", "CPUQuota=", "MemoryMax=", "ReadWritePaths="] {
        assert!(!daemon.contains(word), "{word} in\n{daemon}");
    }
    assert!(
        !daemon.contains("User="),
        "a user unit names no user:\n{daemon}"
    );
    let job = text(&ws.join("user/build-job.service"));
    assert!(
        job.contains("Type=oneshot\n") && !job.contains("[Install]") && !job.contains("Restart="),
        "{job}"
    );
    let node = text(&fixtures().join("systemd/host-daemon/build-node/system/node-daemon.service"));
    for line in [
        "User=builder",
        "Restart=on-failure",
        "WantedBy=multi-user.target",
    ] {
        assert!(node.lines().any(|l| l == line), "{line} in\n{node}");
    }
    assert!(
        !node.contains("ExecReload") && !node.contains("CPUQuota"),
        "{node}"
    );

    let cov = coverage(&beside(&ws));
    for (object, status) in [
        ("parts.workstation.placement", "mapped_with_loss"),
        ("parts.pool-daemon.upgrade", "mapped"),
        ("parts.pool-daemon.volumes[0]", "mapped"),
        ("parts.pool-daemon.ports[0]", "mapped"),
        ("parts.pool-daemon.ports[1]", "mapped"),
        ("parts.pool-daemon.checks.ready", "mapped_with_loss"),
        ("parts.pool-daemon.claims", "mapped_with_loss"),
        ("parts.node-daemon", "mapped"),
        ("links[4]", "mapped_with_loss"),
        ("links[5]", "mapped_with_loss"),
        ("parity", "mapped_with_loss"),
    ] {
        assert_eq!(entry(&cov, S, object)["status"], status, "{object}");
    }
    let sock = entry(&cov, S, "parts.pool-daemon.ports[0]")["note"]
        .as_str()
        .unwrap();
    assert!(
        sock.contains("bound by the process") && sock.contains("no socket unit"),
        "{sock}"
    );
    let bn = coverage(&fixtures().join("systemd/host-daemon/build-node.coverage.json"));
    let ssh = entry(&bn, S, "parts.node-daemon.ports[0]");
    assert_eq!(ssh["status"], "mapped_with_loss");
    assert!(
        ssh["note"]
            .as_str()
            .unwrap()
            .contains("CAP_NET_BIND_SERVICE"),
        "{ssh}"
    );
}

#[test]
fn several_scopes_with_workloads_need_a_scope_and_an_unknown_scope_is_an_error() {
    let from = fx("architectures/host-daemon.yaml");
    let (code, err, out) = systemd(&from, "systemd-no-scope", &[]);
    assert_eq!(code, Some(2), "{err}");
    assert!(err.contains("name one with --scope"), "{err}");
    assert!(tree(&out).is_empty());
    let (code, err, _) = systemd(&from, "systemd-unknown-scope", &["--scope", "nowhere"]);
    assert_eq!(code, Some(2), "{err}");
    assert!(err.contains("--scope nowhere"), "{err}");
}

/// One scope `ws` with a socket-activated daemon run as the deploying user.
const ACTIVATED: &str = r#"format: cloudspec-architecture/1
architecture: activated
parts:
  ws:
    block: scope
  d:
    block: workloads
    kind: process
    shape: daemon
    in: ws
    command: [/usr/bin/d, 'two words', '50%', '$HOME', '', ';', -v]
    environment:
      GREETING: hello world
      RATIO: 50%
    isolation: none
    run_as: {user: deployer}
    ports:
    - {name: control, unix: '${runtime_dir}/d/control.sock', activation: socket}
    - {name: slots, fifo: /run/d/slots.fifo, activation: socket}
    - {name: plain, unix: '${runtime_dir}/d/plain.sock'}
    volumes:
    - {host_path: '${home}/src', mount: /src, mode: ro}
  client:
    block: workloads
    kind: process
    in: ws
    command: [/usr/bin/client]
    isolation: none
    run_as: {user: deployer}
links:
- {from: client, to: d, carries: control, to_port: control}
- {from: client, to: d, carries: plain, to_port: plain}
"#;

#[test]
fn socket_activation_writes_a_socket_unit_per_port_and_the_words_are_quoted_for_systemd() {
    let from = arch("systemd-activated", ACTIVATED);
    let (code, err, out) = systemd(&from, "systemd-activated-out", &[]);
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(
        tree(&out).into_keys().collect::<Vec<_>>(),
        [
            "user/client.service",
            "user/d-control.socket",
            "user/d-slots.socket",
            "user/d.service"
        ]
    );
    let control = text(&out.join("user/d-control.socket"));
    for line in [
        "ListenStream=%t/d/control.sock",
        "Accept=no",
        "FileDescriptorName=control",
        "Service=d.service",
        "WantedBy=sockets.target",
    ] {
        assert!(control.lines().any(|l| l == line), "{line} in\n{control}");
    }
    let slots = text(&out.join("user/d-slots.socket"));
    assert!(
        slots.lines().any(|l| l == "ListenFIFO=/run/d/slots.fifo"),
        "{slots}"
    );
    let d = text(&out.join("user/d.service"));
    for line in [
        r#"ExecStart=/usr/bin/d "two words" 50%% $$HOME "" \; -v"#,
        r#"Environment="GREETING=hello world""#,
        "Environment=RATIO=50%%",
        "Sockets=d-control.socket d-slots.socket",
        "Requires=d-control.socket d-slots.socket",
        "BindReadOnlyPaths=%h/src:/src",
    ] {
        assert!(d.lines().any(|l| l == line), "{line} in\n{d}");
    }
    let cov = coverage(&beside(&out));
    assert_eq!(entry(&cov, S, "links[0]")["to"], "d-control.socket");
    assert!(entry(&cov, S, "links[1]")["to"].is_null());
    // A socket under the user's runtime directory is the user's to create; one under /run is not.
    assert_eq!(entry(&cov, S, "parts.d.ports[0]")["status"], "mapped");
    assert_eq!(
        entry(&cov, S, "parts.d.ports[1]")["status"],
        "mapped_with_loss"
    );
    assert_eq!(entry(&cov, S, "parts.d.ports[2]")["status"], "mapped");
}

/// A scope `ws` with a daemon the generator writes beside parts it refuses.
const MIXED: &str = r#"format: cloudspec-architecture/1
architecture: mixed
parts:
  ws:
    block: scope
  d:
    block: workloads
    kind: process
    in: ws
    command: [d]
    isolation: none
    run_as: {user: deployer}
    secret_files:
    - {secret: token, path: /etc/d/token}
  sandboxed:
    block: workloads
    kind: process
    in: ws
    command: [s]
    isolation: process_sandbox
  nobody:
    block: workloads
    kind: process
    in: ws
    command: [n]
  api:
    block: workloads
    kind: service
    in: ws
    replicas: 1
    image: registry.example/api@sha256:1111111111111111111111111111111111111111111111111111111111111111
  data:
    block: resources
    kind: volume
    per: api
    access: read_write_once
    size: 1Gi
    sharing: exclusive
    mount: /data
"#;

#[test]
fn parts_without_a_systemd_form_are_refused_by_name_and_the_other_units_are_written() {
    let from = arch("systemd-mixed", MIXED);
    let (code, err, out) = systemd(&from, "systemd-mixed-out", &[]);
    assert_eq!(code, Some(1), "{err}");
    assert_eq!(
        tree(&out).into_keys().collect::<Vec<_>>(),
        ["user/d.service"]
    );
    let cov = coverage(&beside(&out));
    let want: Vec<(String, String)> = [
        ("parts.d.secret_files[0]", "secret_file_no_systemd_form"),
        ("parts.sandboxed.isolation", "isolation_no_systemd_form"),
        ("parts.nobody.run_as", "run_as_unset"),
        ("parts.api", "container_no_systemd_form"),
        ("parts.data", "resource_no_systemd_form"),
        // The runtime ports systemd does not serve (story:runtime-ports).
        ("parts.data.per", "port_not_served"),
        ("parts.api.image", "port_not_served"),
    ]
    .iter()
    .map(|(o, r)| (o.to_string(), r.to_string()))
    .collect();
    assert_eq!(refused(&cov), want);
    for (o, r) in &want {
        assert!(
            err.contains(&format!("refused: {o} [{r}]")),
            "{o} in\n{err}"
        );
    }

    // An agent and a frontend (the agenticspec workstation with its operator UI) too.
    let (code, _, out) = systemd(
        &fx("cloudspec/operator-ui/workstation.operator-ui.yaml"),
        "systemd-operator-ui",
        &[],
    );
    assert_eq!(code, Some(1));
    let rules: Vec<String> = refused(&coverage(&beside(&out)))
        .into_iter()
        .map(|(_, r)| r)
        .collect();
    for r in [
        "container_no_systemd_form",
        "agent_no_systemd_form",
        "frontend_no_systemd_form",
    ] {
        assert!(rules.iter().any(|x| x == r), "{r} in {rules:?}");
    }
}

#[test]
fn a_snippet_is_a_oneshot_user_unit_and_a_snippet_without_a_form_is_refused_by_name() {
    let (code, err, out) = systemd(&fx("weft/snippet.yaml"), "systemd-snippet", &[]);
    assert_eq!(code, Some(0), "{err}");
    let golden = fixtures().join("systemd/snippet");
    assert_eq!(tree_out(&out), tree_out(&golden), "byte for byte");
    let unit = text(&golden.join("user/hello.service"));
    for line in [
        "Type=oneshot",
        r#"ExecStart=sh -c "echo hello""#,
        "Environment=GREETING=hello",
    ] {
        assert!(unit.lines().any(|l| l == line), "{line} in\n{unit}");
    }
    assert!(
        !unit.contains("[Install]") && !unit.contains("User="),
        "{unit}"
    );

    for (name, extra, object, rule) in [
        (
            "shape",
            "    shape: daemon\n    command: [s]\n",
            "parts.s.shape",
            "shape_no_systemd_form",
        ),
        (
            "command",
            "    command: []\n",
            "parts.s.command",
            "command_missing",
        ),
        (
            "environment",
            "    command: [s]\n    environment: {A: {b: c}}\n",
            "parts.s.environment",
            "environment_no_systemd_form",
        ),
    ] {
        let from = arch(
            &format!("systemd-snippet-{name}"),
            &format!(
                "format: cloudspec-architecture/1\narchitecture: s\nparts:\n  ws:\n    block: scope\n  s:\n    block: workloads\n    kind: snippet\n    in: ws\n{extra}"
            ),
        );
        let (code, err, out) = systemd(&from, &format!("systemd-snippet-{name}-out"), &[]);
        assert_eq!(code, Some(1), "{name}: {err}");
        let cov = coverage(&beside(&out));
        assert_eq!(
            refused(&cov),
            [(object.to_owned(), rule.to_owned())],
            "{name}"
        );
    }
}

#[test]
fn the_architecture_check_runs_first_and_a_violation_writes_no_unit() {
    let (code, _, out) = systemd(
        &fx("architectures/broken/deployer_path_without_deployer.yaml"),
        "systemd-broken",
        &[],
    );
    assert_eq!(code, Some(1));
    assert!(tree(&out).is_empty(), "{:?}", tree(&out).keys());
}

/// `cloudspec check --json`: the exit code and each violation as (rule, the path of its message).
fn violations(file: &str) -> (Option<i32>, Vec<(String, String)>) {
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
                m.split(": ").next().unwrap().to_owned(),
            )
        })
        .collect();
    (run.status.code(), v)
}

/// A process `d` in scope `ws` run as `user`, with `extra` appended to its fields.
fn process(name: &str, user: &str, extra: &str) -> String {
    arch(
        name,
        &format!(
            "format: cloudspec-architecture/1
architecture: paths
parts:
  ws:
    block: scope
  d:
    block: workloads
    kind: process
    in: ws
    command: [d]
    isolation: none
    run_as: {{user: {user}}}
{extra}"
        ),
    )
}

#[test]
fn a_path_relative_to_the_deploying_user_needs_run_as_deployer() {
    let paths = "    ports:
    - {name: s, unix: '${runtime_dir}/d/s.sock'}
    - {name: f, fifo: '${home}/d/f.fifo'}
    volumes:
    - {host_path: '${home}/src', mount: '${home}/work', mode: rw}
";
    let ok = process("systemd-paths-deployer", "deployer", paths);
    assert_eq!(violations(&ok), (Some(0), vec![]));
    let bad = process("systemd-paths-named", "builder", paths);
    let rule = "deployer_path_without_deployer".to_owned();
    assert_eq!(
        violations(&bad),
        (
            Some(1),
            vec![
                (rule.clone(), "parts.d.volumes[0].host_path".into()),
                (rule.clone(), "parts.d.volumes[0].mount".into()),
                (rule.clone(), "parts.d.ports[0].unix".into()),
                (rule, "parts.d.ports[1].fifo".into()),
            ]
        )
    );
    // Another variable is no such path: relative.
    let other = process(
        "systemd-paths-other",
        "deployer",
        "    volumes:\n    - {host_path: '${state}/src', mount: same, mode: rw}\n",
    );
    assert_eq!(
        violations(&other),
        (
            Some(1),
            vec![("host_path_relative".into(), "parts.d.volumes[0]".into())]
        )
    );
}

/// A process run as the deploying user whose program, arguments and environment name its home
/// and runtime directory.
const PLACEHOLDERS: &str = "    environment:
      PATH: '${home}/.local/bin:/usr/bin'
      PLAIN: '$HOME'
";

/// The command of the process `d` of [`process`]: one flow sequence of words.
const PLACEHOLDER_COMMAND: &str =
    "command: ['${home}/.local/bin/d', serve, '--state=${runtime_dir}/d', '50%', '$X']";

/// [`process`] with the command `[d]` replaced by `command`.
fn process_command(name: &str, user: &str, extra: &str, command: &str) -> String {
    let f = process(name, user, extra);
    let body = std::fs::read_to_string(&f)
        .unwrap()
        .replace("command: [d]", command);
    std::fs::write(&f, body).unwrap();
    f
}

#[test]
fn home_and_runtime_dir_are_specifiers_in_every_word_of_command_and_in_environment_values() {
    let from = process_command(
        "systemd-placeholders",
        "deployer",
        PLACEHOLDERS,
        PLACEHOLDER_COMMAND,
    );
    let (code, err, out) = systemd(&from, "systemd-placeholders-out", &[]);
    assert_eq!(code, Some(0), "{err}");
    let d = text(&out.join("user/d.service"));
    for line in [
        "ExecStart=%h/.local/bin/d serve --state=%t/d 50%% $$X",
        "Environment=PATH=%h/.local/bin:/usr/bin",
        "Environment=PLAIN=$HOME",
    ] {
        assert!(d.lines().any(|l| l == line), "{line} in\n{d}");
    }
    assert!(!d.contains("${"), "{d}");
    let cov = coverage(&beside(&out));
    let note = entry(&cov, S, "parts.d")["note"].as_str().unwrap();
    assert!(!note.contains("looked up"), "a path, not a name: {note}");

    // Under another user they are refused by the check, as a path is.
    let named = process_command(
        "systemd-placeholders-named",
        "builder",
        PLACEHOLDERS,
        PLACEHOLDER_COMMAND,
    );
    let rule = "deployer_path_without_deployer".to_owned();
    assert_eq!(
        violations(&named),
        (
            Some(1),
            vec![
                (rule.clone(), "parts.d.command[0]".into()),
                (rule.clone(), "parts.d.command[2]".into()),
                (rule, "parts.d.environment.PATH".into()),
            ]
        )
    );

    // Kubernetes refuses each by name; weft maps each.
    let dir = scratch("systemd-placeholders-others");
    let k8s = dir.join("k8s");
    let run = cloudspec(&[
        "generate",
        "kubernetes",
        "--from",
        &from,
        "--out",
        k8s.to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(1));
    let weft = dir.join("weft.json");
    let run = cloudspec(&[
        "generate",
        "weft",
        "--from",
        &from,
        "--out",
        weft.to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(1));
    let weft: Value = serde_json::from_slice(&std::fs::read(&weft).unwrap()).unwrap();
    let k8s = coverage(&beside(&k8s));
    let to = "cloud.workloads.Workload.run_as deployer: \
              the home or runtime directory of the node's deploying user";
    for object in [
        "parts.d.command[0]",
        "parts.d.command[2]",
        "parts.d.environment.PATH",
    ] {
        let e = entry(&k8s, "generate kubernetes", object);
        assert_eq!(
            (&e["status"], &e["rule"]),
            (
                &"refused".into(),
                &"deployer_path_no_kubernetes_form".into()
            )
        );
        let e = entry(&weft["coverage"], "generate weft", object);
        assert_eq!((&e["status"], &e["to"]), (&"mapped".into(), &to.into()));
    }
    // weft writes the node's deploying user into each word, but scope `ws` is placed nowhere,
    // so no node is known and the part is refused as a whole.
    let e = entry(&weft["coverage"], "generate weft", "parts.d");
    assert_eq!(
        (&e["status"], &e["rule"]),
        (&"refused".into(), &"weft_deployer_unresolved".into())
    );
}

#[test]
fn an_unquoted_placeholder_in_a_flow_sequence_is_an_error_that_says_to_quote_it() {
    let from = process_command(
        "systemd-unquoted",
        "deployer",
        "",
        "command: [${home}/bin/d, serve]",
    );
    let (code, err, _) = systemd(&from, "systemd-unquoted-out", &[]);
    assert_eq!(code, Some(2), "{err}");
    assert!(
        err.contains("line 10: an unquoted ${…} in a YAML flow sequence")
            && err.contains("quote it"),
        "{err}"
    );
    let run = cloudspec(&["check", &from]);
    let out = String::from_utf8_lossy(&run.stdout);
    assert!(out.contains("quote it"), "{out}");
}

#[test]
fn activation_is_none_or_socket_and_only_on_a_unix_or_fifo_port() {
    let tcp = process(
        "systemd-activation-tcp",
        "deployer",
        "    ports:\n    - {name: web, tcp: 8080, activation: socket}\n",
    );
    assert_eq!(
        violations(&tcp),
        (
            Some(1),
            vec![(
                "activation_form".into(),
                "parts.d.ports[0].activation".into()
            )]
        )
    );
    let unknown = process(
        "systemd-activation-unknown",
        "deployer",
        "    ports:\n    - {name: s, unix: /run/d.sock, activation: inetd}\n",
    );
    assert_eq!(
        violations(&unknown),
        (
            Some(1),
            vec![("unknown_value".into(), "parts.d.ports[0].activation".into())]
        )
    );
}

#[test]
fn an_environment_is_a_map_from_a_variable_name_to_a_scalar() {
    for (name, env) in [
        ("list", "    environment: [A=1]\n"),
        ("name", "    environment: {1A: x}\n"),
        ("nested", "    environment: {A: {b: c}}\n"),
    ] {
        let f = process(&format!("systemd-env-{name}"), "deployer", env);
        assert_eq!(
            violations(&f),
            (
                Some(1),
                vec![("unknown_value".into(), "parts.d.environment".into())]
            ),
            "{name}"
        );
    }
}

/// `systemd-analyze verify` on the golden units and the socket-activated ones, when it is on
/// PATH. A bare program name is resolved on the host, where `poold` is not installed: each
/// `ExecStart=` and `ExecStartPre=` program is replaced by `/bin/sh` (its prefix kept) in the copy
/// that is verified. A user unit is
/// verified in the session's runtime directory, else in one of its own under the target
/// directory. Each mode (`--user`, `--system`) first verifies a probe: a service that runs
/// `/bin/true` and a socket under the runtime directory. When the probe fails (no user manager can
/// start, the runtime directory is too long for a socket path, which holds at most 107 bytes, or
/// the host's own units do not load), the mode is skipped with the reason printed, so only a fault
/// of the generated units fails the test.
#[test]
fn systemd_analyze_verify_accepts_the_units_when_it_is_installed() {
    let found = std::env::var_os("PATH")
        .is_some_and(|p| std::env::split_paths(&p).any(|d| d.join("systemd-analyze").is_file()));
    if !found {
        eprintln!("systemd-analyze is not on PATH: not verified");
        return;
    }
    let dir = scratch("sdv");
    let activated = systemd(
        &arch("systemd-verify-arch", ACTIVATED),
        "systemd-verify-out",
        &[],
    )
    .2;
    let settings = systemd(
        &arch("systemd-verify-host", host::HOST),
        "systemd-verify-host-out",
        &[],
    )
    .2;
    let sources = [
        fixtures().join("systemd/host-daemon/workstation"),
        fixtures().join("systemd/host-daemon/build-node"),
        fixtures().join("systemd/snippet"),
        activated,
        settings,
        fixtures().join("systemd/host-pool/workstation"),
        fixtures().join("systemd/host-pool/build-node"),
        fixtures().join("systemd/host-secrets/build-node"),
    ];
    for (i, src) in sources.iter().enumerate() {
        for (rel, bytes) in tree(src) {
            if rel.ends_with(".json") {
                continue;
            }
            let body: String = String::from_utf8(bytes)
                .unwrap()
                .lines()
                .map(|l| match l.split_once('=') {
                    Some((key @ ("ExecStart" | "ExecStartPre"), cmd)) => {
                        let prefix: String =
                            cmd.chars().take_while(|c| "+-@:!".contains(*c)).collect();
                        let rest = cmd.split_once(' ').map_or("", |(_, r)| r);
                        format!("{key}={prefix}/bin/sh {rest}\n")
                    }
                    _ => format!("{l}\n"),
                })
                .collect();
            let path = dir.join(i.to_string()).join(&rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, body).unwrap();
        }
    }
    let runtime = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .filter(|d| d.is_dir())
        .unwrap_or_else(|| {
            let rt = dir.join("rt");
            std::fs::create_dir_all(&rt).unwrap();
            std::fs::set_permissions(&rt, std::os::unix::fs::PermissionsExt::from_mode(0o700))
                .unwrap();
            rt
        });
    let verify = |mode: &str, units: &[String]| {
        std::process::Command::new("systemd-analyze")
            .arg(mode)
            .arg("verify")
            .args(units)
            .env("XDG_RUNTIME_DIR", &runtime)
            .output()
            .unwrap()
    };
    let probe_dir = dir.join("probe");
    std::fs::create_dir_all(&probe_dir).unwrap();
    let service = probe_dir.join("cloudspec-probe.service");
    std::fs::write(&service, "[Service]\nType=oneshot\nExecStart=/bin/true\n").unwrap();
    let socket = probe_dir.join("cloudspec-probe.socket");
    std::fs::write(
        &socket,
        "[Socket]\nListenStream=%t/cloudspec-probe/probe.sock\nService=cloudspec-probe.service\n",
    )
    .unwrap();
    let probe: Vec<String> = [service, socket]
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect();
    let mut runs = Vec::new();
    for mode in ["--user", "--system"] {
        let run = verify(mode, &probe);
        if run.status.success() {
            runs.push(mode);
        } else {
            eprintln!(
                "systemd-analyze {mode} verify cannot run here, not verified: {}",
                String::from_utf8_lossy(&run.stderr).trim()
            );
        }
    }
    for i in 0..sources.len() {
        for (mode, sub) in [("--user", "user"), ("--system", "system")] {
            if !runs.contains(&mode) {
                continue;
            }
            let d = dir.join(i.to_string()).join(sub);
            if !d.is_dir() {
                continue;
            }
            let units: Vec<String> = tree(&d)
                .into_keys()
                .map(|k| d.join(k).to_string_lossy().into_owned())
                .collect();
            let run = verify(mode, &units);
            assert!(
                run.status.success(),
                "systemd-analyze {mode} verify {units:?}:\n{}{}",
                String::from_utf8_lossy(&run.stdout),
                String::from_utf8_lossy(&run.stderr)
            );
        }
    }
}
