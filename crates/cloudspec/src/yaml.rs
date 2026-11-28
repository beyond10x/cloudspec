//! Small helpers over `serde_norway::Value`. A `Mapping` keeps insertion order, so a document built
//! here prints its keys in the order they were inserted, the same bytes on every run.

use std::fmt::Write as _;
use std::path::Path;

use serde_norway::{Mapping, Value};
use sha2::{Digest, Sha256};

pub fn load(path: &Path) -> Result<(Value, String), String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let value = serde_norway::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok((value, text))
}

pub fn to_string(value: &Value) -> Result<String, String> {
    serde_norway::to_string(value).map_err(|e| e.to_string())
}

pub fn map<const N: usize>(pairs: [(&str, Value); N]) -> Value {
    let mut m = Mapping::new();
    for (k, v) in pairs {
        m.insert(s(k), v);
    }
    Value::Mapping(m)
}

pub fn s(x: &str) -> Value {
    Value::String(x.to_owned())
}

pub fn n(x: u64) -> Value {
    Value::Number(x.into())
}

pub fn list(items: Vec<Value>) -> Value {
    Value::Sequence(items)
}

pub fn at<'a>(v: &'a Value, path: &[&str]) -> Option<&'a Value> {
    path.iter().try_fold(v, |v, k| v.get(k))
}

pub fn str_at<'a>(v: &'a Value, path: &[&str]) -> Option<&'a str> {
    at(v, path).and_then(Value::as_str)
}

pub fn seq(v: Option<&Value>) -> &[Value] {
    v.and_then(Value::as_sequence)
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

/// The pairs of a mapping whose keys are strings, in document order.
pub fn entries(v: Option<&Value>) -> Vec<(&str, &Value)> {
    v.and_then(Value::as_mapping)
        .map(|m| {
            m.iter()
                .filter_map(|(k, v)| Some((k.as_str()?, v)))
                .collect()
        })
        .unwrap_or_default()
}

/// A scalar as text: a string as it is, a number or a bool printed.
pub fn text(v: &Value) -> Option<String> {
    match v {
        Value::String(x) => Some(x.clone()),
        Value::Number(x) => Some(x.to_string()),
        Value::Bool(x) => Some(x.to_string()),
        _ => None,
    }
}

/// The destination name of an egress entry: a plain name, else its `name`, else its `to`.
pub fn dest(v: &Value) -> Option<String> {
    text(v)
        .or_else(|| str_at(v, &["name"]).map(Into::into))
        .or_else(|| str_at(v, &["to"]).map(Into::into))
}

pub fn sha256(bytes: &[u8]) -> String {
    let mut out = String::from("sha256:");
    for b in Sha256::digest(bytes) {
        let _ = write!(out, "{b:02x}");
    }
    out
}
