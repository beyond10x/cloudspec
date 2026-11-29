//! Tiers (`tiers` of the document, `tier` of a part, layer 9, `cloud.architecture.Tier`): the
//! logical order of the parts, top first, that links flow down through, with no runtime meaning
//! (`docs/layers/composition.md` § Tiers).
//!
//! - `tiers` is a list of `{name, summary}`, the fields of the format table's `tier`; another field
//!   of an entry is `unknown_field`, `tiers` that is no list, an entry without a name or a summary
//!   and a name given before are `unknown_value` ([`document`]).
//! - A part names its tier with `tier`; a part with none takes the tier of the nearest group above
//!   it that names one ([`of`]). A scope and a node pool take no `tier` (the format table). A
//!   `tier` that names no declared tier is `unknown_value` ([`part`]).
//! - `tier_direction`: a link whose `from` sits in a lower tier than its `to` goes up, refused at
//!   the link naming both tiers ([`link`]). A link within one tier, down the tiers, or with an end
//!   of no tier passes.
//! - [`untiered`]: the architecture with its tiers stripped, which [`super::groups::ungrouped`]
//!   applies first, so every generator writes the same output with and without tiers.

use serde_norway::{Mapping, Value};

use super::format::{block_of, Format};
use super::{groups, Checker};
use crate::yaml::{entries, seq, str_at, text};

/// One entry of `tiers` in its form: a mapping whose `name` and `summary` are texts. Its other
/// fields are not judged here.
fn entry(x: &Value) -> Option<(String, String)> {
    x.as_mapping()?;
    let name = x.get("name").and_then(text).filter(|n| !n.is_empty())?;
    let summary = x.get("summary").and_then(text).filter(|s| !s.is_empty())?;
    Some((name, summary))
}

/// The tiers the document declares, top first, each with its summary: every entry of `tiers` in
/// its form, the first of a name only. Empty without `tiers` or when it is no list.
pub fn declared(doc: &Value) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for (name, summary) in seq(doc.get("tiers")).iter().filter_map(entry) {
        if !out.iter().any(|(n, _)| *n == name) {
            out.push((name, summary));
        }
    }
    out
}

/// The tier of the part `name` as written: its own `tier`, else the `tier` of the nearest group
/// above it that names one; none when neither does.
pub fn of<'a>(parts: &[(&'a str, &'a Value)], name: &'a str) -> Option<&'a str> {
    let own = parts
        .iter()
        .find(|(n, _)| *n == name)
        .and_then(|(_, p)| str_at(p, &["tier"]));
    own.or_else(|| {
        groups::groups_of(parts, name).into_iter().find_map(|g| {
            parts
                .iter()
                .find(|(n, _)| *n == g)
                .and_then(|(_, p)| str_at(p, &["tier"]))
        })
    })
}

/// Whether a part may carry `tier`: its block takes the field (the format table's `part` list, or
/// the block's own), or it is an external part of no block of the format.
fn takes(fmt: &Format, p: &Value) -> bool {
    match block_of(p) {
        Some(b) => fmt
            .blocks
            .get(b)
            .and_then(|d| d.part.as_ref())
            .unwrap_or(&fmt.part)
            .iter()
            .any(|f| f == "tier"),
        None => p.get("external").and_then(Value::as_bool) == Some(true),
    }
}

/// The names of the declared tiers, joined for a message.
fn listed(order: &[(String, String)]) -> String {
    order
        .iter()
        .map(|(n, _)| n.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

/// The rules on the form of `tiers` (subject: the architecture `name`).
pub(super) fn document(c: &mut Checker, name: &str, doc: &Value) {
    let Some(v) = doc.get("tiers") else { return };
    let Some(list) = v.as_sequence() else {
        c.add(
            "unknown_value",
            name,
            "tiers",
            "tiers: a list of {name, summary}, the tiers of the parts top first".into(),
        );
        return;
    };
    let fields: Vec<&str> = c.format.tier.keys().map(String::as_str).collect();
    let mut seen: Vec<String> = Vec::new();
    for (i, x) in list.iter().enumerate() {
        let at = format!("tiers[{i}]");
        if x.as_mapping().is_some() {
            for (k, _) in entries(Some(x)) {
                if !fields.contains(&k) {
                    c.add(
                        "unknown_field",
                        name,
                        &format!("{at}.{k}"),
                        format!(
                            "{at}.{k}: a field a tier does not declare ({})",
                            fields.join(", ")
                        ),
                    );
                }
            }
        }
        let Some((tier, _)) = entry(x) else {
            c.add(
                "unknown_value",
                name,
                &at,
                format!("{at}: a tier is {{name, summary}}, its name and what it holds"),
            );
            continue;
        };
        if seen.contains(&tier) {
            c.add(
                "unknown_value",
                name,
                &format!("{at}.name"),
                format!("{at}.name: {tier} is declared before; a tier's name is unique"),
            );
        } else {
            seen.push(tier);
        }
    }
}

/// `unknown_value` for a `tier` of the part `pn` that names no declared tier. Not judged when the
/// part takes no `tier` (that is `unknown_field`) or when `tiers` is no list (one violation says
/// so).
pub(super) fn part(c: &mut Checker, doc: &Value, order: &[(String, String)], pn: &str, p: &Value) {
    let Some(v) = p.get("tier") else { return };
    if !takes(c.format, p) || doc.get("tiers").is_some_and(|t| t.as_sequence().is_none()) {
        return;
    }
    let at = format!("parts.{pn}.tier");
    let known = if order.is_empty() {
        "the document declares none".to_owned()
    } else {
        format!("the tiers are {}", listed(order))
    };
    match text(v) {
        Some(t) if order.iter().any(|(n, _)| *n == t) => {}
        Some(t) => c.add(
            "unknown_value",
            pn,
            &at,
            format!("{at}: {t} is no tier of the document; {known}"),
        ),
        None => c.add(
            "unknown_value",
            pn,
            &at,
            format!("{at}: the name of a tier of the document; {known}"),
        ),
    }
}

/// `tier_direction`: the link `l` (at `lp`, subject `subject`) goes from a part in a lower tier
/// to a part in a higher one. An end of no tier, or of a tier not declared, is not judged.
pub(super) fn link(
    c: &mut Checker,
    order: &[(String, String)],
    lp: &str,
    subject: &str,
    l: &Value,
    parts: &[(&str, &Value)],
) {
    let rank = |end: &str| -> Option<(&str, usize)> {
        let name = str_at(l, &[end])?;
        let (name, _) = parts.iter().find(|(n, _)| *n == name)?;
        let tier = of(parts, name)?;
        let i = order.iter().position(|(n, _)| n == tier)?;
        Some((tier, i))
    };
    let (Some((ft, fi)), Some((tt, ti))) = (rank("from"), rank("to")) else {
        return;
    };
    if fi > ti {
        let from = str_at(l, &["from"]).unwrap_or("");
        let to = str_at(l, &["to"]).unwrap_or("");
        c.add(
            "tier_direction",
            subject,
            lp,
            format!(
                "{lp}: {from} ({ft}) -> {to} ({tt}) goes up; a link flows from a tier to the same tier or a lower one (top first: {})",
                listed(order)
            ),
        );
    }
}

/// The architecture with its tiers stripped: no `tiers`, and no `tier` on a part. An
/// architecture with neither is returned as it is.
pub fn untiered(doc: &Value) -> Value {
    let parts = entries(doc.get("parts"));
    let tiered = parts.iter().any(|(_, p)| p.get("tier").is_some());
    if doc.get("tiers").is_none() && !tiered {
        return doc.clone();
    }
    let mut out = doc.clone();
    if let Some(m) = out.as_mapping_mut() {
        m.remove("tiers");
        if tiered {
            let mut ps = Mapping::new();
            for (n, p) in &parts {
                let mut p = (*p).clone();
                if let Some(pm) = p.as_mapping_mut() {
                    pm.remove("tier");
                }
                ps.insert((*n).into(), p);
            }
            m.insert("parts".into(), Value::Mapping(ps));
        }
    }
    out
}
