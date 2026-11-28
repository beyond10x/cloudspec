//! The rules of the architecture check on a workload of kind `ess_system` (`docs/layers.md`
//! § ESS systems), an ESS system or one domain of it run by a runtime:
//!
//! - `ess_package_form`: no `package`, a package that is no map, a field of `repository`, `ref`
//!   and `path` missing, a field outside these and `domain` and `system`, both or neither of
//!   `domain` and `system`, or a field (but `ref`) that is no text without white space; each
//!   named with its path;
//! - `ess_package_ref_form`: a `ref` that is not a full revision, 40 lower-case hexadecimal
//!   digits;
//! - `ess_package_path_form`: a `path` that is absolute or holds a `..` segment, so it is no path
//!   inside the repository;
//! - `ess_runtime_need_missing`: no contract need on `ess_runtime` (a `needs` entry, or a port of
//!   kind `need`): the runtime that runs the system is a need the binding maps, never a
//!   transport.
//!
//! An external part is never deployed and is not checked here.

use serde_norway::Value;

use super::Checker;
use crate::yaml::{entries, seq, str_at};

/// The kind these rules are for.
pub const KIND: &str = "ess_system";

/// The contract of the runtime that runs an ESS system.
pub const RUNTIME: &str = "ess_runtime";

const REQUIRED: [&str; 3] = ["repository", "ref", "path"];
const ONE_OF: [&str; 2] = ["domain", "system"];
const FORM: &str = "{repository, ref, path, domain | system}";

/// Whether a part is a deployed workload of kind `ess_system`.
pub fn is(p: &Value) -> bool {
    str_at(p, &["block"]) == Some("workloads")
        && str_at(p, &["kind"]) == Some(KIND)
        && p.get("external").and_then(Value::as_bool) != Some(true)
}

/// A non-empty text without white space.
fn word(v: &Value) -> bool {
    v.as_str()
        .is_some_and(|s| !s.is_empty() && !s.chars().any(char::is_whitespace))
}

/// A full revision: 40 lower-case hexadecimal digits.
pub fn revision(s: &str) -> bool {
    s.len() == 40 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// A contract named `ess_runtime` or `ess_runtime/<major>`.
fn on_runtime(v: &Value) -> bool {
    str_at(v, &["contract"]).is_some_and(|c| c.split('/').next() == Some(RUNTIME))
}

pub(super) fn part(c: &mut Checker, pn: &str, p: &Value) {
    if !is(p) {
        return;
    }
    let pp = format!("parts.{pn}");
    package(c, pn, &format!("{pp}.package"), p.get("package"));
    let need = seq(p.get("needs")).iter().any(on_runtime)
        || seq(p.get("ports"))
            .iter()
            .any(|x| str_at(x, &["kind"]) == Some("need") && on_runtime(x));
    if !need {
        let at = format!("{pp}.needs");
        c.add(
            "ess_runtime_need_missing",
            pn,
            &at,
            format!("{at}: a workload of kind {KIND} needs the runtime that runs it, a contract need on {RUNTIME} (a needs entry {{contract: {RUNTIME}}} or a port of kind need)"),
        );
    }
}

fn package(c: &mut Checker, pn: &str, at: &str, v: Option<&Value>) {
    let Some(m) = v.filter(|v| v.as_mapping().is_some()) else {
        c.add(
            "ess_package_form",
            pn,
            at,
            format!("{at}: a workload of kind {KIND} takes package {FORM}"),
        );
        return;
    };
    for (k, x) in entries(Some(m)) {
        let fp = format!("{at}.{k}");
        if !REQUIRED.contains(&k) && !ONE_OF.contains(&k) {
            c.add(
                "ess_package_form",
                pn,
                &fp,
                format!("{fp}: a field the package {FORM} does not take"),
            );
        } else if k == "ref" {
            if !x.as_str().is_some_and(revision) {
                c.add(
                    "ess_package_ref_form",
                    pn,
                    &fp,
                    format!("{fp}: a full revision, 40 lower-case hexadecimal digits"),
                );
            }
        } else if !word(x) {
            c.add(
                "ess_package_form",
                pn,
                &fp,
                format!("{fp}: a text without white space"),
            );
        } else if k == "path" {
            let path = x.as_str().unwrap_or_default();
            if path.starts_with('/') || path.split('/').any(|s| s == "..") {
                c.add(
                    "ess_package_path_form",
                    pn,
                    &fp,
                    format!("{fp}: {path} is no path inside the repository; a path relative to it, with no .. segment"),
                );
            }
        }
    }
    for k in REQUIRED {
        if m.get(k).is_none() {
            let fp = format!("{at}.{k}");
            c.add(
                "ess_package_form",
                pn,
                &fp,
                format!("{fp}: missing; the package is {FORM}"),
            );
        }
    }
    let given: Vec<&str> = ONE_OF.into_iter().filter(|k| m.get(k).is_some()).collect();
    if given.len() != 1 {
        let what = if given.is_empty() {
            "neither domain nor system"
        } else {
            "both domain and system"
        };
        c.add(
            "ess_package_form",
            pn,
            at,
            format!("{at}: {what}; the package names exactly one of them, the domain or the whole system it runs"),
        );
    }
}
