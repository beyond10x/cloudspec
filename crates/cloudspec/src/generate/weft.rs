//! Outbound generator: the weft submission (`cloudspec-weft-submission/1`), one JSON document
//! `{format, architecture, binding, coverage, digests: {architecture, binding}}`.
//!
//! weft runs a cloudspec specification itself: the architecture and the binding go in unchanged,
//! as JSON, and each digest is the sha256 of the canonical JSON of its member ([`canonical`]:
//! keys sorted, no white space). The coverage says which parts weft runs today, by the table of
//! [`runs`]: a workload of kind `snippet` (one bounded command) maps; a host process maps with
//! its command, `run_as`, `prestart`, `stop`, `restart`, `per`, each host directory at its own
//! path, each `${instance}` of its command or environment and each `${home}` or `${runtime_dir}`
//! of its command, environment or host directories, unless weft would run it otherwise than
//! written ([`process_row`]); a scope's placement maps (its lease with loss), a placement of
//! several `pools` is refused by name (weft reads one pool of a scope); a data link maps with
//! loss (weft records it and moves no data); the text variables of an environment and the
//! arguments of a service or an agent map. Every other workload kind (service, agent, ess_system,
//! frontend), a port (TCP, contract, unix socket, FIFO), an egress destination, a link, an
//! ingress on the border, an endpoint, a secret, a volume, a host directory of a service or an
//! agent, a parity, the activation of a socket port, a path of the deploying user where weft does
//! not write it, a variable from a secret, a secret file, a scratch directory and the other host
//! settings of a process (limits, priority, environment files, `new_pid`, a prestart
//! `${instance}`) is refused by name with the note "weft does not run this yet". The architecture check runs first and refuses as in every
//! other command. As the Kubernetes generator does, the file is written and a refusal makes the
//! exit code 1.
//!
//! A snippet part: `{block: workloads, kind: snippet, command: [<argv>...], environment?: {<name>:
//! <value>}, shape?: job, in?: <scope part>, source?}` (`blocks/5-workloads/workloads.yaml`:
//! `PackageKind::Snippet`, `Process.command`, `Process.environment`). A process part: `{block:
//! workloads, kind: process, command, environment?, isolation?: none, run_as: {user}, shape?:
//! daemon, prestart?, stop?, restart?, in?, per?}`.

pub mod runs;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde_norway::Value;

use crate::cover::{self, Step};
use crate::yaml::{self, entries, seq, str_at, text};
use runs::{Runs, TABLE};

pub const FORMAT: &str = "cloudspec-weft-submission/1";

/// The canonical JSON of a value: object keys sorted by their UTF-8 bytes, no white space,
/// strings and numbers as serde_json writes them.
pub fn canonical(v: &serde_json::Value) -> String {
    serde_json::to_string(&sorted(v)).expect("a JSON value serializes")
}

/// The value with every object rebuilt in key order, so the output is sorted whether or not
/// serde_json keeps insertion order.
fn sorted(v: &serde_json::Value) -> serde_json::Value {
    match v {
        serde_json::Value::Object(m) => {
            let mut keys: Vec<&String> = m.keys().collect();
            keys.sort();
            serde_json::Value::Object(
                keys.into_iter()
                    .map(|k| (k.clone(), sorted(&m[k])))
                    .collect(),
            )
        }
        serde_json::Value::Array(a) => serde_json::Value::Array(a.iter().map(sorted).collect()),
        other => other.clone(),
    }
}

fn json(v: &Value) -> Result<serde_json::Value, String> {
    serde_json::to_value(v).map_err(|e| format!("not representable as JSON: {e}"))
}

/// One coverage entry by the row of the table: mapped to the row's construct, or refused with
/// its refusal name and the note [`runs::NOT_YET`].
fn cover(step: &mut Step, row: usize, object: &str, name: &str) {
    let r = &TABLE[row];
    match r.runs {
        Runs::Yes(to) => step.mapped(object, to, &format!("{} ({name})", r.what)),
        Runs::No(rule) => step.refuse(
            object,
            rule,
            &format!("{}: {} ({name})", runs::NOT_YET, r.what),
        ),
        Runs::Loss => step.loss(object, None, &format!("{} ({name})", r.what)),
    }
}

/// What a workload asks of its host and network: each port (a TCP endpoint, a contract port, a
/// unix socket or FIFO), egress destination and secret, refused by name, and each host directory:
/// mapped on a process at its own path, else refused.
fn host_and_network(step: &mut Step, pp: &str, p: &Value, process: bool) {
    for (i, x) in seq(p.get("ports")).iter().enumerate() {
        let xp = format!("{pp}.ports[{i}]");
        let named = |what: &str| match str_at(x, &["name"]) {
            Some(n) => format!("{n}, {what}"),
            None => what.to_owned(),
        };
        if let Some(k) = crate::arch::socket(x) {
            let path = x.get(k).and_then(text).unwrap_or_default();
            cover(step, runs::SOCKET, &xp, &named(&format!("{k} {path}")));
            if let Some(a) = x.get("activation").and_then(text) {
                let o = format!("{xp}.activation");
                cover(
                    step,
                    runs::SOCKET_ACTIVATION,
                    &o,
                    &named(&format!("activation {a}")),
                );
            }
            deployer_path(step, &format!("{xp}.{k}"), &path, false);
        } else if x.get("direction").is_some() {
            let dir = x.get("direction").and_then(text).unwrap_or_default();
            cover(
                step,
                runs::CONTRACT_PORT,
                &xp,
                &named(&format!("direction {dir}")),
            );
        } else if let Some(k) = crate::arch::L4_ADDRESS.iter().find(|k| x.get(*k).is_some()) {
            // A port below HTTP (`story:l4-media-endpoints`), named with its address.
            let at = match crate::arch::udp_range(x) {
                Some((a, b)) => format!("{a}-{b}"),
                None => x.get(*k).and_then(text).unwrap_or_default(),
            };
            cover(step, runs::PORT, &xp, &named(&format!("{k} {at}")));
        } else {
            let port = text(x)
                .or_else(|| x.get("tcp").and_then(text))
                .or_else(|| x.get("port").and_then(text))
                .unwrap_or_default();
            cover(step, runs::PORT, &xp, &named(&format!("port {port}")));
        }
    }
    if str_at(p, &["network"]) == Some("host") {
        let name = pp.strip_prefix("parts.").unwrap_or(pp);
        cover(step, runs::HOST_NETWORK, &format!("{pp}.network"), name);
    }
    for (i, x) in seq(p.get("egress")).iter().enumerate() {
        let to = yaml::dest(x).unwrap_or_default();
        cover(step, runs::EGRESS, &format!("{pp}.egress[{i}]"), &to);
    }
    for (i, x) in seq(p.get("secrets")).iter().enumerate() {
        let name = text(x).unwrap_or_default();
        cover(step, runs::SECRET, &format!("{pp}.secrets[{i}]"), &name);
    }
    for (i, x) in seq(p.get("volumes")).iter().enumerate() {
        let path = x.get("host_path").and_then(text).unwrap_or_default();
        let row = match (process, same_mount(x)) {
            (true, true) => runs::HOST_PATH_MAPPED,
            (true, false) => runs::MOUNT_NOT_SAME,
            (false, _) => runs::HOST_PATH,
        };
        cover(step, row, &format!("{pp}.volumes[{i}]"), &path);
        for k in ["host_path", "mount"] {
            let v = x.get(k).and_then(text).unwrap_or_default();
            deployer_path(step, &format!("{pp}.volumes[{i}].{k}"), &v, process);
        }
    }
}

/// Whether a `volumes` entry is seen at its own path (`mount: same`), the one form weft's apply
/// route takes on a process (weft@a8157dd:product/cloud/crates/weft-bin/src/cloudspec_apply.rs,
/// `mounts`: any other `mount` is its 422 `MountNotSame` for the whole apply).
fn same_mount(volume: &Value) -> bool {
    str_at(volume, &["mount"]) == Some("same")
}

/// A path relative to the deploying user (`${runtime_dir}/`, `${home}/`): mapped where weft
/// writes the node's deploying user into it (a host path or a mount of a process, `written`),
/// else refused by name.
fn deployer_path(step: &mut Step, object: &str, path: &str, written: bool) {
    if crate::arch::deployer_prefix(path).is_some() {
        let row = if written {
            runs::DEPLOYER_PATH_MAPPED
        } else {
            runs::DEPLOYER_PATH
        };
        cover(step, row, object, path);
    }
}

/// Whether weft writes `${home}` and `${runtime_dir}` of the node's deploying user into the word
/// at `object`: a word of the command or a value of the environment of a process
/// (weft@a8157dd:product/cloud/crates/weft-impl/src/placement.rs, `with_deployer`). A prestart
/// word and an environment file path it leaves as written.
fn deployer_written(object: &str) -> bool {
    object.contains(".command[") && !object.contains(".prestart[")
        || object.contains(".environment.")
}

/// Each word of a `command`, a `prestart` command, an `environment` value and an
/// `environment_files` path naming a placeholder of the deploying user (`${runtime_dir}`,
/// `${home}`): mapped on a process where weft writes it ([`deployer_written`]), else refused by
/// name.
fn deployer_words(step: &mut Step, pp: &str, p: &Value, process: bool) {
    for (o, v) in crate::arch::deployer_words(pp, p) {
        let row = if process && deployer_written(&o) {
            runs::DEPLOYER_PATH_MAPPED
        } else {
            runs::DEPLOYER_PATH
        };
        cover(step, row, &o, v);
    }
}

/// The host settings of a process (`story:systemd-unit-fidelity`): `stop`, each `prestart`
/// command and `restart` map (weft takes them); `per` on a placed scope and each word of the
/// command or environment naming `${instance}` map (the Daemon's node_selector, the scope
/// node's name); `limits`, `priority`, each `environment_files` entry, `per` on a scope with no
/// placement, a `${instance}` weft does not resolve and `upgrade.reload.new_pid` are refused by
/// name.
fn host_settings(step: &mut Step, pp: &str, pn: &str, p: &Value, parts: &[(&str, &Value)]) {
    for (field, row) in [
        ("limits", runs::LIMITS),
        ("priority", runs::PRIORITY),
        ("stop", runs::STOP),
        ("restart", runs::RESTART),
    ] {
        if p.get(field).is_some() {
            cover(step, row, &format!("{pp}.{field}"), pn);
        }
    }
    for (i, _) in seq(p.get("prestart")).iter().enumerate() {
        cover(step, runs::PRESTART, &format!("{pp}.prestart[{i}]"), pn);
    }
    for (i, f) in seq(p.get("environment_files")).iter().enumerate() {
        let path = str_at(f, &["path"]).unwrap_or("");
        cover(
            step,
            runs::ENVIRONMENT_FILES,
            &format!("{pp}.environment_files[{i}]"),
            path,
        );
    }
    if let Some(s) = str_at(p, &["per"]) {
        let row = if placed(parts, s) {
            runs::PER_PROCESS
        } else {
            runs::PER_UNPLACED
        };
        cover(step, row, &format!("{pp}.per"), &format!("{pn} per {s}"));
    }
    for (o, v) in crate::arch::instance_words(pp, p) {
        let row = if unresolved_instance(&o) {
            runs::INSTANCE
        } else {
            runs::INSTANCE_MAPPED
        };
        cover(step, row, &o, v);
    }
    if yaml::at(p, &["upgrade", "reload", "new_pid"]).is_some() {
        cover(
            step,
            runs::NEW_PID,
            &format!("{pp}.upgrade.reload.new_pid"),
            pn,
        );
    }
}

/// The text variables of a part's `environment` under `row`, named in document order: what
/// weft's `Process.environment` takes (a number or a Boolean as its text). No entry when every
/// variable is a secret; each of those is refused by [`config`].
fn environment(step: &mut Step, row: usize, pp: &str, p: &Value) {
    let texts: Vec<&str> = crate::config::variables(p)
        .into_iter()
        .filter(|(_, v)| matches!(v, Some(crate::config::Var::Text(_))))
        .map(|(k, _)| k)
        .collect();
    if !texts.is_empty() {
        cover(step, row, &format!("{pp}.environment"), &texts.join(", "));
    }
}

/// Whether `scope` names a scope part placed on a host or a pool by name: what weft's reader
/// answers as its placement (weft@b6642a6:product/cloud/crates/weft-cloudspec/src/lib.rs,
/// `Submission::placement`).
fn placed(parts: &[(&str, &Value)], scope: &str) -> bool {
    parts.iter().any(|(n, x)| {
        *n == scope
            && str_at(x, &["block"]) == Some("scope")
            && (yaml::at(x, &["placement", "host"])
                .and_then(Value::as_str)
                .is_some()
                || yaml::at(x, &["placement", "pool"])
                    .and_then(Value::as_str)
                    .is_some())
    })
}

/// Whether the word at `object` names `${instance}` where weft does not write the scope node's
/// name: weft replaces it in the words of the command and the values of the environment only
/// (weft@b6642a6:product/cloud/crates/weft-impl/src/placement.rs, `with_instance`).
fn unresolved_instance(object: &str) -> bool {
    object.contains(".prestart[") || object.contains(".environment_files[")
}

/// The fields of a process weft does not apply and would drop without skipping the part:
/// `limits`, `priority`, `environment_files`, `upgrade.reload.new_pid` and a socket port.
fn dropped_fields(p: &Value) -> Vec<&'static str> {
    let mut out = Vec::new();
    if p.get("limits").is_some() {
        out.push("limits");
    }
    if p.get("priority").is_some() {
        out.push("priority");
    }
    if !seq(p.get("environment_files")).is_empty() {
        out.push("environment_files");
    }
    if yaml::at(p, &["upgrade", "reload", "new_pid"]).is_some() {
        out.push("upgrade.reload.new_pid");
    }
    if seq(p.get("ports"))
        .iter()
        .any(|x| crate::arch::socket(x).is_some())
    {
        out.push("a socket port");
    }
    out
}

/// The port weft's apply route records a data link with
/// (weft@a8157dd:product/cloud/crates/weft-bin/src/cloudspec_apply.rs, `link_port`): the
/// number (`port`, else `tcp`) of the port its `to_port` names on the target part; else of the
/// port named after its protocol on the target, then on the caller; else 22 for `ssh` and 80 for
/// `http`; else 0, which `AddLink` refuses.
fn link_port(parts: &[(&str, &Value)], link: &Value) -> i64 {
    let named = |end: &str, name: &str| {
        let part = str_at(link, &[end])
            .and_then(|key| parts.iter().find(|(n, _)| *n == key).map(|(_, p)| *p))?;
        seq(part.get("ports"))
            .iter()
            .find(|x| str_at(x, &["name"]) == Some(name))
            .and_then(|x| x.get("port").or_else(|| x.get("tcp")))
            .and_then(Value::as_i64)
    };
    let protocol = str_at(link, &["protocol"]).unwrap_or_default();
    str_at(link, &["to_port"])
        .and_then(|name| named("to", name))
        .or_else(|| named("to", protocol))
        .or_else(|| named("from", protocol))
        .unwrap_or(match protocol {
            "ssh" => 22,
            "http" => 80,
            _ => 0,
        })
}

/// Whether a process needs the deploying user of its node: it runs as `deployer`, or a word of
/// its command, a value of its environment, a host path or a mount names `${home}` or
/// `${runtime_dir}` (weft@a8157dd:product/cloud/crates/weft-impl/src/placement.rs,
/// `names_deployer`).
fn needs_deployer(pp: &str, p: &Value) -> bool {
    str_at(p, &["run_as", "user"]) == Some("deployer")
        || crate::arch::deployer_words(pp, p)
            .iter()
            .any(|(o, _)| deployer_written(o))
        || seq(p.get("volumes")).iter().any(|x| {
            ["host_path", "mount"]
                .iter()
                .any(|k| str_at(x, &[k]).is_some_and(crate::arch::deployer_word))
        })
}

/// Whether weft knows the one node a process's instance runs on before it is placed, the node
/// whose deploying user it writes in: its own scope placed, and for a process `per` another
/// scope its own scope placed on a host
/// (weft@a8157dd:product/cloud/crates/weft-impl/src/placement.rs, `Placed::run_node`).
fn run_node_known(p: &Value, parts: &[(&str, &Value)]) -> bool {
    let Some(own) = str_at(p, &["in"]) else {
        return false;
    };
    if !placed(parts, own) {
        return false;
    }
    p.get("per").is_none()
        || parts.iter().any(|(n, x)| {
            *n == own
                && yaml::at(x, &["placement", "host"])
                    .and_then(Value::as_str)
                    .is_some()
        })
}

/// Whether a placeholder of a process lies where weft does not resolve it: `${home}`,
/// `${runtime_dir}` or `${instance}` in a prestart word, or `${instance}` in a host path or a
/// mount (weft writes the deploying user into commands, environment values and host
/// directories, the scope node's name into commands and environment values only).
fn unresolved_placeholder(pp: &str, p: &Value) -> bool {
    crate::arch::deployer_words(pp, p)
        .iter()
        .any(|(o, _)| o.contains(".prestart["))
        || crate::arch::instance_words(pp, p)
            .iter()
            .any(|(o, _)| o.contains(".prestart["))
        || seq(p.get("volumes")).iter().any(|x| {
            ["host_path", "mount"]
                .iter()
                .any(|k| str_at(x, &[k]).is_some_and(|v| v.contains(crate::arch::INSTANCE)))
        })
}

/// The row of a process part, and what the note adds to its name. weft's apply route defines
/// a workload for each process part whose own entry is not refused, as package kind Process,
/// shape Daemon, isolation None, with its `command`, `environment`, `run_as`, `prestart`,
/// `stop`, `restart` and `volumes`, and the placement of its scope and its `per` scope in the
/// node_selector (weft@a8157dd:product/cloud/crates/weft-bin/src/cloudspec_apply.rs). It skips
/// no refused object inside a part, so a part weft would run otherwise than written is refused
/// as a whole: an isolation other than none, no `run_as` (`DefineWorkload` answers 422
/// `run-as-missing`), a shape other than daemon, no command, a variable from a secret (passed as
/// its text), `per` a scope with no placement (422 `UnplacedPerScope` for the whole apply), a
/// host directory not at its own path (422 `MountNotSame` for the whole apply), a placeholder
/// where weft does not resolve it ([`unresolved_placeholder`]), the deploying user on no known
/// node (`CreateInstance` answers `no-deployer`, [`run_node_known`]), or a field weft drops
/// ([`dropped_fields`]).
fn process_row(pp: &str, p: &Value, parts: &[(&str, &Value)]) -> (usize, String) {
    let isolation = p
        .get("isolation")
        .map(|v| v.get("value").unwrap_or(v))
        .and_then(text);
    let user = str_at(p, &["run_as", "user"]).filter(|u| !u.trim().is_empty());
    let command = seq(p.get("command"));
    let secret = crate::config::variables(p)
        .iter()
        .any(|(_, v)| matches!(v, Some(crate::config::Var::Secret { .. })));
    let unplaced = str_at(p, &["per"]).is_some_and(|s| !placed(parts, s));
    let elsewhere = seq(p.get("volumes")).iter().any(|x| !same_mount(x));
    let dropped = dropped_fields(p);
    let row = if isolation.as_deref().is_some_and(|i| i != "none") {
        runs::PROCESS_ISOLATION
    } else if user.is_none() {
        runs::RUN_AS_MISSING
    } else if str_at(p, &["shape"]).is_some_and(|s| !s.eq_ignore_ascii_case("daemon")) {
        runs::PROCESS_SHAPE
    } else if command.is_empty() || command.iter().any(|a| a.as_str().is_none()) {
        runs::PROCESS_COMMAND_MISSING
    } else if secret {
        runs::PROCESS_SECRET
    } else if unplaced {
        runs::PER_UNPLACED
    } else if elsewhere {
        runs::MOUNT_NOT_SAME
    } else if unresolved_placeholder(pp, p) {
        runs::PROCESS_PLACEHOLDER
    } else if needs_deployer(pp, p) && !run_node_known(p, parts) {
        runs::DEPLOYER_UNRESOLVED
    } else if !dropped.is_empty() {
        return (runs::PROCESS_FIELDS, format!("; {}", dropped.join(", ")));
    } else {
        runs::PROCESS
    };
    (row, String::new())
}

/// The command and the host user of a process, mapped where given.
fn process_fields(step: &mut Step, pp: &str, pn: &str, p: &Value) {
    let command = seq(p.get("command"));
    if !command.is_empty() && command.iter().all(|a| a.as_str().is_some()) {
        cover(
            step,
            runs::PROCESS_COMMAND,
            &format!("{pp}.command"),
            &format!("{} words", command.len()),
        );
    }
    if let Some(u) = str_at(p, &["run_as", "user"]).filter(|u| !u.trim().is_empty()) {
        cover(
            step,
            runs::RUN_AS,
            &format!("{pp}.run_as"),
            &format!("{pn} as {u}"),
        );
    }
}

/// The arguments of a workload, each variable of its environment from a secret, each secret file
/// (`story:workload-config-env-args`) and each scratch directory
/// (`story:workload-scratch-directories`), refused by name.
fn config(step: &mut Step, pp: &str, p: &Value) {
    if p.get("args").is_some() {
        let n = crate::config::args(p).len();
        cover(
            step,
            runs::ARGS,
            &format!("{pp}.args"),
            &format!("{n} words"),
        );
    }
    for (k, v) in crate::config::variables(p) {
        if let Some(crate::config::Var::Secret { secret, key }) = v {
            cover(
                step,
                runs::SECRET_ENVIRONMENT,
                &format!("{pp}.environment.{k}"),
                &format!("{k} from secret {secret}, key {key}"),
            );
        }
    }
    for (i, f) in crate::config::secret_files(p) {
        cover(
            step,
            runs::SECRET_FILE,
            &format!("{pp}.secret_files[{i}]"),
            &format!("secret {} at {}", f.secret, f.path),
        );
    }
    for (i, d) in crate::config::scratch(p) {
        cover(step, runs::SCRATCH, &format!("{pp}.scratch[{i}]"), d.path);
    }
}

/// A snippet part: the part, its command and environment mapped; a shape other than job
/// refused. The architecture check admits no other field on a snippet. A snippet in a placed
/// scope is refused as a part: weft runs a snippet as a Job, whose settings name no node, so it
/// would run off its placement (weft@b6642a6:product/cloud/crates/weft-bin/src/cloudspec_apply.rs).
fn snippet(step: &mut Step, pp: &str, pn: &str, p: &Value, parts: &[(&str, &Value)]) {
    let row = match str_at(p, &["in"]) {
        Some(s) if placed(parts, s) => runs::SNIPPET_PLACED,
        _ => runs::SNIPPET,
    };
    cover(step, row, pp, pn);
    deployer_words(step, pp, p, false);
    let command = seq(p.get("command"));
    if command.is_empty() || command.iter().any(|a| a.as_str().is_none()) {
        cover(step, runs::COMMAND_MISSING, &format!("{pp}.command"), pn);
    } else {
        cover(
            step,
            runs::COMMAND,
            &format!("{pp}.command"),
            &format!("{} words", command.len()),
        );
    }
    if let Some(env) = p.get("environment") {
        let vars = entries(Some(env));
        let scalars = env.as_mapping().is_some_and(|m| m.len() == vars.len())
            && vars.iter().all(|(_, v)| text(v).is_some());
        if scalars {
            let names: Vec<&str> = vars.iter().map(|(k, _)| *k).collect();
            cover(
                step,
                runs::ENVIRONMENT,
                &format!("{pp}.environment"),
                &names.join(", "),
            );
        } else {
            cover(
                step,
                runs::ENVIRONMENT_INVALID,
                &format!("{pp}.environment"),
                pn,
            );
        }
    }
    if let Some(shape) = p.get("shape") {
        let s = text(shape).unwrap_or_default();
        if !s.eq_ignore_ascii_case("job") {
            cover(
                step,
                runs::SHAPE,
                &format!("{pp}.shape"),
                &format!("{pn}, shape {s}"),
            );
        }
    }
}

/// The coverage of the weft step over an architecture whose digest is `digest`. A block or a
/// kind the architecture check admits and the table has no row for is an error, never a silent
/// mapping.
pub fn coverage(arch: &Value, digest: &str) -> Result<Step, String> {
    let mut step = Step::new("generate weft", crate::generate::FORMAT, digest);
    let parts = entries(arch.get("parts"));
    let external = |p: &Value| p.get("external").and_then(Value::as_bool) == Some(true);
    for (pn, p) in &parts {
        let pp = format!("parts.{pn}");
        if external(p) {
            cover(&mut step, runs::EXTERNAL, &pp, pn);
            continue;
        }
        let kind = str_at(p, &["kind"]);
        match (str_at(p, &["block"]), kind) {
            (Some("scope"), _) => {
                cover(&mut step, runs::SCOPE, &pp, pn);
                if let Some(pl) = p.get("placement").filter(|pl| pl.get("pools").is_some()) {
                    // weft's reader takes `placement.pool` alone: the scope would reach it
                    // unplaced.
                    let pools = crate::arch::pools::allowed(pl).join(", ");
                    cover(
                        &mut step,
                        runs::SCOPE_POOLS,
                        &format!("{pp}.placement"),
                        &format!("{pn} on pools {pools}"),
                    );
                } else if let Some(pl) = p.get("placement") {
                    let on = str_at(pl, &["host"])
                        .map(|h| format!("host {h}"))
                        .or_else(|| str_at(pl, &["pool"]).map(|x| format!("pool {x}")))
                        .unwrap_or_default();
                    cover(
                        &mut step,
                        runs::PLACEMENT,
                        &format!("{pp}.placement"),
                        &format!("{pn} on {on}"),
                    );
                    if pl.get("lease").is_some() {
                        let h = yaml::at(pl, &["lease", "max_hours"])
                            .and_then(text)
                            .unwrap_or_default();
                        cover(
                            &mut step,
                            runs::LEASE,
                            &format!("{pp}.placement.lease"),
                            &format!("{pn}, at most {h} h"),
                        );
                    }
                }
            }
            (Some("workloads"), Some("snippet")) => snippet(&mut step, &pp, pn, p, &parts),
            (Some("workloads"), Some(k @ crate::arch::ess::KIND)) => {
                cover(
                    &mut step,
                    runs::ESS_SYSTEM,
                    &pp,
                    &format!("{pn}, workload kind {k}"),
                );
                host_and_network(&mut step, &pp, p, false);
            }
            (Some("workloads"), Some(k @ ("service" | "agent" | "frontend" | "process"))) => {
                let (row, more) = match k {
                    "service" => (runs::SERVICE, String::new()),
                    "agent" => (runs::AGENT, String::new()),
                    "frontend" => (runs::FRONTEND, String::new()),
                    _ => process_row(&pp, p, &parts),
                };
                let shape = str_at(p, &["shape"])
                    .map(|s| format!(", shape {s}"))
                    .unwrap_or_default();
                cover(
                    &mut step,
                    row,
                    &pp,
                    &format!("{pn}, workload kind {k}{shape}{more}"),
                );
                host_and_network(&mut step, &pp, p, k == "process");
                deployer_words(&mut step, &pp, p, k == "process");
                let env = if k == "process" {
                    process_fields(&mut step, &pp, pn, p);
                    host_settings(&mut step, &pp, pn, p, &parts);
                    runs::PROCESS_ENVIRONMENT
                } else {
                    runs::CONTAINER_ENVIRONMENT
                };
                environment(&mut step, env, &pp, p);
                config(&mut step, &pp, p);
            }
            (Some("resources"), Some("volume")) => cover(&mut step, runs::VOLUME, &pp, pn),
            (Some("endpoints"), _) => {
                let mut name = pn.to_string();
                if let Some(l) = str_at(p, &["layer"]) {
                    name.push_str(&format!(", layer {l}"));
                }
                if crate::arch::dedicated(p) {
                    name.push_str(", dedicated");
                }
                cover(&mut step, runs::ENDPOINT, &pp, &name)
            }
            (Some(b @ ("workloads" | "resources")), k) => {
                return Err(format!(
                    "{pp}: {b} kind {} has no row in the weft table (src/generate/weft/runs.rs)",
                    k.unwrap_or("none")
                ))
            }
            (block, _) => cover(
                &mut step,
                runs::OTHER_BLOCK,
                &pp,
                &format!("{pn}, block {}", block.unwrap_or("none")),
            ),
        }
    }
    for (i, l) in seq(arch.get("links")).iter().enumerate() {
        let name = format!(
            "{}->{}:{}",
            str_at(l, &["from"]).unwrap_or(""),
            str_at(l, &["to"]).unwrap_or(""),
            str_at(l, &["carries"]).unwrap_or("")
        );
        match str_at(l, &["data"]) {
            Some(d) => {
                let port = link_port(&parts, l);
                let row = if (1..=65535).contains(&port) {
                    runs::DATA_LINK
                } else {
                    runs::DATA_LINK_PORT
                };
                cover(
                    &mut step,
                    row,
                    &format!("links[{i}]"),
                    &format!("{name}, data {d}, port {port}"),
                )
            }
            None => cover(&mut step, runs::LINK, &format!("links[{i}]"), &name),
        }
    }
    for b in seq(arch.get("border")) {
        let name = text(b).unwrap_or_default();
        let ext = parts.iter().any(|(pn, p)| *pn == name && external(p));
        let row = if ext {
            runs::BORDER_EXTERNAL
        } else {
            runs::BORDER_INGRESS
        };
        cover(&mut step, row, &format!("border.{name}"), &name);
    }
    for (pp, x) in crate::arch::parities(arch) {
        let scopes: Vec<String> = seq(x.get("scopes")).iter().filter_map(text).collect();
        cover(&mut step, runs::PARITY, &pp, &scopes.join(", "));
    }
    Ok(step)
}

/// The submission of an architecture and its binding, with the coverage of `steps` before the
/// weft step; the steps gain the weft step.
pub fn submission(
    arch: &Value,
    binding: Option<&Value>,
    steps: &mut Vec<Step>,
) -> Result<serde_json::Value, String> {
    if str_at(arch, &["format"]) != Some(crate::generate::FORMAT) {
        return Err(format!("the input is not {}", crate::generate::FORMAT));
    }
    if let (Some(want), Some(got)) = (
        binding.and_then(|b| str_at(b, &["architecture"])),
        str_at(arch, &["architecture"]),
    ) {
        if want != got {
            return Err(format!(
                "the binding is for architecture {want}, the input is {got}"
            ));
        }
    }
    let a = json(arch)?;
    let b = binding
        .map(json)
        .transpose()?
        .unwrap_or(serde_json::Value::Null);
    let da = yaml::sha256(canonical(&a).as_bytes());
    let db = yaml::sha256(canonical(&b).as_bytes());
    steps.push(coverage(arch, &da)?);
    let mut digests = serde_json::Map::new();
    digests.insert("architecture".into(), da.into());
    digests.insert("binding".into(), db.into());
    let mut doc = serde_json::Map::new();
    doc.insert("format".into(), FORMAT.into());
    doc.insert("architecture".into(), a);
    doc.insert("binding".into(), b);
    doc.insert("coverage".into(), cover::to_json(steps)?);
    doc.insert("digests".into(), digests.into());
    Ok(sorted(&serde_json::Value::Object(doc)))
}

/// `generate weft --from <bundle|architecture> [--binding f] --out <submission.json>`: writes the
/// submission (pretty JSON, keys sorted, a final newline), prints its sha256 and lists each
/// refusal; exit 1 on a refusal. An architecture the architecture check refuses, or a bundle
/// whose translation refuses, writes nothing: the check's report and the refusals are printed.
pub fn run(args: &[String]) -> Result<ExitCode, String> {
    let from = crate::need(args, "--from")?;
    let out = PathBuf::from(crate::need(args, "--out")?);
    let mut steps = Vec::new();
    let (arch, _, _) = crate::architecture(&from, &mut steps)?;
    let valid = crate::checked(&from, &arch, steps.last_mut())?;
    if cover::report_refused(&steps) || !valid {
        return Ok(ExitCode::from(1));
    }
    // Groups have no runtime meaning: weft receives the architecture without them.
    let arch = crate::arch::groups::ungrouped(&arch);
    let source = yaml::load(Path::new(&from))?.0;
    let file = crate::flag(args, "--binding")
        .map(|p| yaml::load(Path::new(&p)).map(|(v, _)| v))
        .transpose()?;
    let binding = crate::binding(&source, file, &arch)?;
    let doc = submission(&arch, binding.as_ref(), &mut steps)?;
    let mut bytes = serde_json::to_string_pretty(&doc).map_err(|e| e.to_string())?;
    bytes.push('\n');
    std::fs::write(&out, &bytes).map_err(|e| format!("{}: {e}", out.display()))?;
    println!("{}", yaml::sha256(bytes.as_bytes()));
    Ok(if cover::report_refused(&steps) {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    })
}
