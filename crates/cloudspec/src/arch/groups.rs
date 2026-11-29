//! Groups (`kind: group`, layer 9, `cloud.architecture.Group`): a grouping of parts with a
//! `summary` and no runtime meaning (`docs/layers.md` § Groups). Parts and groups name a group with
//! `in`; a group sits in a scope, in another group, or at the top.
//!
//! - `container_cycle`: a part whose `in` chain comes back to it, one violation per part on the
//!   cycle, in `mod.rs`; `unknown_value` for a group whose `in` names a part that is neither a
//!   scope nor a group, in `rules.rs`.
//! - [`ungrouped`]: the architecture every generator reads, the groups removed and each part that
//!   sat in one moved to the first container above it that is no group. So `generate kubernetes`,
//!   `systemd` and `weft` write the same output with and without groups, and a part's scope is
//!   still its innermost scope.
//! - A group may provide a contract on behalf of its parts (`docs/layers.md` § Groups that provide
//!   a contract): `provides: [{contract, via: <part>.<port>}]`. A link to the group reaches that
//!   port ([`reached`], which [`ungrouped`] and the page of `render html` apply first), and a
//!   caller sees the group's contract and nothing of its inside. [`provides`] runs the rules:
//!   `unknown_value` for an entry of another form, `group_via_unknown` for a `via` that names no
//!   in port of a part inside the group, `group_via_contract` for one whose contract differs (the
//!   contract of the port, or for a served port the contract its part provides on it).

use serde_norway::{Mapping, Value};

use super::Checker;
use crate::arch::format::block_of;
use crate::yaml::{entries, seq, str_at, text};

pub const GROUP: &str = "group";

pub fn is_group(p: &Value) -> bool {
    block_of(p) == Some(GROUP)
}

fn find<'a>(parts: &[(&'a str, &'a Value)], name: &str) -> Option<(&'a str, &'a Value)> {
    parts.iter().find(|(n, _)| *n == name).copied()
}

/// The parts the `in` chain of `name` passes through, `name` first, up to the first part with no
/// `in` or naming no part; `Err` with the chain up to its return when it comes back to `name`. A
/// chain that runs into a cycle `name` is not on ends where it would repeat.
pub fn chain<'a>(
    parts: &[(&'a str, &'a Value)],
    name: &'a str,
) -> Result<Vec<&'a str>, Vec<&'a str>> {
    let mut out = vec![name];
    let mut at = name;
    while let Some(next) = find(parts, at).and_then(|(_, p)| str_at(p, &["in"])) {
        let Some((next, _)) = find(parts, next) else {
            break;
        };
        if next == name {
            out.push(next);
            return Err(out);
        }
        if out.contains(&next) {
            break;
        }
        out.push(next);
        at = next;
    }
    Ok(out)
}

/// The groups `name` sits in, innermost first (not `name` itself).
pub fn groups_of<'a>(parts: &[(&'a str, &'a Value)], name: &'a str) -> Vec<&'a str> {
    let c = chain(parts, name).unwrap_or_default();
    c.into_iter()
        .skip(1)
        .filter(|n| find(parts, n).is_some_and(|(_, p)| is_group(p)))
        .collect()
}

/// The first container above `name` that is no group: the part its `in` names, past every group.
fn outer<'a>(parts: &[(&'a str, &'a Value)], name: &'a str) -> Option<&'a str> {
    chain(parts, name)
        .unwrap_or_default()
        .into_iter()
        .skip(1)
        .find(|n| find(parts, n).is_some_and(|(_, p)| !is_group(p)))
}

/// The architecture with its groups and tiers stripped: each link to a group that provides a
/// contract, and each such group on the border, first moved to the port it reaches ([`reached`]),
/// and the tiers removed (`tiers::untiered`); then each
/// group part removed, and a part whose `in` names a group moved to the first container above it
/// that is no group (no `in` when there is none). An architecture with no group and no tier is
/// returned as it is.
pub fn ungrouped(doc: &Value) -> Value {
    let doc = &super::tiers::untiered(&reached(doc));
    let parts = entries(doc.get("parts"));
    if !parts.iter().any(|(_, p)| is_group(p)) {
        return doc.clone();
    }
    let mut out = Mapping::new();
    for (n, p) in &parts {
        if is_group(p) {
            continue;
        }
        let mut p = (*p).clone();
        let inside = str_at(&p, &["in"]).and_then(|i| find(&parts, i));
        if let (Some((_, c)), Some(m)) = (inside, p.as_mapping_mut()) {
            if is_group(c) {
                match outer(&parts, n) {
                    Some(o) => {
                        m.insert("in".into(), o.into());
                    }
                    None => {
                        m.remove("in");
                    }
                }
            }
        }
        out.insert((*n).into(), p);
    }
    let mut doc = doc.clone();
    if let Some(m) = doc.as_mapping_mut() {
        m.insert("parts".into(), Value::Mapping(out));
    }
    doc
}

/// One entry of a group's `provides` in its form `{contract, via: <part>.<port>}`: the contract
/// as written and the `via` as written.
fn entry(x: &Value) -> Option<(&str, &str)> {
    let form = x.as_mapping().is_some()
        && entries(Some(x))
            .iter()
            .all(|(k, _)| matches!(*k, "contract" | "via"));
    if !form {
        return None;
    }
    Some((str_at(x, &["contract"])?, str_at(x, &["via"])?))
}

/// The contract a port of a part serves: a contract port's `contract`, or, for a served port or
/// a contract port without one, the contract a `provides` entry of the part names on it.
fn served<'a>(p: &'a Value, q: &'a Value, port: &str) -> Option<&'a str> {
    str_at(q, &["contract"]).or_else(|| {
        seq(p.get("provides"))
            .iter()
            .find(|x| str_at(x, &["port"]) == Some(port))
            .and_then(|x| str_at(x, &["contract"]))
    })
}

/// The port `via` names for the group `group`, `Ok` with the contract it serves (`None` when it
/// serves none), or `Err` with why it names no in port of a part inside the group: no
/// `<part>.<port>` form, no such part, a part outside the group, no such port, an out port.
fn via_port<'a>(
    parts: &[(&'a str, &'a Value)],
    group: &str,
    via: &'a str,
) -> Result<Option<&'a str>, String> {
    let Some((part, port)) = via.split_once('.') else {
        return Err(format!("{via} is not of the form <part>.<port>"));
    };
    let Some((part, p)) = find(parts, part) else {
        return Err(format!("{part} is no part"));
    };
    if !groups_of(parts, part).contains(&group) {
        return Err(format!("{part} does not sit in {group}"));
    }
    let Some(q) = seq(p.get("ports"))
        .iter()
        .find(|q| str_at(q, &["name"]) == Some(port))
    else {
        return Err(format!("{part} has no port {port}"));
    };
    if super::ports::contract_port(q) && str_at(q, &["direction"]) != Some("in") {
        return Err(format!("{part}.{port} is no in port"));
    }
    Ok(served(p, q, port))
}

/// Two contracts written `<name>/<major>` that are the same contract on the same major.
fn same(a: &str, b: &str) -> bool {
    crate::contracts::reference(a) == crate::contracts::reference(b)
}

/// The port a link to the group `group` reaches for the contract `contract`, as `(part, port)`:
/// the `via` of the group's `provides` entry on the same contract and major, when it names an in
/// port of a part inside the group that serves that contract. `Err` with why it reaches none.
pub(super) fn reaches<'a>(
    parts: &[(&'a str, &'a Value)],
    group: &str,
    contract: &str,
) -> Result<(&'a str, &'a str), String> {
    let Some((_, g)) = find(parts, group) else {
        return Err(format!("{group} is no part"));
    };
    let list = seq(g.get("provides"));
    let Some(via) = list
        .iter()
        .filter_map(entry)
        .find(|(c, _)| same(c, contract))
        .map(|(_, via)| via)
    else {
        let given: Vec<&str> = list.iter().filter_map(entry).map(|(c, _)| c).collect();
        let given = if given.is_empty() {
            "nothing".to_owned()
        } else {
            given.join(", ")
        };
        return Err(format!(
            "{group} provides no {contract} (it provides {given}); a caller of a group sees only the contracts the group provides"
        ));
    };
    match via_port(parts, group, via) {
        Ok(Some(theirs)) if same(theirs, contract) => {
            let (part, port) = via.split_once('.').unwrap_or((via, ""));
            Ok((part, port))
        }
        Ok(_) => Err(format!(
            "{group} provides {contract} via {via}, which does not serve it"
        )),
        Err(why) => Err(format!("{group} provides {contract} via {via}: {why}")),
    }
}

/// The contract a link names: the contract of the caller's port `from_port`, else the contract
/// `carries` names (`<contract>/<major>` or `<contract>.<operation>`), else none.
fn link_contract<'a>(parts: &[(&'a str, &'a Value)], l: &'a Value) -> Option<String> {
    let from = str_at(l, &["from"]).and_then(|f| find(parts, f));
    let port = str_at(l, &["from_port"]);
    if let (Some((_, p)), Some(port)) = (from, port) {
        let q = seq(p.get("ports"))
            .iter()
            .find(|q| str_at(q, &["name"]) == Some(port));
        if let Some(c) = q.and_then(|q| str_at(q, &["contract"])) {
            return Some(c.to_owned());
        }
    }
    let carries = l.get("carries").and_then(text)?;
    Some(carries.split('.').next().unwrap_or_default().to_owned())
}

/// The `(part, port)` a link to the group `group` is moved to: the `via` of the entry on the
/// link's contract (by name, and by major when both name one), or of the group's one entry.
fn moved_to<'a>(
    parts: &[(&'a str, &'a Value)],
    group: &'a Value,
    contract: Option<&str>,
) -> Option<(&'a str, &'a str)> {
    let list: Vec<(&str, &str)> = seq(group.get("provides"))
        .iter()
        .filter_map(entry)
        .collect();
    let named = contract.and_then(|c| {
        let (name, major) = crate::contracts::reference(c);
        list.iter().find(|(x, _)| {
            let (n, m) = crate::contracts::reference(x);
            n == name && (m.is_none() || major.is_none() || m == major)
        })
    });
    let (_, via) = match named {
        Some(x) => *x,
        None if list.len() == 1 => list[0],
        None => return None,
    };
    let (part, port) = via.split_once('.')?;
    find(parts, part).map(|(part, _)| (part, port))
}

/// The architecture with each link to a group that provides a contract moved to the port it
/// reaches (`to` the part, `to_port` the port of the `via`), and each such group on the border
/// replaced by the parts its `via`s name. A link or a border entry that reaches no port is left
/// as written; the check names why.
pub fn reached(doc: &Value) -> Value {
    let parts = entries(doc.get("parts"));
    let providing =
        |n: &str| find(&parts, n).filter(|(_, p)| is_group(p) && p.get("provides").is_some());
    if !parts.iter().any(|(n, _)| providing(n).is_some()) {
        return doc.clone();
    }
    let mut out = doc.clone();
    let links: Vec<Value> = seq(doc.get("links"))
        .iter()
        .map(|l| {
            let Some((_, g)) = str_at(l, &["to"]).and_then(providing) else {
                return l.clone();
            };
            let contract = link_contract(&parts, l);
            let Some((part, port)) = moved_to(&parts, g, contract.as_deref()) else {
                return l.clone();
            };
            let mut l = l.clone();
            if let Some(m) = l.as_mapping_mut() {
                m.insert("to".into(), part.into());
                m.insert("to_port".into(), port.into());
            }
            l
        })
        .collect();
    let mut border: Vec<Value> = Vec::new();
    for b in seq(doc.get("border")) {
        let names: Vec<String> = match text(b).as_deref().and_then(providing) {
            Some((_, g)) => seq(g.get("provides"))
                .iter()
                .filter_map(entry)
                .filter_map(|(_, via)| via.split_once('.'))
                .filter(|(part, _)| find(&parts, part).is_some())
                .map(|(part, _)| part.to_owned())
                .collect(),
            None => vec![text(b).unwrap_or_default()],
        };
        for n in names {
            let v = Value::from(n);
            if !border.contains(&v) {
                border.push(v);
            }
        }
    }
    if let Some(m) = out.as_mapping_mut() {
        if doc.get("links").is_some() {
            m.insert("links".into(), Value::Sequence(links));
        }
        if doc.get("border").is_some() {
            m.insert("border".into(), Value::Sequence(border));
        }
    }
    out
}

/// The rules on a group's `provides` (`docs/layers.md` § Groups that provide a contract): each
/// entry `{contract, via: <part>.<port>}`, else `unknown_value`; its contract known
/// (`unknown_contract`, `contract_version`, `contracts.rs`); its `via` an in port of a part
/// inside the group (`group_via_unknown`) that serves the same contract and major
/// (`group_via_contract`).
pub(super) fn provides(
    c: &mut Checker,
    named: &super::contracts::Named,
    pn: &str,
    p: &Value,
    parts: &[(&str, &Value)],
) {
    if !is_group(p) {
        return;
    }
    let Some(v) = p.get("provides") else { return };
    let pp = format!("parts.{pn}");
    let Some(list) = v.as_sequence() else {
        c.add(
            "unknown_value",
            pn,
            &format!("{pp}.provides"),
            format!("{pp}.provides: a list of {{contract, via: <part>.<port>}}"),
        );
        return;
    };
    for (i, x) in list.iter().enumerate() {
        let xp = format!("{pp}.provides[{i}]");
        let Some((contract, via)) = entry(x) else {
            c.add(
                "unknown_value",
                pn,
                &xp,
                format!("{xp}: a group's provides entry is {{contract, via: <part>.<port>}}, a contract the group provides through the in port of a part inside it"),
            );
            continue;
        };
        let known =
            super::contracts::known(c, named, pn, &format!("{xp}.contract"), Some(contract));
        let at = format!("{xp}.via");
        match via_port(parts, pn, via) {
            Err(why) => c.add(
                "group_via_unknown",
                pn,
                &at,
                format!("{at}: {why}; a group provides a contract through an in port of a part inside it, <part>.<port>"),
            ),
            Ok(theirs) if known.is_some() && !theirs.is_some_and(|t| same(t, contract)) => {
                let serves = match theirs {
                    Some(t) => format!("serves {t}"),
                    None => "serves no contract (its port names none, and no provides of its part names the port)".to_owned(),
                };
                c.add(
                    "group_via_contract",
                    pn,
                    &at,
                    format!("{at}: {via} {serves}, and {pn} provides {contract}; a group provides a contract through a port on the same contract and major"),
                );
            }
            Ok(_) => {}
        }
    }
}
