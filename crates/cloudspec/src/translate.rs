//! Inbound translator: `agenticspec-deployment/1` to `cloudspec-architecture/1`.
//!
//! What this slice maps: units of kind `core` and `service` to `workloads` parts of kind
//! `service`; a unit's per-instance volume claims to `resources` parts of kind `volume` with
//! `per`; external principals to `actors` parts; links and border as they are; the binding's name
//! to the one `scope` part. Served ports come only from the bundle's `ingress` (an entry with
//! `port` and `unit` or `part`) and probe targets only from a check's own `port`; an `address` on
//! a part is never read as a port. Everything else is listed in the coverage report as mapped with
//! loss or refused by name.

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
const MEMBERS: [&str; 13] = [
    "format",
    "generator",
    "architecture",
    "nested",
    "contract",
    "binding",
    "packing",
    "units",
    "ingress",
    "requirements",
    "agents",
    "runtimes",
    "digest",
];

/// Fields of an architecture part this translator reads.
const PART_FIELDS: [&str; 4] = ["block", "kind", "per", "sharing"];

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

    // Served ports, from the ingress member only.
    let mut served: BTreeMap<String, Vec<u64>> = BTreeMap::new();
    let ingress = seq(b.get("ingress"));
    if ingress.is_empty() {
        step.mapped("ingress", "", "none declared: no served port, no Service");
    }
    for (i, e) in ingress.iter().enumerate() {
        let obj = format!("ingress[{i}]");
        let target = str_at(e, &["unit"]).or_else(|| str_at(e, &["part"]));
        match (target, at(e, &["port"]).and_then(Value::as_u64)) {
            (Some(t), Some(port)) => {
                served.entry(t.to_owned()).or_default().push(port);
                step.mapped(
                    &obj,
                    &format!("parts.{t}.ports"),
                    "a served port of the part",
                );
            }
            _ => step.refuse(
                &obj,
                "ingress_form",
                "an ingress entry needs `port` and `unit` or `part`",
            ),
        }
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
    let external: BTreeSet<&str> = seq(at(b, &["packing", "document", "external"]))
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let given = str_at(binding, &["target", "isolation"]).unwrap_or("none");

    for (pn, p) in &arch_parts {
        let pp = format!("architecture.document.parts.{pn}");
        for (k, _) in entries(Some(p)) {
            if k == "address" {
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
                let w = workload(&mut step, b, digest, scope, given, u, served.get(*pn));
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
                v.insert(s("source"), source(digest, &pp));
                parts.insert(s(pn), Value::Mapping(v));
                step.mapped(
                    &pp,
                    &format!("parts.{pn}"),
                    "a volume, one per instance of its unit",
                );
                step.mapped(&cp, &format!("parts.{pn}"), "size and access of the volume");
            }
            None if external.contains(pn) && str_at(p, &["block"]) == Some("principal") => {
                let mut a = Mapping::new();
                a.insert(s("block"), s("actors"));
                if let Some(k) = p.get("kind") {
                    a.insert(s("kind"), k.clone());
                }
                a.insert(s("external"), Value::Bool(true));
                a.insert(s("source"), source(digest, &pp));
                parts.insert(s(pn), Value::Mapping(a));
                step.mapped(
                    &pp,
                    &format!("parts.{pn}"),
                    "an external principal: an actor",
                );
            }
            None => step.refuse(
                &pp,
                "part_unpacked",
                "a part in no unit that is not an external principal",
            ),
        }
    }

    let mut links = Vec::new();
    for (i, l) in seq(doc.get("links")).iter().enumerate() {
        let lp = format!("architecture.document.links[{i}]");
        let field = |k: &str| at(l, &[k]).cloned().unwrap_or(Value::Null);
        links.push(map([
            ("from", field("from")),
            ("to", field("to")),
            ("carries", field("carries")),
            ("source", source(digest, &lp)),
        ]));
        step.mapped(&lp, &format!("links[{i}]"), "");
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
        "units and external principals, read through units[] and the parts",
    );
    step.mapped(
        "binding.document.target.isolation",
        "",
        "what the target gives; each unit's isolation (what its parts need) is checked against it",
    );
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

/// One unit as a `workloads` part; the entries of the unit go to `step`.
fn workload(
    step: &mut Step,
    b: &Value,
    digest: &str,
    scope: &str,
    given: &str,
    u: &Value,
    served: Option<&Vec<u64>>,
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
            w.insert(s("image"), s(&r));
            step.mapped(
                &format!("{up}.code.runtime"),
                &format!("parts.{un}.image"),
                note,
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

    let served = served.cloned().unwrap_or_default();
    if !served.is_empty() {
        w.insert(s("ports"), list(served.iter().map(|p| n(*p)).collect()));
    }

    let mut checks = Mapping::new();
    for (cn, c) in entries(u.get("checks")) {
        let obj = format!("{up}.checks.{cn}");
        if str_at(c, &["kind"]) != Some("http") {
            step.refuse(&obj, "check_kind", "only http checks map in this slice");
            continue;
        }
        let mut m = Mapping::new();
        m.insert(s("kind"), s("http"));
        if let Some(p) = c.get("path") {
            m.insert(s("path"), p.clone());
        }
        if let Some(p) = c.get("port") {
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

    for (key, field) in [("secrets", "secrets"), ("egress", "egress")] {
        let mut names = Vec::new();
        let items = seq(u.get(key));
        if items.is_empty() {
            step.mapped(&format!("{up}.{key}"), "", "none declared; nothing granted");
        }
        for (i, x) in items.iter().enumerate() {
            let obj = format!("{up}.{key}[{i}]");
            match text(x).or_else(|| str_at(x, &["name"]).map(Into::into)) {
                Some(v) => {
                    step.mapped(
                        &obj,
                        &format!("parts.{un}.{field}"),
                        "by name, never a value",
                    );
                    names.push(crate::yaml::s(&v));
                }
                None => step.refuse(
                    &obj,
                    &format!("{key}_form"),
                    "an entry that is neither a name nor has one",
                ),
            }
        }
        w.insert(s(field), list(names));
    }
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

/// The image of a unit as `name@sha256:<digest>`: from the unit's code when it names one, or from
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
