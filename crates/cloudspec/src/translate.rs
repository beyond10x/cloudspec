//! Inbound translator: `agenticspec-deployment/1` to `cloudspec-architecture/1`.
//!
//! Unit kinds, check kinds and roles are decided by the accepted list (`translation/accepts.yaml`,
//! [`crate::accepts`]). What this slice maps: units of kind `core` and `service` to `workloads`
//! parts of kind `service`; units of kind `agent` to `workloads` parts of kind `agent` that stay
//! agents: a `shape` (the unit's `shape` `service`, `job` or `scheduled` mapped by the list,
//! default `service`; `scheduled`, or a `schedule` alone as older bundles write it, gives `schedule`
//! with the cron rule as `calendar`) and a `package` of the agent document by digest (`code.agents`;
//! its exact bytes from `agents.<digest>.content_base64`, refused as `agent_digest_mismatch` when
//! their sha256 is not the digest, else its `document`) and the runtime (`code.role`, bound at
//! generation, or an image
//! by digest); a check of kind `role` as `{kind: role, role, step}`; the role `model-route:<name>`
//! to a contract need `{contract: model_endpoint, route: <name>}` in `needs`; a role not on the
//! list is refused (`role_unknown`); a unit's per-instance volume claims to `resources` parts of kind `volume` with
//! `per` and `mount`; any other part a unit packs to that unit's workload, with loss; parts listed
//! in `packing.document.external` (`{part, kind, reach}`, `kind` the part's block), else in the
//! bundle's `external`, else the older names of `packing.document.external`, to external parts,
//! never deployed (a principal to an `actors` part, any other part keeping its block, with its
//! `reach`); links and border as they are, an egress entry that crosses to another unit as a link
//! with `protocol`; the binding's name to the one `scope` part. Served ports come only from the
//! bundle's `ingress` (an entry with `port`, `unit` or `part`, and `bind`; in the newer format one
//! entry per export with `ingress` and `protocol`, which name the port) and probe targets only from
//! a check's own `port`; an `address` on a part is never read as a port. An egress entry keeps
//! `named`, `unresolved` and its `address`; `network: isolated` on a unit, or on one of its parts
//! in the binding or the architecture, marks the unit's workload. Everything else is listed in the
//! coverage report as mapped with loss or refused by name.
//!
//! Two bundle formats: the older one (agenticspec c619edd) and the newer one (batch 2), told apart
//! by [`newer`]. In the newer format an ingress entry with no `bind` is bound to loopback, with no
//! `unit` it is the core unit's, with no `part` the control part's, a unit need not be named after
//! a part, and a volume claim needs `mount`. In the older format a missing bind is every address and
//! a volume is mounted at its part name.

use std::collections::{BTreeMap, BTreeSet};

use serde_norway::{Mapping, Value};

use crate::accepts;
use crate::cover::Step;
use crate::yaml::{at, entries, list, map, n, seq, str_at, text};

pub const FORMAT: &str = "agenticspec-deployment/1";

/// The name of this translator in `translation/accepts.yaml`.
const TRANSLATOR: &str = "agenticspec";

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

/// Fields of the architecture document and of a link this translator reads.
const DOC_FIELDS: [&str; 6] = [
    "format",
    "architecture",
    "summary",
    "parts",
    "links",
    "border",
];
const LINK_FIELDS: [&str; 3] = ["from", "to", "carries"];

/// The part of the core unit an ingress entry of the newer format names when it names none.
const CONTROL: &str = "control";

/// Whether the bundle is of the newer format (agenticspec batch 2), and the marker that says so: a
/// volume claim with `mount`, an object in `packing.document.external`, or an ingress entry with
/// `ingress` (one entry per export). `None`: the older format (agenticspec c619edd).
pub fn newer(b: &Value) -> Option<&'static str> {
    let units = seq(b.get("units"));
    if units.iter().any(|u| {
        seq(at(u, &["claims", "volumes"]))
            .iter()
            .any(|v| v.get("mount").is_some())
    }) {
        return Some("a volume claim with `mount`");
    }
    if seq(at(b, &["packing", "document", "external"]))
        .iter()
        .any(Value::is_mapping)
    {
        return Some("an object in packing.document.external");
    }
    if seq(b.get("ingress"))
        .iter()
        .any(|e| e.get("ingress").is_some())
    {
        return Some("an ingress entry with `ingress`");
    }
    None
}

/// One served port of a unit while the ingress entries are read: the bind and every
/// `(ingress, protocol)` pair the entries on it name.
struct Served {
    port: u64,
    loopback: bool,
    exports: Vec<(Option<String>, Option<String>)>,
}

impl Served {
    /// The port as written in `ports`: a number when it is bound to every address and has no
    /// name; else `{port, bind, name, protocol}`. The name is the one protocol on the port, else
    /// the one ingress all its protocols belong to; `protocol` is written when there is one.
    fn value(&self) -> Value {
        let protocols: BTreeSet<&str> = self
            .exports
            .iter()
            .filter_map(|(_, p)| p.as_deref())
            .collect();
        let ingresses: BTreeSet<&str> = self
            .exports
            .iter()
            .filter_map(|(i, _)| i.as_deref())
            .collect();
        let protocol = (protocols.len() == 1)
            .then(|| protocols.iter().next().copied())
            .flatten();
        let name = protocol.or_else(|| {
            (ingresses.len() == 1 && self.exports.iter().all(|(i, _)| i.is_some()))
                .then(|| ingresses.iter().next().copied())
                .flatten()
        });
        if !self.loopback && name.is_none() {
            return n(self.port);
        }
        let mut m = Mapping::new();
        m.insert(s("port"), n(self.port));
        m.insert(s("bind"), s(if self.loopback { "loopback" } else { "all" }));
        if let Some(x) = name {
            m.insert(s("name"), s(x));
        }
        if let Some(x) = protocol {
            m.insert(s("protocol"), s(x));
        }
        Value::Mapping(m)
    }
}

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

    let newer = newer(b);
    for k in entries(Some(doc)).into_iter().map(|(k, _)| k) {
        if !DOC_FIELDS.contains(&k) {
            step.loss(
                &format!("architecture.document.{k}"),
                None,
                "an architecture field this translator does not read",
            );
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
    let core = units
        .iter()
        .find(|u| str_at(u, &["kind"]) == Some("core"))
        .and_then(|u| str_at(u, &["name"]));

    // Served ports, from the ingress member only, one entry per unit, port and bind.
    let mut served: BTreeMap<String, Vec<Served>> = BTreeMap::new();
    let ingress = seq(b.get("ingress"));
    if ingress.is_empty() {
        step.mapped("ingress", "", "none declared: no served port, no Service");
    }
    for (i, e) in ingress.iter().enumerate() {
        let obj = format!("ingress[{i}]");
        let port = at(e, &["port"]).and_then(Value::as_u64);
        let mut defaults = String::new();
        let target = if newer.is_some() {
            let part = str_at(e, &["part"]);
            let unit = str_at(e, &["unit"])
                .or_else(|| {
                    part.and_then(|p| owner.get(p))
                        .and_then(|u| str_at(u, &["name"]))
                })
                .or_else(|| {
                    defaults.push_str("; no unit declared: the core unit");
                    core
                });
            if part.is_none() {
                defaults.push_str("; no part declared: the control part");
            }
            let part = part.unwrap_or(CONTROL);
            let packs = |u: &str| {
                if part == CONTROL {
                    Some(u) == core
                } else {
                    owner.get(part).and_then(|x| str_at(x, &["name"])) == Some(u)
                }
            };
            match unit {
                Some(u) if packs(u) => Some(u),
                _ => {
                    step.refuse(
                        &obj,
                        "ingress_target",
                        "the entry's part is not packed in its unit (the control part is the core unit's)",
                    );
                    continue;
                }
            }
        } else {
            str_at(e, &["unit"]).or_else(|| str_at(e, &["part"]))
        };
        let Some(t) = target else {
            step.refuse(
                &obj,
                "ingress_form",
                "an ingress entry needs an integer `port` and `unit` or `part`",
            );
            continue;
        };
        let to = format!("parts.{t}.ports");
        let mut older_default = false;
        let loopback = match (str_at(e, &["bind"]), e.get("bind"), newer) {
            (Some("all"), _, _) => false,
            (Some("loopback"), _, _) => true,
            (None, None, Some(marker)) => {
                defaults.push_str(&format!(
                    "; no bind declared: loopback, the default of the newer bundle format ({marker})"
                ));
                true
            }
            (None, None, None) => {
                older_default = true;
                false
            }
            _ => {
                step.refuse(&obj, "ingress_bind", "known binds: loopback, all");
                continue;
            }
        };
        let Some(port) = port else {
            if loopback && newer.is_some() {
                step.loss(
                    &obj,
                    None,
                    &format!("bound to loopback with no port: nothing served on the network, nothing written{defaults}"),
                );
            } else {
                step.refuse(
                    &obj,
                    "ingress_form",
                    "an ingress entry needs an integer `port` and `unit` or `part`",
                );
            }
            continue;
        };
        let what = if loopback {
            "bound to loopback: no Service"
        } else {
            "served on every address: a Service port"
        };
        let protocol = str_at(e, &["protocol"]).map(String::from);
        let named = protocol
            .as_deref()
            .map(|p| format!("; protocol {p}"))
            .unwrap_or_default();
        if older_default {
            step.loss(
                &obj,
                Some(&to),
                "no bind declared: every address, the default of the older bundle format; a Service port",
            );
        } else {
            step.mapped(&obj, &to, &format!("{what}{named}{defaults}"));
        }
        for k in ["audience", "authenticated"] {
            if e.get(k).is_some() {
                step.loss(
                    &format!("{obj}.{k}"),
                    None,
                    "no construct in this slice: the unit enforces it itself",
                );
            }
        }
        let list = served.entry(t.to_owned()).or_default();
        let export = (str_at(e, &["ingress"]).map(String::from), protocol);
        match list
            .iter_mut()
            .find(|x| x.port == port && x.loopback == loopback)
        {
            Some(x) => x.exports.push(export),
            None => list.push(Served {
                port,
                loopback,
                exports: vec![export],
            }),
        }
    }
    let served: BTreeMap<String, Vec<Value>> = served
        .into_iter()
        .map(|(t, xs)| (t, xs.iter().map(Served::value).collect()))
        .collect();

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
        if newer.is_none() && !arch_parts.iter().any(|(pn, _)| *pn == un) {
            step.refuse(
                &format!("units.{un}"),
                "unit_without_part",
                "the unit's name is no part of the architecture",
            );
        }
    }
    // External parts: `packing.document.external` (`{part, kind, reach}` each, or a part name in
    // the older form, no reach), else the bundle's `external`.
    let (ext_list, ext_base) = match at(b, &["packing", "document", "external"]) {
        Some(x) => (seq(Some(x)), "packing.document.external"),
        None => (seq(b.get("external")), "external"),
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
    // In the older format volumes are mounted at their part name.
    let old_mounts = newer.is_none();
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
                    step.loss(
                        &pp,
                        Some(&format!("parts.{un}")),
                        &format!("packed in unit {un}: runs inside its workload; the part's block has no construct of its own"),
                    );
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

    // In the newer format a unit need not be named after a part (the core unit holds the control
    // part): its workload takes the unit's name.
    for u in units.iter().filter(|_| newer.is_some()) {
        let un = str_at(u, &["name"]).unwrap_or("");
        if arch_parts.iter().any(|(pn, _)| *pn == un) {
            continue;
        }
        if un == scope {
            step.refuse(
                &format!("units.{un}"),
                "scope_name_taken",
                "the binding's name is also the name of a unit",
            );
            continue;
        }
        let w = workload(
            &mut step,
            b,
            digest,
            scope,
            given,
            u,
            served.get(un),
            isolated.contains(un),
            &mut crossings,
        );
        parts.insert(s(un), w);
    }

    // The architecture's links; a unit's egress entry that crosses to another unit gives its link
    // the transport as `protocol`, or a link of its own when the architecture has none like it.
    let mut links = Vec::new();
    let mut used = vec![false; crossings.len()];
    for (i, l) in seq(doc.get("links")).iter().enumerate() {
        let lp = format!("architecture.document.links[{i}]");
        let field = |k: &str| at(l, &[k]).cloned().unwrap_or(Value::Null);
        let mut m = Mapping::new();
        for k in LINK_FIELDS {
            m.insert(s(k), field(k));
        }
        for (k, _) in entries(Some(l)) {
            if !LINK_FIELDS.contains(&k) {
                step.loss(
                    &format!("{lp}.{k}"),
                    None,
                    "a link field this translator does not read",
                );
            }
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
                &runtime_note(rn, "read through the bundle's runtimes, keyed by digest"),
            );
        } else {
            step.refuse(&rp, "runtime_digest_missing", "a runtime without a digest");
        }
    }
    for (rk, r) in entries(b.get("runtimes")) {
        let rp = format!("runtimes.{rk}");
        let image = str_at(r, &["image"]).unwrap_or("");
        if image.contains("@sha256:")
            || rk.starts_with("sha256:")
            || str_at(r, &["digest"]).is_some_and(|d| d.starts_with("sha256:"))
        {
            step.mapped(
                &rp,
                "",
                &runtime_note(rk, "the image of the units whose code names this digest"),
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
    for (e, _) in entries(b.get("nested")) {
        step.refuse(
            &format!("nested.{e}"),
            "nested_unsupported",
            "no mapping in this slice",
        );
    }
    // An agent document is mapped through the agent units that name it.
    for (d, _) in entries(b.get("agents")) {
        let users: Vec<&str> = units
            .iter()
            .filter(|u| {
                accepts::unit_kind(TRANSLATOR, str_at(u, &["kind"]).unwrap_or("")).as_deref()
                    == Ok("agent")
            })
            .filter(|u| {
                seq(at(u, &["code", "agents"]))
                    .iter()
                    .any(|a| str_at(a, &["agent"]) == Some(d))
            })
            .filter_map(|u| str_at(u, &["name"]))
            .collect();
        match users.first() {
            Some(first) => step.mapped(
                &format!("agents.{d}"),
                &format!("parts.{first}.package.agent"),
                &format!(
                    "the agent document of the agent workload {}, delivered by digest",
                    users.join(", ")
                ),
            ),
            None => step.loss(
                &format!("agents.{d}"),
                None,
                "named by no agent unit: not deployed",
            ),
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

/// Whether a runtime key names a listed role that gives an agent workload its runtime.
fn runtime_role(key: &str) -> bool {
    accepts::role(key).is_some_and(|r| r.to == "package.runtime")
}

/// The coverage note of a runtimes entry: a role's runtime when its key is such a role, else
/// `other`.
fn runtime_note(key: &str, other: &str) -> String {
    if runtime_role(key) {
        format!("the runtime the bundle binds to role {key}; read by generate kubernetes, pulled by the target.images rules of every image")
    } else {
        other.to_owned()
    }
}

/// The runtime a bundle binds to a role: `runtimes.<role>` `{image, tag?, digest}`, else the
/// binding's `runtimes.<role>`, as `name[:tag]@sha256:<digest>`, with the member it came from.
/// `None` when neither names the role or the entry has no sha256 digest.
pub fn role_runtime<'a>(b: &'a Value, role: &str) -> Option<(String, &'static str, &'a Value)> {
    let (r, from) = at(b, &["runtimes", role])
        .map(|r| (r, "the bundle's runtimes"))
        .or_else(|| {
            at(b, &["binding", "document", "runtimes", role])
                .map(|r| (r, "the bundle's binding.document.runtimes"))
        })?;
    let (name, ref_tag, ref_digest) = crate::generate::split_image(str_at(r, &["image"])?);
    let digest = ref_digest
        .or_else(|| str_at(r, &["digest"]))
        .filter(|d| d.starts_with("sha256:"))?;
    let tag = ref_tag
        .or_else(|| str_at(r, &["tag"]))
        .map(|t| format!(":{t}"))
        .unwrap_or_default();
    Some((format!("{name}{tag}@{digest}"), from, r))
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
    // In `packing.document.external` an entry's `kind` is the part's block, not a kind.
    let entry_kind = e
        .and_then(|e| e.get("kind"))
        .filter(|_| !ep.starts_with("packing.document.external"));
    if let Some(k) = entry_kind.or_else(|| p.get("kind")) {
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

    let kind = str_at(u, &["kind"]).unwrap_or("");
    let wkind = match accepts::unit_kind(TRANSLATOR, kind) {
        Ok(k) => {
            step.mapped(
                &up,
                &format!("parts.{un}"),
                &format!("a unit of kind {kind}: a workload of kind {k}"),
            );
            k
        }
        Err((rule, note)) => {
            step.refuse(&up, &rule, &note);
            "service".into()
        }
    };
    let agent = wkind == "agent";
    w.insert(s("kind"), s(&wkind));
    if agent {
        shape(step, u, &up, un, &mut w);
    }
    w.insert(s("in"), s(scope));
    if !agent && u.get("schedule").is_some_and(|x| !x.is_null()) {
        step.refuse(
            &format!("{up}.schedule"),
            "schedule_unsupported",
            "no mapping in this slice: only an agent unit takes the shape schedule",
        );
    }
    w.insert(s("replicas"), at(u, &["replicas"]).cloned().unwrap_or(n(1)));

    if agent {
        package(step, b, u, &up, un, &mut w);
    } else {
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
        let listed = str_at(c, &["kind"]).and_then(|k| accepts::check_kind(TRANSLATOR, k));
        if listed == Some("role") {
            let role = str_at(c, &["role"]);
            let check_step = str_at(c, &["step"]);
            match (role, check_step, role.and_then(accepts::role)) {
                (Some(r), Some(st), Some(_)) => {
                    m.insert(s("kind"), s("role"));
                    m.insert(s("role"), s(r));
                    m.insert(s("step"), s(st));
                    checks.insert(s(cn), Value::Mapping(m));
                    step.mapped(
                        &obj,
                        &format!("parts.{un}.checks.{cn}"),
                        &format!("the check the runtime bound to role {r} declares as step {st}; resolved from the binding at generation"),
                    );
                }
                (Some(_), Some(_), None) => step.refuse(
                    &obj,
                    "role_unknown",
                    "the check names a role not on translation/accepts.yaml",
                ),
                _ => step.refuse(&obj, "check_form", "a role check needs `role` and `step`"),
            }
            continue;
        }
        match (listed, command(c)) {
            (Some("http"), _) => {
                m.insert(s("kind"), s("http"));
                if let Some(p) = c.get("path") {
                    m.insert(s("path"), p.clone());
                }
            }
            (Some("exec"), Some(cmd)) => {
                m.insert(s("kind"), s("exec"));
                m.insert(s("command"), cmd);
            }
            (Some("exec"), None) => {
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
                    &format!(
                        "known check kinds (translation/accepts.yaml): {}",
                        accepts::check_kinds(TRANSLATOR).join(", ")
                    ),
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
    let mut needs = Vec::new();
    for (i, r) in seq(u.get("roles")).iter().enumerate() {
        let obj = format!("{up}.roles[{i}]");
        let name = r.as_str().unwrap_or("");
        let Some(role) = accepts::role(name) else {
            step.refuse(
                &obj,
                "role_unknown",
                "a role not on translation/accepts.yaml",
            );
            continue;
        };
        if !role.kinds.is_empty() && !role.kinds.contains(&wkind) {
            step.refuse(
                &obj,
                "role_kind",
                &format!(
                    "role {} is for workloads of kind {}; this unit is a workload of kind {wkind}",
                    role.listed,
                    role.kinds.join(", ")
                ),
            );
            continue;
        }
        match (role.to.as_str(), &role.contract, &role.arg_field, &role.arg) {
            ("needs", Some(contract), Some(field), Some(arg)) => {
                let to = format!("parts.{un}.needs[{}]", needs.len());
                needs.push(map([("contract", s(contract)), (field.as_str(), s(arg))]));
                step.mapped(
                    &obj,
                    &to,
                    &format!(
                        "a contract need on {contract} with {field} {arg}; unbound until a binding names an engine; grants: {}",
                        role.grants
                    ),
                );
            }
            ("", ..) => step.loss(
                &obj,
                None,
                &format!(
                    "on the accepted list, no construct in this slice; grants: {}",
                    role.grants
                ),
            ),
            (to, ..) => step.mapped(
                &obj,
                &format!("parts.{un}.{to}"),
                &format!("grants: {}", role.grants),
            ),
        }
    }
    if !needs.is_empty() {
        w.insert(s("needs"), list(needs));
    }
    w.insert(s("source"), source(digest, &up));
    Value::Mapping(w)
}

/// The shape of an agent workload: `schedule` (with the unit's `schedule` as calendar) when the
/// unit has one, else the unit's `shape` when it is one of the agent kind's shapes, else `service`
/// (a persistent agent).
fn shape(step: &mut Step, u: &Value, up: &str, un: &str, w: &mut Mapping) {
    let to = format!("parts.{un}.shape");
    let schedule = u
        .get("schedule")
        .filter(|x| !x.is_null())
        .map(|x| text(x).unwrap_or_default());
    let shape = str_at(u, &["shape"]);
    let mapped = shape.map(|x| accepts::unit_shape(TRANSLATOR, x));
    match (shape, mapped, schedule) {
        (_, Some(None), _) => step.refuse(
            &format!("{up}.shape"),
            "shape_unknown",
            &format!(
                "unit shapes (translation/accepts.yaml): {}",
                accepts::unit_shapes(TRANSLATOR).join(", ")
            ),
        ),
        (_, None | Some(Some("schedule")), Some(cal)) if !cal.trim().is_empty() => {
            w.insert(s("shape"), s("schedule"));
            w.insert(s("calendar"), s(&cal));
            let note = if shape.is_some() {
                "shape scheduled: a job started on the unit's `schedule` (cron)"
            } else {
                "no shape, a `schedule` (cron): shape scheduled, as older bundles mean it"
            };
            step.mapped(&format!("{up}.schedule"), &to, note);
        }
        (_, _, Some(_)) => step.refuse(
            &format!("{up}.schedule"),
            "shape_form",
            "a schedule is a non-empty cron rule on a unit of shape scheduled or of no shape",
        ),
        (_, Some(Some("schedule")), None) => step.refuse(
            &format!("{up}.shape"),
            "shape_form",
            "shape scheduled needs the unit's `schedule`, a cron rule",
        ),
        (Some(x), Some(Some(to_shape)), None) => {
            w.insert(s("shape"), s(to_shape));
            step.mapped(
                &format!("{up}.shape"),
                &to,
                &format!("the unit's shape {x}"),
            );
        }
        _ => {
            w.insert(s("shape"), s("service"));
            step.mapped(
                &format!("{up}.shape"),
                &to,
                "none declared and no schedule: a persistent agent, shape service",
            );
        }
    }
}

/// The package of an agent workload: the agent document by digest (`code.agents`, one entry, its
/// document from the bundle's `agents.<digest>`) and the runtime: by role (`code.role`, bound at
/// generation) or by image digest (`code.runtime`).
fn package(step: &mut Step, b: &Value, u: &Value, up: &str, un: &str, w: &mut Mapping) {
    let mut pkg = Mapping::new();
    let agents = seq(at(u, &["code", "agents"]));
    let ap = format!("{up}.code.agents");
    match agents {
        [one] => {
            let d = str_at(one, &["agent"]).unwrap_or("");
            let doc = at(b, &["agents", d, "document"]);
            let content = str_at(b, &["agents", d, "content_base64"]);
            let obj = format!("{ap}[0]");
            let to = format!("parts.{un}.package.agent");
            let part = str_at(one, &["part"])
                .map(|p| format!("; the agent of part {p}"))
                .unwrap_or_default();
            match (doc, content) {
                _ if !d.starts_with("sha256:") => step.refuse(
                    &obj,
                    "agent_digest_missing",
                    "an agent document is named by its sha256 digest",
                ),
                (_, Some(c)) => match crate::yaml::base64_decode(c) {
                    None => step.refuse(
                        &obj,
                        "agent_content_form",
                        "agents.<digest>.content_base64 is not standard base64",
                    ),
                    Some(bytes) if crate::yaml::sha256(&bytes) != d => step.refuse(
                        &obj,
                        "agent_digest_mismatch",
                        "the sha256 of the decoded content_base64 differs from the agent's digest",
                    ),
                    Some(_) => {
                        pkg.insert(
                            s("agent"),
                            map([("digest", s(d)), ("content_base64", s(c))]),
                        );
                        step.mapped(
                            &obj,
                            &to,
                            &format!("the agent document's exact bytes (agents.<digest>.content_base64), their sha256 equal to the digest{part}"),
                        );
                    }
                },
                (None, None) => step.refuse(
                    &obj,
                    "agent_document_missing",
                    "no agents entry with a document or content_base64 for the digest",
                ),
                (Some(doc), None) => {
                    pkg.insert(
                        s("agent"),
                        map([("digest", s(d)), ("document", doc.clone())]),
                    );
                    step.mapped(
                        &obj,
                        &to,
                        &format!("the agent document by digest, from agents.<digest>.document (no content_base64){part}"),
                    );
                }
            }
        }
        [] => step.refuse(
            &ap,
            "agent_document_missing",
            "an agent unit names no agent document",
        ),
        _ => step.refuse(
            &ap,
            "agents_per_unit",
            "one agent document per agent unit in this slice",
        ),
    }
    let rto = format!("parts.{un}.package.runtime");
    match (
        str_at(u, &["code", "role"]),
        u.get("code").and_then(|c| c.get("runtime")),
    ) {
        (Some(r), _) => match accepts::role(r) {
            Some(role) if role.to == "package.runtime" => {
                pkg.insert(s("runtime"), map([("role", s(r))]));
                step.mapped(
                    &format!("{up}.code.role"),
                    &rto,
                    &format!(
                        "the runtime is the one bound to role {r} at generation; grants: {}",
                        role.grants
                    ),
                );
            }
            Some(_) => step.refuse(
                &format!("{up}.code.role"),
                "role_kind",
                "a role that names no runtime",
            ),
            None => step.refuse(
                &format!("{up}.code.role"),
                "role_unknown",
                "a role not on translation/accepts.yaml",
            ),
        },
        (None, Some(_)) => match image(b, u) {
            Ok((r, note)) => {
                pkg.insert(s("runtime"), map([("image", s(&r))]));
                step.mapped(&format!("{up}.code.runtime"), &rto, note);
            }
            Err(note) => step.refuse(
                &format!("{up}.code.runtime"),
                "runtime_digest_missing",
                &note,
            ),
        },
        (None, None) => step.refuse(
            &format!("{up}.code.runtime"),
            "runtime_digest_missing",
            "an agent unit names neither code.role nor code.runtime",
        ),
    }
    w.insert(s("package"), Value::Mapping(pkg));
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
    let field = runtime(b, digest)
        .and_then(|r| str_at(r, &["tag"]))
        .or_else(|| {
            entries(at(b, &["binding", "document", "runtimes"]))
                .into_iter()
                .find(|(_, r)| str_at(r, &["digest"]) == Some(digest))
                .and_then(|(_, r)| str_at(r, &["tag"]))
        })?;
    Some(format!("{name}:{field}@{digest}"))
}

/// The bundle's `runtimes` entry of a digest: keyed by it, or (a local runtime `{image, tag,
/// digest}` keyed by its name) whose `digest` is it.
fn runtime<'a>(b: &'a Value, digest: &str) -> Option<&'a Value> {
    at(b, &["runtimes", digest]).or_else(|| {
        entries(b.get("runtimes"))
            .into_iter()
            .find(|(_, r)| str_at(r, &["digest"]) == Some(digest))
            .map(|(_, r)| r)
    })
}

/// The image of a unit as `name[:tag]@sha256:<digest>`: from the unit's code when it names one, or from
/// the bundle's `runtimes` entry of the unit's digest.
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
    let r = runtime(b, code).ok_or("no runtimes entry for the unit's digest")?;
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
