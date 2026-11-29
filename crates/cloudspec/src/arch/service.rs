//! The service figures of a part (`story:load-profile-format`, `docs/layers.md` § Load profiles
//! and service figures): what one instance of the part takes to answer a request. A part carries
//! them under `service:` in the architecture, a load profile overrides them per part, and
//! `translation/block-service.yaml` holds the defaults per block kind. The fields are those of
//! the format table's `service` section:
//!
//! - `time_ms`: the service time in milliseconds, one distribution: `{fixed: <ms>}`,
//!   `{exponential: <mean ms>}` or `{lognormal: {median: <ms>, p99: <ms>}}`, each number above 0
//!   and `p99` above `median`;
//! - `concurrency`: the requests one instance serves at once, a whole number of at least 1;
//! - `error_rate`: the share of requests that fail, a number from 0 up to, not including, 1.
//!
//! `service_form`: a figure of another form, at its field. The check reads the form alone; the
//! load model reads the numbers.

use serde_norway::Value;

use super::Checker;
use crate::yaml::entries;

pub const FORM: &str = "service_form";

/// The forms of a time distribution in `unit` (`ms`, `s`).
pub(super) fn forms(unit: &str) -> String {
    format!(
        "one distribution: {{fixed: <{unit}>}}, {{exponential: <mean {unit}>}} or {{lognormal: {{median: <{unit}>, p99: <{unit}>}}}}"
    )
}

/// A finite number above 0.
fn positive(v: &Value) -> Option<f64> {
    v.as_f64().filter(|x| x.is_finite() && *x > 0.0)
}

/// `service_form` for each fault of the figure `v` at `path`, subject the part.
pub(super) fn figure(c: &mut Checker, subject: &str, path: &str, v: &Value) {
    let fields: Vec<&str> = c.format.service.keys().map(String::as_str).collect();
    let given = entries(Some(v));
    if v.as_mapping().is_none() || given.is_empty() {
        c.add(
            FORM,
            subject,
            path,
            format!("{path}: a mapping of {}, at least one", fields.join(", ")),
        );
        return;
    }
    for (k, x) in given {
        let fp = format!("{path}.{k}");
        let why = match k {
            _ if !fields.contains(&k) => Some(format!(
                "a field a service figure does not declare (fields: {})",
                fields.join(", ")
            )),
            "time_ms" => time(x).err(),
            "concurrency" => (!x.as_u64().is_some_and(|n| n >= 1))
                .then(|| "a whole number of at least 1".to_owned()),
            "error_rate" => (!x
                .as_f64()
                .is_some_and(|e| e.is_finite() && (0.0..1.0).contains(&e)))
            .then(|| "a number from 0 up to, not including, 1".to_owned()),
            _ => None,
        };
        if let Some(why) = why {
            c.add(FORM, subject, &fp, format!("{fp}: {why}"));
        }
    }
}

/// The form of a service time distribution, in milliseconds.
fn time(v: &Value) -> Result<(), String> {
    distribution(v, "ms", "milliseconds")
}

/// The form of a time distribution in `unit` (`ms`, `s`; `word` spells it out): one of `fixed`,
/// `exponential` (its mean) and `lognormal` (`median`, `p99`), each number above 0.
pub(super) fn distribution(v: &Value, unit: &str, word: &str) -> Result<(), String> {
    let one = entries(Some(v));
    let [(dist, x)] = one.as_slice() else {
        return Err(forms(unit));
    };
    match *dist {
        "fixed" | "exponential" => positive(x)
            .map(|_| ())
            .ok_or(format!("{dist}: a number of {word} above 0")),
        "lognormal" => {
            let keys: Vec<&str> = entries(Some(x)).iter().map(|(k, _)| *k).collect();
            let (median, p99) = (
                x.get("median").and_then(positive),
                x.get("p99").and_then(positive),
            );
            match (median, p99) {
                _ if keys.len() != 2 => Err("lognormal: {median, p99} and nothing else".into()),
                (Some(m), Some(p)) if p > m => Ok(()),
                (Some(_), Some(_)) => Err("lognormal: p99 lies above median".into()),
                _ => Err(format!(
                    "lognormal: median and p99, each a number of {word} above 0"
                )),
            }
        }
        _ => Err(forms(unit)),
    }
}
