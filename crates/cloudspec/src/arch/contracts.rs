//! The rules of the architecture check on contracts (`docs/layers.md` § Contract documents):
//!
//! - `contract_form`: a `contracts` entry that is not `{name, version?, from}`, names a contract
//!   twice or one of a pack, or whose document cannot be read or fails the form of
//!   `cloudspec-contract/1` (the field named), or is another contract than its name;
//! - `contract_remote_unsupported`: a `from` of the form `<repository>@<revision>:<path>` without
//!   `--repositories`; with it the document is read from the clone, and its operations are held
//!   to the ESS domain of its repository (`remote.rs`, which names the rules it adds);
//! - `unknown_contract`: a need (a `needs` entry or a port of kind `need`) or a `provides` on a
//!   contract that is neither built in (a pack) nor named by the architecture;
//! - `contract_version`: a major (`<contract>/<major>` in a need or a `provides`, or a
//!   `contracts` entry's `version`) other than the contract document's, so a need and a provider
//!   of one contract never differ in major;
//! - `guarantee_unknown`: a setting of a `provides` entry's `guarantees` or of a need's `floor`
//!   that the contract does not declare; `guarantee_value`: a value outside its list;
//! - `need_format`: a need (a `needs` entry or a port of kind `need`) whose `format` is no value
//!   of its contract's guarantee `format`, that names none on a contract declaring that guarantee
//!   (`package_registry`: one registry serves one package format), or that names one on a
//!   contract declaring none;
//! - `need_engine_conflict`: a need (a part whose block is a built-in contract, a `needs` entry
//!   or a port of kind `need`) that names one engine both in `engines.required` and in
//!   `engines.refused`, once per such engine, at its place in `refused`;
//! - `unknown_value` for a `provides` that is no list of `{contract, port?, guarantees?}`, or whose
//!   `port` names no port of the part.

use std::collections::BTreeMap;
use std::path::Path;

use serde_norway::Value;

use super::{remote, Checker};
use crate::arch::format::block_of;
use crate::contracts::{self, Contract};
use crate::yaml::{entries, seq, str_at, text};

/// The contracts an architecture names, by name; `None` when the document did not load (the
/// fault is reported once, at the `contracts` entry).
pub(super) type Named = BTreeMap<String, Option<Contract>>;

enum Lookup<'a> {
    Unknown,
    Unloaded,
    Found(&'a Contract),
}

fn lookup<'a>(named: &'a Named, name: &str) -> Lookup<'a> {
    if let Some((_, k)) = contracts::packs().get(name) {
        return Lookup::Found(k);
    }
    match named.get(name) {
        Some(Some(k)) => Lookup::Found(k),
        Some(None) => Lookup::Unloaded,
        None => Lookup::Unknown,
    }
}

/// The top-level `contracts`: each document loaded relative to `base`, the architecture file's
/// directory.
pub(super) fn named(
    c: &mut Checker,
    arch: &str,
    doc: &Value,
    base: &Path,
    repositories: Option<&Path>,
) -> Named {
    let mut out = Named::new();
    let Some(v) = doc.get("contracts") else {
        return out;
    };
    let subject = if arch.is_empty() { "contracts" } else { arch };
    let Some(list) = v.as_sequence() else {
        c.add(
            "contract_form",
            subject,
            "contracts",
            "contracts: a list of {name, version?, from}".into(),
        );
        return out;
    };
    for (i, x) in list.iter().enumerate() {
        let xp = format!("contracts[{i}]");
        if x.as_mapping().is_none() {
            c.add(
                "contract_form",
                subject,
                &xp,
                format!("{xp}: a contracts entry is {{name, version?, from}}"),
            );
            continue;
        }
        for (k, _) in entries(Some(x)) {
            if !matches!(k, "name" | "version" | "from") {
                c.add(
                    "contract_form",
                    subject,
                    &format!("{xp}.{k}"),
                    format!("{xp}.{k}: a contracts entry is {{name, version?, from}}"),
                );
            }
        }
        let Some(name) = str_at(x, &["name"]).filter(|n| contracts::snake(n)) else {
            c.add(
                "contract_form",
                subject,
                &format!("{xp}.name"),
                format!("{xp}.name: required, the contract's snake-case name"),
            );
            continue;
        };
        if let Some((pack, _)) = contracts::packs().get(name) {
            c.add(
                "contract_form",
                name,
                &format!("{xp}.name"),
                format!("{xp}.name: {name} is a built-in contract (contracts/{pack}/); an architecture names only contracts outside the packs"),
            );
            continue;
        }
        if out.contains_key(name) {
            c.add(
                "contract_form",
                name,
                &format!("{xp}.name"),
                format!("{xp}.name: {name} is named before"),
            );
            continue;
        }
        out.insert(name.to_owned(), None);
        let fp = format!("{xp}.from");
        let Some(from) = str_at(x, &["from"]).filter(|f| !f.is_empty()) else {
            c.add(
                "contract_form",
                name,
                &fp,
                format!("{fp}: required, a path relative to the architecture file"),
            );
            continue;
        };
        let (text, clone) = if contracts::remote(from) {
            let Some(dir) = repositories else {
                c.add(
                    "contract_remote_unsupported",
                    name,
                    &fp,
                    format!("{fp}: {from} is the form <repository>@<revision>:<path>, resolved only against local clones (--repositories <dir>); without them only a path relative to the architecture file is resolved"),
                );
                continue;
            };
            match remote::resolve(dir, from) {
                Ok((t, tree)) => (Ok(t), Some(tree)),
                Err((rule, why)) => {
                    c.add(rule, name, &fp, format!("{fp}: {why}"));
                    continue;
                }
            }
        } else {
            if from.starts_with('/') {
                c.add(
                    "contract_form",
                    name,
                    &fp,
                    format!("{fp}: {from} is absolute; a path relative to the architecture file"),
                );
                continue;
            }
            let read = std::fs::read_to_string(base.join(from))
                .map_err(|e| format!("{from} cannot be read ({})", e.kind()));
            (read, None)
        };
        let read = text.and_then(|t| {
            serde_norway::from_str::<Value>(&t).map_err(|e| format!("{from} is not YAML: {e}"))
        });
        let document = match read {
            Ok(d) => d,
            Err(why) => {
                c.add("contract_form", name, &fp, format!("{fp}: {why}"));
                continue;
            }
        };
        let k = match contracts::form(&document) {
            Err(faults) => {
                for f in faults {
                    c.add(
                        "contract_form",
                        name,
                        &fp,
                        format!("{fp}: {from}: {}: {}", f.field, f.why),
                    );
                }
                continue;
            }
            Ok(k) => k,
        };
        if k.name != name {
            c.add(
                "contract_form",
                name,
                &format!("{xp}.name"),
                format!(
                    "{xp}.name: {name}, but the document at {from} is contract {}",
                    k.name
                ),
            );
            continue;
        }
        if let Some(v) = x.get("version") {
            match contracts::major(v) {
                None => c.add(
                    "contract_form",
                    name,
                    &format!("{xp}.version"),
                    format!("{xp}.version: <major>[.<minor>[.<patch>]] (1, 1.2)"),
                ),
                Some(m) if m != k.major => c.add(
                    "contract_version",
                    name,
                    &format!("{xp}.version"),
                    format!(
                        "{xp}.version: major {m}; the document at {from} is version {}",
                        k.version
                    ),
                ),
                Some(_) => {}
            }
        }
        // The operations by reference against the domain of the contract's repository: the clone
        // at its revision, or the working tree of the repository holding a local document.
        if document.get("operations").is_some_and(Value::is_mapping) {
            let tree = clone.or_else(|| remote::work_tree(&base.join(from)));
            if let Some(tree) = tree {
                for (rule, why) in remote::verify(&document, &tree) {
                    c.add(rule, name, &fp, format!("{fp}: {from}: {why}"));
                }
            }
        }
        out.insert(name.to_owned(), Some(k));
    }
    out
}

/// A contract named at `at` (`<name>` or `<name>/<major>`): `unknown_contract` or
/// `contract_version`; the contract when it is known and loaded.
pub(super) fn known<'a>(
    c: &mut Checker,
    named: &'a Named,
    pn: &str,
    at: &str,
    given: Option<&str>,
) -> Option<&'a Contract> {
    let Some(given) = given else {
        c.add(
            "unknown_contract",
            pn,
            at,
            format!("{at}: required, the contract by name"),
        );
        return None;
    };
    let (name, m) = contracts::reference(given);
    match lookup(named, name) {
        Lookup::Unknown => {
            c.add(
                "unknown_contract",
                pn,
                at,
                format!("{at}: {name} is neither a built-in contract (contracts/<pack>/) nor one the architecture names (contracts)"),
            );
            None
        }
        Lookup::Unloaded => None,
        Lookup::Found(k) => {
            if let Some(m) = m.filter(|m| *m != k.major) {
                c.add(
                    "contract_version",
                    pn,
                    at,
                    format!(
                        "{at}: {given} is major {m}; contract {name} is version {}, the major every need and provides of it is held to",
                        k.version
                    ),
                );
            }
            Some(k)
        }
    }
}

/// The settings of a `provides` entry's `guarantees` or a need's `floor`, against the contract.
fn guarantees(c: &mut Checker, k: &Contract, pn: &str, at: &str, v: &Value) {
    if v.as_mapping().is_none() {
        c.add(
            "guarantee_value",
            pn,
            at,
            format!(
                "{at}: a map from a setting of contract {} to a value",
                k.name
            ),
        );
        return;
    }
    for (s, x) in entries(Some(v)) {
        let sp = format!("{at}.{s}");
        let Some(values) = k.guarantees.get(s) else {
            let declared: Vec<&str> = k.guarantees.keys().map(String::as_str).collect();
            c.add(
                "guarantee_unknown",
                pn,
                &sp,
                format!(
                    "{sp}: contract {} declares no guarantee {s} (it declares: {})",
                    k.name,
                    if declared.is_empty() {
                        "none".to_owned()
                    } else {
                        declared.join(", ")
                    }
                ),
            );
            continue;
        };
        let t = text(x).unwrap_or_default();
        if !values.contains(&t) {
            c.add(
                "guarantee_value",
                pn,
                &sp,
                format!("{sp}: {t} is not one of {}", values.join(", ")),
            );
        }
    }
}

/// The guarantee a need names one value of, apart from its floor: the format a player serves.
const FORMAT: &str = "format";

/// The `format` of the need `x` at `np` against the contract's guarantee `format`.
fn need_format(c: &mut Checker, k: &Contract, pn: &str, np: &str, x: &Value) {
    let declared = k.guarantees.get(FORMAT);
    match (declared, x.get(FORMAT)) {
        (None, None) => {}
        (Some(values), None) => c.add(
            "need_format",
            pn,
            np,
            format!(
                "{np}: a need on contract {} names no format; one player serves one format, so the need names one of {}",
                k.name,
                values.join(", ")
            ),
        ),
        (Some(values), Some(v)) => {
            let t = text(v).unwrap_or_default();
            if !values.contains(&t) {
                c.add(
                    "need_format",
                    pn,
                    &format!("{np}.format"),
                    format!(
                        "{np}.format: {t} is no format of contract {} (its formats: {})",
                        k.name,
                        values.join(", ")
                    ),
                );
            }
        }
        (None, Some(v)) => c.add(
            "need_format",
            pn,
            &format!("{np}.format"),
            format!(
                "{np}.format: contract {} declares no format, so a need on it names none (given: {})",
                k.name,
                text(v).unwrap_or_default()
            ),
        ),
    }
}

/// The `engines` of the need `x` at `np`: an engine named both required and refused.
fn need_engines(c: &mut Checker, pn: &str, np: &str, x: &Value) {
    let Some(e) = x.get("engines") else { return };
    let required: Vec<&str> = seq(e.get("required"))
        .iter()
        .filter_map(Value::as_str)
        .collect();
    for (i, r) in seq(e.get("refused")).iter().enumerate() {
        let Some(name) = r.as_str().filter(|n| required.contains(n)) else {
            continue;
        };
        let at = format!("{np}.engines.refused[{i}]");
        c.add(
            "need_engine_conflict",
            pn,
            &at,
            format!("{at}: {name} is also required (engines.required); a need names an engine required or refused, never both"),
        );
    }
}

/// The contract rules on one part: its needs, its need ports, its `provides`, and the floor and
/// engines of a part whose block is a built-in contract.
pub(super) fn part(c: &mut Checker, named: &Named, pn: &str, p: &Value) {
    let pp = format!("parts.{pn}");
    let need = |c: &mut Checker, np: &str, x: &Value| {
        need_engines(c, pn, np, x);
        let k = known(
            c,
            named,
            pn,
            &format!("{np}.contract"),
            str_at(x, &["contract"]),
        );
        if let Some(k) = k {
            need_format(c, k, pn, np, x);
        }
        if let (Some(k), Some(f)) = (k, x.get("floor")) {
            guarantees(c, k, pn, &format!("{np}.floor"), f);
        }
    };
    for (i, x) in seq(p.get("needs")).iter().enumerate() {
        need(c, &format!("{pp}.needs[{i}]"), x);
    }
    let ports = seq(p.get("ports"));
    for (i, x) in ports.iter().enumerate() {
        if str_at(x, &["kind"]) == Some("need") {
            need(c, &format!("{pp}.ports[{i}]"), x);
        }
    }
    if let Some((_, k)) = block_of(p).and_then(|b| contracts::packs().get(b)) {
        need_engines(c, pn, &pp, p);
        if let Some(f) = p.get("floor") {
            guarantees(c, k, pn, &format!("{pp}.floor"), f);
        }
    }
    // A group's provides has a form of its own, `{contract, via}` (`groups.rs`).
    if super::groups::is_group(p) {
        return;
    }
    let Some(v) = p.get("provides") else { return };
    let Some(list) = v.as_sequence() else {
        c.add(
            "unknown_value",
            pn,
            &format!("{pp}.provides"),
            format!("{pp}.provides: a list of {{contract, port?, guarantees?}}"),
        );
        return;
    };
    for (i, x) in list.iter().enumerate() {
        let xp = format!("{pp}.provides[{i}]");
        let form = x.as_mapping().is_some()
            && entries(Some(x))
                .iter()
                .all(|(k, _)| matches!(*k, "contract" | "port" | "guarantees"));
        if !form {
            c.add(
                "unknown_value",
                pn,
                &xp,
                format!("{xp}: a provides entry is {{contract, port?, guarantees?}}"),
            );
            continue;
        }
        let k = known(
            c,
            named,
            pn,
            &format!("{xp}.contract"),
            str_at(x, &["contract"]),
        );
        if let Some(port) = x.get("port") {
            let name = port.as_str().unwrap_or_default();
            let served = ports.iter().any(|q| str_at(q, &["name"]) == Some(name));
            if !served {
                c.add(
                    "unknown_value",
                    pn,
                    &format!("{xp}.port"),
                    format!("{xp}.port: {name} is no named port of {pn}"),
                );
            }
        }
        if let (Some(k), Some(g)) = (k, x.get("guarantees")) {
            guarantees(c, k, pn, &format!("{xp}.guarantees"), g);
        }
    }
}
