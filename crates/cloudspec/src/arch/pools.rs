//! Node pools in an architecture (`story:node-pools-in-architecture`, `docs/layers.md` § Node
//! pools): a part of block `node_pool` (`cloud.infrastructure.NodePool`), named by a scope's
//! `placement.pool` or `placement.pools` (`story:scope-node-pools`, the first its default) and a
//! workload's `node.pool`.
//!
//! - `node_pool_form`: a pool with no `arch`, with `zones` that are no non-empty list of distinct
//!   names, an `autoscaled` that is no bool, an autoscaled pool without `instance_families` or
//!   with `machine_type` or `desired_size`, a fixed pool without `machine_type` or `desired_size`
//!   or with `instance_families` or `limits`, sizes that are no whole numbers or break
//!   `min_size <= desired_size <= max_size`, `limits` that is no `{cpu?, memory?}` of whole
//!   numbers of at least 1, a taint that is no `{key, value?, effect}`, or a `label_value`
//!   (`story:pool-label-value`) that is no non-empty name or that selects another pool too (its
//!   `label_value`, else its name);
//! - `unknown_node_pool`: in a document that declares a node pool, a `placement.pool`, an entry
//!   of `placement.pools` or a `node.pool` that names no `node_pool` part;
//! - `node_arch_unmet`: a workload whose `node.arch` is not the arch of its pool: the one it
//!   names, else no pool its scope allows is of that arch;
//! - `node_taint_unmet`: a taint of a workload's pool, of effect `no_schedule` or `no_execute`,
//!   that none of its `tolerations` meets; a toleration meets a taint of its key, of its value
//!   (any when it names none) and of its effect (any when it names none). The tolerations of the
//!   workload's scope (`story:scope-tolerations`) count as its own. Tolerations of another form,
//!   of a workload or of a scope, are `unknown_value`.
//!
//! A workload's pool is the one its `node.pool` names, else, with a `node.arch`, the first pool
//! its scope allows of that arch, else its scope's default ([`chosen`]); with
//! the pool's zones it is the failure domain of `single_point_of_failure` ([`zones_of`]). The
//! rules on the pool of a workload apply to a service, an agent and a frontend.

use serde_norway::Value;

use super::rules::{node, scope_of, scope_placement, ARCHES};
use super::Checker;
use crate::arch::format::block_of;
use crate::yaml::{entries, seq, str_at};

/// The effects of a taint (`cloud.shared.TaintEffect`).
pub const TAINT_EFFECTS: [&str; 3] = ["no_schedule", "prefer_no_schedule", "no_execute"];

/// Whether a part is a node pool.
pub fn is_pool(p: &Value) -> bool {
    block_of(p) == Some("node_pool")
}

/// Whether a document's parts declare a node pool.
pub fn declared(parts: &[(&str, &Value)]) -> bool {
    parts.iter().any(|(_, p)| is_pool(p))
}

/// The node pool part of a name.
fn pool<'a>(parts: &[(&'a str, &'a Value)], name: &str) -> Option<&'a Value> {
    parts
        .iter()
        .find(|(n, p)| *n == name && is_pool(p))
        .map(|(_, p)| *p)
}

/// The value of the node-group label that selects a pool part's nodes
/// (`story:pool-label-value`): its `label_value`, else its name.
pub fn label_of<'a>(name: &'a str, p: &'a Value) -> &'a str {
    str_at(p, &["label_value"])
        .filter(|x| !x.trim().is_empty())
        .unwrap_or(name)
}

/// The label value that selects the nodes of the pool of a name: that of its node pool part, else
/// the name itself (a document that declares no pool).
pub fn label_value<'a>(parts: &[(&'a str, &'a Value)], name: &'a str) -> &'a str {
    pool(parts, name).map_or(name, |p| label_of(name, p))
}

/// The pools a scope's placement allows, its default first: `[pool]`, the names of `pools`, or
/// none (a host placement).
pub fn allowed(pl: &Value) -> Vec<&str> {
    match str_at(pl, &["pool"]) {
        Some(x) => vec![x],
        None => seq(pl.get("pools"))
            .iter()
            .filter_map(Value::as_str)
            .collect(),
    }
}

/// How a workload's pool was chosen.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Chosen {
    /// Its own `node.pool`.
    Named,
    /// The first pool its scope allows whose `arch` is its `node.arch`.
    Arch,
    /// The default of its scope, the first pool it allows.
    Default,
}

/// A workload's pool and how it was chosen: its `node.pool`; else, with a `node.arch`, the first
/// pool its scope allows that is a node pool part of that arch; else its scope's default.
pub fn chosen<'a>(
    parts: &[(&'a str, &'a Value)],
    pn: &'a str,
    p: &'a Value,
) -> Option<(&'a str, Chosen)> {
    let n = node(p);
    if let Some(x) = n.and_then(|n| n.pool) {
        return Some((x, Chosen::Named));
    }
    let allowed = scope_placement(parts, pn).map(allowed).unwrap_or_default();
    n.and_then(|n| n.arch)
        .and_then(|a| {
            allowed
                .iter()
                .find(|x| pool(parts, x).and_then(|np| str_at(np, &["arch"])) == Some(a))
        })
        .map(|x| (*x, Chosen::Arch))
        .or_else(|| allowed.first().map(|x| (*x, Chosen::Default)))
}

/// The name of a workload's pool ([`chosen`]).
pub fn pool_of<'a>(parts: &[(&'a str, &'a Value)], pn: &'a str, p: &'a Value) -> Option<&'a str> {
    chosen(parts, pn, p).map(|(x, _)| x)
}

/// The zones of a pool: a non-empty list of distinct non-empty names, else `None`.
pub fn zones(p: &Value) -> Option<Vec<&str>> {
    let list = p.get("zones")?.as_sequence()?;
    let mut out: Vec<&str> = Vec::new();
    for z in list {
        let z = z.as_str().filter(|z| !z.trim().is_empty())?;
        if out.contains(&z) {
            return None;
        }
        out.push(z);
    }
    (!out.is_empty()).then_some(out)
}

/// A workload's pool by name and its zones, when the pool is a node pool part of the document
/// with zones of a valid form.
pub fn zones_of<'a>(
    parts: &[(&'a str, &'a Value)],
    pn: &'a str,
    p: &'a Value,
) -> Option<(&'a str, Vec<&'a str>)> {
    let name = pool_of(parts, pn, p)?;
    Some((name, zones(pool(parts, name)?)?))
}

/// A taint or a toleration: key, value and effect.
#[derive(Clone, Copy)]
pub struct Mark<'a> {
    pub key: &'a str,
    pub value: Option<&'a str>,
    pub effect: Option<&'a str>,
}

/// A taint `{key, value?, effect}` or a toleration `{key, value?, effect?}`; `None` for another
/// form.
fn mark(v: &Value, effect_required: bool) -> Option<Mark<'_>> {
    let ok = v.as_mapping().is_some()
        && entries(Some(v))
            .iter()
            .all(|(k, _)| matches!(*k, "key" | "value" | "effect"));
    if !ok {
        return None;
    }
    let key = str_at(v, &["key"]).filter(|k| !k.trim().is_empty())?;
    let value = match v.get("value") {
        None => None,
        Some(x) => Some(x.as_str()?),
    };
    let effect = match v.get("effect") {
        None if effect_required => return None,
        None => None,
        Some(x) => Some(x.as_str().filter(|e| TAINT_EFFECTS.contains(e))?),
    };
    Some(Mark { key, value, effect })
}

/// Whether a toleration meets a taint.
fn meets(t: &Mark, taint: &Mark) -> bool {
    t.key == taint.key
        && t.value.is_none_or(|v| Some(v) == taint.value)
        && t.effect.is_none_or(|e| Some(e) == taint.effect)
}

/// A taint written `key=value:effect` (`key:effect` without a value).
fn written(t: &Mark) -> String {
    let effect = t.effect.unwrap_or("");
    match t.value {
        Some(v) => format!("{}={v}:{effect}", t.key),
        None => format!("{}:{effect}", t.key),
    }
}

/// The tolerations of a workload, or of a scope, of a valid form.
pub fn tolerations(p: &Value) -> Vec<Mark<'_>> {
    seq(p.get("tolerations"))
        .iter()
        .filter_map(|v| mark(v, false))
        .collect()
}

/// The scope a part is in and the tolerations it gives every workload in it
/// (`story:scope-tolerations`); none when the part is in no scope or its scope gives none.
pub fn scope_tolerations<'a>(
    parts: &[(&'a str, &'a Value)],
    pn: &'a str,
) -> Option<(&'a str, Vec<Mark<'a>>)> {
    let scope = scope_of(parts, pn)?;
    let (_, sp) = parts.iter().find(|(n, _)| *n == scope)?;
    let held = tolerations(sp);
    (!held.is_empty()).then_some((scope, held))
}

/// `unknown_value` for `tolerations` of another form than a list of `{key, value?, effect?}`.
fn toleration_form(c: &mut Checker, pn: &str, pp: &str, p: &Value) {
    if let Some(v) = p.get("tolerations") {
        let ok = v
            .as_sequence()
            .is_some_and(|l| l.iter().all(|t| mark(t, false).is_some()));
        if !ok {
            c.add(
                "unknown_value",
                pn,
                &format!("{pp}.tolerations"),
                format!(
                    "{pp}.tolerations: a list of {{key, value?, effect?: {}}}",
                    TAINT_EFFECTS.join(" | ")
                ),
            );
        }
    }
}

/// A whole number, or `None` for another value.
fn whole(v: Option<&Value>) -> Option<Option<u64>> {
    match v {
        None => Some(None),
        Some(x) => x.as_u64().map(Some),
    }
}

/// The rules on node pools of one part.
pub(super) fn part(c: &mut Checker, pn: &str, p: &Value, parts: &[(&str, &Value)]) {
    let pp = format!("parts.{pn}");
    if is_pool(p) {
        form(c, pn, &pp, p, parts);
        return;
    }
    let block = block_of(p);
    if block == Some("scope") {
        toleration_form(c, pn, &pp, p);
    }
    let named: Vec<(&str, String)> = match block {
        Some("scope") => match scope_placement(parts, pn) {
            Some(pl) if pl.get("pools").is_some() => allowed(pl)
                .into_iter()
                .enumerate()
                .map(|(i, x)| (x, format!("{pp}.placement.pools[{i}]")))
                .collect(),
            Some(pl) => str_at(pl, &["pool"])
                .map(|x| (x, format!("{pp}.placement.pool")))
                .into_iter()
                .collect(),
            None => Vec::new(),
        },
        Some("workloads") => node(p)
            .and_then(|n| n.pool)
            .map(|x| (x, format!("{pp}.node.pool")))
            .into_iter()
            .collect(),
        _ => Vec::new(),
    };
    for (name, path) in named {
        if declared(parts) && pool(parts, name).is_none() {
            let known: Vec<&str> = parts
                .iter()
                .filter(|(_, x)| is_pool(x))
                .map(|(n, _)| *n)
                .collect();
            c.add(
                "unknown_node_pool",
                pn,
                &path,
                format!(
                    "{path}: {name} is no node_pool part of the document (node pools: {})",
                    known.join(", ")
                ),
            );
        }
    }
    let container = block == Some("workloads")
        && matches!(str_at(p, &["kind"]), Some("service" | "agent" | "frontend"))
        && p.get("external").and_then(Value::as_bool) != Some(true);
    if !container {
        return;
    }
    toleration_form(c, pn, &pp, p);
    let Some((name, how)) = chosen(parts, pn, p) else {
        return;
    };
    let Some(np) = pool(parts, name) else {
        return;
    };
    let has = str_at(np, &["arch"]).filter(|a| ARCHES.contains(a));
    if let (Some(want), Some(has)) = (node(p).and_then(|n| n.arch), has) {
        let several = scope_placement(parts, pn)
            .filter(|pl| pl.get("pools").is_some())
            .map(allowed)
            .filter(|_| how == Chosen::Default);
        if want != has {
            c.add(
                "node_arch_unmet",
                pn,
                &format!("{pp}.node.arch"),
                match several {
                    Some(list) => format!(
                        "{pp}.node.arch: {pn} requires {want} nodes; none of the pools its scope allows ({}) makes {want} nodes",
                        list.join(", ")
                    ),
                    None => format!(
                        "{pp}.node.arch: {pn} requires {want} nodes; its pool {name} makes {has} nodes"
                    ),
                },
            );
        }
    }
    // A scope's tolerations count as each of its workloads' own (`story:scope-tolerations`).
    let mut held = tolerations(p);
    let scope = scope_tolerations(parts, pn);
    if let Some((_, given)) = &scope {
        held.extend(given.iter().copied());
    }
    for t in seq(np.get("taints")).iter().filter_map(|v| mark(v, true)) {
        if t.effect == Some("prefer_no_schedule") || held.iter().any(|h| meets(h, &t)) {
            continue;
        }
        let whose = match &scope {
            Some((s, _)) => format!("{pn} or of its scope {s}"),
            None => pn.to_owned(),
        };
        c.add(
            "node_taint_unmet",
            pn,
            &format!("{pp}.tolerations"),
            format!(
                "{pp}.tolerations: pool {name} taints its nodes {}, and no toleration of {whose} meets it: {pn} cannot run on the pool",
                written(&t)
            ),
        );
    }
}

/// `node_pool_form` for each fault of a node pool's form.
fn form(c: &mut Checker, pn: &str, pp: &str, p: &Value, parts: &[(&str, &Value)]) {
    let mut faults: Vec<(String, String)> = Vec::new();
    let mut fault = |field: &str, why: &str| faults.push((field.to_owned(), why.to_owned()));
    match p.get("zones") {
        None => fault(
            "zones",
            "a node pool names the zones its nodes sit in, one or more",
        ),
        Some(_) if zones(p).is_none() => fault("zones", "a non-empty list of distinct zone names"),
        Some(_) => {}
    }
    if p.get("arch").is_none() {
        fault(
            "arch",
            "a node pool names the arch of its nodes, amd64 or arm64",
        );
    }
    let sizes: Vec<(&str, Option<Option<u64>>)> = ["min_size", "desired_size", "max_size"]
        .into_iter()
        .map(|k| (k, whole(p.get(k))))
        .collect();
    for (k, v) in &sizes {
        if v.is_none() {
            fault(k, "a whole number of nodes");
        }
    }
    let size = |k: &str| {
        sizes
            .iter()
            .find(|(n, _)| *n == k)
            .and_then(|(_, v)| v.flatten())
    };
    let (min, desired, max) = (size("min_size"), size("desired_size"), size("max_size"));
    match p.get("autoscaled").map(Value::as_bool) {
        Some(None) => fault("autoscaled", "true or false"),
        Some(Some(true)) => {
            let families = p
                .get("instance_families")
                .and_then(Value::as_sequence)
                .is_some_and(|l| {
                    !l.is_empty()
                        && l.iter()
                            .all(|f| f.as_str().is_some_and(|f| !f.trim().is_empty()))
                });
            if !families {
                fault("instance_families", "an autoscaled pool picks its machines from instance families, a non-empty list of names");
            }
            for k in ["machine_type", "desired_size"] {
                if p.get(k).is_some() {
                    fault(k, "an autoscaled pool takes none: the provider picks its machines and their count");
                }
            }
            if let Some(l) = p.get("limits") {
                let ok = l.as_mapping().is_some()
                    && !entries(Some(l)).is_empty()
                    && entries(Some(l)).iter().all(|(k, v)| {
                        matches!(*k, "cpu" | "memory") && v.as_u64().is_some_and(|n| n >= 1)
                    });
                if !ok {
                    fault("limits", "{cpu?: <cores>, memory?: <GiB>}, at least one, each a whole number of at least 1");
                }
            }
            if let (Some(a), Some(b)) = (min, max) {
                if a > b {
                    fault("min_size", "min_size is at most max_size");
                }
            }
        }
        None | Some(Some(false)) => {
            if !p
                .get("machine_type")
                .and_then(Value::as_str)
                .is_some_and(|m| !m.trim().is_empty())
            {
                fault(
                    "machine_type",
                    "a fixed pool names the machine type of its nodes",
                );
            }
            for k in ["instance_families", "limits"] {
                if p.get(k).is_some() {
                    fault(k, "a fixed pool takes none: it holds machines of one type, desired_size of them");
                }
            }
            match desired {
                None if p.get("desired_size").is_none() => {
                    fault(
                        "desired_size",
                        "a fixed pool names the number of nodes it holds",
                    );
                }
                Some(d) if min.is_some_and(|m| m > d) || max.is_some_and(|m| m < d) => {
                    fault("desired_size", "min_size <= desired_size <= max_size");
                }
                _ => {}
            }
        }
    }
    match p.get("taints") {
        None => {}
        Some(Value::Sequence(list)) => {
            for (i, t) in list.iter().enumerate() {
                if mark(t, true).is_none() {
                    fault(
                        &format!("taints[{i}]"),
                        &format!(
                            "a taint is {{key, value?, effect: {}}}",
                            TAINT_EFFECTS.join(" | ")
                        ),
                    );
                }
            }
        }
        Some(_) => fault("taints", "a list of {key, value?, effect}"),
    }
    if let Some(v) = p.get("label_value") {
        match v.as_str().filter(|x| !x.trim().is_empty()) {
            None => fault(
                "label_value",
                "the value of the node-group label that selects the pool's nodes, a non-empty name",
            ),
            Some(x) => {
                let other = parts
                    .iter()
                    .find(|(n, q)| *n != pn && is_pool(q) && label_of(n, q) == x);
                if let Some((n, _)) = other {
                    fault(
                        "label_value",
                        &format!("{x} selects the nodes of pool {n} too: one label value selects one pool"),
                    );
                }
            }
        }
    }
    for (field, why) in faults {
        c.add(
            "node_pool_form",
            pn,
            &format!("{pp}.{field}"),
            format!("{pp}.{field}: {why}"),
        );
    }
}
