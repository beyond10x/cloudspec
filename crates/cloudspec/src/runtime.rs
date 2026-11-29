//! The runtime ports an architecture needs (`docs/layers.md` § Derived runtime ports), derived
//! from the format table: every construct of `format/table.yaml` (a block, a kind, a field, a
//! value of a field, a top-level field of the document, a field every part carries) names the
//! ports of `format/ports.yaml` it needs, and this module collects them over one architecture.
//!
//! - A part that is `external` is never deployed and needs nothing; a link to it does.
//! - A part needs the ports of its kind's block and of the kind itself (both by the field
//!   `kind`), each field it carries (the field's ports and those of each of its values,
//!   `value_needs`), and each field of the document's `part` list it carries (the block's
//!   `part_needs`, else the document's: a volume `per` a workload needs `volumes`, one `in` a
//!   workload `zone-volumes`). A field it does not carry reads its `default` value.
//! - A need `when: cross_node` holds on a link whose two ends may run on different nodes: not
//!   both in scopes placed on one host, and not from a caller outside the architecture. A need `when: unprovided` holds on a contract need that no
//!   other part of the architecture provides and no part of that contract's block declares.
//! - A top-level field of the document that needs a port (`border`) is needed by each part it
//!   names.
//! - With a binding, a certificate it names for an endpoint (`certificates.<endpoint>`) needs
//!   `certificates`.
//!
//! The answer lists the needed ports in the order of `ports.yaml`, each with its operations and
//! the parts and fields that need it (`needed_by`), in document order.

use std::collections::BTreeMap;

use serde::Serialize;
use serde_norway::Value;

use crate::arch::format::{self, block_of, Field, Need};
use crate::yaml::{entries, seq, str_at};

/// A part and the field of it that needs a port. A link is named by its caller (`from`) and the
/// field `links[<i>].<field>`; a part named by a top-level field by that field (`border`).
#[derive(Serialize, Clone, PartialEq, Eq, Debug)]
pub struct By {
    pub part: String,
    pub field: String,
}

/// One port an architecture needs.
#[derive(Serialize, Clone, Debug)]
pub struct Needed {
    pub port: String,
    pub id: String,
    pub operations: Vec<String>,
    pub needed_by: Vec<By>,
}

struct Acc {
    by: BTreeMap<String, Vec<By>>,
}

impl Acc {
    fn add(&mut self, ports: &[String], part: &str, field: &str) {
        for p in ports {
            let list = self.by.entry(p.clone()).or_default();
            let b = By {
                part: part.into(),
                field: field.into(),
            };
            if !list.contains(&b) {
                list.push(b);
            }
        }
    }
}

/// A value matches a key of `value_needs`: a text equal to it, a mapping with the key, or a
/// mapping whose `kind` or `contract` (its major dropped) is the key.
fn matches_here(v: &Value, key: &str) -> bool {
    match v {
        Value::String(s) => s == key,
        Value::Bool(b) => b.to_string() == key,
        Value::Mapping(m) => {
            m.contains_key(key)
                || str_at(v, &["kind"]) == Some(key)
                || str_at(v, &["contract"]).map(|c| crate::contracts::reference(c).0) == Some(key)
        }
        _ => false,
    }
}

/// [`matches_here`] on the value or one level below it: an item of a list, a value of a mapping.
fn matches(v: &Value, key: &str) -> bool {
    matches_here(v, key)
        || match v {
            Value::Sequence(xs) => xs.iter().any(|x| matches_here(x, key)),
            Value::Mapping(m) => m.values().any(|x| x.is_mapping() && matches_here(x, key)),
            _ => false,
        }
}

/// The host a part runs on when it is fixed: the placement `host` of the scope it is in.
fn host_of<'a>(parts: &[(&'a str, &'a Value)], name: &'a str) -> Option<&'a str> {
    let scope = crate::arch::scope_of(parts, name)?;
    let (_, s) = parts.iter().find(|(n, _)| *n == scope)?;
    str_at(s, &["placement", "host"])
}

/// A link whose two ends may run on different nodes: either end is in no scope placed on a
/// host, or they are on two hosts. A caller outside the architecture (`external`) enters through
/// the border, which names its own need.
fn cross_node(parts: &[(&str, &Value)], l: &Value) -> bool {
    let (Some(from), Some(to)) = (str_at(l, &["from"]), str_at(l, &["to"])) else {
        return true;
    };
    let external = parts
        .iter()
        .any(|(n, p)| *n == from && p.get("external").and_then(Value::as_bool) == Some(true));
    if external {
        return false;
    }
    match (host_of(parts, from), host_of(parts, to)) {
        (Some(a), Some(b)) => a != b,
        _ => true,
    }
}

/// A contract need of the part `pn` that no other part provides and no part of the contract's
/// block declares, on a contract that is not `own`, the contracts the field gives ports of
/// their own (`value_needs`).
fn unprovided(
    parts: &[(&str, &Value)],
    links: &[Value],
    pn: &str,
    v: &Value,
    own: &[&String],
) -> bool {
    seq(Some(v))
        .iter()
        .any(|x| unprovided_one(parts, links, pn, x, own))
}

/// [`unprovided`] on one contract need `x`.
fn unprovided_one(
    parts: &[(&str, &Value)],
    links: &[Value],
    pn: &str,
    x: &Value,
    own: &[&String],
) -> bool {
    let Some(c) = str_at(x, &["contract"]) else {
        return false;
    };
    let contract = crate::contracts::reference(c).0;
    !own.iter().any(|o| o.as_str() == contract)
        && crate::contracts::providers(parts, links, pn, contract).is_empty()
        && !parts.iter().any(|(_, p)| block_of(p) == Some(contract))
}

/// The port of a managed service: what a contract part, and a contract need no part provides,
/// needs of a runtime.
pub const MANAGED: &str = "managed-services";

/// Whether the contract need `x` of the part `pn` (`p`) needs [`MANAGED`]: its field `needs`
/// names that port `when: unprovided`, and `x` holds the condition ([`unprovided`] on this one
/// need: no other part provides its contract, no part of the contract's block is declared, and
/// the field gives the contract no ports of its own).
pub fn managed_need(
    parts: &[(&str, &Value)],
    links: &[Value],
    pn: &str,
    p: &Value,
    x: &Value,
) -> bool {
    let fmt = format::get();
    let Some(b) = block_of(p).and_then(|b| fmt.blocks.get(b)) else {
        return false;
    };
    let f = str_at(p, &["kind"])
        .and_then(|k| b.kinds.get(k))
        .and_then(|k| k.fields.get("needs"))
        .or_else(|| b.fields.get("needs"));
    let Some(f) = f else {
        return false;
    };
    let own: Vec<&String> = f.value_needs.keys().collect();
    f.needs.iter().any(|n| n == MANAGED)
        && f.when.as_deref() == Some("unprovided")
        && unprovided_one(parts, links, pn, x, &own)
}

/// Whether the part `p` is a contract part, a need on a contract of its own: its block needs
/// [`MANAGED`] (`format/table.yaml`, the contracts of layer 1).
pub fn managed_part(p: &Value) -> bool {
    block_of(p)
        .and_then(|b| format::get().blocks.get(b))
        .is_some_and(|b| b.needs.iter().any(|n| n == MANAGED))
}

/// What the conditions of [`format::WHEN`] read about the part or link at hand.
struct Ctx<'a> {
    parts: &'a [(&'a str, &'a Value)],
    links: &'a [Value],
    /// The part (empty on a link).
    part: &'a str,
    /// On a link: its two ends may run on different nodes.
    cross: bool,
    /// On a part: its `visibility` is `public`.
    public: bool,
}

impl Ctx<'_> {
    /// Whether a need's condition holds for the field `f` with the value `v`.
    fn holds(&self, when: Option<&String>, f: &Field, v: Option<&Value>) -> bool {
        match when.map(String::as_str) {
            None => true,
            Some("cross_node") => self.cross,
            Some("public") => self.public,
            Some("unprovided") => v.is_some_and(|v| {
                let own: Vec<&String> = f.value_needs.keys().collect();
                unprovided(self.parts, self.links, self.part, v, &own)
            }),
            Some(_) => false,
        }
    }
}

/// The ports of one field a part or a link carries (`v`), or of its default when `v` is `None`.
fn field(acc: &mut Acc, ctx: &Ctx, f: &Field, v: Option<&Value>, part: &str, at: &str) {
    match v {
        Some(v) => {
            if ctx.holds(f.when.as_ref(), f, Some(v)) {
                acc.add(&f.needs, part, at);
            }
            for (key, n) in &f.value_needs {
                if matches(v, key) && ctx.holds(n.when.as_ref(), f, Some(v)) {
                    acc.add(&n.needs, part, at);
                }
            }
        }
        None => {
            if let Some(n) = f.default.as_ref().and_then(|d| f.value_needs.get(d)) {
                if ctx.holds(n.when.as_ref(), f, None) {
                    acc.add(&n.needs, part, at);
                }
            }
        }
    }
}

fn need(acc: &mut Acc, n: &Need, part: &str, at: &str) {
    if n.when.is_none() {
        acc.add(&n.needs, part, at);
    }
}

/// The ports `arch` needs (groups stripped: they have no runtime meaning; each value a search
/// may change read as its `value`, `marked.rs`), with `binding` when
/// one is given, in the order of `ports.yaml`.
pub fn derive(arch: &Value, binding: Option<&Value>) -> Vec<Needed> {
    let fmt = format::get();
    let arch = crate::arch::groups::ungrouped(&crate::marked::unmark(arch));
    let parts = entries(arch.get("parts"));
    let links = seq(arch.get("links"));
    let mut acc = Acc {
        by: BTreeMap::new(),
    };
    for (pn, p) in &parts {
        if p.get("external").and_then(Value::as_bool) == Some(true) {
            continue;
        }
        let Some(b) = block_of(p).and_then(|b| fmt.blocks.get(b)) else {
            continue;
        };
        acc.add(&b.needs, pn, "kind");
        let mut fields: Vec<(&String, &Field)> = b.fields.iter().collect();
        if !b.kinds.is_empty() {
            let Some(k) = str_at(p, &["kind"]).and_then(|k| b.kinds.get(k)) else {
                continue;
            };
            acc.add(&k.needs, pn, "kind");
            fields.extend(k.fields.iter());
        }
        for (name, _) in entries(Some(p)) {
            if !fmt.part.iter().any(|x| x == name) || name == "kind" {
                continue;
            }
            if let Some(n) = b.part_needs.get(name).or_else(|| fmt.part_needs.get(name)) {
                need(&mut acc, n, pn, name);
            }
        }
        let ctx = Ctx {
            parts: &parts,
            links,
            part: pn,
            cross: false,
            public: str_at(p, &["visibility"]) == Some("public"),
        };
        for (name, f) in fields {
            field(&mut acc, &ctx, f, p.get(name), pn, name);
        }
    }
    for (i, l) in links.iter().enumerate() {
        let from = str_at(l, &["from"]).unwrap_or("");
        let ctx = Ctx {
            parts: &parts,
            links,
            part: "",
            cross: cross_node(&parts, l),
            public: false,
        };
        for (name, v) in entries(Some(l)) {
            if let Some(f) = fmt.link.get(name) {
                field(
                    &mut acc,
                    &ctx,
                    f,
                    Some(v),
                    from,
                    &format!("links[{i}].{name}"),
                );
            }
        }
    }
    for (name, v) in entries(Some(&arch)) {
        let Some(n) = fmt.document_needs.get(name) else {
            continue;
        };
        if n.needs.is_empty() {
            continue;
        }
        match v.as_sequence() {
            Some(xs) => {
                for x in xs.iter().filter_map(Value::as_str) {
                    need(&mut acc, n, x, name);
                }
            }
            None => need(&mut acc, n, "", name),
        }
    }
    if let Some(b) = binding {
        for (endpoint, _) in entries(b.get("certificates")) {
            acc.add(
                &["certificates".to_owned()],
                endpoint,
                "binding.certificates",
            );
        }
    }
    fmt.ports
        .iter()
        .filter_map(|p| {
            let by = acc.by.remove(&p.port)?;
            Some(Needed {
                port: p.port.clone(),
                id: p.id.clone(),
                operations: p.operations.clone(),
                needed_by: by,
            })
        })
        .collect()
}

/// Whether every device the part `part` of `arch` asks for is optional: the workload runs
/// without them where the port `devices` is not served.
fn optional_devices(arch: &Value, part: &str) -> bool {
    entries(arch.get("parts"))
        .iter()
        .find(|(n, _)| *n == part)
        .is_some_and(|(_, p)| {
            let all = seq(p.get("devices"));
            let admitted = crate::arch::devices::of(p);
            !all.is_empty()
                && admitted.len() == all.len()
                && admitted.iter().all(|(_, d)| d.optional)
        })
}

/// The ports `arch` needs that the generate target `target` does not serve, each refused in
/// `step` by name (`port_not_served`) at `parts.<part>.<field>` (a link at its own path), for the
/// parts the step already lists (`parts.<part>`, or a link `links[<i>]`): a target that writes
/// one scope refuses the ports of that scope only. A part whose devices are all optional is not
/// refused for them: it runs without them, and the generator lists each with loss. Nor is an
/// endpoint `generate kubernetes` writes as the host of an Ingress rule refused for `dns` and
/// `certificates`: the record that points the host at the cluster's ingress and the host's
/// certificate are the target's, and the generator lists both with loss (`story:endpoint-host`).
pub fn refuse_unserved(
    step: &mut crate::cover::Step,
    target: &str,
    arch: &Value,
    binding: Option<&Value>,
) {
    let fmt = format::get();
    let serves: &[String] = fmt
        .targets
        .get(target)
        .map(|t| t.serves.as_slice())
        .unwrap_or(&[]);
    let listed: Vec<String> = step.entries.iter().map(|e| e.object.clone()).collect();
    let covers = |object: &str| {
        listed
            .iter()
            .any(|o| o == object || o.starts_with(&format!("{object}.")))
    };
    let selected = |part: &str| {
        // A target that writes one scope lists the parts of the others as not selected.
        !step_notes(step, &format!("parts.{part}")).any(|n| n.contains("not selected"))
    };
    let mut refusals = Vec::new();
    for n in derive(arch, binding) {
        if serves.contains(&n.port) {
            continue;
        }
        for b in &n.needed_by {
            let (object, owner) = match b.field.split_once('.') {
                Some((link, _)) if b.field.starts_with("links[") => {
                    (b.field.clone(), link.to_owned())
                }
                _ => (
                    format!("parts.{}.{}", b.part, b.field),
                    format!("parts.{}", b.part),
                ),
            };
            if !covers(&owner) || (owner.starts_with("parts.") && !selected(&b.part)) {
                continue;
            }
            if b.field == "devices" && optional_devices(arch, &b.part) {
                continue;
            }
            if target == "kubernetes"
                && matches!(n.port.as_str(), "dns" | "certificates")
                && crate::generate::ingress_hosted(arch, &b.part)
            {
                continue;
            }
            refusals.push((n.port.clone(), n.id.clone(), object, b.clone()));
        }
    }
    for (port, id, object, b) in refusals {
        step.refuse_port(
            &object,
            &port,
            &format!(
                "part {} field {} needs the runtime port {port} ({id}), which generate {target} does not serve",
                b.part, b.field
            ),
        );
    }
}

fn step_notes<'a>(
    step: &'a crate::cover::Step,
    object: &'a str,
) -> impl Iterator<Item = &'a str> + 'a {
    step.entries
        .iter()
        .filter(move |e| e.object == object)
        .map(|e| e.note.as_str())
}

/// `cloudspec ports [--json] [--binding <file>] <architecture-or-bundle>`: the architecture
/// check first (a bundle translated in memory); on a violation its report and exit 1. Then the
/// ports the architecture needs: with `--json` one answer `{architecture, ports: [{port, id,
/// operations, needed_by: [{part, field}]}]}`, else one line per port. Exit 2 and no answer on a
/// usage error.
pub fn cmd(args: &[String]) -> Result<std::process::ExitCode, String> {
    let usage = || {
        format!(
            "usage: cloudspec ports [--json] [--binding <file>] <architecture>\n{}",
            crate::USAGE
        )
    };
    let mut json = false;
    let mut binding = None;
    let mut files = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => json = true,
            "--binding" => {
                binding = Some(args.get(i + 1).ok_or_else(usage)?.clone());
                i += 1;
            }
            a if a.starts_with("--") => {
                return Err(format!("ports: unknown flag {a}\n{}", usage()))
            }
            a => files.push(a.to_owned()),
        }
        i += 1;
    }
    let [file] = files.as_slice() else {
        return Err(usage());
    };
    let mut steps = Vec::new();
    let (arch, _, _) = crate::architecture(file, &mut steps)?;
    let bound = binding
        .as_deref()
        .map(|p| crate::yaml::load(std::path::Path::new(p)).map(|(v, _)| v))
        .transpose()?;
    let report = crate::arch::report_against(
        file,
        &arch,
        false,
        None,
        binding.as_deref().zip(bound.as_ref()),
        None,
    );
    let refused = steps.iter().any(|s| s.refused().next().is_some());
    if !report.valid || refused {
        crate::arch::print_json(std::slice::from_ref(&report))?;
        crate::cover::report_refused(&steps);
        return Ok(std::process::ExitCode::from(1));
    }
    let ports = derive(&arch, bound.as_ref());
    if json {
        #[derive(Serialize)]
        struct Answer<'a> {
            architecture: &'a str,
            ports: &'a [Needed],
        }
        let mut text = serde_json::to_string_pretty(&Answer {
            architecture: str_at(&arch, &["architecture"]).unwrap_or(""),
            ports: &ports,
        })
        .map_err(|e| e.to_string())?;
        text.push('\n');
        print!("{text}");
    } else {
        for p in &ports {
            let by: Vec<String> = p
                .needed_by
                .iter()
                .map(|b| format!("{}.{}", b.part, b.field))
                .collect();
            println!("{} ({}): {}", p.port, p.id, by.join(", "));
        }
    }
    Ok(std::process::ExitCode::SUCCESS)
}
