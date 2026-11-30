//! Workloads kept on distinct nodes (`story:workload-node-separation`, `docs/layers/infrastructure.md`
//! § Node requirements): `node.apart: [<class>, ...]` on a service, an agent or a frontend. No two
//! instances of workloads that share a class run on one node, two instances of one such workload
//! included. A class is a plain name, not a label of a target.
//!
//! - `unknown_value` (in `rules.rs`, at `parts.<part>.node.apart`): `apart` that is no non-empty
//!   list of distinct classes of [`CLASS_FORM`];
//! - `node_apart_unmet`, a warning (`gate: false`, a violation with `--strict`): a class with more
//!   instances on one host or one pool than it holds nodes, where the architecture states the
//!   count: a scope placed on a host is one node; a pool holds at most its `max_size`, else the
//!   `desired_size` of a fixed pool; an autoscaled pool without `max_size` and a scope with no
//!   placement state none. A workload of shape `daemon` has an instance on each node.

use serde_norway::Value;

use super::format::block_of;
use super::rules::{instances, scope_placement};
use super::{Checker, Violation};
use crate::yaml::str_at;

/// The longest class: the label `generate kubernetes` writes for it, [`LABEL_PREFIX`] and the
/// class, keeps the name of a Kubernetes label key within 63 characters.
pub const CLASS_MAX: usize = 57;

/// The form of a class, as a message names it.
pub const CLASS_FORM: &str =
    "1 to 57 lower-case letters, digits and -, a letter or a digit at either end";

/// The pod label of a class, `cloudspec/apart-<class>: <class>`, under cloudspec's own prefix.
pub const LABEL_PREFIX: &str = "cloudspec/apart-";

/// Whether a name is a class of [`CLASS_FORM`].
pub fn class(c: &str) -> bool {
    let b = c.as_bytes();
    let inner = |x: &u8| x.is_ascii_lowercase() || x.is_ascii_digit();
    !b.is_empty()
        && b.len() <= CLASS_MAX
        && b.iter().all(|x| inner(x) || *x == b'-')
        && inner(&b[0])
        && inner(&b[b.len() - 1])
}

/// The classes of a `node.apart` value: none when absent, else a non-empty list of distinct
/// classes; `Err` with what is wrong otherwise.
pub fn form(v: Option<&Value>) -> Result<Vec<&str>, String> {
    let Some(v) = v else { return Ok(Vec::new()) };
    let tail = format!("apart is [<class>, ...], one or more distinct classes, each {CLASS_FORM}");
    let list = match v.as_sequence() {
        Some(l) if !l.is_empty() => l,
        _ => return Err(format!("not a list of one or more classes; {tail}")),
    };
    let mut out: Vec<&str> = Vec::new();
    for x in list {
        let Some(c) = x.as_str().filter(|c| class(c)) else {
            let shown = crate::yaml::text(x).unwrap_or_else(|| "a value".into());
            return Err(format!("{shown} is no class; {tail}"));
        };
        if out.contains(&c) {
            return Err(format!("{c} is named twice; {tail}"));
        }
        out.push(c);
    }
    Ok(out)
}

/// The classes of a part's `node.apart`, when of a valid form; none otherwise.
pub fn classes(p: &Value) -> Vec<&str> {
    form(p.get("node").and_then(|n| n.get("apart"))).unwrap_or_default()
}

/// The host the scope of a part is placed on, when it is placed on one.
pub fn one_host<'a>(parts: &[(&'a str, &'a Value)], pn: &'a str) -> Option<&'a str> {
    scope_placement(parts, pn).and_then(|pl| str_at(pl, &["host"]))
}

/// The most nodes a node pool part holds, where it states it: its `max_size`, else the
/// `desired_size` of a fixed pool.
fn most_nodes(parts: &[(&str, &Value)], pool: &str) -> Option<u64> {
    let p = parts
        .iter()
        .find(|(n, p)| *n == pool && super::pools::is_pool(p))
        .map(|(_, p)| *p)?;
    let size = |k: &str| p.get(k).and_then(Value::as_u64);
    let autoscaled = p.get("autoscaled").and_then(Value::as_bool) == Some(true);
    size("max_size").or_else(|| (!autoscaled).then(|| size("desired_size")).flatten())
}

/// One class on one host or pool: the nodes there and the instances of each workload of it.
struct Group<'a> {
    class: &'a str,
    on: String,
    nodes: u64,
    members: Vec<(&'a str, u64)>,
}

/// `node_apart_unmet` for each class with more instances on one host or pool than it holds
/// nodes, at the first workload of the class there.
pub(super) fn document(c: &mut Checker, parts: &[(&str, &Value)]) {
    let mut groups: Vec<Group> = Vec::new();
    for (pn, p) in parts {
        if block_of(p) != Some("workloads")
            || !matches!(str_at(p, &["kind"]), Some("service" | "agent" | "frontend"))
            || p.get("external").and_then(Value::as_bool) == Some(true)
        {
            continue;
        }
        let classes = classes(p);
        if classes.is_empty() {
            continue;
        }
        let host = one_host(parts, pn);
        let (on, nodes) = match (host, super::pools::pool_of(parts, pn, p)) {
            (Some(h), _) => (format!("host {h}"), Some(1)),
            (None, Some(x)) => (format!("pool {x}"), most_nodes(parts, x)),
            (None, None) => continue,
        };
        let Some(nodes) = nodes else { continue };
        let n = if str_at(p, &["shape"]) == Some("daemon") {
            nodes
        } else {
            instances(p)
        };
        for class in classes {
            match groups.iter_mut().find(|g| g.class == class && g.on == on) {
                Some(g) => g.members.push((pn, n)),
                None => groups.push(Group {
                    class,
                    on: on.clone(),
                    nodes,
                    members: vec![(pn, n)],
                }),
            }
        }
    }
    for g in groups {
        let total: u64 = g.members.iter().map(|(_, n)| n).sum();
        if total <= g.nodes {
            continue;
        }
        let first = g.members[0].0;
        let path = format!("parts.{first}.node.apart");
        let each: Vec<String> = g
            .members
            .iter()
            .map(|(pn, n)| format!("{pn} {n}"))
            .collect();
        let s = if g.nodes == 1 { "" } else { "s" };
        c.out.push(Violation {
            rule: "node_apart_unmet",
            gate: false,
            message: format!(
                "{path}: class {} has {total} instances on {} ({}), which holds at most {} node{s}: no two of them share a node, so {} cannot be placed",
                g.class,
                g.on,
                each.join(", "),
                g.nodes,
                total - g.nodes
            ),
            subject: first.into(),
            port: None,
            path,
            journey: None,
            part: None,
            reason: None,
        });
    }
}
