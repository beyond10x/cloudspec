//! Small helpers over `serde_norway::Value`. A `Mapping` keeps insertion order, so a document built
//! here prints its keys in the order they were inserted, the same bytes on every run.

use std::fmt::Write as _;
use std::path::Path;

use serde_norway::{Mapping, Value};
use sha2::{Digest, Sha256};

pub fn load(path: &Path) -> Result<(Value, String), String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let value = serde_norway::from_str(&text).map_err(|e| {
        let hint = unquoted_placeholder(&text)
            .map(|line| format!("; line {line}: an unquoted ${{…}} in a YAML flow sequence ([…]) is no plain scalar, quote it ('${{home}}/…')"))
            .unwrap_or_default();
        format!("{}: {e}{hint}", path.display())
    })?;
    Ok((value, text))
}

/// The line (from 1) of the first `${` that starts an item of a flow sequence unquoted: after
/// `[` or `,` and blanks, on a line that opens a `[`.
fn unquoted_placeholder(text: &str) -> Option<usize> {
    text.lines().enumerate().find_map(|(i, line)| {
        let open = line.find('[')?;
        let mut prev = '[';
        for c in line[open + 1..].chars() {
            match c {
                '$' if matches!(prev, '[' | ',') => return Some(i + 1),
                ' ' | '\t' => continue,
                c => prev = c,
            }
        }
        None
    })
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

/// Standard base64 (RFC 4648, `+` and `/`, `=` padding), on one line.
pub fn base64_encode(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let b = |i: usize| u32::from(c.get(i).copied().unwrap_or(0));
        let n = (b(0) << 16) | (b(1) << 8) | b(2);
        for i in 0..4 {
            if i <= c.len() {
                out.push(char::from(ALPHABET[(n >> (18 - 6 * i) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// Standard base64 (RFC 4648, `+` and `/`, `=` padding) decoded; white space is skipped. `None`
/// when the text is no valid base64.
pub fn base64_decode(text: &str) -> Option<Vec<u8>> {
    let digits: Vec<u8> = text.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if !digits.len().is_multiple_of(4) {
        return None;
    }
    let value = |c: u8| match c {
        b'A'..=b'Z' => Some(c - b'A'),
        b'a'..=b'z' => Some(c - b'a' + 26),
        b'0'..=b'9' => Some(c - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    };
    let mut out = Vec::with_capacity(digits.len() / 4 * 3);
    let chunks = digits.len() / 4;
    for (i, q) in digits.chunks(4).enumerate() {
        let pad = q.iter().rev().take_while(|c| **c == b'=').count();
        if pad > 2 || (pad > 0 && i + 1 != chunks) {
            return None;
        }
        let mut n: u32 = 0;
        for c in &q[..4 - pad] {
            n = (n << 6) | u32::from(value(*c)?);
        }
        n <<= 6 * pad as u32;
        let bytes = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
        out.extend_from_slice(&bytes[..3 - pad]);
    }
    Some(out)
}
