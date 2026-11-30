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
//! - the rules on its `configuration` (`[{name, type, required, value?}]`):
//!   `ess_configuration_form` (not a list, an entry that is no map, a field outside these four,
//!   `name` or `type` missing or no text, `required` missing or not true or false),
//!   `ess_configuration_name_twice` (a name of an earlier entry), `ess_configuration_type` (a
//!   type outside [`CONFIGURATION_TYPES`]), `ess_configuration_value` (a value not of its type)
//!   and `ess_configuration_secret` (type `secret`, or a value `{secret: <name>}`: a secret
//!   reaches the system by name through `secrets`, never as a configuration value).
//!
//! - `beside_target`: a part placed `beside` anything but a deployed `ess_system` part of its own
//!   scope, or an external part placed beside one ([`beside`]).
//!
//! An external part is never deployed and is not checked here, but for `beside_target`.

use serde_norway::Value;

use super::Checker;
use crate::arch::format::block_of;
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
    block_of(p) == Some("workloads")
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
pub(crate) fn on_runtime(v: &Value) -> bool {
    str_at(v, &["contract"]).is_some_and(|c| c.split('/').next() == Some(RUNTIME))
}

pub(super) fn part(c: &mut Checker, pn: &str, p: &Value) {
    if !is(p) {
        return;
    }
    let pp = format!("parts.{pn}");
    package(c, pn, &format!("{pp}.package"), p.get("package"));
    if let Some(v) = p.get("configuration") {
        configuration(c, pn, &format!("{pp}.configuration"), v);
    }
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

/// The part a part names in `beside`, when it names one by a text.
pub fn beside_of(p: &Value) -> Option<&str> {
    str_at(p, &["beside"])
}

/// The parts placed beside the part `host`, in document order.
pub fn beside_parts<'a>(parts: &[(&'a str, &'a Value)], host: &str) -> Vec<(&'a str, &'a Value)> {
    parts
        .iter()
        .filter(|(_, p)| beside_of(p) == Some(host))
        .copied()
        .collect()
}

/// `beside_target`: a part placed `beside` anything but a deployed `ess_system` part of its own
/// scope (a name of no part, a part of another kind, an external part, a part itself beside
/// another), or an external part placed beside one: a part beside another runs as a further
/// container of that part's runtime pod.
pub(super) fn beside(c: &mut Checker, pn: &str, p: &Value, parts: &[(&str, &Value)]) {
    let Some(v) = p.get("beside") else { return };
    let at = format!("parts.{pn}.beside");
    let target = v.as_str().unwrap_or_default();
    let found = parts.iter().find(|(n, _)| *n == target).map(|(_, t)| *t);
    let why = match found {
        _ if p.get("external").and_then(Value::as_bool) == Some(true) => Some(format!(
            "{pn} is external, never deployed, so it runs beside no part"
        )),
        None => Some(format!("{target:?} is no part")),
        Some(t) if t.get("external").and_then(Value::as_bool) == Some(true) => Some(format!(
            "{target} is external, never deployed, so nothing runs beside it"
        )),
        Some(t) if !is(t) => Some(format!(
            "{target} is a {}, and a part runs beside a workload of kind {KIND} alone",
            str_at(t, &["kind"]).unwrap_or("part of no kind")
        )),
        Some(t) if t.get("beside").is_some() => Some(format!(
            "{target} is itself beside {}; a part runs beside the runtime's part, never beside a part beside it",
            beside_of(t).unwrap_or("another part")
        )),
        Some(_) if super::scope_of(parts, pn) != super::scope_of(parts, target) => {
            Some(format!(
                "{pn} sits in scope {} and {target} in scope {}; a part beside another runs in its pod, in its scope",
                super::scope_of(parts, pn).unwrap_or("(none)"),
                super::scope_of(parts, target).unwrap_or("(none)")
            ))
        }
        Some(_) => None,
    };
    if let Some(why) = why {
        c.add(
            "beside_target",
            pn,
            &at,
            format!("{at}: {why}; a part placed beside another runs as a further container of the pod of a deployed {KIND} part in its scope"),
        );
    }
}

/// The types of a configuration entry (`cloud.workloads.EssConfigurationType`, as wire values).
pub const CONFIGURATION_TYPES: [&str; 5] = ["string", "integer", "number", "boolean", "duration"];

const CONFIGURATION_FIELDS: [&str; 4] = ["name", "type", "required", "value"];

/// A duration: a whole number and `ms`, `s`, `m` or `h`.
fn duration(s: &str) -> bool {
    let digits = s.trim_end_matches(|c: char| c.is_ascii_alphabetic());
    let unit = &s[digits.len()..];
    !digits.is_empty()
        && digits.bytes().all(|b| b.is_ascii_digit())
        && matches!(unit, "ms" | "s" | "m" | "h")
}

/// Whether `v` is a value of the configuration type `t`.
pub(crate) fn of_type(t: &str, v: &Value) -> bool {
    match t {
        "string" => v.is_string(),
        "integer" => v.is_i64() || v.is_u64(),
        "number" => v.is_number(),
        "boolean" => v.is_bool(),
        "duration" => v.as_str().is_some_and(duration),
        _ => true,
    }
}

/// The rules on a configuration `v` at `at`.
fn configuration(c: &mut Checker, pn: &str, at: &str, v: &Value) {
    let form = "[{name, type, required, value?}]";
    let Some(list) = v.as_sequence() else {
        c.add(
            "ess_configuration_form",
            pn,
            at,
            format!("{at}: a configuration is a list {form}"),
        );
        return;
    };
    let mut names: Vec<(String, usize)> = Vec::new();
    for (i, x) in list.iter().enumerate() {
        let xp = format!("{at}[{i}]");
        if x.as_mapping().is_none() {
            c.add(
                "ess_configuration_form",
                pn,
                &xp,
                format!("{xp}: an entry of the configuration {form}"),
            );
            continue;
        }
        for (k, _) in entries(Some(x)) {
            if !CONFIGURATION_FIELDS.contains(&k) {
                let fp = format!("{xp}.{k}");
                c.add(
                    "ess_configuration_form",
                    pn,
                    &fp,
                    format!("{fp}: a field a configuration entry {form} does not take"),
                );
            }
        }
        match str_at(x, &["name"]).filter(|n| !n.trim().is_empty()) {
            None => {
                let fp = format!("{xp}.name");
                c.add(
                    "ess_configuration_form",
                    pn,
                    &fp,
                    format!("{fp}: required, the name of the setting"),
                );
            }
            Some(n) => match names.iter().find(|(m, _)| m == n) {
                Some((_, j)) => {
                    let fp = format!("{xp}.name");
                    c.add(
                        "ess_configuration_name_twice",
                        pn,
                        &fp,
                        format!("{fp}: {n} is the name of {at}[{j}]; a name is unique within the configuration"),
                    );
                }
                None => names.push((n.to_owned(), i)),
            },
        }
        if x.get("required").and_then(Value::as_bool).is_none() {
            let fp = format!("{xp}.required");
            c.add(
                "ess_configuration_form",
                pn,
                &fp,
                format!(
                    "{fp}: required, true or false: whether a deployment must give the setting"
                ),
            );
        }
        let t = str_at(x, &["type"]);
        let tp = format!("{xp}.type");
        match t {
            None => c.add(
                "ess_configuration_form",
                pn,
                &tp,
                format!("{tp}: required, one of {}", CONFIGURATION_TYPES.join(", ")),
            ),
            Some("secret") => c.add(
                "ess_configuration_secret",
                pn,
                &tp,
                format!("{tp}: a secret is no configuration setting; it reaches the system by name through the part's secrets"),
            ),
            Some(t) if !CONFIGURATION_TYPES.contains(&t) => c.add(
                "ess_configuration_type",
                pn,
                &tp,
                format!("{tp}: {t} is not one of {}", CONFIGURATION_TYPES.join(", ")),
            ),
            Some(_) => {}
        }
        let Some(value) = x.get("value") else {
            continue;
        };
        let vp = format!("{xp}.value");
        if value.get("secret").is_some() {
            c.add(
                "ess_configuration_secret",
                pn,
                &vp,
                format!("{vp}: a secret as a value; a secret reaches the system by name through the part's secrets, never as a configuration value"),
            );
            continue;
        }
        if let Some(t) = t.filter(|t| CONFIGURATION_TYPES.contains(t)) {
            if !of_type(t, value) {
                c.add(
                    "ess_configuration_value",
                    pn,
                    &vp,
                    format!("{vp}: not a value of type {t}"),
                );
            }
        }
    }
}
