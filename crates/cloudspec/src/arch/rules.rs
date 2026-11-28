//! The rules of the architecture check on the constructs of a host and its scopes, beside the
//! field rules of `mod.rs`:
//!
//! - `run_as_missing`: a workload of kind `process` under isolation `none` with no
//!   `run_as: {user}` (`story:workload-process-daemon`);
//! - `placement_form`: a scope `placement` that is not `{host: <name>}` or `{pool: <name>,
//!   lease: {max_hours: <n >= 1>}}` (lease optional) (`story:scope-placement`);
//! - `host_path_relative`: a workload `volumes` entry whose `host_path` is not absolute, or whose
//!   `mount` is neither `same` nor absolute (`story:host-path-volume`);
//! - `unknown_value` also for an `upgrade` that is neither `restart` nor `{reload: {signal}}`,
//!   and for a `volumes` entry that is no `{host_path, mount, mode: ro | rw}`.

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
        && s.chars().all(|ch| ch.is_ascii_uppercase() || ch.is_ascii_digit())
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
    if let Some(u) = p.get("upgrade") {
        let ok = match u {
            Value::String(x) => x == "restart",
            Value::Mapping(_) => match entries(Some(u)).as_slice() {
                [("reload", r)] => {
                    let keys: Vec<&str> = entries(Some(r)).iter().map(|(k, _)| *k).collect();
                    keys == ["signal"]
                        && str_at(r, &["signal"]).is_some_and(signal)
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

/// An absolute path.
pub fn absolute(v: Option<&Value>) -> bool {
    v.and_then(Value::as_str).is_some_and(|x| x.starts_with('/'))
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
            && keys.iter().all(|k| matches!(*k, "host_path" | "mount" | "mode"))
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
                format!("{vp}: host_path is an absolute path, and mount is same or an absolute path"),
            );
        }
    }
}

/// A non-empty string.
fn name(v: Option<&Value>) -> bool {
    v.and_then(Value::as_str).is_some_and(|x| !x.trim().is_empty())
}

/// What is wrong with a scope's placement, if anything.
pub fn placement_fault(v: &Value) -> Option<&'static str> {
    if v.as_mapping().is_none() {
        return Some("a placement is a mapping");
    }
    let keys: Vec<&str> = entries(Some(v)).iter().map(|(k, _)| *k).collect();
    if keys.iter().any(|k| !matches!(*k, "host" | "pool" | "lease")) {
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
