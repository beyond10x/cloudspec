//! What the architecture check knows about `cloudspec-architecture/2`: the fields of the document,
//! of a part by block and kind, of a link, of a part's service figures (`service.rs`), of an entry
//! of `tiers` (`tier`, `tiers.rs`) and of an
//! out port of kind `metric` (`metric_port`, `telemetry.rs`) and of an in port of kind `session`
//! (`session_port`, `ports.rs`, `binding.rs`), the
//! values of each enum field, and the one kind vocabulary: every kind name with the block it
//! belongs to (`kinds`), the block of a part being worked out from its `kind`.
//!
//! The source is the hand-maintained table `format/table.yaml`; each field there cites where
//! `blocks/` declares it, and an enum field names its type in `blocks/`. `cloudspec format`
//! compiles the table against the IR of `blocks/` (`ess specify compile --format json`): every
//! citation must resolve, every enum gets its variants as wire values (snake case), and the table's
//! `extra` values are added after them. The result is `format/format.json`, compiled into the CLI;
//! `format/SHA256SUMS` holds the digest of its sources, compared by `task check:format`.
//!
//! Every construct of the table (a block, a kind, a field, a value of a field, each top-level
//! field of the document and each field of `part`) names the runtime ports it needs (`needs`), or
//! says in `ports_note` why it names none or only some; `cloudspec format` refuses one that does
//! neither, and a port that is not one of `format/ports.yaml` (`cloudspec-ports/1`, the ports with
//! their operations and refusals, and the ports each generate target serves), which it compiles
//! into the same file (`src/runtime.rs` derives the set an architecture needs).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use serde_json::Value as Json;

pub const FORMAT: &str = "cloudspec-format/1";
const TABLE: &str = "cloudspec-format-table/1";

#[derive(Deserialize, Serialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Field {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    #[serde(default, rename = "enum", skip_serializing_if = "Option::is_none")]
    pub enum_type: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// The accepted values: the enum's variants, then `extra`. Empty: any value.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<String>,
    /// The runtime ports the field needs when a part carries it (`ports.yaml`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub needs: Vec<String>,
    /// Why the field names no port, or names only some (`none: ...`, `unclear: ...`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ports_note: Option<String>,
    /// The condition under which `needs` holds ([`WHEN`]); absent: always.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
    /// The ports a value of the field needs besides the field's own: a text equal to the key, a
    /// mapping with the key, or a `kind` or `contract` equal to it, in the value or one level
    /// below it (a list's items, a mapping's values).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub value_needs: BTreeMap<String, Need>,
    /// The value `value_needs` reads when a part does not carry the field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
}

/// The ports one construct needs, or a note why it names none.
#[derive(Deserialize, Serialize, Default, Clone)]
#[serde(deny_unknown_fields)]
pub struct Need {
    /// Where `blocks/` declares a top-level field of the document; it must resolve.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// What the field is, when `blocks/` does not declare it or says less.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub needs: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ports_note: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
}

#[derive(Deserialize, Serialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Kind {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(default)]
    pub fields: BTreeMap<String, Field>,
    /// The ports a part of this kind needs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub needs: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ports_note: Option<String>,
}

#[derive(Deserialize, Serialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Block {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// The fields of the document's `part` list a part of this block takes; absent: all of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub fields: BTreeMap<String, Field>,
    /// The kinds of the block, each with its own fields; empty: `kind` is no field of its own.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub kinds: BTreeMap<String, Kind>,
    /// The ports a part of this block needs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub needs: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ports_note: Option<String>,
    /// The ports of a field of the `part` list on a part of this block, in place of the
    /// document's `part_needs` (a volume `per` or `in` a workload).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub part_needs: BTreeMap<String, Need>,
}

/// One runtime port of `ports.yaml`.
#[derive(Deserialize, Serialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Port {
    pub port: String,
    pub id: String,
    pub layer: String,
    pub summary: String,
    pub operations: Vec<String>,
    pub refusals: Vec<String>,
}

/// A generate target and the ports it serves.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Target {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    pub serves: Vec<String>,
}

/// `ports.yaml` (`cloudspec-ports/1`): the port vocabulary and the ports each generate target
/// serves.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Ports {
    format: String,
    #[serde(default)]
    #[allow(dead_code)]
    summary: Option<String>,
    shared_refusals: Vec<String>,
    ports: Vec<Port>,
    targets: BTreeMap<String, Target>,
}

/// The conditions a need may hold under: `cross_node`, a link whose two ends may run on
/// different nodes; `unprovided`, a contract need no part of the architecture provides (on a
/// contract the field gives no ports of its own); `public`, an endpoint of `visibility: public`.
pub const WHEN: [&str; 3] = ["cross_node", "unprovided", "public"];

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Format {
    pub format: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// Top-level fields of the document.
    pub document: Vec<String>,
    /// Fields every part may carry.
    pub part: Vec<String>,
    /// Fields an external part whose block is not a cloudspec block may carry besides `part`.
    pub external: Vec<String>,
    pub link: BTreeMap<String, Field>,
    /// The fields of a part's service figures (`service:` of a part, a part of a load profile,
    /// a row of `translation/block-service.yaml`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub service: BTreeMap<String, Field>,
    /// The fields an out port of kind `metric` takes besides those of every port
    /// (`docs/layers/workload-ports.md` § Metric ports).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub metric_port: BTreeMap<String, Field>,
    /// The fields a port of kind `session` takes besides those of every port
    /// (`docs/layers/workload-ports.md`, `ports.rs`, the binding rule `session_without_channel`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub session_port: BTreeMap<String, Field>,
    /// The fields of one entry of the document's `tiers` (`docs/layers/composition.md` § Tiers,
    /// `tiers.rs`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tier: BTreeMap<String, Field>,
    pub blocks: BTreeMap<String, Block>,
    /// The ports each top-level field of the document needs, one entry per field of `document`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub document_needs: BTreeMap<String, Need>,
    /// The ports each field of `part` needs, one entry per field of `part`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub part_needs: BTreeMap<String, Need>,
    /// The runtime ports, compiled from `ports.yaml`, in its order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ports: Vec<Port>,
    /// The refusals every port shares.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shared_refusals: Vec<String>,
    /// The generate targets, each with the ports it serves.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub targets: BTreeMap<String, Target>,
    /// The one kind vocabulary, compiled from `blocks`: each kind name with the block it belongs
    /// to. A block with kinds gives each of its kinds, a block without kinds its own name; a
    /// name two blocks give does not compile.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub kinds: BTreeMap<String, String>,
}

/// The compiled table of this build.
pub fn get() -> &'static Format {
    static F: OnceLock<Format> = OnceLock::new();
    F.get_or_init(|| {
        serde_json::from_str(include_str!("../../format/format.json"))
            .expect("format/format.json is a cloudspec-format/1 document")
    })
}

/// The block of a part, worked out from its `kind`: none when the kind is no kind of the format
/// (an external part that keeps a kind of its source) or the part names none.
pub fn block_of(p: &serde_norway::Value) -> Option<&'static str> {
    let kind = p.get("kind")?.as_str()?;
    get().kinds.get(kind).map(String::as_str)
}

/// The kind vocabulary of `blocks`, or one error per kind name two blocks give.
fn vocabulary(blocks: &BTreeMap<String, Block>) -> Result<BTreeMap<String, String>, Vec<String>> {
    let mut kinds: BTreeMap<String, String> = BTreeMap::new();
    let mut errors = Vec::new();
    for (bn, b) in blocks {
        let names: Vec<&String> = if b.kinds.is_empty() {
            vec![bn]
        } else {
            b.kinds.keys().collect()
        };
        for k in names {
            if let Some(other) = kinds.get(k) {
                errors.push(format!(
                    "kind {k}: given by two blocks, {other} and {bn}; a kind names one block"
                ));
            } else {
                kinds.insert(k.clone(), bn.clone());
            }
        }
    }
    if errors.is_empty() {
        Ok(kinds)
    } else {
        Err(errors)
    }
}

/// `Http` -> `http`, `ProcessSandbox` -> `process_sandbox`, `MicroVm` -> `micro_vm`.
fn snake(variant: &str) -> String {
    let mut out = String::new();
    for (i, c) in variant.chars().enumerate() {
        if c.is_ascii_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

/// The names of the IR of `blocks/`: domains, entities and types, and the fields of each entity
/// (with its identity) and of each struct type.
struct Ir {
    names: BTreeSet<String>,
    fields: BTreeMap<String, BTreeSet<String>>,
    enums: BTreeMap<String, Vec<String>>,
}

fn ir(doc: &Json) -> Ir {
    let mut names = BTreeSet::new();
    let mut fields: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut enums = BTreeMap::new();
    let field_names = |v: &Json| -> BTreeSet<String> {
        v.as_array()
            .into_iter()
            .flatten()
            .filter_map(|f| f["name"].as_str().map(Into::into))
            .collect()
    };
    for d in doc["domains"].as_object().into_iter().flatten() {
        names.insert(d.0.clone());
    }
    for (name, e) in doc["entities"].as_object().into_iter().flatten() {
        names.insert(name.clone());
        let mut f = field_names(&e["fields"]);
        if let Some(id) = e["identity"]["name"].as_str() {
            f.insert(id.into());
        }
        fields.insert(name.clone(), f);
    }
    for (name, t) in doc["types"].as_object().into_iter().flatten() {
        names.insert(name.clone());
        match t["body"]["kind"].as_str() {
            Some("enum") => {
                let variants = t["body"]["variants"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|v| v.as_str().or_else(|| v["name"].as_str()))
                    .map(snake)
                    .collect();
                enums.insert(name.clone(), variants);
            }
            Some("struct") => {
                fields.insert(name.clone(), field_names(&t["body"]["fields"]));
            }
            _ => {}
        }
    }
    Ir {
        names,
        fields,
        enums,
    }
}

impl Ir {
    /// A domain, an entity, a type, or `<entity or struct type>.<field>`.
    fn resolves(&self, name: &str) -> bool {
        self.names.contains(name)
            || name.rsplit_once('.').is_some_and(|(owner, field)| {
                self.fields.get(owner).is_some_and(|f| f.contains(field))
            })
    }
}

fn resolve_field(ir: &Ir, at: &str, f: &mut Field, errors: &mut Vec<String>) {
    if let Some(from) = &f.from {
        if !ir.resolves(from) {
            errors.push(format!("{at}: from {from} names nothing in blocks/"));
        }
    }
    f.values.clear();
    if let Some(t) = &f.enum_type {
        match ir.enums.get(t) {
            Some(v) => f.values.extend(v.iter().cloned()),
            None => errors.push(format!("{at}: enum {t} is no enum type in blocks/")),
        }
        for x in &f.extra {
            if f.values.contains(x) {
                errors.push(format!(
                    "{at}: extra value {x} is a variant of {t} now; drop it from extra"
                ));
            }
        }
    } else if !f.extra.is_empty() {
        errors.push(format!("{at}: extra without enum"));
    }
    f.values.extend(f.extra.iter().cloned());
}

/// The needs of one construct at `at`: each port is one of `ports`, the condition one of
/// [`WHEN`], and a construct that names no port says why in `ports_note`.
fn check_need(
    at: &str,
    needs: &[String],
    note: Option<&String>,
    when: Option<&String>,
    ports: &[String],
    errors: &mut Vec<String>,
) {
    for n in needs {
        if !ports.contains(n) {
            errors.push(format!("{at}: needs {n}, which is no port of ports.yaml"));
        }
    }
    if let Some(w) = when {
        if !WHEN.contains(&w.as_str()) {
            errors.push(format!("{at}: when {w} is none of {}", WHEN.join(", ")));
        }
    }
    if needs.is_empty() && note.is_none_or(|n| n.trim().is_empty()) {
        errors.push(format!(
            "{at}: names no port (needs) and says no note why (ports_note)"
        ));
    }
}

/// The needs of a field and of each of its values; a value of an enum field is one of its
/// values.
fn check_field_needs(at: &str, f: &Field, ports: &[String], errors: &mut Vec<String>) {
    check_need(
        at,
        &f.needs,
        f.ports_note.as_ref(),
        f.when.as_ref(),
        ports,
        errors,
    );
    for (v, n) in &f.value_needs {
        let vat = format!("{at}.value_needs.{v}");
        if !f.values.is_empty() && !f.values.contains(v) {
            errors.push(format!("{vat}: {v} is no value of the field"));
        }
        check_need(
            &vat,
            &n.needs,
            n.ports_note.as_ref(),
            n.when.as_ref(),
            ports,
            errors,
        );
    }
    if let Some(d) = &f.default {
        if !f.value_needs.contains_key(d) {
            errors.push(format!("{at}: default {d} has no value_needs entry"));
        }
    }
}

/// `ports.yaml` read and checked: unique names and ids, targets serving its ports only.
fn read_ports(text: &str, errors: &mut Vec<String>) -> Result<Ports, String> {
    let p: Ports = serde_norway::from_str(text).map_err(|e| format!("ports: {e}"))?;
    if p.format != PORTS {
        return Err(format!("ports: format {:?} is not {PORTS}", p.format));
    }
    let mut seen = BTreeSet::new();
    for x in &p.ports {
        if !seen.insert(x.port.clone()) || !seen.insert(format!("id {}", x.id)) {
            errors.push(format!("ports: {} ({}) is given twice", x.port, x.id));
        }
        if x.operations.is_empty() {
            errors.push(format!("ports.{}: no operation", x.port));
        }
    }
    for (t, target) in &p.targets {
        for s in &target.serves {
            if !p.ports.iter().any(|x| &x.port == s) {
                errors.push(format!("targets.{t}: serves {s}, which is no port"));
            }
        }
    }
    Ok(p)
}

const PORTS: &str = "cloudspec-ports/1";

/// The table compiled against the IR, with the ports of `ports.yaml`, as the bytes of
/// `format/format.json`.
pub fn compile(ir_doc: &Json, table: &str, ports: &str) -> Result<String, String> {
    let mut f: Format = serde_norway::from_str(table).map_err(|e| format!("table: {e}"))?;
    if f.format != TABLE {
        return Err(format!("table: format {:?} is not {TABLE}", f.format));
    }
    let ir = ir(ir_doc);
    let mut errors = Vec::new();
    let p = read_ports(ports, &mut errors)?;
    let names: Vec<String> = p.ports.iter().map(|x| x.port.clone()).collect();
    for (name, field) in &mut f.link {
        resolve_field(&ir, &format!("link.{name}"), field, &mut errors);
        check_field_needs(&format!("link.{name}"), field, &names, &mut errors);
    }
    for (name, field) in &mut f.service {
        resolve_field(&ir, &format!("service.{name}"), field, &mut errors);
        check_field_needs(&format!("service.{name}"), field, &names, &mut errors);
    }
    for (name, field) in &mut f.metric_port {
        resolve_field(&ir, &format!("metric_port.{name}"), field, &mut errors);
        check_field_needs(&format!("metric_port.{name}"), field, &names, &mut errors);
    }
    for (name, field) in &mut f.session_port {
        resolve_field(&ir, &format!("session_port.{name}"), field, &mut errors);
        check_field_needs(&format!("session_port.{name}"), field, &names, &mut errors);
    }
    for (name, field) in &mut f.tier {
        resolve_field(&ir, &format!("tier.{name}"), field, &mut errors);
        check_field_needs(&format!("tier.{name}"), field, &names, &mut errors);
    }
    for (list, needs, keys) in [
        ("document", &f.document_needs, &f.document),
        ("part", &f.part_needs, &f.part),
    ] {
        for k in keys {
            if let Some(from) = needs.get(k).and_then(|n| n.from.as_ref()) {
                if !ir.resolves(from) {
                    errors.push(format!(
                        "{list}_needs.{k}: from {from} names nothing in blocks/"
                    ));
                }
            }
            match needs.get(k) {
                Some(n) => check_need(
                    &format!("{list}_needs.{k}"),
                    &n.needs,
                    n.ports_note.as_ref(),
                    n.when.as_ref(),
                    &names,
                    &mut errors,
                ),
                None => errors.push(format!(
                    "{list}_needs.{k}: the field {k} of {list} names no port and says no note why"
                )),
            }
        }
        for k in needs.keys() {
            if !keys.contains(k) {
                errors.push(format!("{list}_needs.{k}: {k} is no field of {list}"));
            }
        }
    }
    for (bn, b) in &mut f.blocks {
        if let Some(from) = &b.from {
            if !ir.resolves(from) {
                errors.push(format!("blocks.{bn}: from {from} names nothing in blocks/"));
            }
        }
        for k in b.part.iter().flatten() {
            if !f.part.contains(k) {
                errors.push(format!("blocks.{bn}.part: {k} is no field of part"));
            }
        }
        check_need(
            &format!("blocks.{bn}"),
            &b.needs,
            b.ports_note.as_ref(),
            None,
            &names,
            &mut errors,
        );
        for (k, n) in &b.part_needs {
            let at = format!("blocks.{bn}.part_needs.{k}");
            if !b.part.as_ref().unwrap_or(&f.part).contains(k) {
                errors.push(format!("{at}: {k} is no field of part this block takes"));
            }
            if let Some(from) = &n.from {
                if !ir.resolves(from) {
                    errors.push(format!("{at}: from {from} names nothing in blocks/"));
                }
            }
            check_need(
                &at,
                &n.needs,
                n.ports_note.as_ref(),
                n.when.as_ref(),
                &names,
                &mut errors,
            );
        }
        for (name, field) in &mut b.fields {
            resolve_field(&ir, &format!("blocks.{bn}.{name}"), field, &mut errors);
            check_field_needs(&format!("blocks.{bn}.{name}"), field, &names, &mut errors);
        }
        for (kn, k) in &mut b.kinds {
            check_need(
                &format!("blocks.{bn}.kinds.{kn}"),
                &k.needs,
                k.ports_note.as_ref(),
                None,
                &names,
                &mut errors,
            );
            for (name, field) in &mut k.fields {
                let at = format!("blocks.{bn}.kinds.{kn}.{name}");
                resolve_field(&ir, &at, field, &mut errors);
                check_field_needs(&at, field, &names, &mut errors);
            }
        }
    }
    match vocabulary(&f.blocks) {
        Ok(kinds) => f.kinds = kinds,
        Err(mut e) => errors.append(&mut e),
    }
    if !errors.is_empty() {
        return Err(errors.join("\n"));
    }
    f.format = FORMAT.into();
    f.ports = p.ports;
    f.shared_refusals = p.shared_refusals;
    f.targets = p.targets;
    let mut text = serde_json::to_string_pretty(&f).map_err(|e| e.to_string())?;
    text.push('\n');
    Ok(text)
}

/// `cloudspec format --ir <blocks-ir.json> --table <table.yaml> --ports <ports.yaml> --out
/// <format.json>`.
pub fn cmd(args: &[String]) -> Result<std::process::ExitCode, String> {
    let need = |name: &str| {
        crate::flag(args, name).ok_or(format!(
            "usage: cloudspec format --ir <blocks-ir.json> --table <table.yaml> --ports <ports.yaml> --out <format.json> (missing {name})"
        ))
    };
    let (ir_path, table_path, ports_path, out) = (
        need("--ir")?,
        need("--table")?,
        need("--ports")?,
        need("--out")?,
    );
    let ir_doc = crate::read_json(&ir_path)?;
    let table = std::fs::read_to_string(&table_path).map_err(|e| format!("{table_path}: {e}"))?;
    let ports = std::fs::read_to_string(&ports_path).map_err(|e| format!("{ports_path}: {e}"))?;
    let text = compile(&ir_doc, &table, &ports)?;
    std::fs::write(&out, text).map_err(|e| format!("{out}: {e}"))?;
    Ok(std::process::ExitCode::SUCCESS)
}
