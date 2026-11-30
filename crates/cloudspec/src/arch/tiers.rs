//! Tiers (`tiers` of the document, `tier` of a part, layer 9, `cloud.architecture.Tier`): the
//! logical order of the parts, top first, that links flow down through, with no runtime meaning
//! (`docs/layers/composition.md` § Tiers).
//!
//! - `tiers` is a list of `{name, summary, reaches?}`, the fields of the format table's `tier`;
//!   another field of an entry is `unknown_field`, `tiers` that is no list, an entry without a name
//!   or a summary, a name given before, a `reaches` that is no list or names no tier below its own,
//!   and a `tiers_strict` that is no boolean or stands in a document without `tiers` are
//!   `unknown_value` ([`document`]).
//! - A part names its tier with `tier`; a part with none takes the tier of the nearest group above
//!   it that names one ([`of`]). A scope and a node pool take no `tier` (the format table). A
//!   `tier` that names no declared tier is `unknown_value` ([`part`]).
//! - The rules of a link ([`link`]), at most one per link, each naming both tiers: `tier_direction`,
//!   a link whose `from` sits in a lower tier than its `to` goes up; `tier_reach`, a link from a
//!   tier that lists `reaches` to another tier it does not list; `tier_skip`, with `tiers_strict`,
//!   a link from a tier that lists no `reaches` past the next tier down. A link within one tier
//!   passes. `tier_missing`, a warning (`gate: false`, a violation with `--strict`): a link with an
//!   end of no tier in a document that declares tiers.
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

/// The tiers the tier `tier` lists in `reaches`, as written (the texts of the list, in order);
/// none when its first entry lists no `reaches` or one that is no list.
pub fn reaches(doc: &Value, tier: &str) -> Option<Vec<String>> {
    let x = seq(doc.get("tiers"))
        .iter()
        .find(|x| entry(x).is_some_and(|(n, _)| n == tier))?;
    let list = x.get("reaches")?.as_sequence()?;
    Some(list.iter().filter_map(text).collect())
}

/// Whether the document's tiers are strict: `tiers_strict: true`.
pub fn strict(doc: &Value) -> bool {
    doc.get("tiers_strict").and_then(Value::as_bool) == Some(true)
}

/// What the tier at `i` of `order` may reach beside itself, for a reader: the tiers its `reaches`
/// lists; without one, the next tier down when the tiers are strict, else every tier below; `none`
/// when that is no tier.
pub fn reach_text(doc: &Value, order: &[(String, String)], i: usize) -> String {
    let last = i + 1 >= order.len();
    match reaches(doc, &order[i].0) {
        Some(l) if l.is_empty() => "none".into(),
        Some(l) => l.join(", "),
        None if last => "none".into(),
        None if strict(doc) => order[i + 1].0.clone(),
        None => "every tier below".into(),
    }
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

/// The rules on the form of `tiers` and `tiers_strict` (subject: the architecture `name`).
pub(super) fn document(c: &mut Checker, name: &str, doc: &Value) {
    if let Some(s) = doc.get("tiers_strict") {
        if s.as_bool().is_none() {
            c.add(
                "unknown_value",
                name,
                "tiers_strict",
                "tiers_strict: true or false, whether a link from a tier that lists no reaches goes only to the next tier down".into(),
            );
        } else if doc.get("tiers").is_none() {
            c.add(
                "unknown_value",
                name,
                "tiers_strict",
                "tiers_strict: the document declares no tiers".into(),
            );
        }
    }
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
    let order = declared(doc);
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
            continue;
        }
        seen.push(tier.clone());
        reach_form(c, name, &order, &at, &tier, x.get("reaches"));
    }
}

/// `unknown_value` for a `reaches` of the tier `tier` (at `at`) that is no list, or an entry of
/// it that names no tier below `tier` in `order`.
fn reach_form(
    c: &mut Checker,
    name: &str,
    order: &[(String, String)],
    at: &str,
    tier: &str,
    reaches: Option<&Value>,
) {
    let Some(v) = reaches else { return };
    let rp = format!("{at}.reaches");
    let Some(list) = v.as_sequence() else {
        c.add(
            "unknown_value",
            name,
            &rp,
            format!("{rp}: a list of the tiers below {tier} a link from it may reach"),
        );
        return;
    };
    let own = order.iter().position(|(n, _)| n == tier).unwrap_or(0);
    let below: Vec<&str> = order[own + 1..].iter().map(|(n, _)| n.as_str()).collect();
    let known = if below.is_empty() {
        format!("{tier} is the last tier, it reaches none")
    } else {
        format!("the tiers below {tier} are {}", below.join(", "))
    };
    for (j, e) in list.iter().enumerate() {
        let ep = format!("{rp}[{j}]");
        match text(e) {
            Some(t) if below.contains(&t.as_str()) => {}
            Some(t) if t == tier => c.add(
                "unknown_value",
                name,
                &ep,
                format!(
                    "{ep}: {t} is the tier itself, which a link within it always reaches; {known}"
                ),
            ),
            Some(t) if order.iter().any(|(n, _)| *n == t) => c.add(
                "unknown_value",
                name,
                &ep,
                format!("{ep}: {t} lies above {tier}, and a link never goes up; {known}"),
            ),
            Some(t) => c.add(
                "unknown_value",
                name,
                &ep,
                format!("{ep}: {t} is no tier of the document; {known}"),
            ),
            None => c.add(
                "unknown_value",
                name,
                &ep,
                format!("{ep}: the name of a tier; {known}"),
            ),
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

/// Where one end of a link sits among the tiers.
enum End<'a> {
    /// In the declared tier of this name, at this index of the order.
    Tier(&'a str, usize),
    /// The part has no tier, its own or a group's.
    None,
}

/// The rules of the link `l` (at `lp`, subject `subject`) in a document whose tiers are `order`,
/// at most one finding: `tier_missing` for an end of no tier, else `tier_direction` for a link up,
/// `tier_reach` for a link to a tier its tier's `reaches` does not list, `tier_skip` with
/// `tiers_strict` for a link past the next tier down from a tier without `reaches`. Not judged:
/// a document without tiers, an end that names no part (`unknown_link_parts`) and an end of a tier
/// not declared (`unknown_value`).
pub(super) fn link(
    c: &mut Checker,
    doc: &Value,
    order: &[(String, String)],
    lp: &str,
    subject: &str,
    l: &Value,
    parts: &[(&str, &Value)],
) {
    if order.is_empty() {
        return;
    }
    let end = |key: &str| -> Option<End<'_>> {
        let name = str_at(l, &[key])?;
        let (name, _) = parts.iter().find(|(n, _)| *n == name)?;
        match of(parts, name) {
            None => Some(End::None),
            Some(tier) => {
                let i = order.iter().position(|(n, _)| n == tier)?;
                Some(End::Tier(tier, i))
            }
        }
    };
    let (Some(f), Some(t)) = (end("from"), end("to")) else {
        return;
    };
    let from = str_at(l, &["from"]).unwrap_or("");
    let to = str_at(l, &["to"]).unwrap_or("");
    let (ft, fi, tt, ti) = match (f, t) {
        (End::Tier(ft, fi), End::Tier(tt, ti)) => (ft, fi, tt, ti),
        (f, t) => {
            let shown = |e: &End| match e {
                End::Tier(n, _) => (*n).to_owned(),
                End::None => "no tier".into(),
            };
            c.add(
                "tier_missing",
                subject,
                lp,
                format!(
                    "{lp}: {from} ({}) -> {to} ({}) has an end of no tier; in a document with tiers every end of a link sits in one, its part's own tier or its nearest group's (a warning, a violation with --strict)",
                    shown(&f),
                    shown(&t)
                ),
            );
            if let Some(v) = c.out.last_mut() {
                v.gate = false;
            }
            return;
        }
    };
    let head = format!("{lp}: {from} ({ft}) -> {to} ({tt})");
    if fi > ti {
        c.add(
            "tier_direction",
            subject,
            lp,
            format!(
                "{head} goes up; a link flows from a tier to the same tier or a lower one (top first: {})",
                listed(order)
            ),
        );
        return;
    }
    if fi == ti {
        return;
    }
    match reaches(doc, ft) {
        Some(list) if !list.iter().any(|r| r == tt) => {
            let listed = if list.is_empty() {
                "no tier but itself".to_owned()
            } else {
                format!("{} beside itself", list.join(", "))
            };
            c.add(
                "tier_reach",
                subject,
                lp,
                format!("{head} reaches a tier {ft} does not list; {ft} reaches {listed}"),
            );
        }
        Some(_) => {}
        None if strict(doc) && ti > fi + 1 => {
            let skipped: Vec<&str> = order[fi + 1..ti].iter().map(|(n, _)| n.as_str()).collect();
            c.add(
                "tier_skip",
                subject,
                lp,
                format!(
                    "{head} skips {}; with tiers_strict a link from a tier that lists no reaches goes to its own tier or the next one down, {}",
                    skipped.join(", "),
                    order[fi + 1].0
                ),
            );
        }
        None => {}
    }
}

/// The architecture with its tiers stripped: no `tiers` nor `tiers_strict`, and no `tier` on a
/// part. An architecture with none of them is returned as it is.
pub fn untiered(doc: &Value) -> Value {
    let parts = entries(doc.get("parts"));
    let tiered = parts.iter().any(|(_, p)| p.get("tier").is_some());
    if doc.get("tiers").is_none() && doc.get("tiers_strict").is_none() && !tiered {
        return doc.clone();
    }
    let mut out = doc.clone();
    if let Some(m) = out.as_mapping_mut() {
        m.remove("tiers");
        m.remove("tiers_strict");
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
