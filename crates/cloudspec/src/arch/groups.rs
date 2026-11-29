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

use serde_norway::{Mapping, Value};

use crate::arch::format::block_of;
use crate::yaml::{entries, str_at};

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

/// The architecture with its groups stripped: each group part removed, and a part whose `in`
/// names a group moved to the first container above it that is no group (no `in` when there is
/// none). An architecture with no group is returned as it is.
pub fn ungrouped(doc: &Value) -> Value {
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
