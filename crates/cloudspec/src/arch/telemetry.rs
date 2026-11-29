//! The rules on what a part emits and where each signal goes (`docs/observability.md` § 3,
//! `docs/layers/workload-ports.md` § Metric ports, `docs/layers/composition.md` § Telemetry).
//! A workload of kind `service`, `agent`, `process`, `snippet` or `ess_system` (an **emitter**)
//! names log streams (`logs`) and its traces (`traces`); an out port of kind `metric` names its
//! `measure`, `unit`, `labels` and, on an `ess_system`, `from`; a link names `trace`; the document
//! and a scope route each signal with `telemetry`.
//!
//! - `telemetry_route_unknown`: a route (`telemetry.<signal>` of the document or of a scope) with
//!   no `to`, or a `to` that names no part;
//! - `telemetry_route_kind`: a route to a part that is no store of that signal (kind
//!   `log_store`, `metric_store`, `trace_store`) and no collector of it: a workload, not a
//!   frontend, with a need on that store's contract (a `needs` entry or an out port of kind
//!   `need`);
//! - `metric_measure_unknown`: a metric port's `measure` outside the values of the format table
//!   (`metric_port.measure`, the variants of `cloud.observability.MetricKind`);
//! - `metric_from_unknown`: a metric port's `from` on a part that is no `ess_system`, of another
//!   form than `{view, field?, by?}` or `{event}`, or naming a view, a field of it or an event
//!   the system's domain lacks. The domain is read from the working tree of the git repository
//!   holding the architecture, at the package's `path` (`remote::ess_domain`); when no
//!   specification there declares it, the package names a repository the check does not read and
//!   the names are not judged;
//! - `trace_sampling_missing`: an emitter whose traces are routed (by the innermost scope above it
//!   that routes traces, else the document) and whose share of traces kept is given nowhere: not
//!   on the part (`traces.sampling`), on a scope above it nor on the document
//!   (`telemetry.traces.sampling`);
//! - `scale_signal_unknown`: a `scale.signal` naming no metric the part emits: no default series
//!   ([`DEFAULT_METRICS`], and [`CHECK_METRIC`] on a part with checks) and no `contract` of one of
//!   its metric ports;
//! - `unknown_value`: `logs`, `traces`, a route, a metric port's `unit` or `labels`, or a link's
//!   `trace` of another form;
//! - `unknown_field`: `measure`, `unit`, `labels` or `from` on a port of another kind (`unit` on a
//!   `usage` port names its metered items and is left alone).
//!
//! An external part is never deployed: it emits nothing and is not checked here. A frontend takes
//! no `logs` or `traces` (`unknown_field`) and no metric port (`port_kind_direction`, `ports.rs`).

use std::collections::BTreeSet;
use std::path::Path;

use serde_norway::Value;

use super::format::block_of;
use super::ports::contract_port;
use super::{ess, remote, Checker};
use crate::yaml::{entries, seq, str_at, text};

/// Each signal with the kind of its store.
pub const SIGNALS: [(&str, &str); 3] = [
    ("logs", "log_store"),
    ("metrics", "metric_store"),
    ("traces", "trace_store"),
];

/// The kinds of a workload that emit signals.
pub const EMITTERS: [&str; 5] = ["service", "agent", "process", "snippet", "ess_system"];

/// The series every workload the load model serves emits with no writing
/// (`docs/observability.md` § 3 Defaults), and the rate of requests a scale rule names.
pub const DEFAULT_METRICS: [&str; 5] = [
    "cloud.requests",
    "cloud.request_duration",
    "cloud.busy",
    "cloud.capacity",
    "cloud.requests_per_second",
];

/// The gauge of each check of a part, labelled `check`.
pub const CHECK_METRIC: &str = "cloud.check_passing";

const LOG_FORMATS: [&str; 2] = ["text", "json"];
const TRACE: [&str; 2] = ["propagate", "none"];
const METRIC_FIELDS: [&str; 4] = ["measure", "unit", "labels", "from"];
const ROUTE: &str = "{to, retention_days?} (traces also sampling?, keep_errors?)";
const LOG_STREAM: &str = "{stream, process?, format?: text | json}";
const FROM: &str = "{view, field?, by?} or {event}";

fn workload(p: &Value) -> bool {
    block_of(p) == Some("workloads") && p.get("external").and_then(Value::as_bool) != Some(true)
}

fn emitter(p: &Value) -> bool {
    workload(p) && str_at(p, &["kind"]).is_some_and(|k| EMITTERS.contains(&k))
}

/// A share from 0 to 1.
fn ratio(v: &Value) -> bool {
    v.as_f64().is_some_and(|x| (0.0..=1.0).contains(&x))
}

fn word(v: &Value) -> bool {
    v.as_str().is_some_and(|s| !s.trim().is_empty())
}

fn words(v: &Value) -> bool {
    v.as_sequence().is_some_and(|xs| xs.iter().all(word))
}

/// A part that collects the signal whose store is `store`: a workload, not a frontend, with a
/// need on the contract `store` (a `needs` entry or an out port of kind `need`).
fn collector(p: &Value, store: &str) -> bool {
    let on = |c: Option<&str>| c.is_some_and(|c| crate::contracts::reference(c).0 == store);
    block_of(p) == Some("workloads")
        && str_at(p, &["kind"]) != Some("frontend")
        && (seq(p.get("needs"))
            .iter()
            .any(|n| on(str_at(n, &["contract"])))
            || seq(p.get("ports")).iter().any(|x| {
                contract_port(x)
                    && str_at(x, &["direction"]) == Some("out")
                    && str_at(x, &["kind"]) == Some("need")
                    && on(str_at(x, &["contract"]))
            }))
}

/// The rules on one part: its `logs`, `traces`, metric ports and `scale.signal`.
pub(super) fn part(c: &mut Checker, pn: &str, p: &Value, base: &Path) {
    if !workload(p) {
        return;
    }
    let pp = format!("parts.{pn}");
    if emitter(p) {
        if let Some(v) = p.get("logs") {
            logs(c, pn, &format!("{pp}.logs"), v);
        }
        if let Some(v) = p.get("traces") {
            traces(c, pn, &format!("{pp}.traces"), v);
        }
    }
    let mut emitted: BTreeSet<String> = DEFAULT_METRICS.iter().map(|m| (*m).to_owned()).collect();
    if p.get("checks").is_some() {
        emitted.insert(CHECK_METRIC.into());
    }
    for (i, x) in seq(p.get("ports")).iter().enumerate() {
        if !contract_port(x) {
            continue;
        }
        let xp = format!("{pp}.ports[{i}]");
        let kind = str_at(x, &["kind"]).unwrap_or_default();
        if kind == "metric" {
            if let Some(m) = str_at(x, &["contract"]) {
                emitted.insert(m.into());
            }
            metric(c, pn, p, &xp, x, base);
            continue;
        }
        let name = str_at(x, &["name"]).unwrap_or("(no name)");
        for f in METRIC_FIELDS {
            if x.get(f).is_none() || (f == "unit" && kind == "usage") {
                continue;
            }
            c.add(
                "unknown_field",
                pn,
                &format!("{xp}.{f}"),
                format!("{xp}.{f}: a field a port of kind {kind} does not declare; measure, unit, labels and from are fields of a metric port (port {name})"),
            );
        }
    }
    if let Some(s) = p.get("scale").and_then(|s| s.get("signal")) {
        let at = format!("{pp}.scale.signal");
        let t = text(s).unwrap_or_default();
        if !emitted.contains(&t) {
            let mut known: Vec<&str> = emitted.iter().map(String::as_str).collect();
            known.sort_unstable();
            c.add(
                "scale_signal_unknown",
                pn,
                &at,
                format!("{at}: {t} is no metric {pn} emits; a scale signal names a default series or the contract of one of its metric ports ({})", known.join(", ")),
            );
        }
    }
}

/// `logs`: a list of log streams, each {stream, process?, format?}.
fn logs(c: &mut Checker, pn: &str, at: &str, v: &Value) {
    let Some(xs) = v.as_sequence() else {
        c.add(
            "unknown_value",
            pn,
            at,
            format!("{at}: a list of log streams, each {LOG_STREAM}"),
        );
        return;
    };
    for (i, x) in xs.iter().enumerate() {
        let xp = format!("{at}[{i}]");
        if !x.get("stream").is_some_and(word) {
            c.add(
                "unknown_value",
                pn,
                &xp,
                format!("{xp}: a log stream is {LOG_STREAM}, its stream a name"),
            );
            continue;
        }
        for (k, y) in entries(Some(x)) {
            let fp = format!("{xp}.{k}");
            let why = match k {
                "stream" => None,
                "process" => (!word(y)).then(|| "the name of a process of the workload".to_owned()),
                "format" => {
                    let t = text(y).unwrap_or_default();
                    (!LOG_FORMATS.contains(&t.as_str()))
                        .then(|| format!("{t} is not one of {}", LOG_FORMATS.join(", ")))
                }
                _ => Some(format!("a field a log stream does not take ({LOG_STREAM})")),
            };
            if let Some(why) = why {
                c.add("unknown_value", pn, &fp, format!("{fp}: {why}"));
            }
        }
    }
}

/// `traces`: {sampling?, keep_errors?}.
fn traces(c: &mut Checker, pn: &str, at: &str, v: &Value) {
    if v.as_mapping().is_none() {
        c.add(
            "unknown_value",
            pn,
            at,
            format!("{at}: {{sampling?, keep_errors?}}, the share of traces kept and whether a trace with an error is kept whatever the share"),
        );
        return;
    }
    for (k, y) in entries(Some(v)) {
        let fp = format!("{at}.{k}");
        let why = match k {
            "sampling" => (!ratio(y)).then_some("a share of traces kept, a number from 0 to 1"),
            "keep_errors" => (!y.is_bool()).then_some("true or false"),
            _ => Some("a field traces does not take ({sampling?, keep_errors?})"),
        };
        if let Some(why) = why {
            c.add("unknown_value", pn, &fp, format!("{fp}: {why}"));
        }
    }
}

/// The fields of one metric port.
fn metric(c: &mut Checker, pn: &str, p: &Value, xp: &str, x: &Value, base: &Path) {
    let name = str_at(x, &["name"]).unwrap_or("(no name)");
    if let Some(m) = x.get("measure") {
        let values = c
            .format
            .metric_port
            .get("measure")
            .map(|f| f.values.clone())
            .unwrap_or_default();
        let t = text(m).unwrap_or_default();
        if !values.contains(&t) {
            let at = format!("{xp}.measure");
            c.add_port(
                "metric_measure_unknown",
                pn,
                name,
                &at,
                format!("{at}: {t} is not one of {} (cloud.observability.MetricKind): a counter is read as a rate, a gauge as a value, a histogram as quantiles", values.join(", ")),
            );
        }
    }
    if x.get("unit").is_some_and(|u| !word(u)) {
        let at = format!("{xp}.unit");
        c.add_port(
            "unknown_value",
            pn,
            name,
            &at,
            format!("{at}: the unit of the series' samples is a text (requests, ms, bytes)"),
        );
    }
    if x.get("labels").is_some_and(|l| !words(l)) {
        let at = format!("{xp}.labels");
        c.add_port(
            "unknown_value",
            pn,
            name,
            &at,
            format!("{at}: a list of label names"),
        );
    }
    if let Some(f) = x.get("from") {
        from(c, pn, p, name, &format!("{xp}.from"), f, base);
    }
}

/// `from` of a metric port: on an `ess_system`, a view (a field of it, grouped by fields of it)
/// or an event of its domain.
fn from(c: &mut Checker, pn: &str, p: &Value, name: &str, at: &str, f: &Value, base: &Path) {
    let refuse = |c: &mut Checker, path: &str, why: String| {
        c.add_port(
            "metric_from_unknown",
            pn,
            name,
            path,
            format!("{path}: {why}"),
        );
    };
    if !ess::is(p) {
        let kind = str_at(p, &["kind"]).unwrap_or("(no kind)");
        refuse(
            c,
            at,
            format!("only a part of kind ess_system reads a metric from its domain, and {pn} is a {kind}; its metric is pushed"),
        );
        return;
    }
    let keys: Vec<&str> = entries(Some(f)).iter().map(|(k, _)| *k).collect();
    let view_form = keys.contains(&"view")
        && keys.iter().all(|k| matches!(*k, "view" | "field" | "by"))
        && f.get("view").is_some_and(word)
        && f.get("field").is_none_or(word)
        && f.get("by").is_none_or(words);
    let event_form = keys == ["event"] && f.get("event").is_some_and(word);
    if f.as_mapping().is_none() || !(view_form || event_form) {
        refuse(
            c,
            at,
            format!("a metric is read from {FROM} of the system's domain"),
        );
        return;
    }
    let package = p.get("package");
    let Some(domain) = package.and_then(|pkg| {
        remote::ess_domain(
            base,
            str_at(pkg, &["path"])?,
            str_at(pkg, &["domain"]),
            str_at(pkg, &["system"]),
        )
    }) else {
        return;
    };
    if let Some(event) = str_at(f, &["event"]) {
        if !domain.events.iter().any(|e| e == event) {
            refuse(
                c,
                &format!("{at}.event"),
                format!("{event} is no event of {}", domain.label),
            );
        }
        return;
    }
    let view = str_at(f, &["view"]).unwrap_or_default();
    let Some(fields) = domain.views.get(view) else {
        refuse(
            c,
            &format!("{at}.view"),
            format!("{view} is no view of {}", domain.label),
        );
        return;
    };
    if let Some(field) = str_at(f, &["field"]) {
        if !fields.iter().any(|x| x == field) {
            refuse(
                c,
                &format!("{at}.field"),
                format!("{field} is no field of the view {view} of {}", domain.label),
            );
        }
    }
    for (i, b) in seq(f.get("by")).iter().enumerate() {
        let b = b.as_str().unwrap_or_default();
        if !fields.iter().any(|x| x == b) {
            refuse(
                c,
                &format!("{at}.by[{i}]"),
                format!("{b} is no field of the view {view} of {}", domain.label),
            );
        }
    }
}

/// `trace` on a link: `propagate` or `none`.
pub(super) fn link(c: &mut Checker, lp: &str, subject: &str, l: &Value) {
    let Some(v) = l.get("trace") else { return };
    let t = text(v).unwrap_or_default();
    if !TRACE.contains(&t.as_str()) {
        let at = format!("{lp}.trace");
        c.add(
            "unknown_value",
            subject,
            &at,
            format!(
                "{at}: {t} is not one of {}: whether the trace context travels with the call",
                TRACE.join(", ")
            ),
        );
    }
}

/// The routes of the document and of each scope, and the share of traces kept of each emitter
/// whose traces are routed.
pub(super) fn document(c: &mut Checker, name: &str, doc: &Value, parts: &[(&str, &Value)]) {
    if let Some(t) = doc.get("telemetry") {
        routes(c, name, "telemetry", t, parts);
    }
    for (pn, p) in parts {
        if block_of(p) != Some("scope") {
            continue;
        }
        if let Some(t) = p.get("telemetry") {
            routes(c, pn, &format!("parts.{pn}.telemetry"), t, parts);
        }
    }
    let doc_traces = doc.get("telemetry").and_then(|t| t.get("traces"));
    for (pn, p) in parts {
        if !emitter(p) {
            continue;
        }
        let scopes = scopes_above(parts, pn);
        let route = scopes
            .iter()
            .find_map(|(sn, s)| {
                s.get("telemetry")
                    .and_then(|t| t.get("traces"))
                    .map(|r| (format!("parts.{sn}.telemetry.traces"), r))
            })
            .or_else(|| doc_traces.map(|r| ("telemetry.traces".to_owned(), r)));
        let Some((route_at, _)) = route else { continue };
        let given = p.get("traces").and_then(|t| t.get("sampling")).is_some()
            || scopes.iter().any(|(_, s)| {
                s.get("telemetry")
                    .and_then(|t| t.get("traces"))
                    .and_then(|r| r.get("sampling"))
                    .is_some()
            })
            || doc_traces.and_then(|r| r.get("sampling")).is_some();
        if !given {
            let at = format!("parts.{pn}.traces");
            c.add(
                "trace_sampling_missing",
                pn,
                &at,
                format!("{at}: the traces of {pn} are routed by {route_at}, and no share of traces kept is given, on the part (traces.sampling), a scope above it or the document (telemetry.traces.sampling); there is no safe default share"),
            );
        }
    }
}

/// The scopes above a part, innermost first, following `in`.
fn scopes_above<'a>(parts: &[(&'a str, &'a Value)], name: &str) -> Vec<(&'a str, &'a Value)> {
    let mut out = Vec::new();
    let Some((_, mut p)) = parts.iter().find(|(n, _)| *n == name).copied() else {
        return out;
    };
    for _ in 0..parts.len() {
        let Some(up) = str_at(p, &["in"]) else { break };
        let Some((n, q)) = parts.iter().find(|(n, _)| *n == up).copied() else {
            break;
        };
        if block_of(q) == Some("scope") {
            out.push((n, q));
        }
        p = q;
    }
    out
}

/// The routes of one `telemetry` (the document's, or a scope's at `at`).
fn routes(c: &mut Checker, subject: &str, at: &str, t: &Value, parts: &[(&str, &Value)]) {
    if t.as_mapping().is_none() {
        c.add(
            "unknown_value",
            subject,
            at,
            format!("{at}: a mapping of logs, metrics and traces, each {ROUTE}"),
        );
        return;
    }
    for (signal, r) in entries(Some(t)) {
        let rp = format!("{at}.{signal}");
        let Some((_, store)) = SIGNALS.iter().find(|(s, _)| *s == signal) else {
            c.add(
                "unknown_value",
                subject,
                &rp,
                format!("{rp}: {signal} is no signal (logs, metrics, traces)"),
            );
            continue;
        };
        if r.as_mapping().is_none() {
            c.add(
                "unknown_value",
                subject,
                &rp,
                format!("{rp}: a route is {ROUTE}"),
            );
            continue;
        }
        for (k, y) in entries(Some(r)) {
            let fp = format!("{rp}.{k}");
            let why = match k {
                "to" => None,
                "retention_days" => (!y.as_u64().is_some_and(|d| (1..=365).contains(&d)))
                    .then(|| "the days a signal is kept, a whole number from 1 to 365".to_owned()),
                "sampling" if signal == "traces" => {
                    (!ratio(y)).then(|| "a share of traces kept, a number from 0 to 1".to_owned())
                }
                "keep_errors" if signal == "traces" => {
                    (!y.is_bool()).then(|| "true or false".to_owned())
                }
                _ => Some(format!(
                    "a field a route of {signal} does not take ({ROUTE})"
                )),
            };
            if let Some(why) = why {
                c.add("unknown_value", subject, &fp, format!("{fp}: {why}"));
            }
        }
        let tp = format!("{rp}.to");
        let Some(to) = r.get("to").and_then(text) else {
            c.add(
                "telemetry_route_unknown",
                subject,
                &tp,
                format!("{tp}: the route of {signal} names no part; to names a {store} part or a collector"),
            );
            continue;
        };
        let Some((_, target)) = parts.iter().find(|(n, _)| *n == to) else {
            c.add(
                "telemetry_route_unknown",
                subject,
                &tp,
                format!("{tp}: {to} is no part"),
            );
            continue;
        };
        if str_at(target, &["kind"]) == Some(store) || collector(target, store) {
            continue;
        }
        let kind = str_at(target, &["kind"]).unwrap_or("(no kind)");
        c.add(
            "telemetry_route_kind",
            subject,
            &tp,
            format!("{tp}: {to} is a {kind}, no {store} and no collector of {signal} (a workload with a need on {store})"),
        );
    }
}
