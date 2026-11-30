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
            "weft_link_port_not_served",
            "worker->builds:claim",
        ),
        (
            "parts.gateway.secrets[0]",
            "weft_secret_keys_unsupported",
            "model-api-key",
        ),
        (
            "parts.operator.secrets[0]",
            "weft_secret_keys_unsupported",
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
    // weft (a280b18) puts a border part on the border; no service or agent serves a port, so
    // every link stays refused.
    assert_eq!(entry(&doc, "border.operator")["status"], "mapped");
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

/// weft runs a snippet as a Job, whose settings name no node: a snippet in a placed scope would
/// run off its placement, so it is refused as a part and the placement still maps.
#[test]
fn a_snippet_in_a_placed_scope_is_refused_as_a_part() {
    let arch = super::variant_of(
        "weft/snippet.yaml",
        "weft-snippet-placed",
        "  jobs:\n    kind: scope\n",
        "  jobs:\n    kind: scope\n    placement: {host: workstation}\n",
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

/// The refusal table of `docs/layers/translation.md` § 11 names each rule the weft table can
/// refuse with, and no rule the table no longer has.
#[test]
fn the_layers_document_names_exactly_the_refusals_of_the_weft_table() {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/layers/translation.md");
    let doc = std::fs::read_to_string(&path).unwrap();
    let section = doc
        .split("\n## 11. Weft submission\n")
        .nth(1)
        .and_then(|s| s.split("\n## ").next())
        .expect("docs/layers/translation.md has § 11");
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
        "docs/layers/translation.md § 11 against src/generate/weft/runs.rs"
    );
}

/// The member table of `docs/layers/translation.md` § 11 is `MEMBERS` of the weft table: each
/// member, how weft's loss of it is refused (the member, or the part) and what is lost, in order.
#[test]
fn the_layers_document_names_exactly_the_member_decisions_of_the_weft_table() {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/layers/translation.md");
    let doc = std::fs::read_to_string(&path).unwrap();
    let section = doc
        .split("\n## 11. Weft submission\n")
        .nth(1)
        .and_then(|s| s.split("\n## ").next())
        .expect("docs/layers/translation.md has § 11");
    let named: Vec<(String, bool, String)> = section
        .lines()
        .filter_map(|l| {
            let cells: Vec<&str> = l
                .trim()
                .strip_prefix('|')?
                .strip_suffix('|')?
                .split(" | ")
                .collect();
            match cells.as_slice() {
                [field, how @ ("member" | "part"), lost] => Some((
                    field.trim().trim_matches('`').to_owned(),
                    *how == "part",
                    lost.trim().to_owned(),
                )),
                _ => None,
            }
        })
        .collect();
    let members: Vec<(String, bool, String)> = runs::MEMBERS
        .iter()
        .map(|m| (m.field.to_owned(), m.part, m.lost.to_owned()))
        .collect();
    assert_eq!(
        named, members,
        "docs/layers/translation.md § 11 against MEMBERS of src/generate/weft/runs.rs"
    );
}

/// The host-daemon example as written: weft (a280b18) serves the pool daemon's sockets, FIFO and
/// TCP port and carries each link to it on the port its `to_port` names, and weft (53f0b29)
/// places by the parity and drops the pool daemon's http ready check, which its node does not
/// run; it refuses the job's shape and the node daemon's `run_as: builder` (`NotServed` `run_as`
/// at start), so the node daemon's ssh port serves nothing and the three links over it are
/// refused, each note naming the refused part.
#[test]
fn the_host_daemon_maps_the_pool_daemon_and_the_parity_and_refuses_the_node_daemon_its_links_and_the_job(
) {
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
            "parts.build-job",
            "weft_process_shape_unsupported",
            "shape job",
        ),
        (
            "parts.node-daemon",
            "weft_run_as_not_deployer",
            "NotServed run_as",
        ),
        (
            "parts.node-daemon.run_as",
            "weft_run_as_not_deployer",
            "node-daemon as builder",
        ),
        (
            "links[3]",
            "weft_link_port_not_served",
            "the part node-daemon is refused",
        ),
        (
            "links[4]",
            "weft_data_link_port",
            "the part node-daemon is refused",
        ),
        (
            "links[5]",
            "weft_data_link_port",
            "the part node-daemon is refused",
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
    // weft (a8157dd) takes host directories at their own path and writes ${home} and
    // ${runtime_dir} of the node's deployer; weft (a280b18) serves the sockets, the FIFO and the
    // TCP ports and carries each link on the port its `to_port` names.
    for object in [
        "parts.pool-daemon.run_as",
        "parts.pool-daemon.environment",
        "parts.workstation.placement",
        "parts.build-node.placement",
        "parts.pool-daemon.volumes[0]",
        "parts.pool-daemon.volumes[1]",
        "parts.node-daemon.volumes[0]",
        "parts.pool-daemon.volumes[0].host_path",
        "parts.pool-daemon.volumes[1].host_path",
        "parts.pool-daemon.ports[0]",
        "parts.pool-daemon.ports[1]",
        "parts.pool-daemon.ports[2]",
        "parts.pool-daemon.ports[0].activation",
        "parts.pool-daemon.ports[0].unix",
        "parts.pool-daemon.ports[1].fifo",
        "links[0]",
        "links[1]",
        "links[2]",
        "parity",
    ] {
        assert_eq!(entry(&doc, object)["status"], "mapped", "{object}");
    }
    assert_eq!(
        entry(&doc, "parts.build-node.placement.lease")["status"],
        "mapped_with_loss"
    );
    // weft (53f0b29) runs a `ready` check of kind exec alone: the pool daemon's http check is
    // refused by name, so weft drops it, and the daemon maps with loss.
    let e = entry(&doc, "parts.pool-daemon.checks.ready");
    assert_eq!(
        (e["status"].as_str(), e["rule"].as_str()),
        (Some("refused"), Some("weft_check_unsupported"))
    );
    let p = entry(&doc, "parts.pool-daemon");
    assert_eq!(p["status"], "mapped_with_loss");
    assert!(p["note"].as_str().unwrap().contains("checks.ready"));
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
                note.contains("data push") && note.contains("ssh, tcp 2222"),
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
    // `story:weft-node-network`: weft (a280b18) serves a host process's TCP ports, unix sockets
    // and FIFOs (writing `${home}` and `${runtime_dir}` of a path per node), carries each link
    // by a served port, declares an egress `<host>:<port>` as a claim, takes an egress through a
    // link as that link and puts a border part on the border.
    let served = "cloud.workloads.Workload.ports: a ServedPort weft observes on the node";
    for (object, to) in [
        ("parts.poold.ports[0]", served),
        ("parts.agentd.ports[0]", served),
        ("parts.agentd.ports[1]", served),
        (
            "parts.agentd.ports[0].activation",
            "cloud.workloads.ServedPort.activation None",
        ),
        ("parts.agentd.ports[0].unix", deployer),
        ("parts.agentd.ports[1].fifo", deployer),
        ("parts.poold.egress[0]", "cloud.claims.Claim class egress"),
        (
            "parts.agentd.egress[0]",
            "cloud.architecture.Link the egress names",
        ),
        (
            "links[1]",
            "cloud.architecture.Link on the port that carries it",
        ),
        (
            "border.poold",
            "cloud.architecture.Formation border (AddToBorder)",
        ),
    ] {
        assert_eq!(entry(&doc, object)["to"], to, "{object}");
    }
    let note = entry(&doc, "links[1]")["note"].as_str().unwrap();
    assert!(note.contains("control, unix"), "{note}");
    // `story:weft-single-rules`: weft (53f0b29, weft#42) writes a process's limits and priority
    // into its cgroup, reads its environment files on the node (`${home}` and `${runtime_dir}`
    // of a path written per node), reloads it by its signal, runs its exec ready check on the
    // node and places a part of a parity's scope only on nodes whose named facts match.
    for (object, to) in [
        (
            "parts.agentd.limits",
            "cloud.workloads.Workload.limits: cpu.max and memory.max of its cgroup",
        ),
        (
            "parts.agentd.priority",
            "cloud.workloads.Workload.process_priority: cpu.weight of its cgroup",
        ),
        (
            "parts.agentd.environment_files[0]",
            "cloud.workloads.Workload.environment_files",
        ),
        (
            "parts.agentd.environment_files[1]",
            "cloud.workloads.Workload.environment_files",
        ),
        ("parts.agentd.environment_files[1].path", deployer),
        ("parts.agentd.upgrade", "cloud.workloads.Workload.upgrade"),
        ("parts.agentd.stop", "cloud.workloads.Workload.stop"),
        (
            "parts.agentd.checks.ready",
            "cloud.workloads.Process.checks: a Ready check of kind Command the node runs",
        ),
        (
            "parity",
            "cloud.workloads.DaemonSettings.node_selector weft.parity/<n>",
        ),
    ] {
        assert_eq!(entry(&doc, object)["to"], to, "{object}");
    }
}

/// `story:weft-single-rules`: what weft (53f0b29) takes of a process's single rules maps without
/// loss: a reload that keeps its process ID (`new_pid: false`) and limits without an open-file
/// ceiling; a reload to a new process ID refuses the part (weft answers `422`
/// `ReloadNewPidUnsupported` to the whole apply), so weft skips it.
#[test]
fn a_reload_in_place_maps_and_a_reload_to_a_new_process_id_refuses_its_part() {
    const STOP: &str = "    stop: {grace: 10s, kill: group}\n";
    let mut text = std::fs::read_to_string(fx(PROCESS)).unwrap();
    text = text.replacen(
        STOP,
        "    stop: {grace: 10s, kill: group}\n    upgrade: {reload: {signal: USR2, new_pid: false}}\n    limits: {memory_mib: 512}\n",
        1,
    );
    let arch = scratch("weft-reload-in-place").join("process.yaml");
    std::fs::write(&arch, &text).unwrap();
    let (run, _, doc) = weft(
        "weft-reload-in-place-out",
        &["--from", arch.to_str().unwrap()],
    );
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(entry(&doc, "parts.poold")["status"], "mapped");
    assert_eq!(entry(&doc, "parts.poold.upgrade")["status"], "mapped");
    assert_eq!(entry(&doc, "parts.poold.limits")["status"], "mapped");
    assert!(entries(&doc)
        .iter()
        .all(|e| e["object"] != "parts.poold.upgrade.reload.new_pid"));
    let text = text.replacen("new_pid: false", "new_pid: true", 1);
    std::fs::write(&arch, &text).unwrap();
    let (run, _, doc) = weft(
        "weft-reload-new-pid-out",
        &["--from", arch.to_str().unwrap()],
    );
    assert_eq!(run.status.code(), Some(1));
    let e = entry(&doc, "parts.poold.upgrade.reload.new_pid");
    assert_eq!(
        (e["status"].as_str(), e["rule"].as_str()),
        (Some("refused"), Some("weft_new_pid_unsupported"))
    );
    assert!(e["note"]
        .as_str()
        .unwrap()
        .contains("ReloadNewPidUnsupported"));
    assert_eq!(entry(&doc, "parts.poold")["status"], "refused");
}

/// `story:weft-node-network`: weft (a280b18) refuses to the whole apply a link no served port
/// carries (`422` `LinkPortNotServed`) and an egress naming a part without a link, or a link
/// the architecture does not have (`EgressLinkMissing`), or a name that is no `<host>:<port>`
/// (`EgressUnreadable`). Each is refused by name, so weft leaves it out, and the part that
/// names an egress maps with loss.
#[test]
fn a_link_no_served_port_carries_and_an_egress_weft_cannot_read_are_refused_by_name() {
    type Case<'a> = (&'a str, &'a str, &'a str, &'a [(&'a str, &'a str)], &'a str);
    let cases: [Case; 8] = [
        (
            "data-link-protocol",
            "links[0]",
            "weft_data_link_port",
            &[("protocol: ssh, data: push", "protocol: grpc, data: push")],
            "poold serves no TCP port of protocol grpc",
        ),
        (
            "data-link-port-refused",
            "links[0]",
            "weft_data_link_port",
            &[(
                "{name: ssh, tcp: 2222, bind: all, protocol: ssh}",
                "{name: ssh, tcp: 2222, bind: all, protocol: ssh, published: 22}",
            )],
            "the port ssh of poold is refused",
        ),
        (
            "data-link-target-refused",
            "links[0]",
            "weft_data_link_port",
            &[("isolation: none", "isolation: container")],
            "the part poold is refused",
        ),
        (
            "link-to-port",
            "links[1]",
            "weft_link_port_not_served",
            &[("to_port: control}", "to_port: missing}")],
            "LinkPortNotServed",
        ),
        (
            "link-target-refused",
            "links[1]",
            "weft_link_port_not_served",
            &[(
                "    command: ['${home}/.local/bin/agentd', serve]\n    isolation: none\n",
                "    command: ['${home}/.local/bin/agentd', serve]\n    isolation: container\n",
            )],
            "LinkPortNotServed",
        ),
        (
            "egress-link-missing",
            "parts.agentd.egress[0]",
            "weft_egress_link_missing",
            &[(
                "link: 'agentd -> poold carries tree'",
                "link: 'agentd -> poold carries trees'",
            )],
            "EgressLinkMissing",
        ),
        (
            "egress-to-without-link",
            "parts.agentd.egress[0]",
            "weft_egress_link_missing",
            &[(
                "carries: tree, link: 'agentd -> poold carries tree'}",
                "carries: tree}",
            )],
            "EgressLinkMissing",
        ),
        (
            "egress-unreadable",
            "parts.poold.egress[0]",
            "weft_egress_unreadable",
            &[("{name: 'crates.io:443'}", "{name: crates.io}")],
            "EgressUnreadable",
        ),
    ];
    for (case, object, rule, edits, named) in cases {
        let name = format!("weft-network-{case}");
        let mut text = std::fs::read_to_string(fx(PROCESS)).unwrap();
        for (from, to) in edits {
            assert!(text.contains(from), "{case}: {from}");
            text = text.replacen(from, to, 1);
        }
        let arch = scratch(&name).join("process.yaml");
        std::fs::write(&arch, text).unwrap();
        let (run, _, doc) = weft(&format!("{name}-out"), &["--from", arch.to_str().unwrap()]);
        assert_eq!(run.status.code(), Some(1), "{case}");
        let e = entry(&doc, object);
        assert_eq!(
            (e["status"].as_str(), e["rule"].as_str()),
            (Some("refused"), Some(rule)),
            "{case}"
        );
        let note = e["note"].as_str().unwrap();
        assert!(note.contains(named), "{case}: {note}");
        if let Some(part) = object.strip_suffix(".egress[0]") {
            assert_eq!(entry(&doc, part)["status"], "mapped_with_loss", "{case}");
        }
    }
}

/// A process part weft would run otherwise than written is refused as a part, so weft's apply
/// route skips it: without `run_as` (weft's `DefineWorkload` answers 422 `run-as-missing`),
/// under an isolation other than none (weft runs it with none), of a shape other than daemon
/// (weft supervises it as a Daemon), without a command, with a secret weft does not deliver to it
/// (an entry of `secrets` or a secret file: weft grants a secret as a variable alone), or with a
/// word weft reads naming a placeholder it does not resolve as written. A part whose loss of a member changes what it does is refused as a
/// whole: one reading a required environment file, one with a socket-activated port, and one
/// `per` a scope with no placement (weft answers 422 `UnplacedPerScope` to the whole apply).
#[test]
fn a_process_weft_would_run_otherwise_than_written_is_refused_as_a_part_by_name() {
    /// A case: its name, the part, the text replacements of `fixtures/weft/process.yaml`, the
    /// rule of the part's refusal and a word of its note.
    type Case<'a> = (&'a str, &'a str, &'a [(&'a str, &'a str)], &'a str, &'a str);
    const STOP: &str = "    stop: {grace: 10s, kill: group}\n";
    const FIELD: &str = "weft_process_field_unsupported";
    // A unix port is reached only from its own scope: a case that moves agentd drops the link.
    const SOCKET_LINK: &str = "- {from: sweeper, to: agentd, carries: status, to_port: control}\n";
    let cases: [Case; 17] = [
        (
            "run-as",
            "poold",
            &[("    isolation: none\n    run_as: {user: deployer}\n", "")],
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
            "secret-file",
            "poold",
            &[(
                "      POOLD_VERBOSE: true\n",
                "      POOLD_VERBOSE: true\n    secret_files:\n    - {secret: pool-token, key: token, path: /etc/poold/token}\n",
            )],
            "weft_process_secret_unsupported",
            "secret_files",
        ),
        (
            "secret-keys",
            "poold",
            &[(
                "      POOLD_VERBOSE: true\n",
                "      POOLD_VERBOSE: true\n    secrets: [pool-token]\n",
            )],
            "weft_process_secret_unsupported",
            "secrets",
        ),
        (
            "placeholder",
            "poold",
            &[("[mkdir, -p, /srv/pool/work]", "[mkdir, -p, '${home}/work']")],
            "weft_process_placeholder_unsupported",
            "${home}",
        ),
        (
            "instance-environment-file",
            "sweeper",
            &[(
                "      POOLD_NODE: node-${instance}\n",
                "      POOLD_NODE: node-${instance}\n    environment_files:\n    - {path: '/etc/poold/${instance}.env'}\n",
            )],
            FIELD,
            "environment_files (required, path naming ${instance})",
        ),
        (
            "new-pid",
            "poold",
            &[(
                STOP,
                "    stop: {grace: 10s, kill: group}\n    upgrade: {reload: {signal: HUP, new_pid: true}}\n",
            )],
            FIELD,
            "upgrade.reload.new_pid (true)",
        ),
        (
            "socket-activation",
            "agentd",
            &[(
                "/agentd/control.sock', activation: none}",
                "/agentd/control.sock', activation: socket}",
            )],
            "weft_socket_activation_unsupported",
            "SocketActivationUnsupported",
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
            ), (SOCKET_LINK, "")],
            "weft_deployer_unresolved",
            "no-deployer",
        ),
        (
            "deployer-per-pool",
            "agentd",
            &[(
                "    in: workstation\n    command: ['${home}",
                "    in: node\n    per: workstation\n    command: ['${home}",
            ), (SOCKET_LINK, "")],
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
        (
            "run-as-named",
            "poold",
            &[("run_as: {user: deployer}", "run_as: {user: builder}")],
            "weft_run_as_not_deployer",
            "NotServed run_as",
        ),
        (
            "privileged",
            "poold",
            &[(
                "    - {command: [mkdir, -p, /srv/pool/work]}\n",
                "    - {command: [mkdir, -p, /srv/pool/work]}\n    - {command: [chown, builder, /srv/pool/work], privileged: true}\n",
            )],
            "weft_privileged_prestart",
            "NotServed prestart.privileged",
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

/// `story:weft-member-refusals`: weft (a280b18) applies nothing the coverage refuses, members
/// inside a mapped part included. A member whose loss leaves the part running as written but
/// for that member is refused by name, and the part maps with loss, its note naming what weft
/// runs it without; each member's note says what is lost.
#[test]
fn a_member_weft_drops_is_refused_and_its_part_maps_with_loss() {
    /// A case: its name, the part, the text replacements of `fixtures/weft/process.yaml`, the
    /// refused member, its rule and a word of its note.
    type Case<'a> = (
        &'a str,
        &'a str,
        &'a [(&'a str, &'a str)],
        &'a str,
        &'a str,
        &'a str,
    );
    const STOP: &str = "    stop: {grace: 10s, kill: group}\n";
    let cases: [Case; 7] = [
        (
            "stop-kill",
            "poold",
            &[(STOP, "    stop: {grace: 2h, kill: main}\n")],
            "stop.kill",
            "weft_stop_unsupported",
            "the main process alone: weft kills the whole group",
        ),
        (
            "open-files",
            "poold",
            &[(
                STOP,
                "    stop: {grace: 10s, kill: group}\n    limits: {cpu_millis: 500, open_files: 4096}\n",
            )],
            "limits.open_files",
            "weft_open_files_unsupported",
            "without the open-file ceiling",
        ),
        (
            "alive-check",
            "poold",
            &[(
                STOP,
                "    stop: {grace: 10s, kill: group}\n    checks:\n      alive: {kind: exec, command: [poold, status]}\n",
            )],
            "checks.alive",
            "weft_check_unsupported",
            "alive",
        ),
        (
            "ready-tcp-check",
            "poold",
            &[(
                STOP,
                "    stop: {grace: 10s, kill: group}\n    checks:\n      ready: {kind: tcp, port: 2222}\n",
            )],
            "checks.ready",
            "weft_check_unsupported",
            "kind tcp",
        ),
        (
            "instance-environment-file",
            "sweeper",
            &[(
                "      POOLD_NODE: node-${instance}\n",
                "      POOLD_NODE: node-${instance}\n    environment_files:\n    - {path: '/etc/poold/${instance}.env', optional: true}\n",
            )],
            "environment_files[0]",
            "weft_instance_unsupported",
            "as when the file is missing",
        ),
        (
            "udp-port",
            "poold",
            &[(
                "    - {name: ssh, tcp: 2222, bind: all, protocol: ssh}\n",
                "    - {name: ssh, tcp: 2222, bind: all, protocol: ssh}\n    - {name: stats, udp: 8125}\n",
            )],
            "ports[1]",
            "weft_network_unsupported",
            "an inbound endpoint",
        ),
        (
            "egress-unreadable",
            "poold",
            &[("{name: 'crates.io:443'}", "{name: crates.io}")],
            "egress[0]",
            "weft_egress_unreadable",
            "EgressUnreadable",
        ),
    ];
    for (case, part, edits, member, rule, named) in cases {
        let name = format!("weft-member-{case}");
        let mut text = std::fs::read_to_string(fx(PROCESS)).unwrap();
        for (from, to) in edits {
            assert!(text.contains(from), "{case}: {from}");
            text = text.replacen(from, to, 1);
        }
        let arch = scratch(&name).join("process.yaml");
        std::fs::write(&arch, text).unwrap();
        let (run, _, doc) = weft(&format!("{name}-out"), &["--from", arch.to_str().unwrap()]);
        assert_eq!(run.status.code(), Some(1), "{case}");
        let object = format!("parts.{part}.{member}");
        let e = entry(&doc, &object);
        assert_eq!(
            (e["status"].as_str(), e["rule"].as_str()),
            (Some("refused"), Some(rule)),
            "{case}"
        );
        let note = e["note"].as_str().unwrap();
        assert!(note.contains(named), "{case}: {note}");
        let p = entry(&doc, &format!("parts.{part}"));
        assert_eq!(p["status"], "mapped_with_loss", "{case}: {p}");
        let note = p["note"].as_str().unwrap();
        assert!(
            note.contains("weft runs it without") && note.contains(member),
            "{case}: {note}"
        );
    }
}

/// `story:weft-stop-grace`: weft (1c001f7, weft#45) keeps any stop grace and the kill scopes
/// `group` and `mixed` itself; it refuses `kill: main` at start (`NotServed` `stop.kill`). A
/// process's stop with a grace over 10 s, `kill: mixed`, either alone, or a grace up to 10 s with
/// `kill: group` maps whole: the part maps, its stop maps to `Workload.stop`, no member of the
/// stop is refused, and the submission carries the stop as written. `kill: main` stays refused
/// as the member `stop.kill` while the grace beside it maps.
#[test]
fn a_stop_weft_keeps_maps_whole_and_kill_main_stays_refused() {
    const STOP: &str = "    stop: {grace: 10s, kill: group}\n";
    let cases: [(&str, &str, Value); 5] = [
        (
            "2h-mixed",
            "{grace: 2h, kill: mixed}",
            serde_json::json!({"grace": "2h", "kill": "mixed"}),
        ),
        (
            "10s-group",
            "{grace: 10s, kill: group}",
            serde_json::json!({"grace": "10s", "kill": "group"}),
        ),
        (
            "11s-group",
            "{grace: 11s, kill: group}",
            serde_json::json!({"grace": "11s", "kill": "group"}),
        ),
        ("90m", "{grace: 90m}", serde_json::json!({"grace": "90m"})),
        (
            "mixed",
            "{kill: mixed}",
            serde_json::json!({"kill": "mixed"}),
        ),
    ];
    for (case, stop, written) in cases {
        let name = format!("weft-stop-{case}");
        let text = std::fs::read_to_string(fx(PROCESS)).unwrap();
        assert!(text.contains(STOP), "{case}");
        let text = text.replacen(STOP, &format!("    stop: {stop}\n"), 1);
        let arch = scratch(&name).join("process.yaml");
        std::fs::write(&arch, text).unwrap();
        let (run, _, doc) = weft(&format!("{name}-out"), &["--from", arch.to_str().unwrap()]);
        assert_eq!(
            run.status.code(),
            Some(0),
            "{case}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        assert_eq!(entry(&doc, "parts.poold")["status"], "mapped", "{case}");
        let e = entry(&doc, "parts.poold.stop");
        assert_eq!(
            (e["status"].as_str(), e["to"].as_str()),
            (Some("mapped"), Some("cloud.workloads.Workload.stop")),
            "{case}"
        );
        let members: Vec<&Value> = entries(&doc)
            .into_iter()
            .filter(|e| {
                e["object"]
                    .as_str()
                    .is_some_and(|o| o.starts_with("parts.poold.stop."))
            })
            .collect();
        assert!(members.is_empty(), "{case}: {members:?}");
        assert_eq!(
            doc["architecture"]["parts"]["poold"]["stop"], written,
            "{case}"
        );
    }
    let text = std::fs::read_to_string(fx(PROCESS)).unwrap().replacen(
        STOP,
        "    stop: {grace: 2h, kill: main}\n",
        1,
    );
    let arch = scratch("weft-stop-main").join("process.yaml");
    std::fs::write(&arch, text).unwrap();
    let (run, _, doc) = weft("weft-stop-main-out", &["--from", arch.to_str().unwrap()]);
    assert_eq!(run.status.code(), Some(1));
    let e = entry(&doc, "parts.poold.stop.kill");
    assert_eq!(
        (e["status"].as_str(), e["rule"].as_str()),
        (Some("refused"), Some("weft_stop_unsupported"))
    );
    assert!(
        e["note"].as_str().unwrap().contains("stop.kill main"),
        "{e}"
    );
    assert!(entries(&doc)
        .iter()
        .all(|e| e["object"] != "parts.poold.stop.grace"));
}

/// `story:weft-daemon-user`: weft (a280b18, weft#41) refuses at start today, by name, a `run_as`
/// other than the deployer (`NotServed` `run_as`) and a privileged prestart step (`NotServed`
/// `prestart.privileged`). The node daemon of `architectures/host-pool.yaml` has both: weft
/// refuses the part and each of the two members by name, while `generate systemd` keeps its unit
/// (`User=`, `ExecStartPre=+`).
#[test]
fn a_named_host_user_or_a_privileged_prestart_is_refused_by_weft_and_kept_by_systemd() {
    let from = fx("architectures/host-pool.yaml");
    let binding = fx("architectures/host-pool.binding.yaml");
    let (run, _, doc) = weft(
        "weft-daemon-user",
        &["--from", &from, "--binding", &binding],
    );
    assert_eq!(run.status.code(), Some(1));
    for (object, rule, named) in [
        (
            "parts.node-daemon",
            "weft_run_as_not_deployer",
            "node-daemon",
        ),
        (
            "parts.node-daemon.run_as",
            "weft_run_as_not_deployer",
            "node-daemon as builder",
        ),
        (
            "parts.node-daemon.prestart[0]",
            "weft_privileged_prestart",
            "/usr/local/libexec/poold-prepare",
        ),
    ] {
        let e = entry(&doc, object);
        assert_eq!(
            (e["status"].as_str(), e["rule"].as_str()),
            (Some("refused"), Some(rule)),
            "{object}"
        );
        let note = e["note"].as_str().unwrap();
        assert!(note.contains(named), "{object}: {note}");
    }
    let unit = std::fs::read_to_string(fx(
        "systemd/host-pool/build-node/system/node-daemon.service",
    ))
    .unwrap();
    for line in [
        "User=builder",
        "ExecStartPre=+/usr/local/libexec/poold-prepare /srv/pool",
    ] {
        assert!(unit.lines().any(|l| l == line), "{line} in\n{unit}");
    }
}

/// `story:weft-environment-and-args`: weft (8c8f22e, weft#38) takes a Service process's
/// environment text values and its arguments (the words of its command after the program). The
/// text variables of a service or an agent map, its args map, and a variable from a secret stays
/// refused by name: weft delivers a secret to a host process alone (`story:weft-secret-store`).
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
            (Some("refused"), Some("weft_secret_variable_unsupported")),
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

const MANAGED: &str = "weft/managed.yaml";
const MANAGED_BINDING: &str = "weft/managed.binding.yaml";

/// weft serves the runtime port `managed-services` (C8): a contract need no part of the
/// architecture provides and a contract part map, each with `source: binding`, when the binding
/// names the player (`needs.<contract>.<name>.engine`, a built-in service of the runtime or an
/// engine), and the submitted architecture carries that player on the need as `engine`. Nothing
/// is refused as `port_not_served`.
#[test]
fn a_contract_need_and_a_contract_part_the_binding_names_a_player_for_map_with_source_binding() {
    let (run, bytes, doc) = weft(
        "weft-managed",
        &["--from", &fx(MANAGED), "--binding", &fx(MANAGED_BINDING)],
    );
    let unserved: Vec<&Value> = entries(&doc)
        .into_iter()
        .filter(|e| e["rule"] == "port_not_served")
        .collect();
    assert!(unserved.is_empty(), "{unserved:#?}");
    for (object, contract, name, engine) in [
        (
            "parts.gateway.needs[0]",
            "credential_pool",
            "sessions",
            "weft.credential-pool",
        ),
        (
            "parts.upstream",
            "model_endpoint",
            "upstream",
            "weft.model-gateway",
        ),
    ] {
        let e = entry(&doc, object);
        assert_eq!(e["status"], "mapped", "{e}");
        assert_eq!(e["source"], "binding", "{e}");
        let note = e["note"].as_str().unwrap();
        assert!(note.contains(contract), "{object}: {note}");
        assert!(note.contains(engine), "{object}: {note}");
        assert!(
            note.contains(&format!("needs.{contract}.{name}.engine")),
            "{object}: {note}"
        );
    }
    assert_eq!(
        doc["architecture"]["parts"]["gateway"]["needs"][0]["engine"],
        "weft.credential-pool"
    );
    assert_eq!(
        doc["architecture"]["parts"]["upstream"]["engine"],
        "weft.model-gateway"
    );
    for e in entries(&doc) {
        assert_eq!(e["status"], "mapped", "{e}");
    }
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_digests(&doc, &bytes, &run);
    let golden = std::fs::read(fx("weft/managed.submission.json")).unwrap();
    assert!(
        bytes == golden,
        "differs from fixtures/weft/managed.submission.json"
    );
}

/// With no binding naming the player of a contract need no part provides, or of a contract
/// part, `generate weft` refuses each by name, `contract_unbound`, the note naming the contract,
/// the need and the binding entry that would name its player. `fixtures/weft/broken/
/// contract_unbound.yaml` is refused for that rule alone.
#[test]
fn a_contract_need_no_binding_names_a_player_for_is_refused_contract_unbound() {
    let (run, _, doc) = weft(
        "weft-contract-unbound",
        &["--from", &fx("weft/broken/contract_unbound.yaml")],
    );
    let refused: Vec<(String, String)> = entries(&doc)
        .into_iter()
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
        [
            (
                "parts.gateway.needs[0]".to_owned(),
                "contract_unbound".to_owned()
            ),
            ("parts.cache".to_owned(), "contract_unbound".to_owned()),
        ]
    );
    for (object, contract, name) in [
        ("parts.gateway.needs[0]", "model_endpoint", "upstream"),
        ("parts.cache", "key_value_store", "cache"),
    ] {
        let note = entry(&doc, object)["note"].as_str().unwrap().to_owned();
        assert!(note.contains(contract), "{object}: {note}");
        assert!(
            note.contains(&format!("needs.{contract}.{name}.engine")),
            "{object}: {note}"
        );
    }
    assert_eq!(run.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert!(
        stderr.contains("refused: parts.cache [contract_unbound]"),
        "{stderr}"
    );
    assert!(doc["architecture"]["parts"]["cache"]
        .get("engine")
        .is_none());
    // The workstation's gateway needs model_endpoint (route frontier), which its binding does
    // not bind.
    let (_, _, ws) = weft(
        "weft-contract-unbound-workstation",
        &["--from", &fx(WORKSTATION), "--binding", &fx(BINDING)],
    );
    let e = entry(&ws, "parts.gateway.needs[0]");
    assert_eq!(
        (e["status"].as_str(), e["rule"].as_str()),
        (Some("refused"), Some("contract_unbound")),
        "{e}"
    );
    assert!(entries(&ws).iter().all(|e| e["port"] != "managed-services"));
}

const SECRETS: &str = "weft/model-gateway-host-secrets.yaml";
const SECRETS_GOLDEN: &str = "weft/model-gateway-host-secrets.submission.json";
const PROGRAMS: &str = "weft/model-gateway-host.binding.yaml";

/// The variables `fixtures/weft/model-gateway-host-secrets.yaml` adds to the gateway of
/// `architectures/model-gateway-host.yaml`.
const CREDENTIALS: &str = "    environment:\n      MODEL_CREDENTIAL_A: {secret: model-credential-a}\n      MODEL_CREDENTIAL_B: {secret: model-credential-b}\n";

/// The weft step's `counts`.
fn counts(doc: &Value) -> &Value {
    &doc["coverage"]["steps"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["step"] == STEP)
        .unwrap()["counts"]
}

/// `story:weft-secret-store`: weft serves the runtime port `secret-store`. A variable of a host
/// process from a secret goes into the submission as a grant on its part, `{secret, mode,
/// target, pin}` (the secret by its name, mode EnvVar, the variable as the target, following
/// the latest version), and leaves the part's `environment`, so weft never passes the reference
/// on as a text. The runtime writes the value at each start into a file of its own, mode 0600,
/// read after every environment file; the coverage says so and refuses nothing for it.
#[test]
fn a_variable_from_a_secret_of_a_host_process_maps_to_a_grant_of_the_secret_to_its_part() {
    let original = std::fs::read_to_string(fx("architectures/model-gateway-host.yaml")).unwrap();
    let copy = std::fs::read_to_string(fx(SECRETS)).unwrap();
    let body = |t: &str| -> Vec<String> {
        t.lines()
            .map(|l| {
                if l.starts_with("summary:") {
                    "summary:".to_owned()
                } else {
                    l.to_owned()
                }
            })
            .collect()
    };
    assert!(copy.contains(CREDENTIALS), "{SECRETS}");
    assert_eq!(
        body(&copy.replacen(CREDENTIALS, "", 1)),
        body(&original),
        "{SECRETS} is architectures/model-gateway-host.yaml but its summary and the gateway's variables"
    );

    let (run, bytes, doc) = weft(
        "weft-secret-grant",
        &["--from", &fx(SECRETS), "--binding", &fx(PROGRAMS)],
    );
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let golden = std::fs::read(fx(SECRETS_GOLDEN)).unwrap_or_default();
    assert!(bytes == golden, "differs from fixtures/{SECRETS_GOLDEN}");
    assert_digests(&doc, &bytes, &run);
    let gateway = &doc["architecture"]["parts"]["gateway"];
    assert_eq!(
        gateway["grants"],
        serde_json::json!([
            {"secret": "model-credential-a", "key": "MODEL_CREDENTIAL_A", "mode": "EnvVar", "target": "MODEL_CREDENTIAL_A", "pin": "Latest"},
            {"secret": "model-credential-b", "key": "MODEL_CREDENTIAL_B", "mode": "EnvVar", "target": "MODEL_CREDENTIAL_B", "pin": "Latest"},
        ]),
        "{gateway:#}"
    );
    assert!(
        gateway.get("environment").is_none(),
        "a variable from a secret goes in as its grant, never as a text: {gateway:#}"
    );
    assert_eq!(
        gateway["environment_files"],
        serde_json::json!([{"path": "${home}/.config/model-gateway/credentials.env"}]),
        "the part's own environment file stays as written"
    );
    for (i, (variable, secret)) in [
        ("MODEL_CREDENTIAL_A", "model-credential-a"),
        ("MODEL_CREDENTIAL_B", "model-credential-b"),
    ]
    .into_iter()
    .enumerate()
    {
        let object = format!("parts.gateway.environment.{variable}");
        let e = entry(&doc, &object);
        assert_eq!(
            (e["status"].as_str(), e["to"].as_str()),
            (
                Some("mapped"),
                Some("cloud.secrets.SecretGrant mode EnvVar")
            ),
            "{object}: {e:#}"
        );
        let note = e["note"].as_str().unwrap();
        for word in [
            secret,
            variable,
            &format!("grants[{i}]"),
            "0600",
            "after every environment file",
        ] {
            assert!(note.contains(word), "{object}: {word} not in {note}");
        }
    }
    assert_eq!(entry(&doc, "parts.gateway")["status"], "mapped");
    assert_eq!(counts(&doc)["refused"], 0, "{:#}", counts(&doc));
    assert!(
        entries(&doc).iter().all(|e| e["port"] != "secret-store"),
        "weft serves the port secret-store"
    );
}

/// `story:member-secret-grants`: `generate weft` writes no grant for a member of the credential
/// pool. A grant of the submission comes from a variable of a host process from a secret alone;
/// the members a provider contributes are rows of the running pool, and the runtime's platform
/// grants each member's secret to the part named for it (the level steps of component
/// `credential-pool`, `docs/layers/services.md` § Credential pool). So the pool's part, and every
/// part without such a variable, carries no `grants`, with or without the gateway's variables.
#[test]
fn generate_weft_writes_no_grant_for_a_member_of_the_credential_pool() {
    for (name, from, granted) in [
        (
            "weft-pool-no-grant",
            fx("architectures/model-gateway-host.yaml"),
            vec![],
        ),
        ("weft-pool-no-grant-secrets", fx(SECRETS), vec!["gateway"]),
    ] {
        let (run, _, doc) = weft(name, &["--from", &from, "--binding", &fx(PROGRAMS)]);
        assert_eq!(
            run.status.code(),
            Some(0),
            "{name}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        let parts = doc["architecture"]["parts"].as_object().unwrap();
        assert!(parts.contains_key("pool"), "{name}: the pool is a part");
        let with: Vec<&str> = parts
            .iter()
            .filter(|(_, p)| p.get("grants").is_some())
            .map(|(n, _)| n.as_str())
            .collect();
        assert_eq!(with, granted, "{name}: the parts with grants");
    }
}

/// `weft_secret_unsupported` is gone: every secret form weft does not deliver is refused under a
/// name of its own (an entry of `secrets` as `weft_secret_keys_unsupported`, a secret file as
/// `weft_secret_file_unsupported`, a variable of a container workload as
/// `weft_secret_variable_unsupported`), and a host process with an entry of `secrets` or a
/// secret file is refused as a part (`weft_process_secret_unsupported`): weft would run it
/// without the secret. A variable from one key of a secret maps with loss: weft's secret holds
/// one value, which its grant delivers whole. No form is refused for the port `secret-store`.
#[test]
fn weft_secret_unsupported_is_gone_and_each_form_weft_does_not_deliver_has_a_name_of_its_own() {
    assert!(
        runs::TABLE
            .iter()
            .all(|r| !matches!(r.runs, runs::Runs::No("weft_secret_unsupported"))),
        "no row of src/generate/weft/runs.rs refuses as weft_secret_unsupported"
    );
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for page in [
        "docs/layers/translation.md",
        "docs/layers/workloads.md",
        "docs/secrets.md",
    ] {
        let text = std::fs::read_to_string(root.join(page)).unwrap();
        assert!(
            !text.contains("weft_secret_unsupported"),
            "{page} names weft_secret_unsupported"
        );
    }
    let (run, _, doc) = weft(
        "weft-secret-forms",
        &["--from", &fx("architectures/workload-config-host.yaml")],
    );
    assert_eq!(run.status.code(), Some(1));
    for (object, status, rule) in [
        (
            "parts.poold",
            "refused",
            Some("weft_process_secret_unsupported"),
        ),
        ("parts.poold.environment.POOLD_TOKEN", "mapped", None),
        (
            "parts.poold.environment.POOLD_SIGNING",
            "mapped_with_loss",
            None,
        ),
        (
            "parts.poold.secret_files[0]",
            "refused",
            Some("weft_secret_file_unsupported"),
        ),
    ] {
        let e = entry(&doc, object);
        assert_eq!(
            (e["status"].as_str(), e["rule"].as_str()),
            (Some(status), rule),
            "{object}: {e:#}"
        );
    }
    let part = entry(&doc, "parts.poold")["note"].as_str().unwrap();
    assert!(part.contains("secret_files"), "{part}");
    let keyed = entry(&doc, "parts.poold.environment.POOLD_SIGNING")["note"]
        .as_str()
        .unwrap();
    assert!(
        keyed.contains("pool-signing") && keyed.contains("key private") && keyed.contains("whole"),
        "{keyed}"
    );
    assert_eq!(
        doc["architecture"]["parts"]["poold"]["grants"],
        serde_json::json!([
            {"secret": "pool-token", "key": "POOLD_TOKEN", "mode": "EnvVar", "target": "POOLD_TOKEN", "pin": "Latest"},
            {"secret": "pool-signing", "key": "private", "mode": "EnvVar", "target": "POOLD_SIGNING", "pin": "Latest"},
        ])
    );
    assert_eq!(
        doc["architecture"]["parts"]["poold"]["environment"],
        serde_json::json!({"POOLD_LOG": "info"})
    );
    let (_, _, every) = weft("weft-secret-every", &["--from", &fx("weft/every.yaml")]);
    for d in [&doc, &every] {
        assert!(
            entries(d)
                .iter()
                .all(|e| e["port"] != "secret-store" && e["rule"] != "weft_secret_unsupported"),
            "no form is refused for the port secret-store or as weft_secret_unsupported"
        );
    }
    let e = entry(&every, "parts.api.environment.API_TOKEN");
    assert_eq!(e["rule"], "weft_secret_variable_unsupported", "{e:#}");
    assert!(
        every["architecture"]["parts"]["api"]
            .get("grants")
            .is_none(),
        "a service is granted nothing"
    );
}

/// A secret name that is no DNS label is refused by the architecture check that `generate weft`
/// runs first, by name (`secret_name_form`, the variable named): no submission is written, so
/// nothing is granted. `fixtures/weft/broken/secret_name_form.yaml` is refused for that rule
/// alone.
#[test]
fn a_secret_name_that_is_no_label_is_refused_by_name_and_writes_no_submission() {
    let out = scratch("weft-secret-name").join("submission.json");
    let run = cloudspec(&[
        "generate",
        "weft",
        "--from",
        &fx("weft/broken/secret_name_form.yaml"),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(1));
    assert!(!out.exists(), "a refused architecture writes no submission");
    let report: Value = serde_json::from_slice(&run.stdout).unwrap();
    let violations = report[0]["violations"].as_array().unwrap();
    let found: Vec<(&str, &str)> = violations
        .iter()
        .map(|v| (v["rule"].as_str().unwrap(), v["subject"].as_str().unwrap()))
        .collect();
    assert_eq!(found, [("secret_name_form", "gateway")], "{report:#}");
    let message = violations[0]["message"].as_str().unwrap();
    assert!(
        message
            .starts_with("parts.gateway.environment.MODEL_CREDENTIAL_A: secret MODEL_CREDENTIAL_A"),
        "{message}"
    );
}
