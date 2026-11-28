//! The kinds table (`translation/kubernetes-kinds.yaml`, `cloudspec-kubernetes-kinds/1`,
//! `story:kubernetes-kinds-table`): what `translate kubernetes` makes of each `apiVersion` and
//! `kind`. A row maps the kind to a construct of the architecture format (a path of the format
//! table, with the `shape` of a workload), to a field of the binding (`binding`), or to nothing,
//! `ignored` with its reason; `cluster: true` marks a kind with no namespace. A kind not listed is
//! foreign. The file is compiled into the CLI and parsed once per run; a row that names a construct
//! the format does not know, or one this translator has no reading for, fails the run.

use std::collections::BTreeSet;
use std::sync::OnceLock;

use serde_norway::Value;

use super::kubernetes::Row;
use crate::yaml::{seq, str_at};

/// The path of the table in the repository, as the coverage report names it.
pub const PATH: &str = "translation/kubernetes-kinds.yaml";

const TEXT: &str = include_str!("../../../../translation/kubernetes-kinds.yaml");

const FORMAT: &str = "cloudspec-kubernetes-kinds/1";

/// The constructs `translate kubernetes` has a reading for.
const READ: [&str; 9] = [
    "scope",
    "workloads.service",
    "workloads.service.ports",
    "border",
    "workloads.service.environment",
    "workloads.service.secrets",
    "resources.volume",
    "workloads.service.needs",
    "links",
];

/// The shapes of a service workload the generator writes.
const SHAPES: [&str; 4] = ["service", "job", "schedule", "daemon"];

/// The top-level fields of a binding file.
const BINDING: [&str; 8] = [
    "roles",
    "needs",
    "image_build",
    "frontend",
    "images",
    "target",
    "local_images",
    "systemd",
];

/// One row: the kind, whether it has no namespace, and what it becomes.
pub struct Entry {
    pub api: String,
    pub kind: String,
    pub cluster: bool,
    pub row: Row,
}

pub struct Kinds {
    /// The sha256 of the table's bytes.
    pub digest: String,
    pub rows: Vec<Entry>,
}

impl Kinds {
    /// The row of an `apiVersion` and a `kind`.
    pub fn row(&self, api: &str, kind: &str) -> Option<&Entry> {
        self.rows.iter().find(|e| e.api == api && e.kind == kind)
    }
}

/// The table of this build, parsed on the first call.
pub fn get() -> Result<&'static Kinds, String> {
    static K: OnceLock<Result<Kinds, String>> = OnceLock::new();
    K.get_or_init(|| parse(TEXT))
        .as_ref()
        .map_err(|e| format!("{PATH}: {e}"))
}

/// Whether the format table knows a construct: a field of the document, a block, a kind or a
/// field of a block, or a field of a kind.
fn known(construct: &str) -> bool {
    let f = crate::arch::format::get();
    let segs: Vec<&str> = construct.split('.').collect();
    match segs.as_slice() {
        [one] => f.document.iter().any(|d| d == one) || f.blocks.contains_key(*one),
        [b, k] => f
            .blocks
            .get(*b)
            .is_some_and(|b| b.kinds.contains_key(*k) || b.fields.contains_key(*k)),
        [b, k, x] => f
            .blocks
            .get(*b)
            .and_then(|b| b.kinds.get(*k))
            .is_some_and(|k| k.fields.contains_key(*x)),
        _ => false,
    }
}

fn parse(text: &str) -> Result<Kinds, String> {
    let v: Value = serde_norway::from_str(text).map_err(|e| e.to_string())?;
    if str_at(&v, &["format"]) != Some(FORMAT) {
        return Err(format!("format is not {FORMAT}"));
    }
    let mut rows = Vec::new();
    let mut seen = BTreeSet::new();
    for (i, r) in seq(v.get("kinds")).iter().enumerate() {
        let (Some(api), Some(kind)) = (str_at(r, &["api_version"]), str_at(r, &["kind"])) else {
            return Err(format!("kinds[{i}]: api_version and kind are strings"));
        };
        let at = format!("kinds[{i}] ({api} {kind})");
        if !seen.insert((api, kind)) {
            return Err(format!("{at}: listed twice"));
        }
        let cluster = match r.get("cluster") {
            None => false,
            Some(x) => x
                .as_bool()
                .ok_or(format!("{at}: cluster is true or false"))?,
        };
        let shape = str_at(r, &["shape"]);
        let row = match (
            str_at(r, &["construct"]),
            str_at(r, &["binding"]),
            str_at(r, &["ignored"]),
        ) {
            (Some(c), None, None) => {
                if !known(c) {
                    return Err(format!("{at}: construct {c} is not in the format table"));
                }
                if !READ.contains(&c) {
                    return Err(format!("{at}: translate kubernetes has no reading for {c}"));
                }
                match (c, shape) {
                    ("workloads.service", Some(s)) if SHAPES.contains(&s) => {}
                    ("workloads.service", _) => {
                        return Err(format!("{at}: a shape of {}", SHAPES.join(", ")))
                    }
                    (_, Some(_)) => return Err(format!("{at}: a shape on {c}")),
                    _ => {}
                }
                Row::Construct {
                    construct: c.into(),
                    shape: shape.map(Into::into),
                }
            }
            (None, Some(b), None) if BINDING.contains(&b.split('.').next().unwrap_or("")) => {
                Row::Binding(b.into())
            }
            (None, None, Some(why)) if !why.trim().is_empty() => Row::Ignored(why.into()),
            _ => {
                return Err(format!(
                    "{at}: one of construct, binding (a field of {}) or ignored with a reason",
                    BINDING.join(", ")
                ))
            }
        };
        rows.push(Entry {
            api: api.into(),
            kind: kind.into(),
            cluster,
            row,
        });
    }
    Ok(Kinds {
        digest: crate::yaml::sha256(text.as_bytes()),
        rows,
    })
}
