//! The rules of the architecture check on the constructs of a host and its scopes, beside the
//! field rules of `mod.rs`:
//!
//! - `run_as_missing`: a workload of kind `process` under isolation `none` with no
//!   `run_as: {user}` (`story:workload-process-daemon`);
//! - `unknown_value` also for an `upgrade` that is neither `restart` nor `{reload: {signal}}`.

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
