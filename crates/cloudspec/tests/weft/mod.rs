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
            "parts.workstation.placement",
            "weft_placement_unsupported",
            "host workstation",
        ),
        (
            "parts.build-node.placement",
            "weft_placement_unsupported",
            "pool build",
        ),
        (
            "parts.pool-daemon",
            "weft_process_unsupported",
            "shape daemon",
        ),
        ("parts.build-job", "weft_process_unsupported", "shape job"),
        (
            "parts.node-daemon",
            "weft_process_unsupported",
            "node-daemon",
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
            "parts.pool-daemon.volumes[0]",
            "weft_host_path_unsupported",
            "${home}/checkouts",
        ),
        (
            "parts.pool-daemon.volumes[1]",
            "weft_host_path_unsupported",
            "${home}/.local/state/poold",
        ),
        (
            "parts.node-daemon.volumes[0]",
            "weft_host_path_unsupported",
            "/srv/pool/work",
        ),
        (
            "links[3]",
            "weft_network_unsupported",
            "pool-daemon->node-daemon:job",
        ),
        ("links[4]", "weft_data_link_unsupported", "data push"),
        ("links[5]", "weft_data_link_unsupported", "data pull"),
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
            "parts.pool-daemon.volumes[0].host_path",
            "weft_deployer_path_unsupported",
            "${home}/checkouts",
        ),
        (
            "parts.pool-daemon.environment",
            "weft_process_environment_unsupported",
            "pool-daemon",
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
