//! Journeys, link criticality and single points of failure
//! (`story:journeys-single-point-of-failure`, `docs/layers.md` § Journeys and single points of
//! failure). No simulation: the check reads the document alone.
//!
//! - A link's `criticality` (`required`, the default, `degraded` or `optional`) and `on_failure`
//!   (`fail`, `retry`, `fallback`, `queue`) are enum fields of the format table; `fallback` names
//!   the part a link with `on_failure: fallback` falls back to. A fallback without that
//!   `on_failure`, or that `on_failure` without a fallback, is `unknown_value`; a fallback naming
//!   no part is `unknown_link_parts` ([`link`]). `retry: {attempts, backoff_ms?}` is the policy of
//!   a link that calls again (`on_failure: retry` or `queue`); another form, or a policy on
//!   another link, is `unknown_value`.
//! - `journeys: [{name, from, path: [<link>...]}]`: a path a user takes, from an actor (`from`)
//!   over links, each named `from->to` or `from->to:carries`, to the parts it reaches.
//!   `journey_broken`: a journey of another form, a name used twice, a `from` that is no actor,
//!   a link reference naming no link or more than one, a path that does not start at `from` or
//!   whose links do not chain (each link starts where the one before it ends), or whose first
//!   part is not on the border ([`check`]).
//! - Blast radius: the parts whose failure fails a journey. Walking the journey's path from the
//!   actor, each part a `required` link reaches is in it, until a link that is `degraded` or
//!   `optional` or falls back (`on_failure: fallback`): the caller of such a link survives its
//!   failure, and every part past it.
//! - `single_point_of_failure`: a workload in the blast radius of a journey that has one instance
//!   (`one_instance`), or several in one failure domain because no spread is required
//!   (`one_failure_domain`), or because its node pool (`pools.rs`) has one zone, or several and
//!   only a spread over nodes is required, or that holds an exclusive volume
//!   (`exclusive_volume`): a volume `per` it or `in` it (`story:exclusive-volume-in`) of access
//!   `read_write_once` (the default) or of sharing `exclusive`, or a host directory. One finding
//!   per journey, part and reason; a warning (`gate: false`), a refusal with `cloudspec check
//!   --strict`. A part of another block, and an external part, is not judged. A workload on the
//!   host network (`network: host`) that serves a port counts as spread over nodes, required
//!   (`story:l4-media-endpoints`): two of its instances would bind one port of one node. A
//!   journey enters over any link, an L4 endpoint over UDP or a port range as much as an HTTP
//!   one, and a `node_address` endpoint (`story:node-address-endpoint`): the workload
//!   behind it is judged on its nodes, and a finding of one instance says that the failure of its
//!   node fails it.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;
use serde_norway::Value;

use super::{link_subject, Checker};
use crate::arch::format::block_of;
use crate::yaml::{entries, seq, str_at};

pub const BROKEN: &str = "journey_broken";
pub const FINDING: &str = "single_point_of_failure";

/// What the check reads to judge a part, and the failure domains it does not judge in a document
/// that declares no node pool.
pub const JUDGED: [&str; 3] = ["instances", "spread", "exclusive_volume"];
pub const NOT_JUDGED: [&str; 2] = ["node_pool", "zone"];
const NOTE: &str = "instances: the replicas of a workload; spread: instances count as apart only under a required spread over node or zone, or over nodes on the host network when the workload serves a port there; exclusive_volume: a volume per or in the workload of access read_write_once or sharing exclusive, or a host directory. Not judged: the node pool and the zone of layer 2 each node sits in; a document judges them when it declares node pools (node_pool parts, story node-pools-in-architecture). The blast radius follows links, not containment.";
/// What the check judges in a document that declares a node pool.
pub const JUDGED_WITH_POOLS: [&str; 5] = [
    "instances",
    "spread",
    "exclusive_volume",
    "node_pool",
    "zone",
];
const NOTE_WITH_POOLS: &str = "instances: the replicas of a workload; spread: instances count as apart only under a required spread over node or zone, or over nodes on the host network when the workload serves a port there; exclusive_volume: a volume per or in the workload of access read_write_once or sharing exclusive, or a host directory; node_pool: a workload's pool is the node_pool its node.pool names, else the first its scope allows of the arch its node.arch names, else its scope's default (placement.pool, or the first of placement.pools); zone: the zones of that pool. On a pool of one zone a workload's instances share that zone whatever its spread; on a pool of several, only a required spread over zone keeps them apart in zones. A workload of no declared pool is judged by its spread alone. The blast radius follows links, not containment.";

/// The resilience section of a report: the journeys, what was judged, and each part's blast
/// radius (every part of the document, the journeys that fail when it fails, sorted).
#[derive(Serialize)]
pub struct Resilience {
    pub journeys: Vec<String>,
    pub judged: Vec<&'static str>,
    pub not_judged: Vec<&'static str>,
    pub note: &'static str,
    pub blast_radius: BTreeMap<String, Vec<String>>,
}

/// A journey that passed the check: its name and its links in path order.
pub struct Journey<'a> {
    pub name: &'a str,
    pub links: Vec<&'a Value>,
}

/// A link's criticality; `required` when absent.
fn criticality(l: &Value) -> &str {
    str_at(l, &["criticality"]).unwrap_or("required")
}

/// The rules on a link's `on_failure` and `fallback`.
pub(super) fn link(c: &mut Checker, lp: &str, subject: &str, l: &Value, names: &BTreeSet<&str>) {
    let falls_back = str_at(l, &["on_failure"]) == Some("fallback");
    match (falls_back, l.get("fallback")) {
        (true, None) => c.add(
            "unknown_value",
            subject,
            &format!("{lp}.on_failure"),
            format!("{lp}.on_failure: fallback names the part it falls back to in fallback: <part>; there is none"),
        ),
        (false, Some(_)) => c.add(
            "unknown_value",
            subject,
            &format!("{lp}.fallback"),
            format!("{lp}.fallback: a fallback goes with on_failure: fallback"),
        ),
        (true, Some(f)) => match f.as_str() {
            None => c.add(
                "unknown_value",
                subject,
                &format!("{lp}.fallback"),
                format!("{lp}.fallback: the name of a part"),
            ),
            Some(n) if !names.contains(n) => c.add(
                "unknown_link_parts",
                subject,
                &format!("{lp}.fallback"),
                format!("{lp}.fallback: {n:?} names no part"),
            ),
            Some(_) => {}
        },
        (false, None) => {}
    }
    retry(c, lp, subject, l);
}

/// `retry: {attempts, backoff_ms?}`, the policy of a link with `on_failure: retry` or `queue`:
/// the calls in all, a whole number of at least 2, and the wait before each call again in
/// milliseconds, a number of at least 0 (default 0). Another form, or a policy on a link that
/// does not call again, is `unknown_value`.
fn retry(c: &mut Checker, lp: &str, subject: &str, l: &Value) {
    let Some(p) = l.get("retry") else { return };
    let path = format!("{lp}.retry");
    let calls_again = matches!(str_at(l, &["on_failure"]), Some("retry" | "queue"));
    let attempts = p.get("attempts").and_then(Value::as_u64);
    let backoff = p
        .get("backoff_ms")
        .map(|b| b.as_f64().filter(|x| x.is_finite() && *x >= 0.0));
    let known = entries(Some(p))
        .iter()
        .all(|(k, _)| matches!(*k, "attempts" | "backoff_ms"));
    let why = if !calls_again {
        Some("a retry policy goes with on_failure: retry or queue".to_owned())
    } else if !p.is_mapping()
        || !known
        || !attempts.is_some_and(|a| a >= 2)
        || backoff == Some(None)
    {
        Some(
            "{attempts: <calls in all, at least 2>, backoff_ms?: <milliseconds, at least 0>}"
                .to_owned(),
        )
    } else {
        None
    };
    if let Some(why) = why {
        c.add("unknown_value", subject, &path, format!("{path}: {why}"));
    }
}

/// The one link a reference of a journey's path names, as the check requires; `None` for none or
/// more than one.
pub fn link_named<'a>(links: &'a [Value], r: &str) -> Option<&'a Value> {
    match named(links, r).as_slice() {
        [l] => Some(l),
        _ => None,
    }
}

/// The links a reference names: `from->to` every link from `from` to `to`, `from->to:carries`
/// those of them that carry `carries`.
fn named<'a>(links: &'a [Value], r: &str) -> Vec<&'a Value> {
    let (ends, carries) = match r.split_once(':') {
        Some((e, c)) => (e, Some(c)),
        None => (r, None),
    };
    let Some((from, to)) = ends.split_once("->") else {
        return Vec::new();
    };
    links
        .iter()
        .filter(|l| {
            str_at(l, &["from"]) == Some(from)
                && str_at(l, &["to"]) == Some(to)
                && carries.is_none_or(|c| str_at(l, &["carries"]) == Some(c))
        })
        .collect()
}

/// `journey_broken` for each fault of each journey; the journeys with none, in document order.
pub(super) fn check<'a>(
    c: &mut Checker,
    arch: &str,
    doc: &'a Value,
    parts: &[(&str, &Value)],
) -> Vec<Journey<'a>> {
    let mut out = Vec::new();
    let Some(v) = doc.get("journeys") else {
        return out;
    };
    let Some(list) = v.as_sequence() else {
        c.add(
            BROKEN,
            arch,
            "journeys",
            "journeys: a list of {name, from, path: [<link>...]}".into(),
        );
        return out;
    };
    let links = seq(doc.get("links"));
    let border: Vec<String> = seq(doc.get("border"))
        .iter()
        .filter_map(crate::yaml::text)
        .collect();
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for (i, j) in list.iter().enumerate() {
        let jp = format!("journeys[{i}]");
        let name = str_at(j, &["name"]).filter(|n| !n.trim().is_empty());
        let subject = name.map_or(jp.clone(), str::to_owned);
        let before = c.out.len();
        let fault = |c: &mut Checker, path: &str, why: String| {
            c.add(BROKEN, &subject, path, format!("{path}: {why}"));
        };
        let form = j.as_mapping().is_some()
            && entries(Some(j))
                .iter()
                .all(|(k, _)| matches!(*k, "name" | "from" | "path"));
        if !form {
            fault(
                c,
                &jp,
                "a journey is {name, from, path: [<link>...]} and nothing else".into(),
            );
        }
        match name {
            None => fault(c, &format!("{jp}.name"), "a journey has a name".into()),
            Some(n) if !seen.insert(n) => fault(
                c,
                &format!("{jp}.name"),
                format!("{n} names an earlier journey; each journey has a name of its own"),
            ),
            Some(_) => {}
        }
        let from = str_at(j, &["from"]);
        match from.map(|f| (f, parts.iter().find(|(n, _)| *n == f))) {
            None => fault(
                c,
                &format!("{jp}.from"),
                "the actor the journey starts at is missing".into(),
            ),
            Some((f, None)) => fault(c, &format!("{jp}.from"), format!("{f} is no part")),
            Some((f, Some((_, p)))) if block_of(p) != Some("actors") => fault(
                c,
                &format!("{jp}.from"),
                format!("{f} is no actor; a journey starts at an actor outside the border"),
            ),
            Some(_) => {}
        }
        let refs = j.get("path").and_then(Value::as_sequence);
        let mut path = Vec::new();
        match refs {
            Some(rs) if !rs.is_empty() => {
                for (k, r) in rs.iter().enumerate() {
                    let rp = format!("{jp}.path[{k}]");
                    let Some(r) = r.as_str() else {
                        fault(c, &rp, "a link written from->to or from->to:carries".into());
                        continue;
                    };
                    match named(links, r).as_slice() {
                        [l] => path.push(*l),
                        [] => fault(
                            c,
                            &rp,
                            format!("{r} names no link (from->to or from->to:carries)"),
                        ),
                        many => fault(
                            c,
                            &rp,
                            format!(
                                "{r} names {} links; name one with from->to:carries",
                                many.len()
                            ),
                        ),
                    }
                }
            }
            _ => fault(
                c,
                &format!("{jp}.path"),
                "a non-empty list of links, from the actor to the border and on".into(),
            ),
        }
        if refs.is_some_and(|rs| path.len() == rs.len()) && !path.is_empty() {
            let start = str_at(path[0], &["from"]).unwrap_or("");
            if let Some(f) = from.filter(|f| *f != start) {
                fault(
                    c,
                    &format!("{jp}.path[0]"),
                    format!(
                        "{} starts at {start}, not at the journey's actor {f}",
                        link_subject(path[0])
                    ),
                );
            }
            for k in 1..path.len() {
                let (end, next) = (
                    str_at(path[k - 1], &["to"]).unwrap_or(""),
                    str_at(path[k], &["from"]).unwrap_or(""),
                );
                if end != next {
                    fault(
                        c,
                        &format!("{jp}.path[{k}]"),
                        format!(
                            "the links do not chain: path[{}] ends at {end}, {} starts at {next}",
                            k - 1,
                            link_subject(path[k])
                        ),
                    );
                }
            }
            let first = str_at(path[0], &["to"]).unwrap_or("");
            if !border.iter().any(|b| b == first) {
                fault(
                    c,
                    &format!("{jp}.path[0]"),
                    format!("the first part {first} is not on the border; a journey enters the architecture at the border"),
                );
            }
        }
        if c.out.len() == before {
            if let Some(n) = name {
                out.push(Journey {
                    name: n,
                    links: path,
                });
            }
        }
    }
    out
}

/// The parts whose failure fails a journey, in path order: each part a `required` link reaches,
/// up to the first link that is `degraded` or `optional` or falls back.
fn radius<'a>(j: &Journey<'a>) -> Vec<&'a str> {
    let mut out = Vec::new();
    for l in &j.links {
        if criticality(l) != "required" || str_at(l, &["on_failure"]) == Some("fallback") {
            break;
        }
        if let Some(to) = str_at(l, &["to"]) {
            if !out.contains(&to) {
                out.push(to);
            }
        }
    }
    out
}

/// The failure domains a workload's instances may share, as the check judges them.
enum Domains<'a> {
    /// One instance.
    OneInstance,
    /// On a pool whose nodes sit in one zone (the pool, the zone).
    OneZone(&'a str, &'a str),
    /// Required apart over the zones of a pool of several (their number).
    Zones(usize),
    /// Required apart over nodes on a pool of several zones (the pool, the number of zones).
    NodesNotZones(&'a str, usize),
    /// Required apart, on no declared pool: each instance in a domain of its own.
    Apart,
    /// Preferred apart over the named domain, not required.
    Preferred(&'a str),
    /// No spread: the instances may share one node.
    Together,
}

/// The failure domains of a workload of `instances` > 1: its pool (`pools.rs`) and its spread;
/// a workload on the host network that serves a port keeps its instances on distinct nodes,
/// since two of them would bind one port of one node.
fn domains<'a>(pn: &'a str, p: &'a Value, parts: &[(&'a str, &'a Value)]) -> Domains<'a> {
    if super::rules::instances(p) < 2 {
        return Domains::OneInstance;
    }
    let pool = super::pools::zones_of(parts, pn, p);
    let spread = match super::rules::spread(p) {
        Some(s) if s.required => Some(s),
        _ if super::rules::host_apart(p) => Some(super::rules::Spread {
            over: "node",
            required: true,
        }),
        s => s,
    };
    match (pool, spread) {
        (Some((name, zones)), _) if zones.len() == 1 => Domains::OneZone(name, zones[0]),
        (Some((_, zones)), Some(s)) if s.required && s.over == "zone" => {
            Domains::Zones(zones.len())
        }
        (Some((name, zones)), Some(s)) if s.required => Domains::NodesNotZones(name, zones.len()),
        (_, Some(s)) if s.required => Domains::Apart,
        (_, Some(s)) => Domains::Preferred(s.over),
        (_, None) => Domains::Together,
    }
}

/// The instances of a workload left when the node, zone or pool holding the most of them fails:
/// its instances less the most one failure domain may hold, by the failure domains
/// single_point_of_failure judges. Instances spread evenly over the zones of a pool put
/// `ceil(instances / zones)` in the fullest one.
pub(super) fn headroom(pn: &str, p: &Value, parts: &[(&str, &Value)]) -> u64 {
    let n = super::rules::instances(p);
    let most = match domains(pn, p, parts) {
        Domains::Zones(z) => n.div_ceil(z.max(1) as u64),
        Domains::Apart => 1,
        _ => n,
    };
    n - most.min(n)
}

/// Why a part is a single point of failure, each reason with its words; empty when it is none or
/// is not judged.
fn reasons(pn: &str, p: &Value, parts: &[(&str, &Value)]) -> Vec<(&'static str, String)> {
    if block_of(p) != Some("workloads") || p.get("external").and_then(Value::as_bool) == Some(true)
    {
        return Vec::new();
    }
    let mut out = Vec::new();
    let n = super::rules::instances(p);
    match domains(pn, p, parts) {
        Domains::OneInstance => out.push(("one_instance", format!("{pn} has one instance"))),
        Domains::OneZone(name, zone) => out.push((
            "one_failure_domain",
            format!("{pn} has {n} instances on pool {name}, whose nodes sit in one zone, {zone}: a failure of that zone fails them all"),
        )),
        Domains::Zones(_) | Domains::Apart => {}
        Domains::NodesNotZones(name, zones) => out.push((
            "one_failure_domain",
            format!("{pn} has {n} instances apart over nodes, not zones: they may share one of the {zones} zones of pool {name}"),
        )),
        Domains::Preferred(o) => out.push((
            "one_failure_domain",
            format!("{pn} has {n} instances, preferred apart over {o}s, not required: they may share one {o}"),
        )),
        Domains::Together => out.push((
            "one_failure_domain",
            format!("{pn} has {n} instances and no required spread: they may share one node"),
        )),
    }
    for (vn, v) in parts {
        let per = str_at(v, &["per"]) == Some(pn);
        // story:exclusive-volume-in: a volume `in` the workload is read as one `per` it.
        let inside = str_at(v, &["in"]) == Some(pn);
        let exclusive = block_of(v) == Some("resources")
            && (per || inside)
            && (matches!(str_at(v, &["access"]), Some("read_write_once") | None)
                || str_at(v, &["sharing"]) == Some("exclusive"));
        if exclusive {
            out.push((
                "exclusive_volume",
                if per {
                    format!("{pn} holds volume {vn}, which one instance alone reaches")
                } else {
                    format!("{pn} holds volume {vn}, in it, which one node alone mounts")
                },
            ));
        }
    }
    for (i, v) in seq(p.get("volumes")).iter().enumerate() {
        let path = str_at(v, &["host_path"]).unwrap_or("?");
        out.push((
            "exclusive_volume",
            format!("{pn} holds the host directory {path} (volumes[{i}]), which ties an instance to its host"),
        ));
    }
    out
}

/// The findings of the journeys that passed the check, as warnings of `c`, and the resilience
/// section: each part's blast radius.
pub(super) fn judge(c: &mut Checker, journeys: &[Journey], parts: &[(&str, &Value)]) -> Resilience {
    let pools = super::pools::declared(parts);
    let mut blast: BTreeMap<String, Vec<String>> = parts
        .iter()
        .map(|(n, _)| ((*n).to_owned(), Vec::new()))
        .collect();
    for (ji, j) in journeys.iter().enumerate() {
        let start = str_at(j.links[0], &["from"]).unwrap_or("");
        for pn in radius(j) {
            if let Some(js) = blast.get_mut(pn) {
                js.push(j.name.to_owned());
            }
            let Some((_, p)) = parts.iter().find(|(n, _)| *n == pn) else {
                continue;
            };
            // A workload the journey reaches through a node_address endpoint: its nodes are its
            // failure domain, the address callers name is a node's.
            let at_node = j.links.iter().any(|l| {
                str_at(l, &["to"]) == Some(pn)
                    && parts.iter().any(|(n, x)| {
                        Some(*n) == str_at(l, &["from"]) && super::rules::node_address(x)
                    })
            });
            for (reason, why) in reasons(pn, p, parts) {
                let why = if at_node && reason == "one_instance" {
                    format!(
                        "{why}, reached at its node's address: the failure of that node fails it"
                    )
                } else {
                    why
                };
                c.warn(
                    FINDING,
                    pn,
                    &format!("parts.{pn}"),
                    format!("journeys[{ji}] {}: {why}; required links lead to it from {start}, so its failure fails {}", j.name, j.name),
                    j.name,
                    reason,
                );
            }
        }
    }
    for js in blast.values_mut() {
        js.sort();
        js.dedup();
    }
    Resilience {
        journeys: journeys.iter().map(|j| j.name.to_owned()).collect(),
        judged: if pools {
            JUDGED_WITH_POOLS.to_vec()
        } else {
            JUDGED.to_vec()
        },
        not_judged: if pools {
            Vec::new()
        } else {
            NOT_JUDGED.to_vec()
        },
        note: if pools { NOTE_WITH_POOLS } else { NOTE },
        blast_radius: blast,
    }
}
