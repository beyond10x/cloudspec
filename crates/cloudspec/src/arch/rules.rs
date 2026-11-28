//! The rules of the architecture check on the constructs of a host and its scopes, beside the
//! field rules of `mod.rs`:
//!
//! - `run_as_missing`: a workload of kind `process` under isolation `none` with no
//!   `run_as: {user}` (`story:workload-process-daemon`);
//! - `placement_form`: a scope `placement` that is not `{host: <name>}` or `{pool: <name>,
//!   lease: {max_hours: <n >= 1>}}` (lease optional) (`story:scope-placement`);
//! - `host_path_relative`: a workload `volumes` entry whose `host_path` is not absolute, or whose
//!   `mount` is neither `same` nor absolute (`story:host-path-volume`);
//! - `socket_cross_scope`: a link whose `to_port` names a `unix` or `fifo` port of its target,
//!   from a part outside the target's scope (`story:socket-ports`); such a link needs no
//!   `protocol`;
//! - `data_protocol`: a link with `data` (push, pull or both) on a protocol that moves no data
//!   set, or on none (`story:data-links`);
//! - `unknown_parity_scope`: a `parity` naming a scope no scope part declares, and `parity_form`:
//!   a parity with fewer than two scopes, no fact, or another form (`story:scope-parity`);
//! - `deployer_path_without_deployer`: a path relative to the deploying user (`${runtime_dir}/…`,
//!   `${home}/…`; a socket path, a `host_path` or a `mount`), or a word of `command` or an
//!   `environment` value naming `${runtime_dir}` or `${home}` anywhere, on a workload whose
//!   `run_as.user` is not `deployer` (`story:generate-out-systemd`,
//!   `story:systemd-unit-fidelity`); such a path counts as absolute otherwise;
//! - `activation_form`: `activation` on a port that is no unix or fifo port;
//! - `unknown_value` also for an `upgrade` that is neither `restart` nor `{reload: {signal}}`,
//!   and for a `volumes` entry that is no `{host_path, mount, mode: ro | rw}`, and
//!   for a served port with no single address (`tcp`, `port`, `unix`, `fifo`), a relative
//!   socket path, a `bind` on a socket or an `activation` other than `none` or `socket`, and
//!   for an `environment` that is no map from a variable name to a scalar.

use serde_norway::Value;

use super::Checker;
use crate::yaml::{entries, str_at, text};

/// A value as written, or the `value` of a `{value, vary}`.
fn given(v: &Value) -> &Value {
    v.get("value").unwrap_or(v)
}

/// A signal's name without the SIG prefix: upper-case letters and digits (`HUP`, `USR2`).
fn signal(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with("SIG")
        && s.chars()
            .all(|ch| ch.is_ascii_uppercase() || ch.is_ascii_digit())
}

/// The rules on one part whose block and kind the format knows.
pub(super) fn part(c: &mut Checker, pn: &str, p: &Value) {
    let pp = format!("parts.{pn}");
    if str_at(p, &["block"]) == Some("workloads") && str_at(p, &["kind"]) == Some("process") {
        process(c, pn, &pp, p);
    }
    if str_at(p, &["block"]) == Some("workloads") {
        if let Some(v) = p.get("volumes") {
            volumes(c, pn, &pp, v);
        }
        ports(c, pn, &pp, p);
        deployer_paths(c, pn, &pp, p);
    }
    if str_at(p, &["block"]) == Some("scope") {
        if let Some(v) = p.get("placement") {
            placement(c, pn, &pp, v);
        }
    }
}

/// A process workload: isolation `none` names the host user it runs as; `upgrade` is `restart`
/// or `{reload: {signal}}`.
fn process(c: &mut Checker, pn: &str, pp: &str, p: &Value) {
    let none = p.get("isolation").map(given).and_then(text).as_deref() == Some("none");
    let user = str_at(p, &["run_as", "user"]).filter(|u| !u.trim().is_empty());
    if none && user.is_none() {
        c.add(
            "run_as_missing",
            pn,
            &format!("{pp}.run_as"),
            format!("{pp}.run_as: isolation none runs as a named host user; run_as: {{user: <name> | deployer}} is missing"),
        );
    }
    if let Some(env) = p.get("environment") {
        let ok = env.as_mapping().is_some_and(|m| {
            m.iter().all(|(k, v)| {
                k.as_str().is_some_and(variable)
                    && matches!(v, Value::String(_) | Value::Number(_) | Value::Bool(_))
            })
        });
        if !ok {
            c.add(
                "unknown_value",
                pn,
                &format!("{pp}.environment"),
                format!("{pp}.environment: a map from a variable name (a letter or _, then letters, digits and _) to a string, a number or a bool"),
            );
        }
    }
    if let Some(u) = p.get("upgrade") {
        let ok = match u {
            Value::String(x) => x == "restart",
            Value::Mapping(_) => match entries(Some(u)).as_slice() {
                [("reload", r)] => {
                    let keys: Vec<&str> = entries(Some(r)).iter().map(|(k, _)| *k).collect();
                    keys == ["signal"] && str_at(r, &["signal"]).is_some_and(signal)
                }
                _ => false,
            },
            _ => false,
        };
        if !ok {
            c.add(
                "unknown_value",
                pn,
                &format!("{pp}.upgrade"),
                format!("{pp}.upgrade: restart, or {{reload: {{signal: <NAME>}}}} with the signal's name without SIG (HUP, USR2)"),
            );
        }
    }
}

/// The starts of a path relative to the deploying user: its runtime directory and its home.
pub const DEPLOYER_PREFIXES: [&str; 2] = ["${runtime_dir}/", "${home}/"];

/// The deploying user's directory a path starts with (`runtime_dir` or `home`) and the rest of
/// the path from its slash on; `None` for any other path.
pub fn deployer_prefix(x: &str) -> Option<(&'static str, &str)> {
    DEPLOYER_PREFIXES.into_iter().find_map(|p| {
        x.strip_prefix(p)
            .map(|_| (&p[2..p.len() - 2], &x[p.len() - 1..]))
    })
}

/// An absolute path, or one relative to the deploying user.
pub fn absolute(v: Option<&Value>) -> bool {
    v.and_then(Value::as_str)
        .is_some_and(|x| x.starts_with('/') || deployer_prefix(x).is_some())
}

/// The paths of a workload relative to the deploying user (socket paths, `host_path`, a `mount`
/// other than `same`) are allowed only when it runs as the deploying user.
fn deployer_paths(c: &mut Checker, pn: &str, pp: &str, p: &Value) {
    if str_at(p, &["run_as", "user"]) == Some("deployer") {
        return;
    }
    let mut found = Vec::new();
    for (i, x) in crate::yaml::seq(p.get("volumes")).iter().enumerate() {
        for k in ["host_path", "mount"] {
            if let Some(v) = str_at(x, &[k]) {
                found.push((format!("{pp}.volumes[{i}].{k}"), v));
            }
        }
    }
    for (i, x) in crate::yaml::seq(p.get("ports")).iter().enumerate() {
        if let Some(k) = socket(x) {
            if let Some(v) = str_at(x, &[k]) {
                found.push((format!("{pp}.ports[{i}].{k}"), v));
            }
        }
    }
    for (path, v) in found {
        if deployer_prefix(v).is_some() {
            c.add(
                "deployer_path_without_deployer",
                pn,
                &path,
                format!("{path}: {v} is relative to the deploying user; it needs run_as: {{user: deployer}}"),
            );
        }
    }
    for (path, v) in deployer_words(pp, p) {
        c.add(
            "deployer_path_without_deployer",
            pn,
            &path,
            format!("{path}: {v} names ${{home}} or ${{runtime_dir}} of the deploying user; it needs run_as: {{user: deployer}}"),
        );
    }
}

/// Whether a word names a placeholder of the deploying user (`${runtime_dir}`, `${home}`)
/// anywhere in it.
pub fn deployer_word(x: &str) -> bool {
    DEPLOYER_PREFIXES
        .iter()
        .any(|p| x.contains(&p[..p.len() - 1]))
}

/// The words of a workload's `command` and the values of its `environment` that name a
/// placeholder of the deploying user, each with its path (`<pp>.command[<i>]`,
/// `<pp>.environment.<name>`).
pub fn deployer_words<'a>(pp: &str, p: &'a Value) -> Vec<(String, &'a str)> {
    let mut found = Vec::new();
    for (i, w) in crate::yaml::seq(p.get("command")).iter().enumerate() {
        if let Some(w) = w.as_str().filter(|w| deployer_word(w)) {
            found.push((format!("{pp}.command[{i}]"), w));
        }
    }
    for (k, v) in entries(p.get("environment")) {
        if let Some(v) = v.as_str().filter(|v| deployer_word(v)) {
            found.push((format!("{pp}.environment.{k}"), v));
        }
    }
    found
}

/// A variable name of an environment: a letter or `_`, then letters, digits and `_`.
fn variable(x: &str) -> bool {
    x.chars()
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && x.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Host directories: each `{host_path: <abs>, mount: same | <abs>, mode: ro | rw}`.
fn volumes(c: &mut Checker, pn: &str, pp: &str, v: &Value) {
    let Some(list) = v.as_sequence() else {
        c.add(
            "unknown_value",
            pn,
            &format!("{pp}.volumes"),
            format!("{pp}.volumes: a list of {{host_path, mount, mode}}"),
        );
        return;
    };
    for (i, x) in list.iter().enumerate() {
        let vp = format!("{pp}.volumes[{i}]");
        let keys: Vec<&str> = entries(Some(x)).iter().map(|(k, _)| *k).collect();
        let form = x.as_mapping().is_some()
            && keys
                .iter()
                .all(|k| matches!(*k, "host_path" | "mount" | "mode"))
            && matches!(str_at(x, &["mode"]), Some("ro" | "rw"));
        if !form {
            c.add(
                "unknown_value",
                pn,
                &vp,
                format!("{vp}: a host directory is {{host_path, mount, mode: ro | rw}}"),
            );
            continue;
        }
        let mount = x.get("mount");
        let mount_ok = mount.and_then(Value::as_str) == Some("same") || absolute(mount);
        if !absolute(x.get("host_path")) || !mount_ok {
            c.add(
                "host_path_relative",
                pn,
                &vp,
                format!(
                    "{vp}: host_path is an absolute path (or starts with ${{runtime_dir}}/ or ${{home}}/), and mount is same or such a path"
                ),
            );
        }
    }
}

/// The address keys of a served port; exactly one per port.
const ADDRESS: [&str; 4] = ["tcp", "port", "unix", "fifo"];

/// The socket kind of a served port: `unix` or `fifo`, else `None` (a TCP port or a contract
/// port).
pub fn socket(x: &Value) -> Option<&'static str> {
    ["unix", "fifo"].into_iter().find(|k| x.get(k).is_some())
}

/// Served ports: a number, or a mapping with exactly one address; a unix or fifo path is
/// absolute. A contract port (with `direction`) is not a served port and is left alone.
fn ports(c: &mut Checker, pn: &str, pp: &str, p: &Value) {
    for (i, x) in crate::yaml::seq(p.get("ports")).iter().enumerate() {
        if x.as_mapping().is_none() || x.get("direction").is_some() {
            continue;
        }
        let xp = format!("{pp}.ports[{i}]");
        let given: Vec<&str> = ADDRESS.into_iter().filter(|k| x.get(k).is_some()).collect();
        let fault = match (given.as_slice(), socket(x)) {
            ([_], Some(k)) if !absolute(x.get(k)) => Some(format!(
                "a {k} port is an absolute path, or starts with ${{runtime_dir}}/ or ${{home}}/"
            )),
            ([_], Some(k)) if x.get("bind").is_some() => Some(format!(
                "a {k} port has no bind: it is reached on its host's file system"
            )),
            ([_], _) => None,
            _ => Some("a port names one of tcp, unix and fifo (or port, the TCP form)".into()),
        };
        if let Some(why) = fault {
            c.add("unknown_value", pn, &xp, format!("{xp}: {why}"));
        }
        if let Some(a) = x.get("activation") {
            if socket(x).is_none() {
                c.add(
                    "activation_form",
                    pn,
                    &format!("{xp}.activation"),
                    format!("{xp}.activation: activation applies to a unix or fifo port; a TCP port is bound by the process"),
                );
            } else if !matches!(a.as_str(), Some("none" | "socket")) {
                c.add(
                    "unknown_value",
                    pn,
                    &format!("{xp}.activation"),
                    format!("{xp}.activation: none (the process creates the path) or socket (the service manager creates it and hands it over)"),
                );
            }
        }
    }
}

/// The scope part a part is in, following `in`; `None` outside every scope.
pub fn scope_of<'a>(parts: &[(&'a str, &'a Value)], name: &'a str) -> Option<&'a str> {
    let mut at = name;
    for _ in 0..=parts.len() {
        let (_, p) = parts.iter().find(|(n, _)| *n == at)?;
        if str_at(p, &["block"]) == Some("scope") {
            return Some(at);
        }
        at = str_at(p, &["in"])?;
    }
    None
}

/// The protocols that move a data set: a stream of bytes both ways. udp, a2a and schedule do not.
const DATA_PROTOCOLS: [&str; 4] = ["ssh", "tcp", "http", "grpc"];

/// The rules on one link: `data` only on a protocol that moves data; a link to a unix or fifo port
/// comes from a part in the target's scope.
pub(super) fn link(c: &mut Checker, lp: &str, subject: &str, l: &Value, parts: &[(&str, &Value)]) {
    if l.get("data").is_some() {
        let protocol = str_at(l, &["protocol"]);
        if !protocol.is_some_and(|x| DATA_PROTOCOLS.contains(&x)) {
            c.add(
                "data_protocol",
                subject,
                &format!("{lp}.data"),
                format!(
                    "{lp}.data: {} moves no data set; data needs one of {}",
                    protocol.map_or("a link with no protocol".to_owned(), |x| format!(
                        "protocol {x}"
                    )),
                    DATA_PROTOCOLS.join(", ")
                ),
            );
        }
    }
    let (Some(from), Some(to)) = (str_at(l, &["from"]), str_at(l, &["to"])) else {
        return;
    };
    let target = parts.iter().find(|(n, _)| *n == to).map(|(_, p)| *p);
    if let (Some(t), Some(port)) = (target, str_at(l, &["to_port"])) {
        let served = crate::yaml::seq(t.get("ports"))
            .iter()
            .find(|x| str_at(x, &["name"]) == Some(port));
        if let Some(kind) = served.and_then(socket) {
            let (a, b) = (scope_of(parts, from), scope_of(parts, to));
            if a.is_none() || a != b {
                c.add(
                    "socket_cross_scope",
                    subject,
                    &format!("{lp}.to_port"),
                    format!(
                        "{lp}.to_port: {port} is a {kind} port of {to} in scope {}; {from} is in {}: a {kind} port is reached only from its own scope",
                        b.unwrap_or("(none)"),
                        a.map_or("no scope".to_owned(), |s| format!("scope {s}"))
                    ),
                );
            }
        }
    }
}

/// The parities of a document with the path of each: one mapping (`parity`) or a list of them
/// (`parity[<i>]`).
pub fn parities(doc: &Value) -> Vec<(String, &Value)> {
    match doc.get("parity") {
        Some(Value::Sequence(xs)) => xs
            .iter()
            .enumerate()
            .map(|(i, x)| (format!("parity[{i}]"), x))
            .collect(),
        Some(x) => vec![("parity".into(), x)],
        None => Vec::new(),
    }
}

/// Each parity: `{scopes: [<scope part>, ...] (at least two, distinct), facts: [<name>, ...]
/// (at least one)}`. A scope that is no scope part is `unknown_parity_scope`; any other fault
/// is `parity_form`.
pub(super) fn parity(c: &mut Checker, arch: &str, doc: &Value, parts: &[(&str, &Value)]) {
    let subject = if arch.is_empty() { "parity" } else { arch };
    for (pp, x) in parities(doc) {
        let keys: Vec<&str> = entries(Some(x)).iter().map(|(k, _)| *k).collect();
        let scopes = x.get("scopes").and_then(Value::as_sequence);
        let facts = x.get("facts").and_then(Value::as_sequence);
        let mut faults = Vec::new();
        if x.as_mapping().is_none() || keys.iter().any(|k| !matches!(*k, "scopes" | "facts")) {
            faults.push("a parity is {scopes, facts} and nothing else".to_owned());
        }
        let names: Vec<Option<&str>> = scopes
            .into_iter()
            .flatten()
            .map(|s| s.as_str().filter(|n| !n.is_empty()))
            .collect();
        let distinct: std::collections::BTreeSet<&str> = names.iter().flatten().copied().collect();
        if names.len() < 2 || distinct.len() != names.len() {
            faults.push("a parity names at least two distinct scopes".to_owned());
        }
        if facts.is_none_or(|f| f.is_empty() || !f.iter().all(|v| name(Some(v)))) {
            faults.push("a parity names at least one fact, each a name".to_owned());
        }
        for why in faults {
            c.add("parity_form", subject, &pp, format!("{pp}: {why}"));
        }
        for (j, n) in names.iter().enumerate() {
            let Some(n) = n else { continue };
            let scope = parts
                .iter()
                .any(|(pn, p)| pn == n && str_at(p, &["block"]) == Some("scope"));
            if !scope {
                let sp = format!("{pp}.scopes[{j}]");
                c.add(
                    "unknown_parity_scope",
                    n,
                    &sp,
                    format!("{sp}: {n} is no scope part of the architecture"),
                );
            }
        }
    }
}

/// A non-empty string.
fn name(v: Option<&Value>) -> bool {
    v.and_then(Value::as_str)
        .is_some_and(|x| !x.trim().is_empty())
}

/// What is wrong with a scope's placement, if anything.
pub fn placement_fault(v: &Value) -> Option<&'static str> {
    if v.as_mapping().is_none() {
        return Some("a placement is a mapping");
    }
    let keys: Vec<&str> = entries(Some(v)).iter().map(|(k, _)| *k).collect();
    if keys
        .iter()
        .any(|k| !matches!(*k, "host" | "pool" | "lease"))
    {
        return Some("a placement holds host, or pool with an optional lease, and nothing else");
    }
    match (v.get("host"), v.get("pool")) {
        (Some(_), Some(_)) => return Some("a placement names a host or a pool, not both"),
        (None, None) => return Some("a placement names a host or a pool"),
        (Some(h), None) if !name(Some(h)) => return Some("host is a name"),
        (None, Some(p)) if !name(Some(p)) => return Some("pool is a name"),
        _ => {}
    }
    if let Some(l) = v.get("lease") {
        if v.get("pool").is_none() {
            return Some("a lease is of a pool's machine; a host placement has none");
        }
        let keys: Vec<&str> = entries(Some(l)).iter().map(|(k, _)| *k).collect();
        let hours = l.get("max_hours").and_then(Value::as_u64);
        if keys != ["max_hours"] || hours.is_none_or(|h| h < 1) {
            return Some("a lease is {max_hours: <whole hours, at least 1>}");
        }
    }
    None
}

/// `placement_form` for a placement that is neither `{host}` nor `{pool, lease?}`.
fn placement(c: &mut Checker, pn: &str, pp: &str, v: &Value) {
    if let Some(why) = placement_fault(v) {
        c.add(
            "placement_form",
            pn,
            &format!("{pp}.placement"),
            format!("{pp}.placement: {why}"),
        );
    }
}
