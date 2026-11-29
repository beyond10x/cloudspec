//! What the architecture check knows about `cloudspec-architecture/2`: the fields of the document,
//! of a part by block and kind, of a link and of a part's service figures (`service.rs`), the
//! values of each enum field, and the one kind vocabulary: every kind name with the block it
//! belongs to (`kinds`), the block of a part being worked out from its `kind`.
//!
//! The source is the hand-maintained table `format/table.yaml`; each field there cites where
//! `blocks/` declares it, and an enum field names its type in `blocks/`. `cloudspec format`
//! compiles the table against the IR of `blocks/` (`ess specify compile --format json`): every
//! citation must resolve, every enum gets its variants as wire values (snake case), and the table's
//! `extra` values are added after them. The result is `format/format.json`, compiled into the CLI;
//! `format/SHA256SUMS` holds the digest of its sources, compared by `task check:format`.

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
}

#[derive(Deserialize, Serialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Kind {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(default)]
    pub fields: BTreeMap<String, Field>,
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
}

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
    pub blocks: BTreeMap<String, Block>,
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

/// The table compiled against the IR, as the bytes of `format/format.json`.
pub fn compile(ir_doc: &Json, table: &str) -> Result<String, String> {
    let mut f: Format = serde_norway::from_str(table).map_err(|e| format!("table: {e}"))?;
    if f.format != TABLE {
        return Err(format!("table: format {:?} is not {TABLE}", f.format));
    }
    let ir = ir(ir_doc);
    let mut errors = Vec::new();
    for (name, field) in &mut f.link {
        resolve_field(&ir, &format!("link.{name}"), field, &mut errors);
    }
    for (name, field) in &mut f.service {
        resolve_field(&ir, &format!("service.{name}"), field, &mut errors);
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
        for (name, field) in &mut b.fields {
            resolve_field(&ir, &format!("blocks.{bn}.{name}"), field, &mut errors);
        }
        for (kn, k) in &mut b.kinds {
            for (name, field) in &mut k.fields {
                resolve_field(
                    &ir,
                    &format!("blocks.{bn}.kinds.{kn}.{name}"),
                    field,
                    &mut errors,
                );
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
    let mut text = serde_json::to_string_pretty(&f).map_err(|e| e.to_string())?;
    text.push('\n');
    Ok(text)
}

/// `cloudspec format --ir <blocks-ir.json> --table <table.yaml> --out <format.json>`.
pub fn cmd(args: &[String]) -> Result<std::process::ExitCode, String> {
    let need = |name: &str| {
        crate::flag(args, name).ok_or(format!(
            "usage: cloudspec format --ir <blocks-ir.json> --table <table.yaml> --out <format.json> (missing {name})"
        ))
    };
    let (ir_path, table_path, out) = (need("--ir")?, need("--table")?, need("--out")?);
    let ir_doc = crate::read_json(&ir_path)?;
    let table = std::fs::read_to_string(&table_path).map_err(|e| format!("{table_path}: {e}"))?;
    let text = compile(&ir_doc, &table)?;
    std::fs::write(&out, text).map_err(|e| format!("{out}: {e}"))?;
    Ok(std::process::ExitCode::SUCCESS)
}
