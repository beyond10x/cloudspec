//! The routes of a model gateway (`docs/layers.md` § Model routes): a workload that provides
//! `model_endpoint` and has one out port of kind `need` on `model_endpoint` per upstream declares
//! `routes: [{model, upstream, upstream_model?}]`, the model name a caller asks for, the upstream
//! need it goes to, and the model name that upstream expects (the same name when absent).
//!
//! - `unknown_value`: `routes` that is no list, or an entry that is no map of these three fields
//!   with `model` and `upstream` given, each a non-empty text;
//! - `route_upstream_unknown`: an `upstream` that names no out port of kind `need` on
//!   `model_endpoint` of the part.

use serde_norway::Value;

use super::ports::contract_port;
use super::Checker;
use crate::yaml::{entries, seq, str_at};

/// The contract an upstream of a route is a need on.
pub const UPSTREAM: &str = "model_endpoint";

const FIELDS: [&str; 3] = ["model", "upstream", "upstream_model"];
const FORM: &str = "{model, upstream, upstream_model?}";

/// A non-empty text.
fn word(x: &Value, k: &str) -> bool {
    x.get(k)
        .and_then(Value::as_str)
        .is_some_and(|s| !s.trim().is_empty())
}

/// The upstreams of a part: the names of its out ports of kind `need` on `model_endpoint`.
fn upstreams(p: &Value) -> Vec<&str> {
    seq(p.get("ports"))
        .iter()
        .filter(|q| {
            contract_port(q)
                && str_at(q, &["direction"]) == Some("out")
                && str_at(q, &["kind"]) == Some("need")
                && str_at(q, &["contract"])
                    .is_some_and(|c| crate::contracts::reference(c).0 == UPSTREAM)
        })
        .filter_map(|q| str_at(q, &["name"]))
        .collect()
}

pub(super) fn part(c: &mut Checker, pn: &str, p: &Value) {
    if str_at(p, &["block"]) != Some("workloads") {
        return;
    }
    let Some(v) = p.get("routes") else { return };
    let pp = format!("parts.{pn}.routes");
    let Some(list) = v.as_sequence() else {
        c.add(
            "unknown_value",
            pn,
            &pp,
            format!("{pp}: a list of {FORM}"),
        );
        return;
    };
    let ups = upstreams(p);
    for (i, x) in list.iter().enumerate() {
        let xp = format!("{pp}[{i}]");
        let form = x.as_mapping().is_some()
            && entries(Some(x)).iter().all(|(k, _)| FIELDS.contains(k))
            && word(x, "model")
            && word(x, "upstream")
            && (x.get("upstream_model").is_none() || word(x, "upstream_model"));
        if !form {
            c.add(
                "unknown_value",
                pn,
                &xp,
                format!("{xp}: a route is {FORM}, each a text: the model a caller asks for, the upstream need it goes to, the model name the upstream expects"),
            );
            continue;
        }
        let up = str_at(x, &["upstream"]).unwrap_or_default();
        if !ups.contains(&up) {
            let at = format!("{xp}.upstream");
            let have = if ups.is_empty() {
                "none".to_owned()
            } else {
                ups.join(", ")
            };
            c.add(
                "route_upstream_unknown",
                pn,
                &at,
                format!("{at}: {up} names no upstream of {pn}, an out port of kind need on {UPSTREAM} (its upstreams: {have})"),
            );
        }
    }
}
