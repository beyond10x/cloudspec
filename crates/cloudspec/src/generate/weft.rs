//! Outbound generator: the weft submission (`cloudspec-weft-submission/1`), one JSON document
//! `{format, architecture, binding, coverage, digests: {architecture, binding}}`.
//!
//! weft runs a cloudspec specification itself: the architecture and the binding go in as JSON,
//! and each digest is the sha256 of the canonical JSON of its member ([`canonical`]: keys sorted,
//! no white space). weft reads the parts alone, so the architecture goes in with the binding's
//! `programs` applied (`arch::apply_programs`): each named part carries the `command`, the
//! variables of `environment` and the `environment_files` the binding gives it, which the check
//! admitted first (`check --binding`),
//! and the coverage names each such field with source `binding`; the binding goes in as read. The coverage says which parts weft runs today, by the table of
//! [`runs`]: a workload of kind `snippet` (one bounded command) maps; a host process maps with
//! its command, `run_as` deployer (the one host user weft takes today), each prestart
//! step that is not privileged, `stop`, `restart`, `per`, `limits` (but `open_files`), each
//! device it asks of its node (passed through, weft serves the port `devices`),
//! `priority`, each environment file, `upgrade`, a `ready` check of kind `exec`, each host
//! directory at its own path, each TCP port, unix socket and FIFO weft serves, each egress as a
//! claim or as the link it names, each `${instance}` of its command or environment and each
//! `${home}` or `${runtime_dir}` of its command, environment, host directories, socket paths or
//! environment file paths, unless weft would run it otherwise than written ([`process_row`]); a
//! scope's placement maps (its lease with loss, and with loss the classes of a workload's
//! `node.apart` in a scope placed on a host), a placement of several `pools` is refused by
//! name (weft reads one pool of a scope); a parity maps (weft places by the named facts); a link
//! maps on the served port that carries it ([`carrier`]), a data link with loss (weft records it
//! and moves no data); a border part maps; the text variables of an environment and the
//! arguments of a service or an agent map. Every other workload kind (service, agent,
//! ess_system, frontend), a port weft does not serve, a contract port, an egress weft cannot
//! read, a link no served port carries, an endpoint, an entry of `secrets`, a volume, a host
//! directory of a service or an agent, a socket activation, a path of the deploying user where
//! weft does not write it, a variable from a secret of a service or an agent, a secret file, a
//! scratch directory and the other host settings of a process (`limits.open_files`, a stop weft
//! does not keep, `new_pid: true`, a check the node does not run, a prestart or environment file
//! `${instance}`) is refused by name with the note "weft does not run this yet". The
//! architecture check runs first and refuses as in every other command. As the Kubernetes
//! generator does, the file is written and a refusal makes the exit code 1.
//!
//! Outside the table, weft serves the runtime port `managed-services`: a contract part, and a
//! contract need of a workload no part provides ([`contract_needs`], [`contract_part`]), maps
//! with `source: binding` when the binding names its player (`needs.<contract>.<name>.engine`, a
//! built-in service of the runtime or an engine), and the submission writes that player on the
//! need or the part as `engine` ([`with_players`]); with none named it is refused by name,
//! `contract_unbound`.
//!
//! weft serves the runtime port `secret-store` too (`story:weft-secret-store`): a variable of a
//! host process from a secret maps to a grant of the secret's key to its part ([`config`]),
//! which the submission writes on the part as `grants`, the key named, and takes out of its
//! `environment`
//! ([`with_grants`]); the runtime writes the value at each start into a file of its own, mode
//! 0600, read after every environment file.
//!
//! A snippet part: `{kind: snippet, command: [<argv>...], environment?: {<name>:
//! <value>}, shape?: job, in?: <scope part>, source?}` (`blocks/5-workloads/workloads.yaml`:
//! `PackageKind::Snippet`, `Process.command`, `Process.environment`). A process part: `{kind:
//! process, command, environment?, isolation?: none, run_as: {user}, shape?:
//! daemon, prestart?, stop?, restart?, in?, per?}`.

pub mod runs;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde_norway::Value;

use crate::arch::format::block_of;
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

/// What a workload asks of its host and network. On a process: each TCP port, unix socket and
/// FIFO weft serves ([`served_form`]) maps, with `activation: none` and the `${home}` or
/// `${runtime_dir}` of a path; each egress maps as a claim or as the link it names, or is refused
/// as weft would answer it ([`egress_row`]). Every other port, a socket's `activation: socket`,
/// each port and egress of a container workload and each secret is refused by name. Each host
/// directory maps on a process at its own path, else is refused. A contract port is refused
/// named with what it is on the formation's network ([`contract_port`]).
fn host_and_network(
    step: &mut Step,
    pp: &str,
    p: &Value,
    process: bool,
    links: &[String],
    net: &Formation,
) {
    for (i, x) in seq(p.get("ports")).iter().enumerate() {
        let xp = format!("{pp}.ports[{i}]");
        let named = |what: &str| match str_at(x, &["name"]) {
            Some(n) => format!("{n}, {what}"),
            None => what.to_owned(),
        };
        if let Some(k) = crate::arch::socket(x) {
            let path = x.get(k).and_then(text).unwrap_or_default();
            let row = if process {
                runs::SOCKET_SERVED
            } else {
                runs::SOCKET
            };
            cover(step, row, &xp, &named(&format!("{k} {path}")));
            if let Some(a) = x.get("activation").and_then(text) {
                let o = format!("{xp}.activation");
                let row = if process && a == "none" {
                    runs::ACTIVATION_NONE
                } else {
                    runs::SOCKET_ACTIVATION
                };
                cover(step, row, &o, &named(&format!("activation {a}")));
            }
            deployer_path(step, &format!("{xp}.{k}"), &path, process);
        } else if process && served_form(x) {
            let port = tcp_of(x).unwrap_or_default();
            let mut what = format!("tcp {port}");
            for k in ["bind", "protocol"] {
                if let Some(v) = str_at(x, &[k]) {
                    what.push_str(&format!(", {k} {v}"));
                }
            }
            cover(step, runs::SERVED_PORT, &xp, &named(&what));
        } else if x.get("direction").is_some() {
            let (row, what) = contract_port(x, p, net);
            cover(step, row, &xp, &named(&what));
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
        let row = if process {
            egress_row(x, links)
        } else {
            runs::EGRESS
        };
        cover(step, row, &format!("{pp}.egress[{i}]"), &to);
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

/// The architecture around the part a contract port is on: the part's name, the parts, the links
/// and the binding.
struct Formation<'a> {
    pn: &'a str,
    parts: &'a [(&'a str, &'a Value)],
    links: &'a [Value],
    binding: Option<&'a Value>,
}

/// The row and the name of a contract port of the part `p` on the formation's network
/// (`docs/layers/composition.md` § Addresses of contract ports). An in port is named with its
/// address, `<part>:<n>` (the number callers name; an `ess_system`'s the port the binding gives
/// its runtime), or `no number`. An out port a link names as its `from_port` is named with the
/// variable its caller would get, `<PORT>_ADDRESS=<part>:<n>`, or why it has no address; to an
/// external part, with the egress to its reach. Any other out port keeps the row of a contract
/// port, named with its direction.
fn contract_port(x: &Value, p: &Value, net: &Formation) -> (usize, String) {
    let dir = str_at(x, &["direction"]).unwrap_or_default();
    let name = str_at(x, &["name"]).unwrap_or_default();
    if dir == "in" {
        let q = if crate::arch::ess::is(p) {
            net.binding
                .and_then(|b| yaml::at(b, &["ess_runtime", net.pn, "port"]))
                .and_then(Value::as_u64)
        } else {
            super::callers_number(x)
        };
        let at = match q {
            Some(q) => format!("address {}:{q}", net.pn),
            None => "no number".to_owned(),
        };
        return (runs::CONTRACT_PORT, format!("direction in, {at}"));
    }
    let far = net
        .links
        .iter()
        .filter(|l| str_at(l, &["from"]) == Some(net.pn) && str_at(l, &["from_port"]) == Some(name))
        .find_map(|l| {
            let to = str_at(l, &["to"])?;
            let tp = net.parts.iter().find(|(n, _)| *n == to)?.1;
            Some((l, to, tp))
        });
    let Some((l, to, tp)) = far else {
        return (runs::CONTRACT_PORT, format!("direction {dir}"));
    };
    if tp.get("external").and_then(Value::as_bool) == Some(true) {
        let reach = match tp.get("reach") {
            None => ", which has no reach".to_owned(),
            Some(r) => match str_at(r, &["address"]).or_else(|| str_at(r, &["name"])) {
                Some(a) => format!(" at {a}"),
                None if r.get("pods").is_some() => " at its pods".to_owned(),
                None => ", which has no address in its reach".to_owned(),
            },
        };
        return (runs::EXTERNAL_PORT, format!("egress to {to}{reach}"));
    }
    let Some(var) = super::address_variable(name) else {
        return (runs::PORT_ADDRESS, format!("{name} makes no variable name"));
    };
    let what = match super::far_port(net.parts, to, tp, l, net.binding) {
        Ok((host, q, _)) => format!("{var}={host}:{q}"),
        Err(why) => format!("{var}, no address: {why}"),
    };
    (runs::PORT_ADDRESS, what)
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
/// (weft@a8157dd:product/cloud/crates/weft-impl/src/placement.rs, `with_deployer`), and the path
/// of an environment file (weft@53f0b29, `files_with_deployer`). A prestart word it leaves as
/// written.
fn deployer_written(object: &str) -> bool {
    object.contains(".command[") && !object.contains(".prestart[")
        || object.contains(".environment.")
        || object.contains(".environment_files[")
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

/// The host settings of a process (`story:systemd-unit-fidelity`, `story:weft-single-rules`):
/// `limits` (but `open_files`), each device (passed through), `priority`, `stop`, each `prestart`
/// command, `restart`, each `environment_files` entry, `upgrade` and a `ready` check of kind
/// `exec` map (weft takes them);
/// `per` on a placed scope and each word of the command or environment naming `${instance}` map
/// (the Daemon's node_selector, the scope node's name); `limits.open_files`, a stop weft does not
/// keep, an environment file whose path names `${instance}`, `per` on a scope with no placement,
/// a `${instance}` weft does not resolve, `upgrade.reload.new_pid: true` and every other check
/// are refused by name. The node reads the environment files in order, a later one winning; a
/// secret delivered as a variable comes after every entry, from a file of its own the runtime
/// writes with mode 0600 and removes when the process ends (`docs/layers/hosts.md` § Programs):
/// a variable of a process from a secret, granted by [`config`].
fn host_settings(step: &mut Step, pp: &str, pn: &str, p: &Value, parts: &[(&str, &Value)]) {
    if let Some(l) = p.get("limits") {
        let named: Vec<String> = ["cpu_millis", "memory_mib"]
            .iter()
            .filter_map(|k| Some(format!("{k} {}", l.get(*k)?.as_u64()?)))
            .collect();
        let named = if named.is_empty() {
            String::new()
        } else {
            format!(", {}", named.join(", "))
        };
        cover(
            step,
            runs::LIMITS,
            &format!("{pp}.limits"),
            &format!("{pn}{named}"),
        );
        if let Some(n) = l.get("open_files").and_then(Value::as_u64) {
            let lost = runs::member("limits.open_files").lost;
            cover(
                step,
                runs::OPEN_FILES,
                &format!("{pp}.limits.open_files"),
                &format!("{pn}, open_files {n}; {lost}"),
            );
        }
    }
    for (i, d) in crate::arch::devices::of(p) {
        let mut what = format!("{pn}, {} {}", d.count, d.kind);
        if let Some(m) = d.memory {
            what.push_str(&format!(", memory {m}"));
        }
        if d.optional {
            what.push_str(", optional");
        }
        cover(step, runs::DEVICE, &format!("{pp}.devices[{i}]"), &what);
    }
    if let Some(c) = str_at(p, &["priority", "cpu"]) {
        cover(
            step,
            runs::PRIORITY,
            &format!("{pp}.priority"),
            &format!("{pn}, cpu {c}"),
        );
    }
    for (field, row) in [("stop", runs::STOP), ("restart", runs::RESTART)] {
        if p.get(field).is_some() {
            cover(step, row, &format!("{pp}.{field}"), pn);
        }
    }
    for (o, v, member) in unkept_stop(p) {
        let lost = runs::member(member).lost;
        cover(
            step,
            runs::STOP_UNKEPT,
            &format!("{pp}.{o}"),
            &format!("{pn}, {o} {v}; {lost}"),
        );
    }
    for (i, s) in seq(p.get("prestart")).iter().enumerate() {
        let o = format!("{pp}.prestart[{i}]");
        if privileged(s) {
            let words: Vec<String> = seq(s.get("command")).iter().filter_map(text).collect();
            let name = format!("{pn}: {}", words.join(" "));
            cover(step, runs::PRIVILEGED_PRESTART, &o, &name);
        } else {
            cover(step, runs::PRESTART, &o, pn);
        }
    }
    for (i, f) in seq(p.get("environment_files")).iter().enumerate() {
        let path = str_at(f, &["path"]).unwrap_or("");
        let o = format!("{pp}.environment_files[{i}]");
        if path.contains(crate::arch::INSTANCE) {
            let lost = runs::member(environment_file(f)).lost;
            cover(
                step,
                runs::ENVIRONMENT_FILE_INSTANCE,
                &o,
                &format!("{path}; {lost}"),
            );
        } else {
            let need = if optional(f) { "optional" } else { "required" };
            cover(
                step,
                runs::ENVIRONMENT_FILES,
                &o,
                &format!("{path}, {need}"),
            );
        }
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
    if let Some(u) = p.get("upgrade") {
        let how = str_at(u, &["reload", "signal"])
            .map_or_else(|| "restart".to_owned(), |s| format!("reload by {s}"));
        cover(
            step,
            runs::UPGRADE,
            &format!("{pp}.upgrade"),
            &format!("{pn}, {how}"),
        );
    }
    if new_pid(p) {
        cover(
            step,
            runs::NEW_PID,
            &format!("{pp}.upgrade.reload.new_pid"),
            &format!(
                "{pn}; {}",
                runs::member("upgrade.reload.new_pid (true)").lost
            ),
        );
    }
    for (name, c) in entries(p.get("checks")) {
        let o = format!("{pp}.checks.{name}");
        let kind = str_at(c, &["kind"]).unwrap_or("http");
        if name == "ready" && kind == "exec" {
            let words: Vec<String> = seq(c.get("command")).iter().filter_map(text).collect();
            cover(
                step,
                runs::CHECK_READY,
                &o,
                &format!("{pn}: {}", words.join(" ")),
            );
        } else {
            let lost = runs::member(CHECK_MEMBER).lost;
            cover(
                step,
                runs::CHECK_UNRUN,
                &o,
                &format!("{pn}, {name}, kind {kind}; {lost}"),
            );
        }
    }
}

/// The member of a check the node does not run in [`runs::MEMBERS`].
const CHECK_MEMBER: &str = "checks (not ready, or of a kind other than exec)";

/// Whether a process reloads to a new process ID (`upgrade.reload.new_pid: true`): weft's apply
/// route answers it `422` `ReloadNewPidUnsupported` (weft@53f0b29:
/// product/cloud/crates/weft-bin/src/cloudspec_apply.rs, `upgrades`).
fn new_pid(p: &Value) -> bool {
    yaml::at(p, &["upgrade", "reload", "new_pid"]).and_then(Value::as_bool) == Some(true)
}

/// Whether an `environment_files` entry is `optional`.
fn optional(f: &Value) -> bool {
    f.get("optional").and_then(Value::as_bool) == Some(true)
}

/// The text variables of a part's `environment` under `row`, named in document order: what
/// weft's `Process.environment` takes (a number or a Boolean as its text). No entry when every
/// variable is a secret; each of those is a grant or refused, by [`config`].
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
            && block_of(x) == Some("scope")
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

/// The fields of a process weft does not apply whose loss changes what the part does, by
/// [`runs::MEMBERS`]: a reload to a new process ID, and a required environment file whose path
/// names `${instance}`. Each other such field (`limits.open_files`, a check the node does not
/// run, an optional environment file whose path names `${instance}`) is refused as a member and
/// the part maps with loss.
fn dropped_fields(p: &Value) -> Vec<&'static str> {
    let mut out = Vec::new();
    let field = "upgrade.reload.new_pid (true)";
    if new_pid(p) && runs::member(field).part {
        out.push(field);
    }
    for f in seq(p.get("environment_files")) {
        if !str_at(f, &["path"]).is_some_and(|x| x.contains(crate::arch::INSTANCE)) {
            continue;
        }
        let field = environment_file(f);
        if runs::member(field).part && !out.contains(&field) {
            out.push(field);
        }
    }
    out
}

/// The secrets of a process weft does not deliver to it, by [`runs::MEMBERS`]: an entry of
/// `secrets` (every key of a secret) and a secret file. weft grants a secret as a variable alone
/// (`story:weft-secret-store`), so it would run the process without them, and each refuses the
/// part.
fn undelivered(p: &Value) -> Vec<&'static str> {
    [
        ("secrets", "secrets (every key of a secret)"),
        ("secret_files", "secret_files"),
    ]
    .into_iter()
    .filter(|(k, _)| !seq(p.get(*k)).is_empty())
    .map(|(_, field)| runs::member(field))
    .filter(|m| m.part)
    .map(|m| m.field)
    .collect()
}

/// The member of an `environment_files` entry whose path names `${instance}` in
/// [`runs::MEMBERS`]: an optional file, whose loss starts the process as when the file is
/// missing, or a required one.
fn environment_file(f: &Value) -> &'static str {
    if optional(f) {
        "environment_files (optional, path naming ${instance})"
    } else {
        "environment_files (required, path naming ${instance})"
    }
}

/// The TCP number of a `ports` entry as weft reads it (`port`, else `tcp`), absent for a socket
/// and every other form (weft@a280b18:product/cloud/crates/weft-bin/src/cloudspec_apply.rs,
/// `tcp_port`).
fn tcp_of(x: &Value) -> Option<i64> {
    x.get("port")
        .or_else(|| x.get("tcp"))
        .and_then(Value::as_i64)
}

/// Whether weft serves a `ports` entry of a host process as written
/// (weft@a280b18:product/cloud/crates/weft-bin/src/cloudspec_apply.rs, `served_ports`): a unix
/// socket or FIFO the process creates itself (no `activation: socket`), or a TCP port named by
/// `port` or `tcp`, bound to `loopback` or `all`, with no `published` number. A bare number, a
/// UDP port or range, `tcp_udp` and a contract port weft does not read.
fn served_form(x: &Value) -> bool {
    if x.get("direction").is_some() {
        return false;
    }
    if crate::arch::socket(x).is_some() {
        return str_at(x, &["activation"]) != Some("socket");
    }
    tcp_of(x).is_some()
        && x.get("published").is_none()
        && matches!(str_at(x, &["bind"]), None | Some("loopback" | "all"))
}

/// Whether a port of a process is activated by the service manager (`activation: socket`): the
/// process expects the socket handed over, which weft does not do (its `422`
/// `SocketActivationUnsupported`).
fn socket_activated(p: &Value) -> bool {
    seq(p.get("ports"))
        .iter()
        .any(|x| crate::arch::socket(x).is_some() && str_at(x, &["activation"]) == Some("socket"))
}

/// The name weft gives a link in refusals and in an egress's `link`: `<from> -> <to> carries
/// <carries>` (weft@a280b18:product/cloud/crates/weft-bin/src/cloudspec_apply.rs, `link_name`).
fn link_name(link: &Value) -> String {
    let word = |f: &str| str_at(link, &[f]).unwrap_or_default();
    format!(
        "{} -> {} carries {}",
        word("from"),
        word("to"),
        word("carries")
    )
}

/// The row of an egress entry of a process as weft's apply route reads it
/// (weft@a280b18:product/cloud/crates/weft-bin/src/cloudspec_apply.rs, `egress`): one whose
/// `link` names a link of the architecture is that link; one naming another link, or a part
/// (`to`) without a link, is weft's `EgressLinkMissing`; one whose `name` is `<host>:<port>` is
/// an egress claim; any other is weft's `EgressUnreadable` (weft reads the `name` of a mapping
/// only).
fn egress_row(x: &Value, links: &[String]) -> usize {
    match (str_at(x, &["link"]), x.get("to")) {
        (Some(l), _) if links.iter().any(|n| n == l) => runs::EGRESS_LINK,
        (Some(_), _) | (None, Some(_)) => runs::EGRESS_LINK_MISSING,
        (None, None) => {
            let readable = str_at(x, &["name"])
                .and_then(|n| n.rsplit_once(':'))
                .is_some_and(|(host, port)| !host.is_empty() && port.parse::<i64>().is_ok());
            if readable {
                runs::EGRESS_CLAIM
            } else {
                runs::EGRESS_UNREADABLE
            }
        }
    }
}

/// The ports weft serves of the part `key`: each [`served_form`] port of a process part the
/// coverage maps; none for a refused part, another kind or an actor
/// (weft@a280b18:product/cloud/crates/weft-bin/src/cloudspec_apply.rs, `served`).
fn served<'a>(parts: &[(&str, &'a Value)], key: &str) -> Vec<&'a Value> {
    let Some((_, p)) = parts.iter().find(|(n, _)| *n == key) else {
        return Vec::new();
    };
    let process = block_of(p) == Some("workloads")
        && str_at(p, &["kind"]) == Some("process")
        && p.get("external").and_then(Value::as_bool) != Some(true);
    if !process
        || matches!(
            TABLE[process_row(&format!("parts.{key}"), p, parts).0].runs,
            Runs::No(_)
        )
    {
        return Vec::new();
    }
    seq(p.get("ports"))
        .iter()
        .filter(|x| served_form(x))
        .collect()
}

/// The served port that carries `link`, as weft's apply route admits a link
/// (weft@a280b18:product/cloud/crates/weft-bin/src/cloudspec_apply.rs, `carriers`): the port its
/// `to_port` names on the target; otherwise the serving end's (the target, or the caller of a
/// `data: pull` link) TCP port whose `protocol` is the link's, or its only TCP port when that one
/// names no protocol. None is weft's `422` `LinkPortNotServed`.
fn carrier<'a>(parts: &[(&str, &'a Value)], link: &Value) -> Option<&'a Value> {
    let end = |f: &str| str_at(link, &[f]).unwrap_or_default();
    if let Some(name) = str_at(link, &["to_port"]) {
        return served(parts, end("to"))
            .into_iter()
            .find(|x| str_at(x, &["name"]) == Some(name));
    }
    let protocol = str_at(link, &["protocol"]);
    let serving = if str_at(link, &["data"]) == Some("pull") {
        end("from")
    } else {
        end("to")
    };
    let tcp: Vec<&Value> = served(parts, serving)
        .into_iter()
        .filter(|x| tcp_of(x).is_some())
        .collect();
    tcp.iter()
        .find(|x| protocol.is_some() && str_at(x, &["protocol"]) == protocol)
        .or(match tcp.as_slice() {
            [only] if str_at(only, &["protocol"]).is_none() => Some(only),
            _ => None,
        })
        .copied()
}

/// Why no served port carries `link`, for its note: the part that would serve it is refused, the
/// port that would carry it is refused, or no such port is written.
fn uncarried(parts: &[(&str, &Value)], link: &Value) -> String {
    let end = |f: &str| str_at(link, &[f]).unwrap_or_default();
    let refused = |key: &str| {
        parts.iter().any(|(n, p)| {
            *n == key
                && str_at(p, &["kind"]) == Some("process")
                && matches!(
                    TABLE[process_row(&format!("parts.{key}"), p, parts).0].runs,
                    Runs::No(_)
                )
        })
    };
    let process = |key: &str| {
        parts.iter().any(|(n, p)| {
            *n == key && block_of(p) == Some("workloads") && str_at(p, &["kind"]) == Some("process")
        })
    };
    let none = |key: &str| format!("{key} serves no port on weft, being no host process");
    let ports = |key: &str| {
        parts
            .iter()
            .find(|(n, _)| *n == key)
            .map(|(_, p)| seq(p.get("ports")))
            .unwrap_or_default()
    };
    if let Some(name) = str_at(link, &["to_port"]) {
        let to = end("to");
        return match ports(to)
            .iter()
            .find(|x| str_at(x, &["name"]) == Some(name))
        {
            None => format!("{to} has no port {name}"),
            Some(_) if !process(to) => none(to),
            Some(_) if refused(to) => format!("the part {to} is refused"),
            Some(_) => format!("the port {name} of {to} is refused"),
        };
    }
    let serving = if str_at(link, &["data"]) == Some("pull") {
        end("from")
    } else {
        end("to")
    };
    let protocol = str_at(link, &["protocol"]);
    if !process(serving) {
        return none(serving);
    }
    if refused(serving) {
        return format!("the part {serving} is refused");
    }
    let written = ports(serving).iter().find(|x| {
        crate::arch::socket(x).is_none()
            && protocol.is_some()
            && str_at(x, &["protocol"]) == protocol
    });
    match (written, protocol) {
        (Some(x), _) => format!(
            "the port {} of {serving} is refused",
            str_at(x, &["name"]).unwrap_or_default()
        ),
        (None, Some(p)) => format!("{serving} serves no TCP port of protocol {p}"),
        (None, None) => format!("{serving} serves no one TCP port without a protocol"),
    }
}

/// How a carrier port is named in a link's note: `<name>, tcp <n>`, or `<name>, unix` or
/// `<name>, fifo`.
fn carrier_name(x: &Value) -> String {
    let name = str_at(x, &["name"]).unwrap_or_default();
    match (tcp_of(x), crate::arch::socket(x)) {
        (Some(n), _) => format!("{name}, tcp {n}"),
        (None, Some(k)) => format!("{name}, {k}"),
        (None, None) => name.to_owned(),
    }
}

/// The one kill scope weft does not keep: weft (1c001f7) keeps any grace the architecture check
/// takes and the kills `group` and `mixed` itself, and refuses `main` at start (`NotServed`
/// `stop.kill`; weft-platform `local/workloads.rs`, `check_stop`).
const STOP_KILL_UNKEPT: &str = "main";

/// The members of a process's `stop` weft does not keep: `(object, value, member of
/// [`runs::MEMBERS`])` for a `kill` of [`STOP_KILL_UNKEPT`].
fn unkept_stop(p: &Value) -> Vec<(&'static str, String, &'static str)> {
    let mut out = Vec::new();
    if let Some(k) = yaml::at(p, &["stop", "kill"]).and_then(text) {
        if k == STOP_KILL_UNKEPT {
            out.push(("stop.kill", k, "stop.kill (main)"));
        }
    }
    out
}

/// The `run_as` user of the deploying user of a node, the one host user weft runs a process as
/// today: it refuses any other at start (weft@a280b18, `NotServed` `run_as`).
const DEPLOYER: &str = "deployer";

/// Whether a prestart step is privileged (`privileged: true`), which weft refuses at start today
/// (weft@a280b18, `NotServed` `prestart.privileged`).
fn privileged(step: &Value) -> bool {
    step.get("privileged").and_then(Value::as_bool) == Some(true)
}

/// Whether a process needs the deploying user of its node: it runs as `deployer`, or a word of
/// its command, a value of its environment, a host path or a mount names `${home}` or
/// `${runtime_dir}` (weft@a8157dd:product/cloud/crates/weft-impl/src/placement.rs,
/// `names_deployer`).
fn needs_deployer(pp: &str, p: &Value) -> bool {
    str_at(p, &["run_as", "user"]) == Some(DEPLOYER)
        || crate::arch::deployer_words(pp, p)
            .iter()
            .any(|(o, _)| deployer_written(o))
        || seq(p.get("volumes")).iter().any(|x| {
            ["host_path", "mount"]
                .iter()
                .any(|k| str_at(x, &[k]).is_some_and(crate::arch::deployer_word))
        })
        || seq(p.get("ports")).iter().any(|x| {
            crate::arch::socket(x)
                .and_then(|k| str_at(x, &[k]))
                .is_some_and(crate::arch::deployer_word)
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
/// `run-as-missing`), a shape other than daemon, no command, a secret weft does not deliver to it
/// (an entry of `secrets` or a secret file, [`undelivered`]: weft grants a secret as a variable
/// alone, and would run it without the secret), `per` a scope with no placement (422
/// `UnplacedPerScope` for the whole apply), a host directory not at its own path (422
/// `MountNotSame` for the whole apply), a placeholder where weft does not resolve it
/// ([`unresolved_placeholder`]), the deploying user on no known node (`CreateInstance` answers
/// `no-deployer`, [`run_node_known`]), a named host user other
/// than the deployer or a privileged prestart step (weft refuses either at start today:
/// `NotServed` `run_as`, `NotServed` `prestart.privileged`),
/// a socket-activated port (`422` `SocketActivationUnsupported`), or a field weft drops
/// ([`dropped_fields`]).
fn process_row(pp: &str, p: &Value, parts: &[(&str, &Value)]) -> (usize, String) {
    let isolation = p
        .get("isolation")
        .map(|v| v.get("value").unwrap_or(v))
        .and_then(text);
    let user = str_at(p, &["run_as", "user"]).filter(|u| !u.trim().is_empty());
    let command = seq(p.get("command"));
    let undelivered = undelivered(p);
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
    } else if !undelivered.is_empty() {
        return (
            runs::PROCESS_SECRET,
            format!("; {}", undelivered.join(", ")),
        );
    } else if unplaced {
        runs::PER_UNPLACED
    } else if elsewhere {
        runs::MOUNT_NOT_SAME
    } else if unresolved_placeholder(pp, p) {
        runs::PROCESS_PLACEHOLDER
    } else if needs_deployer(pp, p) && !run_node_known(p, parts) {
        runs::DEPLOYER_UNRESOLVED
    } else if user.is_some_and(|u| u != DEPLOYER) {
        runs::RUN_AS_NOT_DEPLOYER
    } else if seq(p.get("prestart")).iter().any(privileged) {
        runs::PRIVILEGED_PRESTART
    } else if socket_activated(p) {
        runs::SOCKET_ACTIVATED
    } else if !dropped.is_empty() {
        return (runs::PROCESS_FIELDS, format!("; {}", dropped.join(", ")));
    } else {
        runs::PROCESS
    };
    (row, String::new())
}

/// A mapped process part (its entry at `at`) with a member the coverage refuses maps with loss:
/// weft (a280b18:product/cloud/crates/weft-bin/src/cloudspec_apply.rs, `Refused::applied`)
/// applies nothing the coverage refuses, so it runs the part without each such member, which
/// the note names. A member whose loss would change what the part does refuses the part itself
/// ([`process_row`], [`runs::MEMBERS`]).
fn without_refused_members(step: &mut Step, at: usize, pp: &str) {
    let inside = format!("{pp}.");
    let lost: Vec<&str> = step.entries[at + 1..]
        .iter()
        .filter(|e| e.status == cover::Status::Refused)
        .filter_map(|e| e.object.strip_prefix(&inside))
        .collect();
    if lost.is_empty() {
        return;
    }
    let note = format!(
        "{}; weft runs it without what the coverage refuses in it: {}",
        step.entries[at].note,
        lost.join(", ")
    );
    step.lose(at, &note);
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
            if u == DEPLOYER {
                runs::RUN_AS
            } else {
                runs::RUN_AS_NOT_DEPLOYER
            },
            &format!("{pp}.run_as"),
            &format!("{pn} as {u}"),
        );
    }
}

/// One grant of a secret to a host process (`story:weft-secret-store`): the variable of its
/// `environment` that names the secret, the secret by its name and the key written, if one is.
struct Grant<'a> {
    variable: &'a str,
    secret: &'a str,
    key: Option<&'a str>,
}

/// The grants of a part, one per variable of its `environment` from a secret, in document
/// order: the index of each is its place in the part's `grants` in the submission.
fn grants(p: &Value) -> Vec<Grant<'_>> {
    entries(p.get("environment"))
        .into_iter()
        .filter_map(|(variable, v)| {
            let (secret, key) = crate::config::secret_ref(v)?;
            Some(Grant {
                variable,
                secret,
                key,
            })
        })
        .collect()
}

/// The classes of a workload's `node.apart` (`story:workload-node-separation`) in a scope placed
/// on one host: every workload of the scope runs there, so a loss. Elsewhere weft runs no
/// service, agent or frontend yet, and the part is refused as a whole.
fn apart(step: &mut Step, pp: &str, pn: &str, p: &Value, parts: &[(&str, &Value)]) {
    let classes = crate::arch::apart::classes(p);
    let host = crate::arch::apart::one_host(parts, pn);
    if let (false, Some(h)) = (classes.is_empty(), host) {
        cover(
            step,
            runs::NODE_APART_ONE_HOST,
            &format!("{pp}.node.apart"),
            &format!("{pn}: classes {}, on host {h}", classes.join(", ")),
        );
    }
}

/// Whether a part is a host process weft runs: a workload of kind `process` that is not external.
fn host_process(p: &Value) -> bool {
    block_of(p) == Some("workloads")
        && str_at(p, &["kind"]) == Some("process")
        && p.get("external").and_then(Value::as_bool) != Some(true)
}

/// The arguments of a workload, each variable of its environment from a secret, each secret file
/// (`story:workload-config-env-args`) and each scratch directory
/// (`story:workload-scratch-directories`). A variable of a host process from a secret maps to its
/// grant (`story:weft-secret-store`), with loss when it names a key, since weft's secret holds
/// one value; a variable of a container workload from a secret, a secret file and a scratch
/// directory are refused by name.
fn config(step: &mut Step, pp: &str, p: &Value, process: bool) {
    if p.get("args").is_some() {
        let n = crate::config::args(p).len();
        cover(
            step,
            runs::ARGS,
            &format!("{pp}.args"),
            &format!("{n} words"),
        );
    }
    for (i, g) in grants(p).into_iter().enumerate() {
        let o = format!("{pp}.environment.{}", g.variable);
        let (variable, secret) = (g.variable, g.secret);
        match (process, g.key) {
            (false, key) => cover(
                step,
                runs::SECRET_ENVIRONMENT_CONTAINER,
                &o,
                &format!(
                    "{variable} from secret {secret}, key {}",
                    key.unwrap_or(variable)
                ),
            ),
            (true, None) => cover(
                step,
                runs::SECRET_ENVIRONMENT,
                &o,
                &format!("{variable} from secret {secret}, grants[{i}]"),
            ),
            (true, Some(key)) => cover(
                step,
                runs::SECRET_ENVIRONMENT_KEY,
                &o,
                &format!("{variable} from secret {secret}, key {key}, grants[{i}]"),
            ),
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

/// The field and the name of a contract need: its first text field other than `contract`
/// (`name`, `route`, ...), else `name` and the empty name, as `generate kubernetes` and
/// `generate systemd` read it.
fn need_name(x: &Value) -> (&str, &str) {
    entries(Some(x))
        .into_iter()
        .find(|(k, _)| *k != "contract")
        .and_then(|(k, v)| Some((k, v.as_str()?)))
        .unwrap_or(("name", ""))
}

/// The player the binding names for the need `name` on `contract`
/// (`needs.<contract>.<name>.engine`): a built-in service of the runtime or an engine.
fn player<'a>(binding: Option<&'a Value>, contract: &str, name: &str) -> Option<&'a str> {
    binding.and_then(|b| str_at(b, &["needs", contract, name, "engine"]))
}

/// The contract needs of a workload that need the runtime port `managed-services`
/// ([`crate::runtime::managed_need`]: no other part provides the contract and no contract part
/// of it is declared): each maps, with `source: binding`, to the `engine` the submission writes
/// on it ([`with_players`]) when the binding names its player, else is refused by name
/// (`contract_unbound`). A need another part provides, or one on a contract that takes another
/// port (`container_registry`), has no entry here.
fn contract_needs(
    step: &mut Step,
    pp: &str,
    pn: &str,
    p: &Value,
    parts: &[(&str, &Value)],
    links: &[Value],
    binding: Option<&Value>,
) {
    for (i, x) in seq(p.get("needs")).iter().enumerate() {
        if !crate::runtime::managed_need(parts, links, pn, p, x) {
            continue;
        }
        let contract = crate::contracts::reference(str_at(x, &["contract"]).unwrap_or("")).0;
        let (field, name) = need_name(x);
        let o = format!("{pp}.needs[{i}]");
        let at = format!("needs.{contract}.{name}.engine");
        match player(binding, contract, name) {
            Some(e) => step.mapped_by_binding(
                &o,
                &format!("{o}.engine"),
                &format!("{contract} {field} {name}: played by {e}, which the binding names ({at}), a built-in service of the runtime or an engine; the submission writes it on the need as engine"),
            ),
            None => step.refuse(
                &o,
                CONTRACT_UNBOUND,
                &format!("{contract} {field} {name}: no part provides it and no binding names its player ({at}), a built-in service of the runtime or an engine"),
            ),
        }
    }
}

/// The refusal of a contract need or a contract part whose player no binding names.
pub const CONTRACT_UNBOUND: &str = "contract_unbound";

/// A contract part ([`crate::runtime::managed_part`]): mapped, with `source: binding`, to the
/// `engine` the submission writes on it when the binding names its player
/// (`needs.<contract>.<part>.engine`), else refused by name (`contract_unbound`).
fn contract_part(step: &mut Step, pp: &str, pn: &str, p: &Value, binding: Option<&Value>) {
    let contract = block_of(p).unwrap_or_default();
    let at = format!("needs.{contract}.{pn}.engine");
    match player(binding, contract, pn) {
        Some(e) => step.mapped_by_binding(
            pp,
            &format!("{pp}.engine"),
            &format!("contract part {pn} on {contract}: played by {e}, which the binding names ({at}), a built-in service of the runtime or an engine; the submission writes it on the part as engine"),
        ),
        None => step.refuse(
            pp,
            CONTRACT_UNBOUND,
            &format!("contract part {pn} on {contract}: no binding names its player ({at}), a built-in service of the runtime or an engine"),
        ),
    }
}

/// The architecture with each player the binding names written where weft reads it, on the
/// parts: `engine: <player>` on each contract need [`contract_needs`] maps and on each contract
/// part [`contract_part`] maps, unless it names an `engine` already.
fn with_players(arch: &Value, binding: Option<&Value>) -> Value {
    let mut out = arch.clone();
    let parts = entries(arch.get("parts"));
    let links = seq(arch.get("links"));
    let key = || Value::String("engine".into());
    for (pn, p) in &parts {
        if p.get("external").and_then(Value::as_bool) == Some(true) {
            continue;
        }
        let Some(Value::Mapping(part)) = out.get_mut("parts").and_then(|ps| ps.get_mut(*pn)) else {
            continue;
        };
        if crate::runtime::managed_part(p) {
            let contract = block_of(p).unwrap_or_default();
            if let Some(e) = player(binding, contract, pn) {
                if !part.contains_key(key()) {
                    part.insert(key(), Value::String(e.into()));
                }
            }
            continue;
        }
        let Some(Value::Sequence(needs)) = part.get_mut(Value::String("needs".into())) else {
            continue;
        };
        for x in needs.iter_mut() {
            if !crate::runtime::managed_need(&parts, links, pn, p, x) {
                continue;
            }
            let contract = crate::contracts::reference(str_at(x, &["contract"]).unwrap_or("")).0;
            let Some(e) = player(binding, contract, need_name(x).1) else {
                continue;
            };
            if let Value::Mapping(m) = x {
                if !m.contains_key(key()) {
                    m.insert(key(), Value::String(e.into()));
                }
            }
        }
    }
    out
}

/// The architecture with each variable of a host process from a secret written as a grant
/// (`story:weft-secret-store`): the part's `grants`, `[{secret, key, mode: EnvVar, target, pin:
/// Latest}]` in the order of [`grants`] (the secret by its name, the key of it the variable
/// names, else the variable's name as the format reads it, `cloud.secrets.SecretGrant.key`,
/// the variable as the target, following the latest version), and the variable taken out of
/// its `environment`, which is dropped when nothing is left in it; weft passes each value of
/// `environment` on as its text.
fn with_grants(arch: &Value) -> Value {
    let mut out = arch.clone();
    let word = |s: &str| Value::String(s.into());
    for (pn, p) in entries(arch.get("parts")) {
        let gs = grants(p);
        if !host_process(p) || gs.is_empty() {
            continue;
        }
        let Some(Value::Mapping(part)) = out.get_mut("parts").and_then(|ps| ps.get_mut(pn)) else {
            continue;
        };
        if let Some(Value::Mapping(env)) = part.get_mut(word("environment")) {
            for g in &gs {
                env.remove(word(g.variable));
            }
            if env.is_empty() {
                part.remove(word("environment"));
            }
        }
        let list = gs
            .iter()
            .map(|g| {
                let mut m = serde_norway::Mapping::new();
                m.insert(word("secret"), word(g.secret));
                m.insert(word("key"), word(g.key.unwrap_or(g.variable)));
                m.insert(word("mode"), word("EnvVar"));
                m.insert(word("target"), word(g.variable));
                m.insert(word("pin"), word("Latest"));
                Value::Mapping(m)
            })
            .collect();
        part.insert(word("grants"), Value::Sequence(list));
    }
    out
}

/// The coverage of the weft step over an architecture whose digest is `digest`, with the
/// binding the contract needs and contract parts read their players from. A block or a kind the
/// architecture check admits and the table has no row for is an error, never a silent mapping.
pub fn coverage(arch: &Value, binding: Option<&Value>, digest: &str) -> Result<Step, String> {
    let mut step = Step::new("generate weft", crate::generate::FORMAT, digest);
    let parts = entries(arch.get("parts"));
    let all_links = seq(arch.get("links"));
    let external = |p: &Value| p.get("external").and_then(Value::as_bool) == Some(true);
    let links: Vec<String> = all_links.iter().map(link_name).collect();
    for (pn, p) in &parts {
        let pp = format!("parts.{pn}");
        if external(p) {
            cover(&mut step, runs::EXTERNAL, &pp, pn);
            continue;
        }
        let kind = str_at(p, &["kind"]);
        match (block_of(p), kind) {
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
                let net = Formation {
                    pn,
                    parts: &parts,
                    links: all_links,
                    binding,
                };
                host_and_network(&mut step, &pp, p, false, &links, &net);
                contract_needs(&mut step, &pp, pn, p, &parts, all_links, binding);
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
                let at = step.entries.len();
                cover(
                    &mut step,
                    row,
                    &pp,
                    &format!("{pn}, workload kind {k}{shape}{more}"),
                );
                let net = Formation {
                    pn,
                    parts: &parts,
                    links: all_links,
                    binding,
                };
                host_and_network(&mut step, &pp, p, k == "process", &links, &net);
                deployer_words(&mut step, &pp, p, k == "process");
                let env = if k == "process" {
                    process_fields(&mut step, &pp, pn, p);
                    host_settings(&mut step, &pp, pn, p, &parts);
                    runs::PROCESS_ENVIRONMENT
                } else {
                    runs::CONTAINER_ENVIRONMENT
                };
                environment(&mut step, env, &pp, p);
                config(&mut step, &pp, p, k == "process");
                apart(&mut step, &pp, pn, p, &parts);
                if k == "process" {
                    without_refused_members(&mut step, at, &pp);
                }
                contract_needs(&mut step, &pp, pn, p, &parts, all_links, binding);
            }
            _ if crate::runtime::managed_part(p) => contract_part(&mut step, &pp, pn, p, binding),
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
        let data = str_at(l, &["data"])
            .map(|d| format!(", data {d}"))
            .unwrap_or_default();
        let (row, by) = match (carrier(&parts, l), data.is_empty()) {
            (Some(x), true) => (
                runs::LINK_CARRIED,
                format!(", carried by {}", carrier_name(x)),
            ),
            (Some(x), false) => (runs::DATA_LINK, format!(", carried by {}", carrier_name(x))),
            (None, true) => (runs::LINK, format!("; {}", uncarried(&parts, l))),
            (None, false) => (runs::DATA_LINK_PORT, format!("; {}", uncarried(&parts, l))),
        };
        cover(
            &mut step,
            row,
            &format!("links[{i}]"),
            &format!("{name}{data}{by}"),
        );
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
/// weft step; the steps gain the weft step. `given`: the fields of the architecture the binding's
/// programs gave (`arch::apply_programs`), each named in the coverage with source `binding`. The
/// architecture goes in with the players of the binding written on its contract needs and parts
/// ([`with_players`]) and each variable of a host process from a secret as a grant on its part
/// ([`with_grants`]); the coverage reads it as it was.
pub fn submission(
    arch: &Value,
    binding: Option<&Value>,
    given: &[String],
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
    let a = json(&with_grants(&with_players(arch, binding)))?;
    let b = binding
        .map(json)
        .transpose()?
        .unwrap_or(serde_json::Value::Null);
    let da = yaml::sha256(canonical(&a).as_bytes());
    let db = yaml::sha256(canonical(&b).as_bytes());
    let mut step = coverage(arch, binding, &da)?;
    step.given_by_binding(given);
    crate::runtime::refuse_unserved(&mut step, "weft", arch, binding);
    steps.push(step);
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
    let file = crate::binding_file(args)?;
    let mut steps = Vec::new();
    let (arch, _, _) = crate::architecture(&from, &mut steps)?;
    let bound = file.as_ref().map(|(f, b)| (f.as_str(), b));
    let valid = crate::checked_bound(&from, &arch, bound, steps.last_mut())?;
    if cover::report_refused(&steps) || !valid {
        return Ok(ExitCode::from(1));
    }
    // Groups have no runtime meaning: weft receives the architecture without them.
    let arch = crate::arch::groups::ungrouped(&crate::marked::unmark(&arch));
    let source = yaml::load(Path::new(&from))?.0;
    let binding = crate::binding(&source, file.map(|(_, b)| b), &arch)?;
    // weft reads the parts alone: each program of the binding goes in on its part.
    let (arch, given) = crate::arch::apply_programs(&arch, binding.as_ref());
    let doc = submission(&arch, binding.as_ref(), &given, &mut steps)?;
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
