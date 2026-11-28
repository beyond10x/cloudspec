//! `cloudspec generate weft`: the submission of the snippet fixture equals its golden file and maps
//! every part, the workstation bundle's refuses each service, agent, network rule, secret and
//! volume by name, each digest is the sha256 of its member's canonical JSON, and every row of the
//! table of what weft runs is reached by `fixtures/weft/every.yaml`.

use std::fmt::Write as _;
use std::process::Output;

use serde_json::Value;
use sha2::{Digest, Sha256};

use super::{cloudspec, fx, scratch};

#[allow(dead_code)]
#[path = "../../src/generate/weft/runs.rs"]
mod runs;

const STEP: &str = "generate weft";
const WORKSTATION: &str = "agenticspec/workstation/workstation.split.yaml";
const BINDING: &str = "cloudspec/workstation.binding.yaml";

fn sha256(bytes: &[u8]) -> String {
    let mut out = String::from("sha256:");
    for b in Sha256::digest(bytes) {
        let _ = write!(out, "{b:02x}");
    }
    out
}

/// Canonical JSON written here on its own: keys sorted by their bytes, no white space.
fn canonical(v: &Value) -> String {
    match v {
        Value::Object(m) => {
            let mut keys: Vec<&String> = m.keys().collect();
            keys.sort();
            let fields: Vec<String> = keys
                .into_iter()
                .map(|k| format!("{}:{}", Value::String(k.clone()), canonical(&m[k])))
                .collect();
            format!("{{{}}}", fields.join(","))
        }
        Value::Array(a) => format!(
            "[{}]",
            a.iter().map(canonical).collect::<Vec<_>>().join(",")
        ),
        other => other.to_string(),
    }
}

/// `generate weft` into a fresh file: the run, the file's bytes and its JSON.
fn weft(name: &str, args: &[&str]) -> (Output, Vec<u8>, Value) {
    let out = scratch(name).join("submission.json");
    let mut all = vec!["generate", "weft"];
    all.extend_from_slice(args);
    all.extend_from_slice(&["--out", out.to_str().unwrap()]);
    let run = cloudspec(&all);
    let bytes = std::fs::read(&out).unwrap_or_else(|e| {
        panic!(
            "{e}: no submission written:\n{}",
            String::from_utf8_lossy(&run.stderr)
        )
    });
    let doc = serde_json::from_slice(&bytes).unwrap();
    (run, bytes, doc)
}

fn entries(doc: &Value) -> Vec<&Value> {
    doc["coverage"]["steps"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["step"] == STEP)
        .flat_map(|s| s["entries"].as_array().unwrap())
        .collect()
}

fn entry<'a>(doc: &'a Value, object: &str) -> &'a Value {
    entries(doc)
        .into_iter()
        .find(|e| e["object"] == object)
        .unwrap_or_else(|| panic!("no weft entry for {object}"))
}

fn assert_digests(doc: &Value, bytes: &[u8], run: &Output) {
    for member in ["architecture", "binding"] {
        assert_eq!(
            doc["digests"][member].as_str().unwrap(),
            sha256(canonical(&doc[member]).as_bytes()),
            "digest of {member}"
        );
    }
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).trim(),
        sha256(bytes),
        "the printed sha256 is the file's"
    );
}

#[test]
fn a_snippet_architecture_gives_the_golden_submission_with_every_part_mapped() {
    let (run, bytes, doc) = weft("weft-snippet", &["--from", &fx("weft/snippet.yaml")]);
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let golden = std::fs::read(fx("weft/snippet.submission.json")).unwrap();
    assert!(
        bytes == golden,
        "differs from fixtures/weft/snippet.submission.json"
    );
    let (_, again, _) = weft("weft-snippet-again", &["--from", &fx("weft/snippet.yaml")]);
    assert!(bytes == again, "two runs give different bytes");
    assert_eq!(doc["format"], "cloudspec-weft-submission/1");
    assert_digests(&doc, &bytes, &run);
    assert_eq!(doc["binding"], Value::Null);
    let arch: serde_norway::Value =
        serde_norway::from_str(&std::fs::read_to_string(fx("weft/snippet.yaml")).unwrap()).unwrap();
    assert_eq!(doc["architecture"], serde_json::to_value(&arch).unwrap());
    for part in doc["architecture"]["parts"].as_object().unwrap().keys() {
        assert_eq!(entry(&doc, &format!("parts.{part}"))["status"], "mapped");
    }
    for e in entries(&doc) {
        assert_eq!(e["status"], "mapped", "{e}");
    }
    assert_eq!(
        entry(&doc, "parts.hello.command")["to"],
        "cloud.workloads.Process.command"
    );
}

#[test]
fn the_workstation_refuses_each_service_agent_network_rule_secret_and_volume_by_name() {
    let (run, bytes, doc) = weft(
        "weft-workstation",
        &["--from", &fx(WORKSTATION), "--binding", &fx(BINDING)],
    );
    assert_eq!(
        run.status.code(),
        Some(1),
        "the file is written, the refusals exit 1"
    );
    let golden = std::fs::read(fx("weft/workstation.submission.json")).unwrap();
    assert!(
        bytes == golden,
        "differs from fixtures/weft/workstation.submission.json"
    );
    assert_digests(&doc, &bytes, &run);
    assert_eq!(
        doc["binding"]["roles"]["agent-runtime"]["image"]
            .as_str()
            .map(|s| s.contains("agent-runtime")),
        Some(true)
    );
    let stderr = String::from_utf8_lossy(&run.stderr);
    for (object, rule, name) in [
        ("parts.builds", "weft_service_unsupported", "builds"),
        ("parts.gateway", "weft_service_unsupported", "gateway"),
        ("parts.core", "weft_service_unsupported", "core"),
        (
            "parts.operator",
            "weft_kind_unsupported",
            "workload kind agent",
        ),
        (
            "parts.worker",
            "weft_kind_unsupported",
            "workload kind agent",
        ),
        (
            "parts.core.ports[0]",
            "weft_network_unsupported",
            "port 9090",
        ),
        (
            "parts.core.ports[1]",
            "weft_network_unsupported",
            "port 8080",
        ),
        (
            "parts.gateway.egress[0]",
            "weft_network_unsupported",
            "models.example:443",
        ),
        (
            "parts.operator.egress[0]",
            "weft_network_unsupported",
            "chat-relay",
        ),
        (
            "parts.worker.egress[0]",
            "weft_network_unsupported",
            "docs-mirror",
        ),
        (
            "links[7]",
            "weft_network_unsupported",
            "worker->builds:claim",
        ),
        ("border.operator", "weft_network_unsupported", "operator"),
        (
            "parts.gateway.secrets[0]",
            "weft_secret_unsupported",
            "model-api-key",
        ),
        (
            "parts.operator.secrets[0]",
            "weft_secret_unsupported",
            "chat-token",
        ),
        ("parts.tree", "weft_volume_unsupported", "tree"),
    ] {
        let e = entry(&doc, object);
        assert_eq!(
            (e["status"].as_str(), e["rule"].as_str()),
            (Some("refused"), Some(rule)),
            "{object}"
        );
        let note = e["note"].as_str().unwrap();
        assert!(
            note.starts_with("weft does not run this yet"),
            "{object}: {note}"
        );
        assert!(note.contains(name), "{object}: {note}");
        assert!(
            stderr.contains(&format!("refused: {object} [{rule}]")),
            "{object} not listed"
        );
    }
    for part in ["split", "model", "owner"] {
        assert_eq!(entry(&doc, &format!("parts.{part}"))["status"], "mapped");
    }
    let links = doc["architecture"]["links"].as_array().unwrap().len();
    for i in 0..links {
        assert_eq!(entry(&doc, &format!("links[{i}]"))["status"], "refused");
    }
    let steps: Vec<&str> = doc["coverage"]["steps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["step"].as_str().unwrap())
        .collect();
    assert_eq!(steps, ["translate agenticspec", STEP]);
}

#[test]
fn every_row_of_the_weft_table_is_reached() {
    let (run, _, doc) = weft("weft-every", &["--from", &fx("weft/every.yaml")]);
    assert_eq!(run.status.code(), Some(1));
    let all = entries(&doc);
    for (i, row) in runs::TABLE.iter().enumerate() {
        for (j, other) in runs::TABLE.iter().enumerate() {
            assert!(
                i == j || !other.what.contains(row.what),
                "{} is inside {}",
                row.what,
                other.what
            );
        }
        let hit = all.iter().any(|e| {
            let note = e["note"].as_str().unwrap();
            note.contains(row.what)
                && match row.runs {
                    runs::Runs::Yes(to) => {
                        e["status"] == "mapped" && e["to"].as_str().unwrap_or("") == to
                    }
                    runs::Runs::Loss => e["status"] == "mapped_with_loss",
                    runs::Runs::No(rule) => {
                        e["status"] == "refused"
                            && e["rule"] == rule
                            && note.starts_with(runs::NOT_YET)
                    }
                }
        });
        assert!(
            hit,
            "row {i} ({}) is reached by no entry of fixtures/weft/every.yaml",
            row.what
        );
    }
    assert_eq!(
        entry(&doc, "parts.web")["rule"],
        "weft_kind_unsupported",
        "a frontend is refused by kind"
    );
}

/// weft (a8157dd) records a data link with `AddLink`, whose port is 1 to 65535: the port its
/// `to_port` names, else the port named after its protocol, else 22 for ssh and 80 for http. A
/// data link over tcp with no such port has none, and is refused by name.
#[test]
fn a_data_link_whose_port_weft_cannot_name_is_refused() {
    let arch = super::variant_of(
        PROCESS,
        "weft-link-port",
        "carries: tree, protocol: ssh, data: push",
        "carries: tree, protocol: tcp, data: push",
    );
    let (run, _, doc) = weft("weft-link-port-out", &["--from", &arch]);
    assert_eq!(run.status.code(), Some(1));
    let e = entry(&doc, "links[0]");
    assert_eq!(
        (e["status"].as_str(), e["rule"].as_str()),
        (Some("refused"), Some("weft_data_link_port")),
        "{e}"
    );
}

/// weft runs a snippet as a Job, whose settings name no node: a snippet in a placed scope would
/// run off its placement, so it is refused as a part and the placement still maps.
#[test]
fn a_snippet_in_a_placed_scope_is_refused_as_a_part() {
    let arch = super::variant_of(
        "weft/snippet.yaml",
        "weft-snippet-placed",
        "  jobs:\n    block: scope\n",
        "  jobs:\n    block: scope\n    placement: {host: workstation}\n",
    );
    let (run, _, doc) = weft("weft-snippet-placed-out", &["--from", &arch]);
    assert_eq!(run.status.code(), Some(1));
    let e = entry(&doc, "parts.hello");
    assert_eq!(
        (e["status"].as_str(), e["rule"].as_str()),
        (Some("refused"), Some("weft_snippet_placement_unsupported"))
    );
    assert_eq!(entry(&doc, "parts.jobs.placement")["status"], "mapped");
}

/// The refusal table of `docs/layers.md` § 11 names each rule the weft table can refuse with,
/// and no rule the table no longer has.
#[test]
fn the_layers_document_names_exactly_the_refusals_of_the_weft_table() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/layers.md");
    let doc = std::fs::read_to_string(&path).unwrap();
    let section = doc
        .split("\n## 11. Weft submission\n")
        .nth(1)
        .and_then(|s| s.split("\n## ").next())
        .expect("docs/layers.md has § 11");
    let named: std::collections::BTreeSet<&str> = section
        .lines()
        .filter_map(|l| l.trim_start().strip_prefix("| `weft_"))
        .filter_map(|l| l.split('`').next())
        .collect();
    let rules: std::collections::BTreeSet<&str> = runs::TABLE
        .iter()
        .filter_map(|r| match r.runs {
            runs::Runs::No(rule) => rule.strip_prefix("weft_"),
            _ => None,
        })
        .collect();
    assert_eq!(
        named, rules,
        "docs/layers.md § 11 against src/generate/weft/runs.rs"
    );
}

#[test]
fn the_host_daemon_refuses_each_process_socket_host_path_placement_data_link_and_parity_by_name() {
    let from = fx("architectures/host-daemon.yaml");
    let (run, bytes, doc) = weft("weft-host-daemon", &["--from", &from]);
    assert_eq!(run.status.code(), Some(1));
    let golden = std::fs::read(fx("weft/host-daemon.submission.json")).unwrap();
    assert!(
        bytes == golden,
        "differs from fixtures/weft/host-daemon.submission.json"
    );
    assert_digests(&doc, &bytes, &run);
    for (object, rule, name) in [
        (
            "parts.pool-daemon",
            "weft_process_field_unsupported",
            "a socket port",
        ),
        (
            "parts.build-job",
            "weft_process_shape_unsupported",
            "shape job",
        ),
        (
            "parts.pool-daemon.ports[0]",
            "weft_socket_unsupported",
            "unix ${runtime_dir}/poold/jobs.sock",
        ),
        (
            "parts.pool-daemon.ports[1]",
            "weft_socket_unsupported",
            "fifo ${home}/.local/state/poold/jobserver.fifo",
        ),
        (
            "parts.pool-daemon.ports[2]",
            "weft_network_unsupported",
            "port 9090",
        ),
        (
            "links[3]",
            "weft_network_unsupported",
            "pool-daemon->node-daemon:job",
        ),
        (
            "parts.pool-daemon.ports[0].activation",
            "weft_socket_activation_unsupported",
            "activation none",
        ),
        (
            "parts.pool-daemon.ports[0].unix",
            "weft_deployer_path_unsupported",
            "${runtime_dir}/poold/jobs.sock",
        ),
        (
            "parity",
            "weft_parity_unsupported",
            "workstation, build-node",
        ),
    ] {
        let e = entry(&doc, object);
        assert_eq!(
            (e["status"].as_str(), e["rule"].as_str()),
            (Some("refused"), Some(rule)),
            "{object}"
        );
        let note = e["note"].as_str().unwrap();
        assert!(
            note.starts_with(runs::NOT_YET) && note.contains(name),
            "{object}: {note}"
        );
    }
    for part in ["workstation", "build-node", "session", "operator"] {
        assert_eq!(entry(&doc, &format!("parts.{part}"))["status"], "mapped");
    }
    // weft (b6642a6) applies a process part on its scope's placement: node-daemon maps on the
    // leased pool (the lease with loss); pool-daemon is refused as a whole for its sockets.
    // weft (a8157dd) takes host directories at their own path, writes ${home} and ${runtime_dir}
    // of the node's deployer and records a data link (with loss: nothing moves data).
    for object in [
        "parts.node-daemon",
        "parts.node-daemon.run_as",
        "parts.pool-daemon.run_as",
        "parts.pool-daemon.environment",
        "parts.workstation.placement",
        "parts.build-node.placement",
        "parts.pool-daemon.volumes[0]",
        "parts.pool-daemon.volumes[1]",
        "parts.node-daemon.volumes[0]",
        "parts.pool-daemon.volumes[0].host_path",
        "parts.pool-daemon.volumes[1].host_path",
    ] {
        assert_eq!(entry(&doc, object)["status"], "mapped", "{object}");
    }
    for object in ["parts.build-node.placement.lease", "links[4]", "links[5]"] {
        assert_eq!(
            entry(&doc, object)["status"],
            "mapped_with_loss",
            "{object}"
        );
    }
}

const PROCESS: &str = "weft/process.yaml";

/// `story:weft-process-workloads`: weft (b6642a6, weft#39) applies a process part as package
/// kind Process, shape Daemon, isolation None, with its `run_as`, `environment`, `prestart`,
/// `stop` and `restart`; the hand-written `fixtures/weft/process.yaml` carries each and every
/// entry of it maps.
#[test]
fn a_process_architecture_gives_the_golden_submission_with_every_field_mapped() {
    let (run, bytes, doc) = weft("weft-process", &["--from", &fx(PROCESS)]);
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let golden = std::fs::read(fx("weft/process.submission.json")).unwrap_or_default();
    assert!(
        bytes == golden,
        "differs from fixtures/weft/process.submission.json"
    );
    assert_digests(&doc, &bytes, &run);
    assert_eq!(doc["binding"], Value::Null);
    for e in entries(&doc) {
        if e["object"] == "parts.node.placement.lease" {
            assert_eq!(e["status"], "mapped_with_loss", "{e}");
            let note = e["note"].as_str().unwrap();
            assert!(note.contains("8 h"), "{note}");
        } else if e["object"] == "links[0]" {
            assert_eq!(e["status"], "mapped_with_loss", "{e}");
            let note = e["note"].as_str().unwrap();
            assert!(
                note.contains("data push") && note.contains("port 22"),
                "{note}"
            );
        } else {
            assert_eq!(e["status"], "mapped", "{e}");
        }
    }
    // `story:weft-host-paths`: weft (a8157dd) takes a host directory at its own path and writes
    // `${home}` and `${runtime_dir}` of the node's deployer into the command, the environment and
    // the host path at instance creation.
    let deployer = "cloud.workloads.Workload.run_as deployer: the home or runtime directory of the node's deploying user";
    for (object, to) in [
        ("parts.poold.volumes[0]", "cloud.workloads.Workload.volumes"),
        (
            "parts.agentd.volumes[0]",
            "cloud.workloads.Workload.volumes",
        ),
        ("parts.agentd.volumes[0].host_path", deployer),
        ("parts.agentd.command[0]", deployer),
        ("parts.agentd.environment.AGENTD_SOCKET", deployer),
        (
            "parts.agentd",
            "cloud.workloads.Workload package_kind Process, shape Daemon, isolation None",
        ),
    ] {
        assert_eq!(entry(&doc, object)["to"], to, "{object}");
    }
    // `story:weft-placement-and-part-refusals`: weft (b6642a6) writes a placed scope and a
    // part's `per` into the Daemon's node_selector and `${instance}` of a command or an
    // environment value as the scope node's name.
    let placement =
        "cloud.workloads.DaemonSettings.node_selector weft.placement/host or weft.placement/pool";
    let per = "cloud.workloads.DaemonSettings.node_selector weft.placement/per-host or weft.placement/per-pool";
    let instance = "cloud.workloads.Process ${instance}: the name of the instance's scope node";
    for (object, to) in [
        ("parts.node.placement", placement),
        ("parts.workstation.placement", placement),
        ("parts.sweeper.per", per),
        ("parts.sweeper.command[3]", instance),
        ("parts.sweeper.environment.POOLD_NODE", instance),
        (
            "parts.sweeper",
            "cloud.workloads.Workload package_kind Process, shape Daemon, isolation None",
        ),
    ] {
        assert_eq!(entry(&doc, object)["to"], to, "{object}");
    }
    for (object, to) in [
        (
            "parts.poold",
            "cloud.workloads.Workload package_kind Process, shape Daemon, isolation None",
        ),
        ("parts.poold.command", "cloud.workloads.Process.command"),
        ("parts.poold.run_as", "cloud.workloads.Workload.run_as"),
        (
            "parts.poold.environment",
            "cloud.workloads.Process.environment",
        ),
        (
            "parts.poold.prestart[0]",
            "cloud.workloads.Workload.prestart",
        ),
        (
            "parts.poold.prestart[1]",
            "cloud.workloads.Workload.prestart",
        ),
        ("parts.poold.stop", "cloud.workloads.Workload.stop"),
        ("parts.poold.restart", "cloud.workloads.Workload.restart"),
    ] {
        assert_eq!(entry(&doc, object)["to"], to, "{object}");
    }
    let note = entry(&doc, "parts.poold.environment")["note"]
        .as_str()
        .unwrap();
    for name in ["POOLD_LOG", "POOLD_SLOTS", "POOLD_VERBOSE"] {
        assert!(note.contains(name), "{note}");
    }
}

/// A process part weft would run otherwise than written is refused as a part, so weft's apply
/// route skips it: without `run_as` (weft's `DefineWorkload` answers 422 `run-as-missing`),
/// under an isolation other than none (weft runs it with none), of a shape other than daemon
/// (weft supervises it as a Daemon), without a command, with a variable from a secret (weft
/// would pass the reference as its text), or with a word weft reads naming a placeholder it does
/// not resolve as written. weft's apply route does not skip a refused sub-object, so a part
/// carrying `limits`, `priority`, `environment_files`, `upgrade.reload.new_pid` or a socket
/// port is refused as a whole, and so is one `per` a scope with no placement (weft answers 422
/// `UnplacedPerScope` to the whole apply).
#[test]
fn a_process_weft_would_run_otherwise_than_written_is_refused_as_a_part_by_name() {
    /// A case: its name, the part, the text replacements of `fixtures/weft/process.yaml`, the
    /// rule of the part's refusal and a word of its note.
    type Case<'a> = (&'a str, &'a str, &'a [(&'a str, &'a str)], &'a str, &'a str);
    const STOP: &str = "    stop: {grace: 30s, kill: mixed}\n";
    const FIELD: &str = "weft_process_field_unsupported";
    let cases: [Case; 16] = [
        (
            "run-as",
            "poold",
            &[("    isolation: none\n    run_as: {user: builder}\n", "")],
            "weft_run_as_missing",
            "without run_as",
        ),
        (
            "isolation",
            "poold",
            &[("isolation: none", "isolation: container")],
            "weft_process_isolation_unsupported",
            "an isolation other than none",
        ),
        (
            "shape",
            "poold",
            &[("shape: daemon", "shape: job")],
            "weft_process_shape_unsupported",
            "a shape other than daemon",
        ),
        (
            "command",
            "poold",
            &[("    command: [poold, serve, --slots, '8']\n", "")],
            "weft_process_command",
            "without a command",
        ),
        (
            "secret",
            "poold",
            &[("POOLD_LOG: info", "POOLD_LOG: {secret: pool-log}")],
            "weft_secret_unsupported",
            "from a secret",
        ),
        (
            "placeholder",
            "poold",
            &[
                ("{user: builder}", "{user: deployer}"),
                ("[mkdir, -p, /srv/pool/work]", "[mkdir, -p, '${home}/work']"),
            ],
            "weft_process_placeholder_unsupported",
            "${home}",
        ),
        (
            "limits",
            "poold",
            &[(STOP, "    stop: {grace: 30s, kill: mixed}\n    limits: {open_files: 4096}\n")],
            FIELD,
            "limits",
        ),
        (
            "priority",
            "poold",
            &[(STOP, "    stop: {grace: 30s, kill: mixed}\n    priority: {cpu: background}\n")],
            FIELD,
            "priority",
        ),
        (
            "environment-files",
            "poold",
            &[(
                STOP,
                "    stop: {grace: 30s, kill: mixed}\n    environment_files:\n    - {path: /etc/poold/env}\n",
            )],
            FIELD,
            "environment_files",
        ),
        (
            "new-pid",
            "poold",
            &[(
                STOP,
                "    stop: {grace: 30s, kill: mixed}\n    upgrade: {reload: {signal: HUP, new_pid: true}}\n",
            )],
            FIELD,
            "new_pid",
        ),
        (
            "socket",
            "poold",
            &[(
                STOP,
                "    stop: {grace: 30s, kill: mixed}\n    ports:\n    - {name: jobs, unix: /run/poold/jobs.sock}\n",
            )],
            FIELD,
            "a socket port",
        ),
        (
            "per-unplaced",
            "sweeper",
            &[("    placement: {pool: build, lease: {max_hours: 8}}\n", "")],
            "weft_per_unplaced",
            "UnplacedPerScope",
        ),
        (
            "mount",
            "poold",
            &[(
                "{host_path: /srv/pool/work, mount: same, mode: rw}",
                "{host_path: /srv/pool/work, mount: /data, mode: rw}",
            )],
            "weft_mount_not_same",
            "MountNotSame",
        ),
        (
            "deployer-unplaced",
            "agentd",
            &[(
                "    in: workstation\n    command: ['${home}",
                "    command: ['${home}",
            )],
            "weft_deployer_unresolved",
            "no-deployer",
        ),
        (
            "deployer-per-pool",
            "agentd",
            &[(
                "    in: workstation\n    command: ['${home}",
                "    in: node\n    per: workstation\n    command: ['${home}",
            )],
            "weft_deployer_unresolved",
            "no-deployer",
        ),
        (
            "instance-host-path",
            "sweeper",
            &[(
                "      POOLD_NODE: node-${instance}\n",
                "      POOLD_NODE: node-${instance}\n    volumes:\n    - {host_path: '/srv/sweep/${instance}', mount: same, mode: rw}\n",
            )],
            "weft_process_placeholder_unsupported",
            "${instance}",
        ),
    ];
    for (case, part, edits, rule, named) in cases {
        let name = format!("weft-process-{case}");
        let mut text = std::fs::read_to_string(fx(PROCESS)).unwrap();
        for (from, to) in edits {
            assert!(text.contains(from), "{case}: {from}");
            text = text.replacen(from, to, 1);
        }
        let arch = scratch(&name).join("process.yaml");
        std::fs::write(&arch, text).unwrap();
        let (run, _, doc) = weft(&format!("{name}-out"), &["--from", arch.to_str().unwrap()]);
        assert_eq!(
            run.status.code(),
            Some(1),
            "{case}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        let object = format!("parts.{part}");
        let e = entry(&doc, &object);
        assert_eq!(
            (e["status"].as_str(), e["rule"].as_str()),
            (Some("refused"), Some(rule)),
            "{case}"
        );
        let note = e["note"].as_str().unwrap();
        assert!(
            note.starts_with(runs::NOT_YET) && note.contains(named) && note.contains(part),
            "{case}: {note}"
        );
        let parts: Vec<&Value> = entries(&doc)
            .into_iter()
            .filter(|e| e["object"] == object.as_str())
            .collect();
        assert_eq!(parts.len(), 1, "{case}: one entry for the part");
        assert!(
            String::from_utf8_lossy(&run.stderr).contains(&format!("refused: {object} [{rule}]")),
            "{case} not listed"
        );
    }
}

/// `story:weft-environment-and-args`: weft (8c8f22e, weft#38) takes a Service process's
/// environment text values and its arguments (the words of its command after the program). The
/// text variables of a service or an agent map, its args map, and a variable from a secret stays
/// refused by name: weft declares no secret form.
#[test]
fn a_service_environment_text_and_args_map_and_a_secret_variable_stays_refused() {
    let (run, bytes, doc) = weft(
        "weft-config",
        &["--from", &fx("architectures/workload-config.yaml")],
    );
    assert_eq!(run.status.code(), Some(1), "the service itself is refused");
    let golden = std::fs::read(fx("weft/workload-config.submission.json")).unwrap_or_default();
    assert!(
        bytes == golden,
        "differs from fixtures/weft/workload-config.submission.json"
    );
    assert_digests(&doc, &bytes, &run);
    for part in ["api", "assistant"] {
        let e = entry(&doc, &format!("parts.{part}.environment"));
        assert_eq!(
            (e["status"].as_str(), e["to"].as_str()),
            (Some("mapped"), Some("cloud.workloads.Process.environment")),
            "{part}: {e}"
        );
        let e = entry(&doc, &format!("parts.{part}.args"));
        assert_eq!(
            (e["status"].as_str(), e["to"].as_str()),
            (Some("mapped"), Some("cloud.workloads.Process.command")),
            "{part}: {e}"
        );
    }
    let note = entry(&doc, "parts.api.environment")["note"]
        .as_str()
        .unwrap();
    assert!(
        !note.contains("API_TOKEN") && !note.contains("DATABASE_URL"),
        "a secret variable is no text value: {note}"
    );
    for object in [
        "parts.api.environment.API_TOKEN",
        "parts.api.environment.DATABASE_URL",
        "parts.assistant.environment.MODEL_KEY",
    ] {
        let e = entry(&doc, object);
        assert_eq!(
            (e["status"].as_str(), e["rule"].as_str()),
            (Some("refused"), Some("weft_secret_unsupported")),
            "{object}"
        );
    }
    for rule in ["weft_environment_unsupported", "weft_args_unsupported"] {
        assert!(
            entries(&doc).iter().all(|e| e["rule"] != rule),
            "{rule} is gone"
        );
    }
}

#[test]
fn an_architecture_the_check_refuses_writes_no_submission() {
    let dir = scratch("weft-check-refuses");
    let arch = dir.join("claims.yaml");
    let text = std::fs::read_to_string(fx("weft/snippet.yaml"))
        .unwrap()
        .replace(
            "    environment:\n",
            "    claims: {cpu_millis: 100}\n    environment:\n",
        );
    assert!(text.contains("claims"));
    std::fs::write(&arch, text).unwrap();
    let out = dir.join("submission.json");
    let run = cloudspec(&[
        "generate",
        "weft",
        "--from",
        arch.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(1));
    assert!(!out.exists(), "a refused architecture writes no submission");
    let stdout = String::from_utf8_lossy(&run.stdout);
    assert!(stdout.contains("unknown_field"), "{stdout}");
}

#[test]
fn a_bundle_and_its_translated_architecture_carry_the_same_architecture() {
    let dir = scratch("weft-translated");
    let arch = dir.join("workstation.yaml");
    let t = cloudspec(&[
        "translate",
        "agenticspec",
        "--from",
        &fx(WORKSTATION),
        "--out",
        arch.to_str().unwrap(),
    ]);
    assert!(t.status.success(), "{}", String::from_utf8_lossy(&t.stderr));
    let (_, _, from_bundle) = weft(
        "weft-translated-bundle",
        &["--from", &fx(WORKSTATION), "--binding", &fx(BINDING)],
    );
    let (_, _, from_arch) = weft(
        "weft-translated-arch",
        &["--from", arch.to_str().unwrap(), "--binding", &fx(BINDING)],
    );
    assert_eq!(from_bundle["architecture"], from_arch["architecture"]);
    assert_eq!(
        from_bundle["digests"]["architecture"],
        from_arch["digests"]["architecture"]
    );
}
