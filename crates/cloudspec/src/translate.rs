//! Inbound translator: `agenticspec-deployment/1` to `cloudspec-architecture/2`.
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
//! by digest); a check of kind `role` as `{kind: role, role, step}`, one of kind `tcp` as `{kind:
//! tcp, port}` (a `path` or `command` on it refused, `check_form`); the role `model-route:<name>`
//! to a contract need `{contract: model_endpoint, route: <name>}` in `needs`; a role not on the
//! list is refused (`role_unknown`); every volume claim of a unit to a `resources` part of kind
//! `volume` with `mount`, `per` the unit's workload for `per_instance: true` and `in` it, one
//! volume every instance mounts, for `per_instance: false` (its `writers`, parts the unit packs,
//! noted), named after the part the claim names or else after the claim; any other part a unit
//! packs to that unit's workload, with loss; parts listed
//! in `packing.document.external` (`{part, kind, reach}`, `kind` the part's block), else in the
//! bundle's `external`, else the older names of `packing.document.external`, to external parts,
//! never deployed (a principal to an `actors` part, any other part keeping its block, with its
//! `reach`); links and border as they are, but that a part packed in a unit not named after it is
//! named by that unit (on a link, and on the border once, with loss), a link between two parts of
//! one unit stays inside it, and two links that meet once so named are merged into the first,
//! whichever of them moved (two the document declares alike stay, and the check refuses them); an
//! egress entry that crosses to another unit as a link with `protocol`; the binding's name to the one `scope` part. Served ports come only from the
//! bundle's `ingress` (an entry with `port`, `unit` or `part`, and `bind`; in the newer format one
//! entry per export with `ingress` and `protocol`, which name the port) and probe targets only from
//! a check's own `port`; an `address` on a part is never read as a port. An egress entry keeps
//! `named`, `unresolved` and its `address`; `network: isolated` on a unit, or on one of its parts
//! in the binding or the architecture, marks the unit's workload. Everything else is listed in the
//! coverage report as mapped with loss or refused by name. A unit's `claims.accelerators` above 0
//! maps onto its workload's `devices` as `[{kind: accelerator, count}]` when the workload is a
//! service; on an agent or a frontend, which hold no devices, it is listed as not expressed with
//! a reason naming the kind, the workload written with its other claims
//! (`story:coverage-not-expressed`).
//!
//! A unit with static code (`code: {kind: static, archive, digest}`) and a role whose `to` is
//! frontend is a `frontend` workload: package `web_bundle`, its one ingress entry as `route`, its
//! `upstream` as a `forward` and a `use` port; a UI unit with no ingress entry (it serves no
//! export) is served on the port `binding.document.ui.<key>.port` gives it, `<key>` from its
//! role's `ui.key`. A core or service unit's image is its own `code.runtime`; the binding's
//! `packing.units[].image` or `parts.<part>.image` it came from is listed as that image's source,
//! and refused (`unit_image_mismatch`) when its digest differs. A unit whose code names a role that
//! maps to the image (`model-server`) and no `code.runtime` runs the image the bundle binds to
//! that role ([`role_runtime`]), refused without one (`role_runtime_unbound`). A scheduled unit's `schedule` is its cron rule; a
//! `clock` without one is refused (`schedule_not_cron`). The older runtime key `runtimes.agent` is
//! refused (`runtime_role_renamed`). On a local target (`target.images: local`) an image by
//! `name:tag` keeps the `sha256:` digest a runtime of the bundle or of the binding states for it
//! (`name:tag@<digest>`, mapped), and without one is accepted with loss. When the binding's name is also a unit's or
//! a part's, the scope is `<architecture>-<binding>`. A unit's `config` maps onto its workload: each
//! `env` variable to `environment` (a text, or `{secret, key?}` by name, never a value) and `args`
//! to `args`; a value of another form is refused (`unit_config_form`), a frontend's config is a
//! loss (code in a browser has neither), and another member of `config` is listed as not read.
//! `config.secret_files` maps onto the workload's `secret_files` and the unit's `scratch` onto its
//! `scratch`, field by field (agenticspec d34ea91; `mount` becomes `path`); an entry of another
//! form is refused (`unit_config_form`, `unit_scratch_form`).
//!
//! agenticspec 033f7f9: a unit that serves an export lists its Interface ports under `ports`
//! (`{port, part, instances: 1, settings: {ingress, protocol}}`); each maps onto the served port
//! of the ingress entry that gives it, and a unit whose Interface ports disagree with its ingress
//! entries is refused (`unit_ports_mismatch`, [`interface_ports`]). An environment value
//! `{served_names: host_port}` reaches the bundle as the text agenticspec filled in, and maps as
//! that text. A UI unit's `upstream.secret` is refused (`upstream_secret_unsupported`): a frontend
//! holds no secret and a forward presents none; another member of `upstream` is listed as not
//! read.
//!
//! Two bundle formats: the older one (agenticspec c619edd) and the newer one (batch 2), told apart
//! by [`newer`]. In the newer format an ingress entry with no `bind` is bound to loopback, with no
//! `unit` it is the core unit's, with no `part` the control part's, a unit need not be named after
//! a part, and a volume claim needs `mount`. In the older format a missing bind is every address and
//! a volume is mounted at its part name.
//!
//! A part `{block: architecture, ref, digest}` nests another architecture, whose document the
//! bundle carries under `nested.<digest>` ([`flatten`]): its parts become parts named
//! `<module>.<part>` and its links links between them, so the units, links and external entries
//! that name them by those dotted names read as in a flat architecture, and [`lower_names`]
//! writes each under its label `<module>-<part>`. A document whose canonical digest
//! ([`nested_digest`]) is not its pin is refused (`nested_document_mismatch`), a pin with no
//! document too (`nested_document_missing`); a dotted name under a nested module that names no part
//! of it is `unknown_link_parts` on a link and `external_unknown` on an external entry. A link or
//! border entry of a document reaches a part of a document it nests only when that part is on the
//! nested document's border (`nested_not_in_border`). A nested part's coverage object and source
//! is the path the bundle holds it at, `nested.<digest>.document.parts.<part>`. What names a part
//! of a refused nested document, or crosses along a refused link, is not refused again: mapped with
//! loss, its note naming the refusal it follows from.

pub mod kinds;
pub mod kubernetes;
mod lenient;

use std::collections::{BTreeMap, BTreeSet};

use serde_norway::{Mapping, Value};

use crate::accepts;
use crate::cover::{Placement, Step};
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
const MEMBERS: [&str; 15] = [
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
    "files",
    "digest",
];

/// Whether a unit's code is a static archive (`code.kind: static`): a frontend when it holds a
/// role whose `to` is frontend.
fn static_code(u: &Value) -> bool {
    str_at(u, &["code", "kind"]) == Some("static")
}

/// A cron rule: five fields separated by white space.
fn is_cron(x: &str) -> bool {
    x.split_whitespace().count() == 5
}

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

/// One ingress entry the translator accepted: its index, the unit that serves it, its part, its
/// ingress and protocol (the export), and its port and bind.
struct Export<'a> {
    index: usize,
    unit: &'a str,
    part: &'a str,
    ingress: Option<&'a str>,
    protocol: Option<&'a str>,
    port: Option<u64>,
    loopback: bool,
}

/// Whether a port of a unit is an Interface port (agenticspec 033f7f9): its name is under
/// `interface_ports` of translation/accepts.yaml, or its settings name an `ingress`.
fn is_interface(p: &Value) -> bool {
    let name = str_at(p, &["port"]);
    at(p, &["settings", "ingress"]).is_some()
        || accepts::interface_ports(TRANSLATOR)
            .iter()
            .any(|x| Some(x.name) == name)
}

/// The Interface ports of the units (agenticspec 033f7f9: `{port, part, instances: 1, settings:
/// {ingress, protocol}}` on the unit that serves an export) against the ingress entries. An
/// entry gives its unit each port of `interface_ports` (translation/accepts.yaml) whose protocol
/// is the entry's and whose operation kind its ingress's interface has
/// (`contract.document.ingress[].operations[].kind`). A listed port an entry gives is the served
/// port of that entry (`parts.<unit>.ports[<k>]`, a frontend's `route`); bound to loopback with
/// no port it serves nothing on the network, a loss. A listed port no entry gives, and one an
/// entry gives that is not listed, is refused (`unit_ports_mismatch`). A bundle that lists no
/// Interface port is of an older agenticspec, and its entries give none.
fn interface_ports(
    step: &mut Step,
    b: &Value,
    exports: &[Export],
    served: &BTreeMap<String, Vec<Served>>,
) {
    let units = seq(b.get("units"));
    if !units
        .iter()
        .any(|u| seq(u.get("ports")).iter().any(is_interface))
    {
        return;
    }
    let table = accepts::interface_ports(TRANSLATOR);
    let kinds = |ingress: &str| -> BTreeSet<&str> {
        seq(at(b, &["contract", "document", "ingress"]))
            .iter()
            .filter(|x| str_at(x, &["name"]) == Some(ingress))
            .flat_map(|x| seq(x.get("operations")))
            .filter_map(|o| str_at(o, &["kind"]))
            .collect()
    };
    // What each entry gives: (unit, port, export).
    let mut given: Vec<(&str, &str, &Export)> = Vec::new();
    for e in exports {
        let (Some(ingress), Some(protocol)) = (e.ingress, e.protocol) else {
            continue;
        };
        let has = kinds(ingress);
        for row in &table {
            if row.protocol == protocol && row.needs.is_none_or(|k| has.contains(k)) {
                given.push((e.unit, row.name, e));
            }
        }
    }
    for u in units {
        let un = str_at(u, &["name"]).unwrap_or("");
        let up = format!("units.{un}");
        for (i, p) in seq(u.get("ports")).iter().enumerate() {
            if !is_interface(p) {
                continue;
            }
            let obj = format!("{up}.ports[{i}]");
            let port = str_at(p, &["port"]).unwrap_or("");
            let part = str_at(p, &["part"]).unwrap_or("");
            let ingress = str_at(p, &["settings", "ingress"]).unwrap_or("");
            let protocol = str_at(p, &["settings", "protocol"]).unwrap_or("");
            let found = given.iter().position(|(gu, gp, e)| {
                *gu == un
                    && *gp == port
                    && e.part == part
                    && e.ingress == Some(ingress)
                    && e.protocol == Some(protocol)
            });
            let Some(k) = found else {
                step.refuse(
                    &obj,
                    "unit_ports_mismatch",
                    &format!("unit {un} lists the Interface port {port} (part {part}, export {ingress}.{protocol}), which no ingress entry of the unit gives it (interface_ports of translation/accepts.yaml)"),
                );
                continue;
            };
            let (_, _, e) = given.remove(k);
            let what = format!(
                "{port}: an operation of the runtime UI interface on export {ingress}.{protocol} of part {part} (ingress[{}])",
                e.index
            );
            let frontend = units
                .iter()
                .any(|x| str_at(x, &["name"]) == Some(un) && static_code(x));
            let at_port = e.port.and_then(|n| {
                served
                    .get(un)?
                    .iter()
                    .position(|x| x.port == n && x.loopback == e.loopback)
                    .map(|k| (n, k))
            });
            match at_port {
                Some((n, k)) => {
                    let to = if frontend {
                        format!("parts.{un}.route")
                    } else {
                        format!("parts.{un}.ports[{k}]")
                    };
                    step.mapped(
                        &obj,
                        &to,
                        &format!("{what}: the served port {n}; the operation and its protocol stay in the package"),
                    );
                }
                None => step.loss(
                    &obj,
                    None,
                    &format!("{what}; the export is bound to loopback with no port: nothing served on the network"),
                ),
            }
        }
    }
    for (un, port, e) in given {
        step.refuse(
            &format!("units.{un}.ports"),
            "unit_ports_mismatch",
            &format!(
                "unit {un} lacks the Interface port {port} (part {}, export {}.{}) that ingress[{}] gives it (interface_ports of translation/accepts.yaml)",
                e.part,
                e.ingress.unwrap_or(""),
                e.protocol.unwrap_or(""),
                e.index
            ),
        );
    }
}

/// The block of a part that nests another architecture.
const NESTED_BLOCK: &str = "architecture";

/// The keys of an architecture document a nested architecture's pin covers.
const DIGESTED: [&str; 3] = ["border", "links", "parts"];

/// `sha256:` and the SHA-256 of the canonical JSON of a document's `border`, `links` and
/// `parts` (keys sorted at every level, no white space): the pin a nesting part writes as its
/// `digest`. Reformatting the document, its key order, summary and other members keep it.
pub fn nested_digest(doc: &Value) -> String {
    let covered: Mapping = DIGESTED
        .iter()
        .filter_map(|k| doc.get(*k).map(|v| (s(k), v.clone())))
        .collect();
    let json = serde_json::to_value(Value::Mapping(covered)).unwrap_or(serde_json::Value::Null);
    let mut out = String::new();
    canonical(&json, &mut out);
    crate::yaml::sha256(out.as_bytes())
}

fn canonical(v: &serde_json::Value, out: &mut String) {
    match v {
        serde_json::Value::Object(o) => {
            let mut keys: Vec<&String> = o.keys().collect();
            keys.sort();
            out.push('{');
            for (i, k) in keys.into_iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&serde_json::Value::from(k.as_str()).to_string());
                out.push(':');
                canonical(&o[k], out);
            }
            out.push('}');
        }
        serde_json::Value::Array(xs) => {
            out.push('[');
            for (i, x) in xs.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                canonical(x, out);
            }
            out.push(']');
        }
        other => out.push_str(&other.to_string()),
    }
}

/// The architecture document with every nested architecture in place of its part.
struct Flat {
    /// The document: its parts and links with the nested ones, named `<module>.<part>`.
    doc: Value,
    /// The coverage object of each link of `doc`, in its order.
    link_paths: Vec<String>,
    /// The nested modules whose document was read, by dotted name.
    modules: BTreeSet<String>,
    /// The coverage object of each part of `doc` by its name: the path the bundle holds it at,
    /// `nested.<digest>.document.parts.<part>` for a nested part.
    part_paths: BTreeMap<String, String>,
    /// Each nested module whose document was refused, by dotted name: its coverage object and
    /// rule.
    refused: BTreeMap<String, (String, &'static str)>,
    /// The coverage objects of the links and border entries refused already
    /// (`nested_not_in_border`).
    skip: BTreeSet<String>,
}

impl Flat {
    /// The coverage object of a part of `doc`.
    fn part_path(&self, pn: &str) -> String {
        self.part_paths
            .get(pn)
            .cloned()
            .unwrap_or_else(|| format!("architecture.document.parts.{pn}"))
    }

    /// When `name` lies in a nested module whose document was refused: the note of an object
    /// that names it, which follows from that refusal and is not refused again.
    fn follows(&self, name: &str) -> Option<String> {
        let (m, (obj, rule)) = self
            .refused
            .iter()
            .filter(|(m, _)| {
                name.strip_prefix(m.as_str())
                    .is_some_and(|t| t.is_empty() || t.starts_with('.'))
            })
            .max_by_key(|(m, _)| m.len())?;
        Some(format!(
            "follows from {rule} of {obj}: {name} lies in nested architecture {m}, whose document is refused; not translated"
        ))
    }
}

/// What [`nest`] gathers over every level.
#[derive(Default)]
struct Gathered<'a> {
    parts: Mapping,
    links: Vec<(Value, String)>,
    modules: BTreeSet<String>,
    pinned: BTreeSet<&'a str>,
    part_paths: BTreeMap<String, String>,
    refused: BTreeMap<String, (String, &'static str)>,
    skip: BTreeSet<String>,
}

/// `doc` with each part of block `architecture` replaced by the parts of the document the bundle
/// carries under `nested.<its digest>`, named `<module>.<part>`, and that document's links between
/// them; recursively, so a nested document nested in one is `<module>.<inner>.<part>`. A pin with
/// no document is refused (`nested_document_missing`), a document whose digest is not its pin
/// (`nested_document_mismatch`); both name the module and the digests, and leave its parts out.
/// A document reaches a part of a document it nests only through that document's border: a link
/// or border entry that names `<module>.<part>` of a part not on the border is refused
/// (`nested_not_in_border`).
fn flatten(b: &Value, doc: &Value, step: &mut Step) -> Flat {
    let mut g = Gathered::default();
    nest(b, doc, ("", "architecture.document"), step, &mut g);
    for (pin, _) in entries(b.get("nested")) {
        if !g.pinned.contains(pin) {
            step.loss(
                &format!("nested.{pin}"),
                None,
                "a nested architecture no part pins: not deployed",
            );
        }
    }
    let mut out = doc.clone();
    if let Value::Mapping(m) = &mut out {
        if m.contains_key("parts") {
            m.insert(s("parts"), Value::Mapping(g.parts));
        }
        if m.contains_key("links") {
            m.insert(
                s("links"),
                Value::Sequence(g.links.iter().map(|(l, _)| l.clone()).collect()),
            );
        }
    }
    Flat {
        doc: out,
        link_paths: g.links.into_iter().map(|(_, p)| p).collect(),
        modules: g.modules,
        part_paths: g.part_paths,
        refused: g.refused,
        skip: g.skip,
    }
}

/// One level of [`flatten`]: the parts and links of `doc`, each name after `prefix`, the coverage
/// objects of its parts, links and border under `base`.
fn nest<'a>(
    b: &'a Value,
    doc: &Value,
    (prefix, base): (&str, &str),
    step: &mut Step,
    g: &mut Gathered<'a>,
) {
    for (i, l) in seq(doc.get("links")).iter().enumerate() {
        let mut l = l.clone();
        if let Value::Mapping(m) = &mut l {
            for k in ["from", "to"] {
                if let Some(Value::String(x)) = m.get_mut(k) {
                    *x = format!("{prefix}{x}");
                }
            }
        }
        g.links.push((l, format!("{base}.links[{i}]")));
    }
    // The border of each nested document read at this level, by its part's name here.
    let mut borders: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for (pn, p) in entries(doc.get("parts")) {
        let name = format!("{prefix}{pn}");
        let pp = format!("{base}.parts.{pn}");
        g.part_paths.insert(name.clone(), pp.clone());
        if str_at(p, &["block"]) != Some(NESTED_BLOCK) {
            g.parts.insert(s(&name), p.clone());
            continue;
        }
        let pin = str_at(p, &["digest"]).unwrap_or("");
        let Some((key, carried)) = entries(b.get("nested"))
            .into_iter()
            .find(|(k, _)| *k == pin)
        else {
            step.refuse(
                &pp,
                "nested_document_missing",
                &format!("nested architecture {name} pins {pin}; the bundle's nested carries no document of that digest"),
            );
            g.refused.insert(name, (pp, "nested_document_missing"));
            continue;
        };
        let inner = carried.get("document").unwrap_or(&Value::Null);
        let actual = nested_digest(inner);
        if actual != pin {
            step.refuse(
                &pp,
                "nested_document_mismatch",
                &format!("nested architecture {name} is pinned at {pin}; the document the bundle carries under that digest has digest {actual}"),
            );
            g.refused.insert(name, (pp, "nested_document_mismatch"));
            continue;
        }
        let label = crate::config::label_of(&name);
        step.mapped(
            &pp,
            "",
            &format!("a nested architecture pinned at {pin}: each of its parts is a part {name}.<part>, written under {label}-<part>"),
        );
        step.place(Placement::Nested {
            digest: pin.to_owned(),
        });
        let inner_base = format!("nested.{key}.document");
        let border: Vec<String> = seq(inner.get("border"))
            .iter()
            .filter_map(|x| x.as_str().map(String::from))
            .collect();
        if g.pinned.insert(key) {
            step.mapped(
                &format!("nested.{key}"),
                "",
                &format!("the document of nested architecture {name}, read through its part"),
            );
            step.mapped(
                &format!("{inner_base}.border"),
                "",
                &format!("the border of nested architecture {name}: the parts a link from outside it may reach; written as nothing itself"),
            );
            for (i, x) in border.iter().enumerate() {
                step.mapped(
                    &format!("{inner_base}.border[{i}]"),
                    "",
                    &format!("on the border of nested architecture {name}: a link from outside it may reach {name}.{x}"),
                );
            }
        }
        borders.insert(pn, border);
        g.modules.insert(name.clone());
        nest(b, inner, (&format!("{name}."), &inner_base), step, g);
    }
    // The names this level writes that reach into a document it nests: each a part of its border.
    let off = |x: &str| -> Option<String> {
        let (head, rest) = x.split_once('.')?;
        let border = borders.get(head)?;
        let part = g.parts.contains_key(format!("{prefix}{x}").as_str());
        (part && !border.iter().any(|b| b == rest)).then(|| {
            format!(
                "{x}: part {rest} of nested architecture {prefix}{head} is not on its border [{}]; only its border parts are reached from outside it",
                border.join(", ")
            )
        })
    };
    let mut refusals = Vec::new();
    for (i, l) in seq(doc.get("links")).iter().enumerate() {
        let why: Vec<String> = ["from", "to"]
            .iter()
            .filter_map(|k| Some(format!("{k} {}", off(str_at(l, &[k])?)?)))
            .collect();
        if !why.is_empty() {
            refusals.push((format!("{base}.links[{i}]"), why.join("; ")));
        }
    }
    for (i, x) in seq(doc.get("border")).iter().enumerate() {
        if let Some(why) = x.as_str().and_then(off) {
            refusals.push((format!("{base}.border[{i}]"), format!("border {why}")));
        }
    }
    for (obj, why) in refusals {
        step.refuse(&obj, "nested_not_in_border", &why);
        g.skip.insert(obj);
    }
}

/// The nested module a dotted name lies under and the rest of the name, when `name` names no part
/// of `parts`: the longest module of `modules` that `name` starts with followed by `.`.
fn unknown_nested<'a>(
    name: &'a str,
    parts: &[(&str, &Value)],
    modules: &'a BTreeSet<String>,
) -> Option<(&'a str, &'a str)> {
    if parts.iter().any(|(pn, _)| *pn == name) {
        return None;
    }
    modules
        .iter()
        .filter_map(|m| {
            Some((
                m.as_str(),
                name.strip_prefix(m.as_str())?.strip_prefix('.')?,
            ))
        })
        .max_by_key(|(m, _)| m.len())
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
    let binding_name = str_at(b, &["binding", "name"]).ok_or("the bundle has no binding.name")?;
    let mut step = Step::new("translate agenticspec", FORMAT, digest);
    let mut parts = Mapping::new();
    let flat = flatten(b, doc, &mut step);
    let doc = &flat.doc;

    for (k, _) in entries(Some(b)) {
        if !MEMBERS.contains(&k) {
            step.loss(k, None, "a bundle member this translator does not read");
        }
    }

    // The one scope: the binding's name, else, when a part or a unit has that name,
    // `<architecture>-<binding>`.
    let taken = |x: &str| {
        doc.get("parts").and_then(|p| p.get(x)).is_some()
            || seq(b.get("units"))
                .iter()
                .any(|u| str_at(u, &["name"]) == Some(x))
    };
    let joined = format!("{name}-{binding_name}");
    let (scope, note) = if !taken(binding_name) {
        (
            binding_name,
            "the bundle declares no scope; its one scope (one namespace) takes the binding's name"
                .to_owned(),
        )
    } else if !taken(&joined) {
        (
            joined.as_str(),
            format!("the bundle declares no scope; a part or unit is named {binding_name}, so its one scope (one namespace) is <architecture>-<binding>, {joined}"),
        )
    } else {
        step.refuse(
            "binding.name",
            "scope_name_taken",
            "the binding's name, and <architecture>-<binding>, are also the names of parts or units",
        );
        (binding_name, String::new())
    };
    parts.insert(
        s(scope),
        map([
            ("kind", s("scope")),
            ("source", source(digest, "binding.name")),
        ]),
    );
    if !note.is_empty() {
        step.mapped("binding.name", &format!("parts.{scope}"), &note);
    }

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
    let mut exports: Vec<Export> = Vec::new();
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
            // A unit of static code (a frontend) serves an export of the control part's ingress.
            let static_unit = |u: &str| {
                units
                    .iter()
                    .any(|x| str_at(x, &["name"]) == Some(u) && static_code(x))
            };
            let packs = |u: &str| {
                if part == CONTROL {
                    Some(u) == core || static_unit(u)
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
        let frontend = units
            .iter()
            .any(|x| str_at(x, &["name"]) == Some(t) && static_code(x));
        let to = format!("parts.{t}.{}", if frontend { "route" } else { "ports" });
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
        exports.push(Export {
            index: i,
            unit: t,
            part: str_at(e, &["part"]).unwrap_or(CONTROL),
            ingress: str_at(e, &["ingress"]),
            protocol: str_at(e, &["protocol"]),
            port,
            loopback,
        });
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
        let what = match (loopback, frontend) {
            (true, false) => "bound to loopback: no Service",
            (false, false) => "served on every address: a Service port",
            (true, true) => "the frontend's route, bound to loopback",
            (false, true) => "the frontend's route, served on every address",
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
    // A UI unit that serves no export of the ingress (another UI serves it) listens on the port
    // the binding's `ui.<key>` gives it; `<key>` from its role's `ui.key` (translation/accepts.yaml).
    for u in units.iter().filter(|u| static_code(u)) {
        let Some(un) = str_at(u, &["name"]) else {
            continue;
        };
        if served.contains_key(un) {
            continue;
        }
        let Some(role) = seq(u.get("roles"))
            .iter()
            .filter_map(Value::as_str)
            .filter_map(accepts::role)
            .find(|r| r.ui_key.is_some())
        else {
            continue;
        };
        let key = role.ui_key.unwrap_or_default().replace("<unit>", un);
        let ui = at(binding, &["ui", key.as_str()]);
        let Some(port) = ui.and_then(|x| at(x, &["port"])).and_then(Value::as_u64) else {
            continue;
        };
        let (loopback, how) = match ui.and_then(|x| str_at(x, &["bind"])) {
            Some("all") => (false, "served on every address"),
            Some("loopback") => (true, "bound to loopback"),
            None => (
                true,
                "no bind declared: loopback, the default of an agenticspec binding",
            ),
            Some(_) => {
                step.refuse(
                    &format!("binding.document.ui.{key}.bind"),
                    "ingress_bind",
                    "known binds: loopback, all",
                );
                continue;
            }
        };
        let export = ui
            .and_then(|x| str_at(x, &["export"]))
            .map(String::from)
            .or(role.ui_export)
            .unwrap_or_default();
        let (ingress, protocol) = export.split_once('.').unwrap_or(("", ""));
        step.mapped(
            &format!("binding.document.ui.{key}.port"),
            &format!("parts.{un}.route"),
            &format!(
                "the frontend's route: the port the binding gives UI {key}, which serves no export of the ingress itself (export {export}); {how}"
            ),
        );
        served.entry(un.to_owned()).or_default().push(Served {
            port,
            loopback,
            exports: vec![(
                Some(ingress.to_owned()).filter(|x| !x.is_empty()),
                Some(protocol.to_owned()).filter(|x| !x.is_empty()),
            )],
        });
    }
    if at(binding, &["ui"]).is_some() {
        step.mapped(
            "binding.document.ui",
            "",
            "the UIs of the bundle: units with static code, read through units[]; the port of a UI that serves no export from ui.<key>.port",
        );
    }

    interface_ports(&mut step, b, &exports, &served);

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
            if let Some(why) = flat.follows(un) {
                step.loss(&format!("units.{un}"), None, &why);
                continue;
            }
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
        if let Some(why) = flat.follows(pn) {
            step.loss(ep, None, &why);
        } else if let Some((m, rest)) = unknown_nested(pn, &arch_parts, &flat.modules) {
            step.refuse(
                ep,
                "external_unknown",
                &format!("an external entry names {pn}: no part {rest} of nested architecture {m}"),
            );
        } else if !arch_parts.iter().any(|(x, _)| x == pn) {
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
                format!("{}.network", flat.part_path(p)),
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
        let pp = flat.part_path(pn);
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
                step.place(Placement::Kept);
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
                    step.place(Placement::PackedIn { unit: un.into() });
                    continue;
                };
                let cp = format!("units.{un}.claims.volumes.{pn}");
                let claimed = Claimed {
                    unit: u,
                    claim,
                    path: &cp,
                    name: pn,
                    sharing: p.get("sharing"),
                    source: &pp,
                };
                let Some((v, per)) = volume(&mut step, digest, old_mounts, &claimed) else {
                    continue;
                };
                parts.insert(s(pn), v);
                step.mapped(
                    &pp,
                    &format!("parts.{pn}"),
                    if per {
                        "a volume, one per instance of its unit"
                    } else {
                        "a volume in its unit's workload, one shared by every instance"
                    },
                );
                step.place(Placement::Kept);
                step.mapped(&cp, &format!("parts.{pn}"), "size and access of the volume");
            }
            None => match external.get(pn) {
                Some((e, ep)) => {
                    let x = external_part(&mut step, digest, (pn, &pp), p, *e, ep);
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

    // A volume claim named after no part its unit packs (`<unit>-state`) is a volume of its own
    // name; one named after a part its unit packs was read with that part above. Every claim
    // gets its line.
    for u in units {
        let un = str_at(u, &["name"]).unwrap_or("");
        for (i, claim) in seq(at(u, &["claims", "volumes"])).iter().enumerate() {
            let Some(vn) = str_at(claim, &["name"]) else {
                step.refuse(
                    &format!("units.{un}.claims.volumes[{i}]"),
                    "volume_form",
                    "a volume claim needs `name`",
                );
                continue;
            };
            let read_with_part = vn != un
                && arch_parts.iter().any(|(pn, _)| *pn == vn)
                && owner.get(vn).and_then(|x| str_at(x, &["name"])) == Some(un);
            if read_with_part {
                continue;
            }
            let cp = format!("units.{un}.claims.volumes.{vn}");
            let taken = parts.contains_key(vn)
                || arch_parts.iter().any(|(pn, _)| *pn == vn)
                || units.iter().any(|x| str_at(x, &["name"]) == Some(vn));
            if taken {
                step.refuse(
                    &cp,
                    "volume_name_taken",
                    "the claim's name is the name of a unit or of a part its unit does not pack: the volume would take that name",
                );
                continue;
            }
            let claimed = Claimed {
                unit: u,
                claim,
                path: &cp,
                name: vn,
                sharing: None,
                source: &cp,
            };
            let Some((v, per)) = volume(&mut step, digest, old_mounts, &claimed) else {
                continue;
            };
            parts.insert(s(vn), v);
            step.mapped(
                &cp,
                &format!("parts.{vn}"),
                &if per {
                    format!("a claim named after no part: volume {vn}, one per instance of {un}, with its size and access")
                } else {
                    format!("a claim named after no part: volume {vn} in the workload {un}, one shared by every instance, with its size and access")
                },
            );
        }
    }

    // The architecture's links; a unit's egress entry that crosses to another unit gives its link
    // the transport as `protocol`, or a link of its own when the architecture has none like it.
    // A part packed in a unit not named after it runs inside that unit's workload: a link names
    // the unit in its place, and a link between two parts of one unit stays inside it.
    let end = |x: &str| match owner.get(x) {
        Some(u) if parts.get(x).is_none() => str_at(u, &["name"]).unwrap_or(x).to_owned(),
        _ => x.to_owned(),
    };
    let mut links: Vec<Value> = Vec::new();
    // Whether each link of `links` had an end moved onto the unit that packs it.
    let mut moved_links: Vec<bool> = Vec::new();
    let mut used = vec![false; crossings.len()];
    // The links not translated, by their text, with the note of an egress entry that crosses
    // along one: it follows from the link's refusal.
    let mut dropped: BTreeMap<String, String> = BTreeMap::new();
    for (i, l) in seq(doc.get("links")).iter().enumerate() {
        let lp = flat
            .link_paths
            .get(i)
            .cloned()
            .unwrap_or_else(|| format!("architecture.document.links[{i}]"));
        let txt = format!(
            "{} -> {} carries {}",
            str_at(l, &["from"]).unwrap_or(""),
            str_at(l, &["to"]).unwrap_or(""),
            str_at(l, &["carries"]).unwrap_or("")
        );
        if flat.skip.contains(&lp) {
            dropped.insert(txt, format!("follows from nested_not_in_border of {lp}: an egress entry along a link that is refused; not translated"));
            continue;
        }
        if let Some(why) = ["from", "to"]
            .iter()
            .find_map(|k| flat.follows(str_at(l, &[k])?))
        {
            step.loss(&lp, None, &why);
            dropped.insert(txt, why);
            continue;
        }
        let unknown: Vec<String> = ["from", "to"]
            .iter()
            .filter_map(|k| {
                let x = str_at(l, &[k])?;
                let (m, rest) = unknown_nested(x, &arch_parts, &flat.modules)?;
                Some(format!(
                    "{k} {x} names no part {rest} of nested architecture {m}"
                ))
            })
            .collect();
        if !unknown.is_empty() {
            step.refuse(&lp, "unknown_link_parts", &unknown.join("; "));
            dropped.insert(txt, format!("follows from unknown_link_parts of {lp}: an egress entry along a link that is refused; not translated"));
            continue;
        }
        let field = |k: &str| at(l, &[k]).cloned().unwrap_or(Value::Null);
        let n = links.len();
        let ends = ["from", "to"].map(|k| end(str_at(l, &[k]).unwrap_or("")));
        let moved = ["from", "to"]
            .iter()
            .zip(&ends)
            .any(|(k, e)| str_at(l, &[k]) != Some(e.as_str()));
        if moved && ends[0] == ends[1] {
            step.loss(
                &lp,
                Some(&format!("parts.{}", ends[0])),
                &format!(
                    "a link between two parts packed in unit {}: inside its workload, no link",
                    ends[0]
                ),
            );
            continue;
        }
        let mut m = Mapping::new();
        for k in LINK_FIELDS {
            m.insert(s(k), field(k));
        }
        if moved {
            m.insert(s("from"), s(&ends[0]));
            m.insert(s("to"), s(&ends[1]));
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
        for (j, c) in crossings.iter().enumerate() {
            if !used[j] && str_at(c, &["link"]) == Some(txt.as_str()) {
                used[j] = true;
                m.insert(s("protocol"), field_of(c, "transport"));
                step.mapped(
                    str_at(c, &["object"]).unwrap_or(""),
                    &format!("links[{n}].protocol"),
                    "a link between two units: the transport is the link's protocol; no egress",
                );
            }
        }
        let same = |x: &Value| {
            ["from", "to", "carries", "protocol"]
                .iter()
                .all(|k| x.get(k) == m.get(*k))
        };
        // Two links that meet once their ends name the units that pack them are one link,
        // whichever of them moved; two the document itself declares alike stay for the check.
        if let Some(k) = links
            .iter()
            .position(same)
            .filter(|&k| moved || moved_links[k])
        {
            step.loss(
                &lp,
                Some(&format!("links[{k}]")),
                &format!("merged into links[{k}]: the same link (from, to, carries, protocol) once its ends name the units that pack them; links[{k}] keeps its source"),
            );
            continue;
        }
        m.insert(s("source"), source(digest, &lp));
        links.push(Value::Mapping(m));
        moved_links.push(moved);
        let note = if moved {
            "an end packed in a unit not named after it names that unit"
        } else {
            ""
        };
        step.mapped(&lp, &format!("links[{n}]"), note);
    }
    for (j, c) in crossings.iter().enumerate() {
        if used[j] {
            continue;
        }
        let obj = str_at(c, &["object"]).unwrap_or("");
        if let Some(why) = str_at(c, &["link"]).and_then(|t| dropped.get(t)) {
            step.loss(obj, None, why);
            continue;
        }
        step.mapped(
            obj,
            &format!("links[{}]", links.len()),
            "a link between two units, with the transport as protocol; no egress",
        );
        links.push(map([
            (
                "from",
                str_at(c, &["from"]).map_or_else(|| field_of(c, "from"), |x| s(&end(x))),
            ),
            ("to", field_of(c, "unit")),
            ("carries", field_of(c, "carries")),
            ("protocol", field_of(c, "transport")),
            ("source", source(digest, obj)),
        ]));
    }
    // A border part packed in a unit not named after it is served by that unit's workload: the
    // border names the unit, once. A name that is no part stays for the check to refuse.
    let mut border: Vec<Value> = Vec::new();
    let mut rewritten: BTreeSet<String> = BTreeSet::new();
    for (i, x) in seq(doc.get("border")).iter().enumerate() {
        let bp = format!("architecture.document.border[{i}]");
        let Some(pn) = x.as_str() else {
            border.push(x.clone());
            continue;
        };
        if flat.skip.contains(&bp) {
            continue;
        }
        if let Some(why) = flat.follows(pn) {
            step.loss(&bp, None, &why);
            continue;
        }
        let to = end(pn);
        let present = border.iter().position(|b| b.as_str() == Some(to.as_str()));
        if to == pn {
            match present.filter(|_| rewritten.contains(pn)) {
                Some(j) => step.loss(
                    &bp,
                    Some(&format!("border[{j}]")),
                    &format!("unit {pn} is on the border already, for a part it packs"),
                ),
                None => border.push(x.clone()),
            }
            continue;
        }
        let j = present.unwrap_or(border.len());
        if present.is_none() {
            border.push(s(&to));
        }
        rewritten.insert(to.clone());
        let once = if present.is_some() {
            "; the unit is on the border once"
        } else {
            ""
        };
        step.loss(
            &bp,
            Some(&format!("border[{j}]")),
            &format!("packed in unit {to}: the border names the unit, whose workload serves the part{once}"),
        );
    }
    let border = Value::Sequence(border);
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
    let local = images(b) == Ok(Some("local"));
    let runtimes = [
        (
            at(binding, &["runtimes"]),
            "binding.document.runtimes",
            "read through the bundle's runtimes, keyed by digest",
        ),
        (
            b.get("runtimes"),
            "runtimes",
            "the image of the units whose code names this digest",
        ),
    ];
    for (member, base, other) in runtimes {
        for (rk, r) in entries(member) {
            let rp = format!("{base}.{rk}");
            let image = str_at(r, &["image"]).unwrap_or("");
            if rk == "agent" {
                step.refuse(
                    &rp,
                    "runtime_role_renamed",
                    "runtimes.agent is the older key: the runtime of the agent units is runtimes.agent-runtime, the role it plays",
                );
            } else if image.contains("@sha256:")
                || (base == "runtimes" && rk.starts_with("sha256:"))
                || str_at(r, &["digest"]).is_some_and(|d| d.starts_with("sha256:"))
            {
                step.mapped(&rp, "", &runtime_note(rk, other));
            } else if let Some((_, from)) = local
                .then(|| tagged_ref(image, r))
                .flatten()
                .and_then(|i| local_digest(b, &i))
            {
                step.mapped(
                    &rp,
                    "",
                    &format!("a local image (target.images local) by name and tag, its digest from {from}: the target's own store resolves it by name:tag; the digest names its bytes"),
                );
            } else if local && !image.is_empty() {
                step.loss(
                    &rp,
                    None,
                    "a local image (target.images local) by name and tag, without a digest: the target's own store resolves it by name:tag; nothing pins its bytes",
                );
            } else {
                step.refuse(&rp, "runtime_digest_missing", "a runtime without a digest");
            }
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

    // A file is the archive of the frontend units that name it; its bytes stay in the bundle.
    for (f, x) in entries(b.get("files")) {
        let fp = format!("files.{f}");
        let users: Vec<&Value> = units
            .iter()
            .filter(|u| static_code(u) && str_at(u, &["code", "archive"]) == Some(f))
            .collect();
        let Some(first) = users.first() else {
            step.loss(&fp, None, "named by no unit's archive: not deployed");
            continue;
        };
        let un = str_at(first, &["name"]).unwrap_or("");
        if users
            .iter()
            .any(|u| str_at(u, &["code", "digest"]) != str_at(x, &["digest"]))
        {
            step.refuse(
                &fp,
                "archive_digest_mismatch",
                "the file's digest differs from the digest of the unit that names its archive",
            );
            continue;
        }
        step.mapped(
            &fp,
            &format!("parts.{un}.package.digest"),
            "the bytes of the frontend's web bundle, named by digest; not copied into the architecture: an image_build provider builds the image from them, or generate kubernetes with the files lowering writes them into ConfigMaps",
        );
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
    let mut arch = Value::Mapping(arch);
    lower_names(&mut arch, &mut step);
    Ok((arch, step))
}

/// The part names of the translated architecture as RFC 1123 labels
/// (`story:agenticspec-part-names-lowered`), by the rule `translate kubernetes` lowers a workload
/// name by ([`crate::config::label_of`]): a unit or part name that is no label is written under
/// its label, its source's one coverage entry mapped with loss with `renamed`
/// (`story:coverage-rename-one-entry`), and every reference follows it (`in`,
/// `per`, an egress entry's `to` and a `name` that names the part, a forward's and a use port's
/// `to`, the links, the border, and the `to` and `placement` of every coverage entry). Two names
/// of one label, one of them renamed, are refused by name (`part_name_collision`) and neither is
/// renamed; a label that is still no RFC 1123 label is left for the check (`part_name_form`).
fn lower_names(arch: &mut Value, step: &mut Step) {
    let mut by_label: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for (pn, p) in entries(arch.get("parts")) {
        let path =
            str_at(p, &["source", "path"]).map_or_else(|| format!("parts.{pn}"), String::from);
        by_label
            .entry(crate::config::label_of(pn))
            .or_default()
            .push((pn.to_owned(), path));
    }
    let mut renames: BTreeMap<String, String> = BTreeMap::new();
    for (label, named) in by_label {
        let renamed = named.iter().any(|(n, _)| *n != label);
        if !renamed || !crate::config::part_name(&label) {
            continue;
        }
        if named.len() > 1 {
            let names: Vec<&str> = named.iter().map(|(n, _)| n.as_str()).collect();
            for (_, path) in &named {
                step.refuse_listed(
                    path,
                    "part_name_collision",
                    &format!(
                        "{} give one part name {label} (lower case, `_` and `.` to `-`): a part name names one part, so neither is written",
                        names.join(", ")
                    ),
                );
            }
            continue;
        }
        let (name, path) = &named[0];
        let kind = if path.starts_with("units.") {
            "unit"
        } else if path == "binding.name" {
            "binding"
        } else {
            "part"
        };
        // The source's one entry: the rename is a field of it (`story:coverage-rename-one-entry`).
        let at = step.lowered(
            path,
            &format!("parts.{label}"),
            &format!("the {kind} name {name} is no RFC 1123 label (part_name_form): written as {label} (lower case, `_` and `.` to `-`), and every reference to it follows"),
            crate::cover::Renamed {
                kind: kind.into(),
                original: name.clone(),
                label: label.clone(),
            },
        );
        // A source part (an external part, a nested one) is kept, under its label.
        let nested_part = path.starts_with("nested.") && path.contains(".document.parts.");
        if path.starts_with("architecture.document.parts.") || nested_part {
            if let Some(e) = at.and_then(|i| step.entries.get_mut(i)) {
                e.placement.get_or_insert(Placement::Kept);
            }
        }
        renames.insert(name.clone(), label);
    }
    if renames.is_empty() {
        return;
    }
    let to = |x: &str| renames.get(x).cloned().unwrap_or_else(|| x.to_owned());
    let swap = |v: Option<&mut Value>| {
        if let Some(Value::String(x)) = v {
            *x = to(x);
        }
    };
    let Value::Mapping(root) = arch else {
        return;
    };
    if let Some(Value::Mapping(parts)) = root.get_mut("parts") {
        let old = std::mem::take(parts);
        for (k, mut p) in old {
            for f in ["in", "per"] {
                swap(p.get_mut(f));
            }
            for (field, names) in [("egress", "name"), ("forward", ""), ("ports", "name")] {
                let Some(Value::Sequence(xs)) = p.get_mut(field) else {
                    continue;
                };
                for x in xs.iter_mut().filter(|x| x.is_mapping()) {
                    let target = str_at(x, &["to"]).map(String::from);
                    let named = str_at(x, &[names]).map(String::from);
                    // A port named after the part it uses, an egress entry named after its part.
                    if named.as_ref().is_some_and(|n| renames.contains_key(n))
                        && (field == "egress" || named == target)
                    {
                        swap(x.get_mut(names));
                    }
                    swap(x.get_mut("to"));
                }
            }
            let k = match k {
                Value::String(x) => Value::String(to(&x)),
                other => other,
            };
            parts.insert(k, p);
        }
    }
    if let Some(Value::Sequence(links)) = root.get_mut("links") {
        for l in links {
            swap(l.get_mut("from"));
            swap(l.get_mut("to"));
        }
    }
    if let Some(Value::Sequence(border)) = root.get_mut("border") {
        for b in border {
            if let Value::String(x) = b {
                *x = to(x);
            }
        }
    }
    for e in &mut step.entries {
        // A renamed name may hold `.` itself (`<module>.<part>`): the longest one `to` names.
        let moved = e.to.as_deref().and_then(|t| {
            let rest = t.strip_prefix("parts.")?;
            renames
                .iter()
                .filter(|(n, _)| {
                    rest.strip_prefix(n.as_str())
                        .is_some_and(|tail| tail.is_empty() || tail.starts_with('.'))
                })
                .max_by_key(|(n, _)| n.len())
                .map(|(n, label)| format!("parts.{label}{}", &rest[n.len()..]))
        });
        if moved.is_some() {
            e.to = moved;
        }
        if let Some(Placement::PackedIn { unit }) = e.placement.as_mut() {
            *unit = to(unit);
        }
    }
}

/// Fields of a unit's volume claim this translator reads; any other is listed as not read.
const CLAIM_FIELDS: [&str; 6] = ["name", "per_instance", "access", "size", "mount", "writers"];

/// One volume claim of a unit: the claim, its object path in the coverage, the name of the
/// volume part it becomes, the `sharing` of the part it is named after, and the object path
/// written as the volume's source.
struct Claimed<'a> {
    unit: &'a Value,
    claim: &'a Value,
    path: &'a str,
    name: &'a str,
    sharing: Option<&'a Value>,
    source: &'a str,
}

/// A unit's volume claim as a `resources` volume, and whether it is one per instance: `per` the
/// unit's workload with `per_instance: true`, else `in` it, one volume every instance mounts.
/// Its `writers` are parts the unit packs, noted, and refused when one is not
/// (`volume_writer_outside`). `None` when an entry was refused.
fn volume(step: &mut Step, digest: &str, old_mounts: bool, c: &Claimed) -> Option<(Value, bool)> {
    let un = str_at(c.unit, &["name"]).unwrap_or("");
    let (cp, vn) = (c.path, c.name);
    let Some(per) = at(c.claim, &["per_instance"]).and_then(Value::as_bool) else {
        step.refuse(
            cp,
            "volume_form",
            "a volume claim declares per_instance: true (one volume per instance) or false (one volume of the workload, shared by every instance)",
        );
        return None;
    };
    let mut v = Mapping::new();
    v.insert(s("kind"), s("volume"));
    v.insert(s(if per { "per" } else { "in" }), s(un));
    for k in ["access", "size"] {
        if let Some(x) = at(c.claim, &[k]) {
            v.insert(s(k), x.clone());
        }
    }
    if let Some(x) = c.sharing {
        v.insert(s("sharing"), x.clone());
    }
    let mp = format!("{cp}.mount");
    let to = format!("parts.{vn}.mount");
    match str_at(c.claim, &["mount"]) {
        Some(m) if m.starts_with('/') => {
            v.insert(s("mount"), s(m));
            step.mapped(&mp, &to, "the volume's mount path");
        }
        Some(_) => {
            step.refuse(&mp, "volume_mount_relative", "a mount is an absolute path");
            return None;
        }
        None if old_mounts => {
            v.insert(s("mount"), s(&format!("/{vn}")));
            step.loss(
                &mp,
                Some(&to),
                &format!("older bundle format, no mount declared: mounted at /{vn}, the part name"),
            );
        }
        None => {
            step.refuse(&mp, "volume_mount_missing", "a volume claim needs `mount`");
            return None;
        }
    }
    if let Some(w) = c.claim.get("writers") {
        let wp = format!("{cp}.writers");
        let packed: Vec<&str> = seq(c.unit.get("parts"))
            .iter()
            .filter_map(Value::as_str)
            .collect();
        let writers: Option<Vec<&str>> = w
            .as_sequence()
            .map(|xs| xs.iter().filter_map(Value::as_str).collect());
        match writers {
            Some(ws) if ws.len() == seq(Some(w)).len() => {
                let outside: Vec<&str> =
                    ws.iter().copied().filter(|x| !packed.contains(x)).collect();
                if !outside.is_empty() {
                    step.refuse(
                        &wp,
                        "volume_writer_outside",
                        &format!(
                            "{} not packed in unit {un}: only the workload {un} mounts the volume",
                            outside.join(", ")
                        ),
                    );
                    return None;
                }
                step.mapped(
                    &wp,
                    &format!("parts.{un}"),
                    &format!("written by {}, parts packed in workload {un}, which mounts the volume; the writers have no field of their own", ws.join(", ")),
                );
            }
            _ => {
                step.refuse(&wp, "volume_form", "writers is a list of part names");
                return None;
            }
        }
    }
    for (k, _) in entries(Some(c.claim)) {
        if !CLAIM_FIELDS.contains(&k) {
            step.loss(
                &format!("{cp}.{k}"),
                None,
                "a claim field this translator does not read",
            );
        }
    }
    v.insert(s("source"), source(digest, c.source));
    Some((Value::Mapping(v), per))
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

/// The local images of a bundle's units by the part name each unit's workload is written under
/// ([`lower_names`]): each image a unit's code names by `name:tag` alone on a local target
/// (`target.images: local`). The architecture holds none of them (`image_digest_missing`); the
/// generator reads them as the binding's `local_images`.
pub fn local_images(b: &Value) -> Vec<(String, String)> {
    seq(b.get("units"))
        .iter()
        .filter_map(|u| {
            let name = str_at(u, &["name"])?;
            let (r, _, _) = image(b, u).ok()?;
            let label = crate::config::label_of(name);
            let name = if crate::config::part_name(&label) {
                label
            } else {
                name.to_owned()
            };
            crate::generate::split_image(&r)
                .2
                .is_none()
                .then_some((name, r))
        })
        .collect()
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

/// An external part, never deployed: a principal becomes an actor, its kind the principal's when
/// that is a kind of block `actors` (none otherwise, which the check refuses as `unknown_block`);
/// any other part keeps the block of its source as its kind and the kind of its source as its
/// `variant`. Both carry `external: true` and the entry's `reach` when it declares one. `pp` is
/// the part's coverage object and source: the path the bundle holds the part at.
fn external_part(
    step: &mut Step,
    digest: &str,
    (pn, pp): (&str, &str),
    p: &Value,
    e: Option<&Value>,
    ep: &str,
) -> Value {
    let principal = str_at(p, &["block"]) == Some("principal");
    // In `packing.document.external` an entry's `kind` is the part's block, not a kind.
    let entry_kind = e
        .and_then(|e| e.get("kind"))
        .filter(|_| !ep.starts_with("packing.document.external"));
    let kind = entry_kind.or_else(|| p.get("kind"));
    let mut a = Mapping::new();
    if principal {
        let actor = kind.and_then(Value::as_str).filter(|k| {
            crate::arch::format::get().kinds.get(*k).map(String::as_str) == Some("actors")
        });
        if let Some(k) = actor {
            a.insert(s("kind"), s(k));
        }
    } else {
        if let Some(x) = p.get("block") {
            a.insert(s("kind"), x.clone());
        }
        if let Some(k) = kind {
            a.insert(s("variant"), k.clone());
        }
    }
    a.insert(s("external"), Value::Bool(true));
    step.mapped(
        pp,
        &format!("parts.{pn}"),
        if principal {
            "an external principal: an actor"
        } else {
            "an external dependency: never deployed, keeps the block of its source as its kind"
        },
    );
    step.place(Placement::Kept);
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
    a.insert(s("source"), source(digest, pp));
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

    let kind = str_at(u, &["kind"]).unwrap_or("");
    let mut wkind = match accepts::unit_kind(TRANSLATOR, kind) {
        Ok(k) => k,
        Err((rule, note)) => {
            step.refuse(&up, &rule, &note);
            "service".into()
        }
    };
    // Static code with a UI role: the code kind decides the workload kind (translation/accepts.yaml).
    if let Some(ck) = str_at(u, &["code", "kind"]) {
        let roles: Vec<accepts::Role> = seq(u.get("roles"))
            .iter()
            .filter_map(Value::as_str)
            .filter_map(accepts::role)
            .collect();
        match accepts::code_kind(TRANSLATOR, ck) {
            Some((to, needs)) if needs.is_none_or(|n| roles.iter().any(|r| r.to == n)) => {
                wkind = to.to_owned();
            }
            Some(_) => step.refuse(
                &format!("{up}.code.kind"),
                "code_kind",
                &format!("code of kind {ck} on a unit with no role whose `to` is frontend (translation/accepts.yaml)"),
            ),
            None => step.refuse(
                &format!("{up}.code.kind"),
                "code_kind",
                &format!("code of kind {ck}: not under code_kinds of translation/accepts.yaml"),
            ),
        }
    }
    if accepts::unit_kind(TRANSLATOR, kind).is_ok() {
        let how = if wkind == "frontend" {
            " (static code with a UI role)"
        } else {
            ""
        };
        step.mapped(
            &up,
            &format!("parts.{un}"),
            &format!("a unit of kind {kind}: a workload of kind {wkind}{how}"),
        );
    }
    let agent = wkind == "agent";
    let frontend = wkind == "frontend";
    w.insert(s("kind"), s(&wkind));
    if agent {
        shape(step, u, &up, un, &mut w);
    }
    w.insert(s("in"), s(scope));
    if u.get("clock").is_some() {
        step.loss(
            &format!("{up}.clock"),
            None,
            "the clock that wakes the unit (every, first firing, overlap policy): no construct in this slice; its cron rule is the unit's `schedule`",
        );
    }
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
    } else if frontend {
        web_bundle(step, u, &up, un, &mut w);
    } else if let Some((r, role)) = image_role(u) {
        role_image(step, b, &up, un, &r, &role, &mut w);
    } else {
        match image(b, u) {
            Ok((r, _, _)) if crate::generate::split_image(&r).2.is_none() => step.loss(
                &format!("{up}.code.runtime"),
                None,
                &format!("a local image (target.images local) by name:tag, {r}, without a digest: not written into the architecture, where a workload image names its digest (image_digest_missing); it is the binding's, and generate kubernetes reads it from the bundle (local_images.{un}); nothing pins its bytes"),
            ),
            Ok((r, note, loss)) => {
                let (r, note) = match tagged(b, &r) {
                    Some(t) => (t, format!("{note}; the tag from the runtime's `tag` field")),
                    None => (r, note),
                };
                w.insert(s("image"), s(&r));
                let (obj, to) = (format!("{up}.code.runtime"), format!("parts.{un}.image"));
                if loss {
                    step.loss(&obj, Some(&to), &note);
                } else {
                    step.mapped(&obj, &to, &note);
                }
                unit_image(step, b, u, un, &r);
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
    let mut from_binding = false;
    for k in ["cpu_millis", "memory_mib"] {
        // A frontend's claims may come from the binding (`claims.<unit>`), as agenticspec writes them.
        let given = at(u, &["claims", k]).or_else(|| {
            let x = at(b, &["binding", "document", "claims", un, k]).filter(|_| frontend);
            from_binding |= x.is_some();
            x
        });
        if let Some(x) = given {
            claims.insert(s(k), x.clone());
        }
    }
    w.insert(s("claims"), Value::Mapping(claims));
    let note = if from_binding {
        "cpu and memory; what the unit does not give from the binding's claims.<unit>"
    } else {
        "cpu and memory"
    };
    step.mapped(&cp, &format!("parts.{un}.claims"), note);
    let accelerators = at(u, &["claims", "accelerators"])
        .and_then(Value::as_u64)
        .unwrap_or(0);
    // Only a service or a process asks for devices (docs/layers/workloads.md § Devices).
    if accelerators > 0 && wkind == "service" {
        let mut d = Mapping::new();
        d.insert(s("kind"), s("accelerator"));
        d.insert(s("count"), n(accelerators));
        w.insert(s("devices"), list(vec![Value::Mapping(d)]));
        step.mapped(
            &format!("{cp}.accelerators"),
            &format!("parts.{un}.devices"),
            &format!("{accelerators} accelerator device(s) of its node, kind accelerator"),
        );
    } else if accelerators > 0 {
        step.not_expressed(
            &format!("{cp}.accelerators"),
            &format!("a workload of kind {wkind} holds no devices; only a service or a process asks for them"),
            None,
            &format!("{accelerators} accelerators: left out, the workload written with its cpu and memory claims"),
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
    if frontend {
        route(step, b, u, &up, un, &served, &mut w);
    } else if !served.is_empty() {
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
            (Some("tcp"), _) => {
                if c.get("path").is_some() || c.get("command").is_some() {
                    step.refuse(
                        &obj,
                        "check_form",
                        "a tcp check takes only `port`: it passes when a TCP connection opens",
                    );
                    continue;
                }
                m.insert(s("kind"), s("tcp"));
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
        // A frontend's check port may come from the binding (`checks.<unit>.<check>.port`).
        let bound = at(b, &["binding", "document", "checks", un, cn, "port"]).filter(|_| frontend);
        if let Some(p) = c.get("port").or(bound) {
            if p.as_u64().is_none() {
                step.refuse(&obj, "check_form", "a check's port is an integer");
                continue;
            }
            m.insert(s("port"), p.clone());
        }
        checks.insert(s(cn), Value::Mapping(m));
        let note = match (c.get("port"), bound) {
            (Some(_), _) => "probe target: the check's own port",
            (None, Some(_)) => "probe target: the port the binding's checks.<unit>.<check> gives",
            (None, None) => "the check names no port",
        };
        step.mapped(&obj, &format!("parts.{un}.checks.{cn}"), note);
    }
    w.insert(s("checks"), Value::Mapping(checks));

    // An Interface port is read with the ingress entries ([`interface_ports`]).
    for (i, p) in seq(u.get("ports")).iter().enumerate() {
        if is_interface(p) {
            continue;
        }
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
    config(step, b, u, &up, un, frontend, &mut w);
    scratch(step, u, &up, un, &mut w);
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
            ("frontend", ..) => step.mapped(
                &obj,
                &format!("parts.{un}.kind"),
                &format!("the workload kind frontend; grants: {}", role.grants),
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

/// Where the bundle's binding gives a unit's variable `name` as `{served_names: host_port}`
/// (agenticspec 033f7f9, R129), in agenticspec's order of the unit's sources: its entry of
/// `packing.units`, then each of its parts by name.
fn served_names(b: &Value, u: &Value, name: &str) -> Option<String> {
    let binding = at(b, &["binding", "document"])?;
    let un = str_at(u, &["name"])?;
    let is = |v: Option<&Value>| {
        v.and_then(Value::as_mapping).is_some_and(|m| m.len() == 1)
            && v.and_then(|v| str_at(v, &["served_names"])) == Some("host_port")
    };
    let mut sources = Vec::new();
    for (i, x) in seq(at(binding, &["packing", "units"])).iter().enumerate() {
        if str_at(x, &["name"]) == Some(un) {
            sources.push((format!("packing.units[{i}]"), x));
        }
    }
    let mut parts: Vec<&str> = seq(u.get("parts"))
        .iter()
        .filter_map(Value::as_str)
        .collect();
    parts.sort_unstable();
    for p in parts {
        if let Some(x) = at(binding, &["parts", p]) {
            sources.push((format!("parts.{p}"), x));
        }
    }
    sources
        .into_iter()
        .find(|(_, x)| is(at(x, &["env", name])))
        .map(|(at, _)| format!("binding.document.{at}.env.{name}"))
}

/// A unit's configuration (agenticspec 277e0e5: `config: {env: {<NAME>: <text> | {secret: <name>,
/// key?: <key>}}, args: [<text>]}`) onto its workload's `environment` and `args`
/// (`story:workload-config-env-args`): a text as written, a secret by name and key, never a value.
/// A name or value of another form is refused (`unit_config_form`); a frontend's config is a loss
/// (code in the caller's browser has no environment and no arguments); another member of `config`
/// is listed as not read. `secret_files` (agenticspec d34ea91, its R120: `[{path, secret, key?}]`)
/// maps onto the workload's `secret_files` ([`secret_files`]). A text agenticspec filled in for
/// `{served_names: host_port}` (033f7f9, R129) is that text; its note names the binding's value
/// ([`served_names`]).
fn config(
    step: &mut Step,
    b: &Value,
    u: &Value,
    up: &str,
    un: &str,
    frontend: bool,
    w: &mut Mapping,
) {
    let Some(c) = u.get("config") else {
        return;
    };
    let cp = format!("{up}.config");
    if frontend {
        step.loss(
            &cp,
            None,
            "a frontend runs in the caller's browser: it has no environment and no arguments",
        );
        return;
    }
    if !c.is_mapping() {
        step.refuse(
            &cp,
            "unit_config_form",
            "a unit's config is {env?, args?, secret_files?}",
        );
        return;
    }
    for (k, _) in entries(Some(c)) {
        if !matches!(k, "env" | "args" | "secret_files") {
            step.loss(
                &format!("{cp}.{k}"),
                None,
                "a config member this translator does not read",
            );
        }
    }
    if let Some(env) = c.get("env") {
        if !env.is_mapping() {
            step.refuse(
                &format!("{cp}.env"),
                "unit_config_form",
                "env is a map from a variable name to a text or {secret: <name>, key?: <key>}",
            );
        }
        let mut m = Mapping::new();
        for (name, v) in entries(Some(env)) {
            let obj = format!("{cp}.env.{name}");
            let to = format!("parts.{un}.environment.{name}");
            if !crate::config::variable(name) {
                step.refuse(
                    &obj,
                    "unit_config_form",
                    "a variable name is a letter or _, then letters, digits and _",
                );
                continue;
            }
            if v.is_mapping() {
                let Some((secret, key)) = crate::config::secret_ref(v) else {
                    step.refuse(
                        &obj,
                        "unit_config_form",
                        "a value that is no text is {secret: <name>, key?: <key>}: a secret by name, never its value",
                    );
                    continue;
                };
                let mut r = Mapping::new();
                r.insert(s("secret"), s(secret));
                if let Some(k) = key {
                    r.insert(s("key"), s(k));
                }
                m.insert(s(name), Value::Mapping(r));
                let key = match key {
                    Some(k) => format!("key {k}"),
                    None => format!("key {name}, the variable name"),
                };
                step.mapped(
                    &obj,
                    &to,
                    &format!("Secret {secret}, {key}: by name, never a value"),
                );
            } else if let Some(t) = text(v) {
                m.insert(s(name), s(&t));
                match served_names(b, u, name) {
                    Some(from) => step.mapped(
                        &obj,
                        &to,
                        &format!("a text: the names unit {un} is reached under (<unit>:<port> of each port it serves, each export address), which agenticspec filled in for {{served_names: host_port}} of {from}; each unit's workload keeps the unit's name"),
                    ),
                    None => step.mapped(&obj, &to, "a text"),
                }
            } else {
                step.refuse(
                    &obj,
                    "unit_config_form",
                    "an env value is a text or {secret: <name>, key?: <key>}",
                );
            }
        }
        if !m.is_empty() {
            w.insert(s("environment"), Value::Mapping(m));
        }
    }
    if let Some(a) = c.get("args") {
        let obj = format!("{cp}.args");
        if crate::config::args_form(a) {
            let words: Vec<Value> = seq(Some(a))
                .iter()
                .filter_map(text)
                .map(|x| s(&x))
                .collect();
            step.mapped(
                &obj,
                &format!("parts.{un}.args"),
                &format!("the program's arguments, in order ({})", words.len()),
            );
            w.insert(s("args"), list(words));
        } else {
            step.refuse(&obj, "unit_config_form", "args is a list of strings");
        }
    }
    if let Some(f) = c.get("secret_files") {
        secret_files(step, f, &cp, un, w);
    }
}

/// A unit's `config.secret_files` (agenticspec d34ea91, R120: `[{path: <abs>, secret: <name>,
/// key?: <key>}]`, sorted by path) onto the workload's `secret_files` (`[{secret, key?, path}]`),
/// field by field: `secret` to `secret`, `key` to `key`, `path` to `path`. A secret by name, never
/// a value; each entry names the Secret the cluster must hold. A value that is no list, or an
/// entry of another form (another key, no `secret` or no `path`), is refused
/// (`unit_config_form`); a path that is not absolute is the check's (`secret_file_relative`).
fn secret_files(step: &mut Step, f: &Value, cp: &str, un: &str, w: &mut Mapping) {
    let obj = format!("{cp}.secret_files");
    let Some(xs) = f.as_sequence() else {
        step.refuse(
            &obj,
            "unit_config_form",
            "secret_files is a list of {path: <abs>, secret: <name>, key?: <key>}",
        );
        return;
    };
    let mut out = Vec::new();
    for (i, x) in xs.iter().enumerate() {
        let eo = format!("{obj}[{i}]");
        let Some(file) = crate::config::secret_file(x) else {
            step.refuse(
                &eo,
                "unit_config_form",
                "a secret file is {path: <abs>, secret: <name>, key?: <key>}: a secret by name, never its value",
            );
            continue;
        };
        let mut m = Mapping::new();
        m.insert(s("secret"), s(file.secret));
        if let Some(k) = file.key {
            m.insert(s("key"), s(k));
        }
        m.insert(s("path"), s(file.path));
        let keys = match file.key {
            Some(k) => format!("key {k}"),
            None => "every key it holds".to_owned(),
        };
        step.mapped(
            &eo,
            &format!("parts.{un}.secret_files[{}]", out.len()),
            &format!(
                "Secret {}, {keys}: by name, never a value; a file read-only at {}",
                file.secret, file.path
            ),
        );
        out.push(Value::Mapping(m));
    }
    if !out.is_empty() {
        w.insert(s("secret_files"), list(out));
    }
}

/// A unit's `scratch` (agenticspec d34ea91, R118: `[{mount: <abs>, size?: <size>}]`, sorted by
/// mount) onto the workload's `scratch` (`[{path, size?, medium?}]`), field by field: `mount` to
/// `path`, `size` to `size`; agenticspec names no medium, so none is written (`disk`, the
/// default). A value that is no list, or an entry of another form (another key, no `mount`, a
/// size that is no whole number with `Ki`, `Mi`, `Gi` or `Ti`), is refused (`unit_scratch_form`);
/// a mount that is not absolute is the check's (`scratch_path_form`).
fn scratch(step: &mut Step, u: &Value, up: &str, un: &str, w: &mut Mapping) {
    let Some(v) = u.get("scratch") else {
        return;
    };
    let obj = format!("{up}.scratch");
    let Some(xs) = v.as_sequence() else {
        step.refuse(
            &obj,
            "unit_scratch_form",
            "a unit's scratch is a list of {mount: <abs>, size?: <n>Ki | Mi | Gi | Ti}",
        );
        return;
    };
    let mut out = Vec::new();
    for (i, x) in xs.iter().enumerate() {
        let eo = format!("{obj}[{i}]");
        let keys: Vec<&str> = entries(Some(x)).iter().map(|(k, _)| *k).collect();
        let mount = str_at(x, &["mount"]).filter(|m| !m.trim().is_empty());
        let size = x
            .get("size")
            .map(|z| text(z).filter(|z| crate::config::size_form(z)));
        let why = if !x.is_mapping() || keys.len() != x.as_mapping().map_or(0, Mapping::len) {
            Some("a scratch directory is {mount: <abs>, size?: <size>}".to_owned())
        } else if let Some(k) = keys.iter().find(|k| !matches!(**k, "mount" | "size")) {
            Some(format!("{k}: a scratch directory has mount and size alone"))
        } else if mount.is_none() {
            Some("a scratch directory needs a mount, the path of the directory".to_owned())
        } else if size == Some(None) {
            Some("size is a whole number with Ki, Mi, Gi or Ti".to_owned())
        } else {
            None
        };
        if let Some(why) = why {
            step.refuse(&eo, "unit_scratch_form", &why);
            continue;
        }
        let mount = mount.unwrap_or_default();
        let mut m = Mapping::new();
        m.insert(s("path"), s(mount));
        let mut note = format!("a directory of each instance at {mount}");
        if let Some(Some(z)) = &size {
            m.insert(s("size"), s(z));
            note.push_str(&format!(", at most {z}"));
        }
        note.push_str(", on disk: agenticspec names no medium");
        step.mapped(&eo, &format!("parts.{un}.scratch[{}]", out.len()), &note);
        out.push(Value::Mapping(m));
    }
    if !out.is_empty() {
        w.insert(s("scratch"), list(out));
    }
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
        (_, None | Some(Some("schedule")), Some(cal)) if !cal.trim().is_empty() && !is_cron(&cal) => {
            step.refuse(
                &format!("{up}.schedule"),
                "schedule_not_cron",
                &format!("unit {un}: its schedule {cal:?} is not a cron rule of five fields"),
            )
        }
        (_, Some(Some("schedule")), None) if u.get("clock").is_some() => step.refuse(
            &format!("{up}.schedule"),
            "schedule_not_cron",
            &format!(
                "unit {un}: shape scheduled with a clock (every {}) and no `schedule`: agenticspec states no exact cron rule for it",
                at(u, &["clock", "every"]).and_then(text).unwrap_or_else(|| "?".into())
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
            Ok((r, note, loss)) => {
                pkg.insert(s("runtime"), map([("image", s(&r))]));
                let obj = format!("{up}.code.runtime");
                if loss {
                    step.loss(&obj, Some(&rto), &note);
                } else {
                    step.mapped(&obj, &rto, &note);
                }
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

/// The image a core or service unit's binding names for it: its own (`packing.units[].image`),
/// else the one its parts name (`parts.<part>.image`), as agenticspec picks it. Listed as the
/// source of the workload's image when its digest is the one of the unit's `code.runtime`
/// (`image`); refused `unit_image_mismatch` when it differs.
fn unit_image(step: &mut Step, b: &Value, u: &Value, un: &str, image: &str) {
    let digest_of = |v: &Value| -> Option<String> {
        match v {
            Value::String(x) => x.split_once('@').map(|(_, d)| d.to_owned()),
            _ => str_at(v, &["digest"]).map(String::from),
        }
    };
    let listed = seq(at(b, &["binding", "document", "packing", "units"]))
        .iter()
        .enumerate()
        .find(|(_, x)| str_at(x, &["name"]) == Some(un))
        .and_then(|(i, x)| {
            x.get("image").map(|v| {
                (
                    format!("binding.document.packing.units[{i}].image"),
                    "the unit's own image",
                    v,
                )
            })
        });
    let named = || {
        seq(u.get("parts"))
            .iter()
            .filter_map(Value::as_str)
            .find_map(|p| {
                at(b, &["binding", "document", "parts", p, "image"]).map(|v| {
                    (
                        format!("binding.document.parts.{p}.image"),
                        "the image the unit's part names",
                        v,
                    )
                })
            })
    };
    let Some((obj, what, v)) = listed.or_else(named) else {
        return;
    };
    let ours = image.split_once('@').map(|(_, d)| d);
    match (digest_of(v), ours) {
        (Some(d), Some(o)) if d != o => step.refuse(
            &obj,
            "unit_image_mismatch",
            &format!("{what} has digest {d}; the unit's code.runtime has {o}"),
        ),
        _ => step.mapped(
            &obj,
            &format!("parts.{un}.image"),
            &format!("{what}: the image of this workload, the same as the unit's code.runtime"),
        ),
    }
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

/// A runtime's image as `name:tag`, the tag from its image reference or its `tag`; `None` with
/// neither.
fn tagged_ref(image: &str, r: &Value) -> Option<String> {
    let (name, tag, _) = crate::generate::split_image(image);
    tag.or_else(|| str_at(r, &["tag"]))
        .map(|t| format!("{name}:{t}"))
}

/// The sha256 digest the bundle states for the local image `name:tag`, with the entry it came
/// from: a runtime of the bundle's `runtimes` or of the binding's whose image is that name and tag
/// (the tag in its image reference or its `tag`; a `runtimes` entry keyed by `name:tag` too),
/// its digest from its image reference, its `digest`, or a `runtimes` key that is the digest.
fn local_digest<'a>(b: &'a Value, image: &str) -> Option<(&'a str, String)> {
    let (name, Some(tag), _) = crate::generate::split_image(image) else {
        return None;
    };
    let members = [
        (b.get("runtimes"), "runtimes"),
        (
            at(b, &["binding", "document", "runtimes"]),
            "binding.document.runtimes",
        ),
    ];
    members.into_iter().find_map(|(member, base)| {
        entries(member).into_iter().find_map(|(k, r)| {
            let (rn, rtag, rdig) = crate::generate::split_image(str_at(r, &["image"])?);
            let rtag = rtag.or_else(|| str_at(r, &["tag"]));
            let keyed = base == "runtimes" && k == image;
            if !keyed && (rn != name || rtag != Some(tag)) {
                return None;
            }
            let key = (base == "runtimes").then_some(k);
            rdig.or_else(|| str_at(r, &["digest"]))
                .or(key)
                .filter(|d| d.starts_with("sha256:"))
                .map(|d| (d, format!("{base}.{k}")))
        })
    })
}

/// The image of a unit as `name[:tag]@sha256:<digest>`: from the unit's code when it names one, or from
/// the bundle's `runtimes` entry of the unit's digest; on a local target (`target.images: local`)
/// also `name:tag`, with the digest a runtime of the bundle states for it ([`local_digest`]), else
/// without one, with loss. The note, and whether it is a loss.
/// The role a unit's code names (`code: {role}`, no `code.runtime`) when the accepted list maps
/// that role to the workload's image (`to: image`, as `model-server`). Any other unit, a core or
/// service unit among them, keeps its image from `code.runtime` ([`image`]).
fn image_role(u: &Value) -> Option<(String, accepts::Role)> {
    if u.get("code").and_then(|c| c.get("runtime")).is_some() {
        return None;
    }
    let r = str_at(u, &["code", "role"])?;
    accepts::role(r)
        .filter(|role| role.to == "image")
        .map(|role| (r.to_owned(), role))
}

/// The image of a unit whose code names a role: the runtime the bundle binds to that role
/// ([`role_runtime`]), by digest; refused when neither the bundle nor its binding binds one
/// with a sha256 digest (`role_runtime_unbound`).
fn role_image(
    step: &mut Step,
    b: &Value,
    up: &str,
    un: &str,
    r: &str,
    role: &accepts::Role,
    w: &mut Mapping,
) {
    let obj = format!("{up}.code.role");
    match role_runtime(b, r) {
        Some((image, from, _)) => {
            w.insert(s("image"), s(&image));
            step.mapped(
                &obj,
                &format!("parts.{un}.image"),
                &format!(
                    "the image bound to role {r} in {from} (runtimes.{r}), by digest; grants: {}",
                    role.grants
                ),
            );
        }
        None => step.refuse(
            &obj,
            "role_runtime_unbound",
            &format!("unit {un} runs the runtime bound to role {r}; neither the bundle's runtimes nor its binding's runtimes bind {r} to an image with a sha256 digest"),
        ),
    }
}

fn image(b: &Value, u: &Value) -> Result<(String, String, bool), String> {
    let code = str_at(u, &["code", "runtime"]).ok_or("the unit names no code.runtime")?;
    if let Some((_, d)) = code.split_once('@') {
        return if d.starts_with("sha256:") {
            Ok((
                code.to_owned(),
                "the unit's code names the image with its digest".into(),
                false,
            ))
        } else {
            Err("code.runtime names an image without a sha256 digest".into())
        };
    }
    if !code.starts_with("sha256:") {
        let (_, tag, _) = crate::generate::split_image(code);
        if images(b) == Ok(Some("local")) && tag.is_some() {
            if let Some((d, from)) = local_digest(b, code) {
                return Ok((
                    format!("{code}@{d}"),
                    format!("a local image (target.images local) by name:tag, its digest from {from}: the target's own store resolves it by name:tag; the digest names its bytes"),
                    false,
                ));
            }
            return Ok((
                code.to_owned(),
                "a local image (target.images local) by name:tag, without a digest: the target's own store resolves it; nothing pins its bytes".into(),
                true,
            ));
        }
        return Err("code.runtime is neither name@sha256:<digest> nor a digest".into());
    }
    let r = runtime(b, code).ok_or("no runtimes entry for the unit's digest")?;
    let image = str_at(r, &["image"]).ok_or("the runtime names no image")?;
    match image.split_once('@') {
        Some((_, d)) if d == code => Ok((
            image.to_owned(),
            "runtimes.<digest>.image names the image with its digest".into(),
            false,
        )),
        Some(_) => Err("the runtime's image digest differs from the unit's".into()),
        None => Ok((
            format!("{image}@{code}"),
            "image name from runtimes.<digest>.image, digest from code.runtime".into(),
            false,
        )),
    }
}

/// The package of a frontend workload: a web bundle by the digest of the unit's static code, its
/// archive name as provenance (`code: {kind: static, archive, digest}`).
fn web_bundle(step: &mut Step, u: &Value, up: &str, un: &str, w: &mut Mapping) {
    let mut pkg = Mapping::new();
    pkg.insert(s("kind"), s("web_bundle"));
    let to = format!("parts.{un}.package");
    match str_at(u, &["code", "digest"]).filter(|d| d.starts_with("sha256:")) {
        Some(d) => {
            pkg.insert(s("digest"), s(d));
            step.mapped(
                &format!("{up}.code.digest"),
                &format!("{to}.digest"),
                "the web bundle by digest, an artifact (layer 4)",
            );
        }
        None => step.refuse(
            &format!("{up}.code.digest"),
            "package_digest_missing",
            &format!("frontend {un}: its static code names no sha256 digest"),
        ),
    }
    if let Some(a) = str_at(u, &["code", "archive"]) {
        pkg.insert(s("archive"), s(a));
        step.mapped(
            &format!("{up}.code.archive"),
            &format!("{to}.archive"),
            "the archive's name in the bundle's files, kept as provenance",
        );
    }
    w.insert(s("package"), Value::Mapping(pkg));
}

/// The route of a frontend (its one served port, path `/`) and, from the unit's `upstream: {unit,
/// port, path}`, a forward of `path` on the same route to that unit's port with the `use` port it
/// exposes. The forward exposes the upstream through the frontend's own route, so the use port is
/// public by it (no `frontend_use_not_public`).
fn route(
    step: &mut Step,
    b: &Value,
    u: &Value,
    up: &str,
    un: &str,
    served: &[Value],
    w: &mut Mapping,
) {
    let one = match served {
        [one] => one,
        _ => {
            step.refuse(
                &format!("{up}.ingress"),
                "route_form",
                &format!(
                    "frontend {un} is served on {} ports; a frontend has one route",
                    served.len()
                ),
            );
            return;
        }
    };
    let mut r = Mapping::new();
    match one {
        Value::Mapping(m) => {
            for (k, v) in m {
                r.insert(k.clone(), v.clone());
            }
        }
        port => {
            r.insert(s("port"), port.clone());
            r.insert(s("bind"), s("all"));
        }
    }
    r.insert(s("path"), s("/"));
    w.insert(s("route"), Value::Mapping(r));
    let Some(x) = u.get("upstream") else {
        return;
    };
    let obj = format!("{up}.upstream");
    for (k, _) in entries(Some(x)) {
        if !matches!(k, "unit" | "port" | "path" | "secret") {
            step.loss(
                &format!("{obj}.{k}"),
                None,
                "an upstream member this translator does not read",
            );
        }
    }
    if let Some(secret) = x.get("secret") {
        let name = text(secret).unwrap_or_default();
        let to = str_at(x, &["unit"]).unwrap_or("");
        step.refuse(
            &format!("{obj}.secret"),
            "upstream_secret_unsupported",
            &format!("frontend {un} presents secret {name} to its upstream unit {to}: no construct, a frontend holds no secret and a forward presents no credential"),
        );
    }
    let unit = str_at(x, &["unit"]);
    let port = at(x, &["port"]).and_then(Value::as_u64);
    let path = str_at(x, &["path"]).unwrap_or("/");
    let known = |x: &str| {
        x != un
            && seq(b.get("units"))
                .iter()
                .any(|v| str_at(v, &["name"]) == Some(x))
    };
    let (Some(unit), Some(port)) = (unit.filter(|x| known(x)), port) else {
        step.refuse(
            &obj,
            "upstream_unknown",
            &format!(
                "frontend {un}: upstream names no other unit of the bundle, or no integer port"
            ),
        );
        return;
    };
    w.insert(
        s("forward"),
        list(vec![map([
            ("path", s(path)),
            ("to", s(unit)),
            ("port", n(port)),
        ])]),
    );
    w.insert(
        s("ports"),
        list(vec![map([
            ("name", s(unit)),
            ("direction", s("out")),
            ("kind", s("use")),
            ("to", s(unit)),
            ("port", n(port)),
            ("exposed_by", s("forward")),
        ])]),
    );
    step.mapped(
        &obj,
        &format!("parts.{un}.forward[0]"),
        &format!("a route at {path} on the frontend's route, forwarded to {unit} port {port}, and the use port parts.{un}.ports[0] it exposes"),
    );
}
