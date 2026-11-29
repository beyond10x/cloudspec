//! Values a search may change, written `{value, vary}` in a composed architecture (`docs/layers.md`
//! § Layout): a mapping of exactly `value` and `vary`, at any depth of the
//! document. `vary` is a non-empty list of values, or a mapping of exactly `min`, `max` and
//! `step`, each a number or each a text of a number and one unit suffix (`2`, `0.5`, `3s`,
//! `1Gi`), `step` above 0, `min` not above `max`, at most [`MAX_VALUES`] values. These are the
//! forms metaspec's search reads (metaspec `schema/metaspec-graph-1.schema.json`, `$defs/marker`;
//! its story `search-candidate-space`). A mapping of `value` and `vary` in another form is no such
//! value and stays the field it is.
//!
//! The check judges each such value by its `value` and holds each entry of a list to the values
//! of an enum field; `simulate` and the generators read the document with each value in its place
//! ([`unmark`]).

use serde_norway::{Mapping, Value};

/// The most values a range `{min, max, step}` may give.
pub const MAX_VALUES: f64 = 100_000.0;

/// The `value` and the `vary` of a value a search may change; none for any other value.
pub fn parts(v: &Value) -> Option<(&Value, &Value)> {
    let m = v.as_mapping()?;
    if m.len() != 2 {
        return None;
    }
    let (value, vary) = (m.get("value")?, m.get("vary")?);
    vary_form(vary).then_some((value, vary))
}

/// The document with each value a search may change replaced by its `value`.
pub fn unmark(v: &Value) -> Value {
    if let Some((value, _)) = parts(v) {
        return value.clone();
    }
    match v {
        Value::Mapping(m) => Value::Mapping(
            m.iter()
                .map(|(k, x)| (k.clone(), unmark(x)))
                .collect::<Mapping>(),
        ),
        Value::Sequence(s) => Value::Sequence(s.iter().map(unmark).collect()),
        other => other.clone(),
    }
}

/// Whether `vary` is a non-empty list or a range `{min, max, step}`.
fn vary_form(vary: &Value) -> bool {
    match vary {
        Value::Sequence(s) => !s.is_empty(),
        Value::Mapping(m) if m.len() == 3 => match (m.get("min"), m.get("max"), m.get("step")) {
            (Some(min), Some(max), Some(step)) => range(min, max, step),
            _ => false,
        },
        _ => false,
    }
}

/// `min`, `max` and `step` all numbers, or all texts of a number with one unit suffix; `step`
/// above 0, `min` not above `max`, at most [`MAX_VALUES`] values.
fn range(min: &Value, max: &Value, step: &Value) -> bool {
    let read = |v: &Value| -> Option<(f64, Option<String>)> {
        match v {
            Value::Number(n) => n.as_f64().map(|x| (x, None)),
            Value::String(s) => quantity(s).map(|(x, unit)| (x, Some(unit))),
            _ => None,
        }
    };
    let (Some((lo, u1)), Some((hi, u2)), Some((by, u3))) = (read(min), read(max), read(step))
    else {
        return false;
    };
    u1 == u2 && u2 == u3 && by > 0.0 && lo <= hi && (hi - lo) / by + 1.0 <= MAX_VALUES
}

/// A text of a number and a unit suffix of letters (`3s`, `1Gi`, `0.5`, no suffix): the number
/// and the suffix.
fn quantity(s: &str) -> Option<(f64, String)> {
    let at = s.find(|c: char| c.is_ascii_alphabetic()).unwrap_or(s.len());
    let (number, unit) = s.split_at(at);
    if !unit.chars().all(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    let x: f64 = number.parse().ok()?;
    x.is_finite().then(|| (x, unit.to_owned()))
}
