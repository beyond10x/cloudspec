//! Inbound translator: `agenticspec-deployment/1` to `cloudspec-architecture/1`.
//!
//! What this slice maps: units of kind `core` and `service` to `workloads` parts of kind
//! `service`; a unit's per-instance volume claims to `resources` parts of kind `volume` with
//! `per` and `mount`; parts listed in the bundle's `external` (or the older `packing.external`)
//! to external parts, never deployed (a principal to an `actors` part, any other part keeping its
//! block, with its `reach`); links and border as they are, an egress entry that crosses to another
//! unit as a link with `protocol`; the binding's name to the one `scope` part. Served ports come
//! only from the bundle's `ingress` (an entry with `port`, `unit` or `part`, and `bind`) and
//! probe targets only from a check's own `port`; an `address` on a part is never read as a port.
//! An egress entry keeps `named`, `unresolved` and its `address`; `network: isolated` on a unit,
//! or on one of its parts in the binding or the architecture, marks the unit's workload. Everything
//! else is listed in the coverage report as mapped with loss or refused by name.

use std::collections::{BTreeMap, BTreeSet};

use serde_norway::{Mapping, Value};

use crate::cover::Step;
use crate::yaml::{at, entries, list, map, n, seq, str_at, text};

pub const FORMAT: &str = "agenticspec-deployment/1";

/// Isolation levels, weakest first. A unit's `isolation` is the least level its parts need; the
/// binding's `target.isolation` is what the target gives.
const LEVELS: [&str; 4] = ["none", "process", "container", "vm"];

pub fn level(x: &str) -> Option<usize> {
    LEVELS.iter().position(|l| *l == x)
}

/// Top-level members of a bundle this translator reads; any other member is listed as not read.
const MEMBERS: [&str; 14] = [
    "format",
    "generator",
    "architecture",
    "nested",
    "contract",
    "binding",
    "packing",
    "units",
    "ingress",
    "external",
    "requirements",
    "agents",
    "runtimes",
    "digest",
];

/// Fields of an architecture part this translator reads.
const PART_FIELDS: [&str; 5] = ["block", "kind", "network", "per", "sharing"];

fn source(digest: &str, path: &str) -> Value {
    map([
        ("format", s(FORMAT)),
        ("digest", s(digest)),
        ("path", s(path)),
    ])
}

fn s(x: &str) -> Value {
    crate::yaml::s(x)
}

pub fn translate(b: &Value) -> Result<(Value, Step), String> {
    if str_at(b, &["format"]) != Some(FORMAT) {
        return Err(format!("the input is not {FORMAT}"));
    }
    let digest = str_at(b, &["digest"]).ok_or("the bundle has no digest")?;
    let doc =
        at(b, &["architecture", "document"]).ok_or("the bundle has no architecture.document")?;
    let name = str_at(b, &["architecture", "name"]).ok_or("the bundle has no architecture.name")?;
    let binding = at(b, &["binding", "document"]).ok_or("the bundle has no binding.document")?;
    let scope = str_at(b, &["binding", "name"]).ok_or("the bundle has no binding.name")?;
    let mut step = Step::new("translate agenticspec", FORMAT, digest);
    let mut parts = Mapping::new();

    for (k, _) in entries(Some(b)) {
        if !MEMBERS.contains(&k) {
            step.loss(k, None, "a bundle member this translator does not read");
        }
    }

    // The one scope.
    if doc.get("parts").and_then(|p| p.get(scope)).is_some() {
        step.refuse(
            "binding.name",
            "scope_name_taken",
            "the binding's name is also the name of a part",
        );
    }
    parts.insert(
        s(scope),
        map([
            ("block", s("scope")),
            ("source", source(digest, "binding.name")),
        ]),
    );
    step.mapped(
        "binding.name",
        &format!("parts.{scope}"),
        "the bundle declares no scope; its one scope (one namespace) takes the binding's name",
    );

    // Served ports, from the ingress member only. A port bound to every address is a number in
    // `ports`; a port bound to loopback is `{port, bind: loopback}`.
    let mut served: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    let ingress = seq(b.get("ingress"));
    if ingress.is_empty() {
        step.mapped("ingress", "", "none declared: no served port, no Service");
    }
    for (i, e) in ingress.iter().enumerate() {
        let obj = format!("ingress[{i}]");
        let target = str_at(e, &["unit"]).or_else(|| str_at(e, &["part"]));
        let (Some(t), Some(port)) = (target, at(e, &["port"]).and_then(Value::as_u64)) else {
            step.refuse(
                &obj,
                "ingress_form",
                "an ingress entry needs an integer `port` and `unit` or `part`",
            );
            continue;
        };
        let to = format!("parts.{t}.ports");
        let entry = match str_at(e, &["bind"]) {
            Some("all") => {
                step.mapped(&obj, &to, "served on every address: a Service port");
                n(port)
            }
            Some("loopback") => {
                step.mapped(&obj, &to, "bound to loopback: no Service");
                map([("port", n(port)), ("bind", s("loopback"))])
            }
            None if e.get("bind").is_none() => {
                step.loss(
                    &obj,
                    Some(&to),
                    "no bind declared: taken as every address, a Service port",
                );
                n(port)
            }
            _ => {
                step.refuse(&obj, "ingress_bind", "known binds: loopback, all");
                continue;
            }
        };
        served.entry(t.to_owned()).or_default().push(entry);
    }

    // Which unit packs which part.
    let units = seq(b.get("units"));
    let mut owner: BTreeMap<&str, &Value> = BTreeMap::new();
    for u in units {
        for p in seq(u.get("parts")) {
            if let (Some(p), Some(_)) = (p.as_str(), str_at(u, &["name"])) {
                owner.insert(p, u);
            }
        }
    }
    for t in served.keys() {
        if !units
            .iter()
            .any(|u| str_at(u, &["name"]) == Some(t.as_str()))
        {
            step.refuse(
                "ingress",
                "ingress_target",
                "an ingress entry names a part that is no unit's workload",
            );
        }
    }
    let arch_parts = entries(doc.get("parts"));
    for u in units {
        let un = str_at(u, &["name"]).unwrap_or("");
        if !arch_parts.iter().any(|(pn, _)| *pn == un) {
            step.refuse(
                &format!("units.{un}"),
                "unit_without_part",
                "the unit's name is no part of the architecture",
            );
        }
    }
    // External parts: the bundle's `external` (`{part, kind, reach}` each), else the names of
    // `packing.external` (the older form, no reach).
    let (ext_list, ext_base) = match b.get("external") {
        Some(x) => (seq(Some(x)), "external"),
        None => (
            seq(at(b, &["packing", "document", "external"])),
            "packing.document.external",
        ),
    };
    let mut external: BTreeMap<&str, (Option<&Value>, String)> = BTreeMap::new();
    for (i, e) in ext_list.iter().enumerate() {
        let ep = format!("{ext_base}[{i}]");
        match (e.as_str(), str_at(e, &["part"])) {
            (Some(pn), _) => {
                external.insert(pn, (None, ep));
            }
            (None, Some(pn)) => {
                external.insert(pn, (Some(e), ep));
            }
            _ => step.refuse(
                &ep,
                "external_form",
                "an external entry is a part name or has `part`",
            ),
        }
    }
    for (pn, (_, ep)) in &external {
        if !arch_parts.iter().any(|(x, _)| x == pn) {
            step.refuse(
                ep,
                "external_unknown",
                "an external entry names no part of the architecture",
            );
        }
    }
    // A bundle with no `mount` on any volume claim is of the older format: volumes are mounted at
    // their part name.
    let old_mounts = !units.iter().any(|u| {
        seq(at(u, &["claims", "volumes"]))
            .iter()
            .any(|v| v.get("mount").is_some())
    });
    let mut crossings = Vec::new();
    let given = str_at(binding, &["target", "isolation"]).unwrap_or("none");

    // Required network isolation: `network: isolated` on a unit, or on one of its parts in the
    // binding's `parts` or in the architecture.
    let mut isolated: BTreeSet<&str> = BTreeSet::new();
    for u in units {
        let un = str_at(u, &["name"]).unwrap_or("");
        let mut places = vec![(format!("units.{un}.network"), u.get("network"))];
        for p in seq(u.get("parts")).iter().filter_map(Value::as_str) {
            places.push((
                format!("binding.document.parts.{p}.network"),
                at(binding, &["parts", p, "network"]),
            ));
            places.push((
                format!("architecture.document.parts.{p}.network"),
                at(doc, &["parts", p, "network"]),
            ));
        }
        for (obj, v) in places {
            match v.map(Value::as_str) {
                None => {}
                Some(Some("isolated")) => {
                    isolated.insert(un);
                    step.mapped(
                        &obj,
                        &format!("parts.{un}.network"),
                        "requires network isolation: its unit does",
                    );
                }
                Some(_) => step.refuse(&obj, "network_form", "known value: isolated"),
            }
        }
    }

    for (pn, p) in &arch_parts {
        let pp = format!("architecture.document.parts.{pn}");
        for (k, _) in entries(Some(p)) {
            if k == "network" && !owner.contains_key(pn) {
                step.loss(
                    &format!("{pp}.network"),
                    None,
                    "a part in no unit is never deployed: no network rule isolates it",
                );
            } else if k == "address" {
                step.loss(
                    &format!("{pp}.address"),
                    None,
                    "not mapped: an address is no served port; no port is derived from it",
                );
            } else if !PART_FIELDS.contains(&k) {
                step.loss(
                    &format!("{pp}.{k}"),
                    None,
                    "a part field this translator does not read",
                );
            }
        }
        match owner.get(pn) {
            Some(u) if str_at(u, &["name"]) == Some(*pn) => {
                let w = workload(
                    &mut step,
                    b,
                    digest,
                    scope,
                    given,
                    u,
                    served.get(*pn),
                    isolated.contains(pn),
                    &mut crossings,
                );
                step.mapped(
                    &pp,
                    &format!("parts.{pn}"),
                    "the part its unit is named after: a workload",
                );
                parts.insert(s(pn), w);
            }
            Some(u) => {
                let un = str_at(u, &["name"]).unwrap_or("");
                let claim = seq(at(u, &["claims", "volumes"]))
                    .iter()
                    .find(|v| str_at(v, &["name"]) == Some(*pn));
                let Some(claim) = claim else {
                    step.refuse(&pp, "part_unmapped", "a part packed in a unit that is neither the unit's workload nor one of its volume claims");
                    continue;
                };
                let cp = format!("units.{un}.claims.volumes.{pn}");
                if at(claim, &["per_instance"]).and_then(Value::as_bool) != Some(true) {
                    step.refuse(
                        &cp,
                        "volume_shared",
                        "a volume shared by every instance has no mapping in this slice",
                    );
                    continue;
                }
                let mut v = Mapping::new();
                v.insert(s("block"), s("resources"));
                v.insert(s("kind"), s("volume"));
                v.insert(s("per"), s(un));
                for k in ["access", "size"] {
                    if let Some(x) = at(claim, &[k]) {
                        v.insert(s(k), x.clone());
                    }
                }
                if let Some(x) = p.get("sharing") {
                    v.insert(s("sharing"), x.clone());
                }
                let mp = format!("{cp}.mount");
                let to = format!("parts.{pn}.mount");
                match str_at(claim, &["mount"]) {
                    Some(m) if m.starts_with('/') => {
                        v.insert(s("mount"), s(m));
                        step.mapped(&mp, &to, "the volume's mount path");
                    }
                    Some(_) => {
                        step.refuse(&mp, "volume_mount_relative", "a mount is an absolute path");
                        continue;
                    }
                    None if old_mounts => {
                        v.insert(s("mount"), s(&format!("/{pn}")));
                        step.loss(
                            &mp,
                            Some(&to),
                            &format!("older bundle format, no mount declared: mounted at /{pn}, the part name"),
                        );
                    }
                    None => {
                        step.refuse(&mp, "volume_mount_missing", "a volume claim needs `mount`");
                        continue;
                    }
                }
                v.insert(s("source"), source(digest, &pp));
                parts.insert(s(pn), Value::Mapping(v));
                step.mapped(
                    &pp,
                    &format!("parts.{pn}"),
                    "a volume, one per instance of its unit",
                );
                step.mapped(&cp, &format!("parts.{pn}"), "size and access of the volume");
            }
            None => match external.get(pn) {
                Some((e, ep)) => {
                    let x = external_part(&mut step, digest, pn, p, *e, ep);
                    parts.insert(s(pn), x);
                }
                None => step.refuse(
                    &pp,
                    "part_unpacked",
                    "a part in no unit that is not listed as external",
                ),
            },
        }
    }

    // The architecture's links; a unit's egress entry that crosses to another unit gives its link
    // the transport as `protocol`, or a link of its own when the architecture has none like it.
    let mut links = Vec::new();
    let mut used = vec![false; crossings.len()];
    for (i, l) in seq(doc.get("links")).iter().enumerate() {
        let lp = format!("architecture.document.links[{i}]");
        let field = |k: &str| at(l, &[k]).cloned().unwrap_or(Value::Null);
        let mut m = Mapping::new();
        for k in ["from", "to", "carries"] {
            m.insert(s(k), field(k));
        }
        let txt = format!(
            "{} -> {} carries {}",
            str_at(l, &["from"]).unwrap_or(""),
            str_at(l, &["to"]).unwrap_or(""),
            str_at(l, &["carries"]).unwrap_or("")
        );
        for (j, c) in crossings.iter().enumerate() {
            if !used[j] && str_at(c, &["link"]) == Some(txt.as_str()) {
                used[j] = true;
                m.insert(s("protocol"), field_of(c, "transport"));
                step.mapped(
                    str_at(c, &["object"]).unwrap_or(""),
                    &format!("links[{i}].protocol"),
                    "a link between two units: the transport is the link's protocol; no egress",
                );
            }
        }
        m.insert(s("source"), source(digest, &lp));
        links.push(Value::Mapping(m));
        step.mapped(&lp, &format!("links[{i}]"), "");
    }
    for (j, c) in crossings.iter().enumerate() {
        if used[j] {
            continue;
        }
        let obj = str_at(c, &["object"]).unwrap_or("");
        step.mapped(
            obj,
            &format!("links[{}]", links.len()),
            "a link between two units, with the transport as protocol; no egress",
        );
        links.push(map([
            ("from", field_of(c, "from")),
            ("to", field_of(c, "unit")),
            ("carries", field_of(c, "carries")),
            ("protocol", field_of(c, "transport")),
            ("source", source(digest, obj)),
        ]));
    }
    let border = at(doc, &["border"])
        .cloned()
        .unwrap_or(Value::Sequence(vec![]));
    step.mapped("architecture.document.border", "border", "");

    // Members read through the units, and members with no construct in this slice.
    step.mapped("architecture.name", "architecture", "");
    if doc.get("summary").is_some() {
        step.mapped("architecture.document.summary", "summary", "");
    }
    step.mapped(
        "packing",
        "",
        "units and external parts, read through units[], external and the parts",
    );
    step.mapped(
        "binding.document.target.isolation",
        "",
        "what the target gives; each unit's isolation (what its parts need) is checked against it",
    );
    match images(b) {
        Ok(None) => {}
        Ok(Some(_)) => step.mapped(
            "binding.document.target.images",
            "",
            "where the target pulls images from: a target fact, not in the architecture; read by generate kubernetes",
        ),
        Err(e) => step.refuse("binding.document.target.images", "images_unknown", &e),
    }
    match crate::generate::network::policy(b) {
        Ok(None) => {}
        Ok(Some(_)) => step.mapped(
            "binding.document.target.network_policy",
            "",
            "whether the target enforces network rules: a target fact, not in the architecture; read by generate kubernetes",
        ),
        Err(e) => step.refuse(
            "binding.document.target.network_policy",
            "network_policy_unknown",
            &e,
        ),
    }
    for k in ["claims", "parts", "packing"] {
        step.mapped(
            &format!("binding.document.{k}"),
            "",
            "the same values as units[]; read from there",
        );
    }
    for (rn, r) in entries(at(binding, &["runtimes"])) {
        let rp = format!("binding.document.runtimes.{rn}");
        let image = str_at(r, &["image"]).unwrap_or("");
        if image.contains("@sha256:")
            || str_at(r, &["digest"]).is_some_and(|d| d.starts_with("sha256:"))
        {
            step.mapped(
                &rp,
                "",
                "read through the bundle's runtimes, keyed by digest",
            );
        } else {
            step.refuse(&rp, "runtime_digest_missing", "a runtime without a digest");
        }
    }
    for (rk, r) in entries(b.get("runtimes")) {
        let rp = format!("runtimes.{rk}");
        let image = str_at(r, &["image"]).unwrap_or("");
        if image.contains("@sha256:") || rk.starts_with("sha256:") {
            step.mapped(
                &rp,
                "",
                "the image of the units whose code names this digest",
            );
        } else {
            step.refuse(&rp, "runtime_digest_missing", "a runtime without a digest");
        }
    }
    step.loss(
        "contract",
        None,
        "ports, protocols and invariants of the contract have no construct in this slice",
    );
    for k in ["requirements", "nested", "agents"] {
        let empty = match b.get(k) {
            Some(Value::Sequence(x)) => x.is_empty(),
            Some(Value::Mapping(x)) => x.is_empty(),
            _ => true,
        };
        if empty {
            step.mapped(k, "", "none declared");
        }
    }
    for (i, _) in seq(b.get("requirements")).iter().enumerate() {
        step.loss(
            &format!("requirements[{i}]"),
            None,
            "a requirement is not enforced by this slice",
        );
    }
    for k in ["nested", "agents"] {
        for (e, _) in entries(b.get(k)) {
            step.refuse(
                &format!("{k}.{e}"),
                &format!("{k}_unsupported"),
                "no mapping in this slice",
            );
        }
    }

    let mut arch = Mapping::new();
    arch.insert(s("format"), s(crate::generate::FORMAT));
    arch.insert(s("architecture"), s(name));
    if let Some(x) = doc.get("summary") {
        arch.insert(s("summary"), x.clone());
    }
    arch.insert(s("source"), source(digest, "architecture.document"));
    arch.insert(s("parts"), Value::Mapping(parts));
    arch.insert(s("links"), list(links));
    arch.insert(s("border"), border);
    Ok((Value::Mapping(arch), step))
}

fn field_of(v: &Value, k: &str) -> Value {
    at(v, &[k]).cloned().unwrap_or(Value::Null)
}

/// The binding's `target.images` (`registry` or `local`): where the target pulls images from.
pub fn images(b: &Value) -> Result<Option<&str>, String> {
    match at(b, &["binding", "document", "target", "images"]) {
        None => Ok(None),
        Some(v) => match v.as_str() {
            Some(x @ ("registry" | "local")) => Ok(Some(x)),
            _ => Err("known values: registry, local".into()),
        },
    }
}

/// An external part, never deployed: a principal becomes an actor, any other part keeps its
/// block; both carry `external: true` and the entry's `reach` when it declares one.
fn external_part(
    step: &mut Step,
    digest: &str,
    pn: &str,
    p: &Value,
    e: Option<&Value>,
    ep: &str,
) -> Value {
    let pp = format!("architecture.document.parts.{pn}");
    let principal = str_at(p, &["block"]) == Some("principal");
    let mut a = Mapping::new();
    if principal {
        a.insert(s("block"), s("actors"));
    } else if let Some(x) = p.get("block") {
        a.insert(s("block"), x.clone());
    }
    if let Some(k) = e.and_then(|e| e.get("kind")).or_else(|| p.get("kind")) {
        a.insert(s("kind"), k.clone());
    }
    a.insert(s("external"), Value::Bool(true));
    step.mapped(
        &pp,
        &format!("parts.{pn}"),
        if principal {
            "an external principal: an actor"
        } else {
            "an external dependency: never deployed, keeps its block"
        },
    );
    match e.and_then(|e| e.get("reach")) {
        None => step.loss(ep, None, "reached: not declared"),
        Some(r) => match (
            str_at(r, &["address"]),
            str_at(r, &["name"]),
            entries(Some(r)).len(),
        ) {
            (Some(x), None, 1) => {
                a.insert(s("reach"), map([("address", s(x))]));
                step.mapped(ep, &format!("parts.{pn}.reach"), "reached at an address");
            }
            (None, Some(x), 1) => {
                a.insert(s("reach"), map([("name", s(x))]));
                step.mapped(
                    ep,
                    &format!("parts.{pn}.reach"),
                    "reached by a destination name",
                );
            }
            _ => step.refuse(ep, "external_reach", "reach is `{address}` or `{name}`"),
        },
    }
    a.insert(s("source"), source(digest, &pp));
    Value::Mapping(a)
}

/// One unit as a `workloads` part; the entries of the unit go to `step`, an egress entry that
/// crosses to another unit to `crossings`.
#[allow(clippy::too_many_arguments)]
fn workload(
    step: &mut Step,
    b: &Value,
    digest: &str,
    scope: &str,
    given: &str,
    u: &Value,
    served: Option<&Vec<Value>>,
    isolated: bool,
    crossings: &mut Vec<Value>,
) -> Value {
    let un = str_at(u, &["name"]).unwrap_or("");
    let up = format!("units.{un}");
    let mut w = Mapping::new();
    w.insert(s("block"), s("workloads"));
    w.insert(s("kind"), s("service"));
    w.insert(s("in"), s(scope));

    let kind = str_at(u, &["kind"]).unwrap_or("");
    if matches!(kind, "core" | "service") {
        step.mapped(
            &up,
            &format!("parts.{un}"),
            &format!("a unit of kind {kind}: a workload of kind service"),
        );
    } else {
        step.refuse(
            &up,
            "unit_kind",
            "only units of kind core and service map in this slice",
        );
    }
    if u.get("schedule").is_some_and(|x| !x.is_null()) {
        step.refuse(
            &format!("{up}.schedule"),
            "schedule_unsupported",
            "no mapping in this slice",
        );
    }
    w.insert(s("replicas"), at(u, &["replicas"]).cloned().unwrap_or(n(1)));

    match image(b, u) {
        Ok((r, note)) => {
            let (r, note) = match tagged(b, &r) {
                Some(t) => (t, format!("{note}; the tag from the runtime's `tag` field")),
                None => (r, note.to_owned()),
            };
            w.insert(s("image"), s(&r));
            step.mapped(
                &format!("{up}.code.runtime"),
                &format!("parts.{un}.image"),
                &note,
            );
        }
        Err(note) => step.refuse(
            &format!("{up}.code.runtime"),
            "runtime_digest_missing",
            &note,
        ),
    }

    let cp = format!("{up}.claims");
    let mut claims = Mapping::new();
    for k in ["cpu_millis", "memory_mib"] {
        if let Some(x) = at(u, &["claims", k]) {
            claims.insert(s(k), x.clone());
        }
    }
    w.insert(s("claims"), Value::Mapping(claims));
    step.mapped(&cp, &format!("parts.{un}.claims"), "cpu and memory");
    if at(u, &["claims", "accelerators"])
        .and_then(Value::as_u64)
        .unwrap_or(0)
        > 0
    {
        step.refuse(
            &format!("{cp}.accelerators"),
            "accelerators_unsupported",
            "no mapping in this slice",
        );
    }

    let need = str_at(u, &["isolation"]).unwrap_or("none");
    let ip = format!("{up}.isolation");
    match (level(need), level(given)) {
        (Some(a), Some(g)) if a <= g => step.mapped(
            &ip,
            &format!("parts.{un}.isolation"),
            &format!("the least level the unit's parts need ({need}); the target gives {given}"),
        ),
        (Some(_), Some(_)) => step.refuse(
            &ip,
            "isolation_unmet",
            &format!("the unit needs {need}; the target gives {given}"),
        ),
        _ => step.refuse(
            &ip,
            "isolation_unknown",
            &format!("known levels: {}", LEVELS.join(", ")),
        ),
    }
    w.insert(s("isolation"), s(need));
    if isolated {
        w.insert(s("network"), s("isolated"));
    }

    let served = served.cloned().unwrap_or_default();
    if !served.is_empty() {
        w.insert(s("ports"), list(served));
    }

    let mut checks = Mapping::new();
    for (cn, c) in entries(u.get("checks")) {
        let obj = format!("{up}.checks.{cn}");
        let mut m = Mapping::new();
        match (str_at(c, &["kind"]), command(c)) {
            (Some("http"), _) => {
                m.insert(s("kind"), s("http"));
                if let Some(p) = c.get("path") {
                    m.insert(s("path"), p.clone());
                }
            }
            (Some("exec" | "command"), Some(cmd)) => {
                m.insert(s("kind"), s("exec"));
                m.insert(s("command"), cmd);
            }
            (Some("exec" | "command"), None) => {
                step.refuse(
                    &obj,
                    "check_form",
                    "an exec check needs `command`, a list of words or one string",
                );
                continue;
            }
            _ => {
                step.refuse(
                    &obj,
                    "check_kind",
                    "known check kinds: http, exec (command)",
                );
                continue;
            }
        }
        if let Some(p) = c.get("port") {
            if p.as_u64().is_none() {
                step.refuse(&obj, "check_form", "a check's port is an integer");
                continue;
            }
            m.insert(s("port"), p.clone());
        }
        checks.insert(s(cn), Value::Mapping(m));
        let note = if c.get("port").is_some() {
            "probe target: the check's own port"
        } else {
            "the check names no port"
        };
        step.mapped(&obj, &format!("parts.{un}.checks.{cn}"), note);
    }
    w.insert(s("checks"), Value::Mapping(checks));

    for (i, p) in seq(u.get("ports")).iter().enumerate() {
        let port = str_at(p, &["port"]).unwrap_or("");
        step.loss(
            &format!("{up}.ports[{i}]"),
            None,
            &format!("{port}: a protocol port; the protocol stays in the package, no construct in this slice"),
        );
    }

    let mut names = Vec::new();
    let items = seq(u.get("secrets"));
    if items.is_empty() {
        step.mapped(
            &format!("{up}.secrets"),
            "",
            "none declared; nothing granted",
        );
    }
    for (i, x) in items.iter().enumerate() {
        let obj = format!("{up}.secrets[{i}]");
        match text(x).or_else(|| str_at(x, &["name"]).map(Into::into)) {
            Some(v) => {
                step.mapped(
                    &obj,
                    &format!("parts.{un}.secrets"),
                    "by name, never a value",
                );
                names.push(s(&v));
            }
            None => step.refuse(
                &obj,
                "secrets_form",
                "an entry that is neither a name nor has one",
            ),
        }
    }
    w.insert(s("secrets"), list(names));
    w.insert(s("egress"), list(egress(step, un, u, crossings)));
    if seq(u.get("roles")).is_empty() {
        step.mapped(&format!("{up}.roles"), "", "none declared; nothing granted");
    }
    for (i, _) in seq(u.get("roles")).iter().enumerate() {
        step.refuse(
            &format!("{up}.roles[{i}]"),
            "role_unknown",
            "no role is accepted in this slice",
        );
    }
    w.insert(s("source"), source(digest, &up));
    Value::Mapping(w)
}

/// The command of an exec check: a list of words, or one string split at white space.
fn command(c: &Value) -> Option<Value> {
    let words: Vec<Value> = match c.get("command")? {
        Value::String(x) => x.split_whitespace().map(s).collect(),
        Value::Sequence(xs) => xs
            .iter()
            .map(|x| x.as_str().map(s))
            .collect::<Option<_>>()?,
        _ => return None,
    };
    (!words.is_empty()).then_some(list(words))
}

/// A unit's egress destinations. An entry is a plain name, or an object: with `unit` and
/// `transport` it crosses to another unit of the bundle (a link, pushed to `crossings`, no
/// egress); else its destination is its `name`, or its `to` when it is `external: true`. The
/// object keeps `carries` and `link` as provenance.
fn egress(step: &mut Step, un: &str, u: &Value, crossings: &mut Vec<Value>) -> Vec<Value> {
    let up = format!("units.{un}");
    let items = seq(u.get("egress"));
    if items.is_empty() {
        step.mapped(
            &format!("{up}.egress"),
            "",
            "none declared; nothing granted",
        );
    }
    let to = format!("parts.{un}.egress");
    let mut out = Vec::new();
    for (i, x) in items.iter().enumerate() {
        let obj = format!("{up}.egress[{i}]");
        if let Value::String(name) = x {
            step.mapped(&obj, &to, "a destination by name");
            out.push(s(name));
            continue;
        }
        let field = |k: &str| str_at(x, &[k]);
        if let (Some(unit), Some(transport)) = (field("unit"), field("transport")) {
            let mut c = Mapping::new();
            c.insert(s("object"), s(&obj));
            c.insert(s("from"), s(un));
            c.insert(s("unit"), s(unit));
            c.insert(s("transport"), s(transport));
            for k in ["link", "carries"] {
                if let Some(v) = field(k) {
                    c.insert(s(k), s(v));
                }
            }
            crossings.push(Value::Mapping(c));
            continue;
        }
        let external = x.get("external").and_then(Value::as_bool) == Some(true);
        let name = field("name").or(field("to").filter(|_| external));
        let Some(name) = name else {
            step.refuse(
                &obj,
                "egress_form",
                "an egress entry is a name, an object with `name`, an object with `to` and `external: true`, or one with `unit` and `transport`",
            );
            continue;
        };
        let mut d = Mapping::new();
        d.insert(s("name"), s(name));
        for k in ["to", "carries", "link"] {
            if let Some(v) = field(k) {
                d.insert(s(k), s(v));
            }
        }
        for k in ["named", "unresolved"] {
            if let Some(v) = x.get(k).filter(|v| v.is_bool()) {
                d.insert(s(k), v.clone());
            }
        }
        let note = match x.get("address") {
            Some(a) => {
                d.insert(s("address"), a.clone());
                "a destination by name, with its address; carries and link kept as provenance"
            }
            None => "a destination by name; carries and link kept as provenance",
        };
        step.mapped(&obj, &to, note);
        out.push(Value::Mapping(d));
    }
    out
}

/// The image reference with the tag of a `tag` field beside the runtime's image and digest (in
/// `runtimes.<digest>`, else in the binding's runtime of that digest), when the reference names
/// no tag of its own.
fn tagged(b: &Value, image: &str) -> Option<String> {
    let (name, tag, digest) = crate::generate::split_image(image);
    let digest = digest?;
    if tag.is_some() {
        return None;
    }
    let field = str_at(b, &["runtimes", digest, "tag"]).or_else(|| {
        entries(at(b, &["binding", "document", "runtimes"]))
            .into_iter()
            .find(|(_, r)| str_at(r, &["digest"]) == Some(digest))
            .and_then(|(_, r)| str_at(r, &["tag"]))
    })?;
    Some(format!("{name}:{field}@{digest}"))
}

/// The image of a unit as `name[:tag]@sha256:<digest>`: from the unit's code when it names one, or from
/// the bundle's `runtimes` entry keyed by the unit's digest.
fn image(b: &Value, u: &Value) -> Result<(String, &'static str), String> {
    let code = str_at(u, &["code", "runtime"]).ok_or("the unit names no code.runtime")?;
    if let Some((_, d)) = code.split_once('@') {
        return if d.starts_with("sha256:") {
            Ok((
                code.to_owned(),
                "the unit's code names the image with its digest",
            ))
        } else {
            Err("code.runtime names an image without a sha256 digest".into())
        };
    }
    if !code.starts_with("sha256:") {
        return Err("code.runtime is neither name@sha256:<digest> nor a digest".into());
    }
    let r = at(b, &["runtimes", code]).ok_or("no runtimes entry for the unit's digest")?;
    let image = str_at(r, &["image"]).ok_or("the runtime names no image")?;
    match image.split_once('@') {
        Some((_, d)) if d == code => Ok((
            image.to_owned(),
            "runtimes.<digest>.image names the image with its digest",
        )),
        Some(_) => Err("the runtime's image digest differs from the unit's".into()),
        None => Ok((
            format!("{image}@{code}"),
            "image name from runtimes.<digest>.image, digest from code.runtime",
        )),
    }
}
