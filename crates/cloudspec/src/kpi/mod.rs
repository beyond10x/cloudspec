//! KPI bindings and measured snapshots (`docs/layers/measured.md`, `story:measured-snapshots`).
//!
//! A `cloudspec-kpi-binding/1` document binds a KPI id of `kpis/catalogue.yaml`, overall or for a
//! journey, part or route, to the query that measures it: opaque text with a free-text language
//! label. cloudspec runs no query and names no engine. A `cloudspec-measured/1` snapshot holds
//! the window it was measured in, the environment, the binding and the load profile it
//! corresponds to, per KPI either a value with its unit or why it was not measured, and per figure
//! without a KPI its gap or reason, with a value and its unit when one was measured.
//!
//! `cloudspec check` holds either document to its form (`kpi_binding_form`, `measured_form`), to
//! the catalogue's ids (`kpi_unknown`) and a snapshot to the catalogue's units
//! (`kpi_unit_mismatch`). `compare.rs` compares a snapshot with a simulate answer.

pub mod compare;

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde_norway::Value;

use crate::arch::Violation;
use crate::yaml::{entries, str_at};

pub const BINDING: &str = "cloudspec-kpi-binding/1";
pub const MEASURED: &str = "cloudspec-measured/1";
pub const TOLERANCE: &str = "cloudspec-tolerance/1";
pub const COMPARE: &str = "cloudspec-compare/1";

/// The subjects a KPI is bound or measured for besides `overall`, each a map from an id; the
/// simulate answer reports each under its key (`per_route` once simulate reports routes).
pub const SUBJECTS: [(&str, &str); 3] = [
    ("journeys", "per_journey"),
    ("parts", "per_part"),
    ("routes", "per_route"),
];

const CATALOGUE: &str = include_str!("../../../../kpis/catalogue.yaml");

/// The unit of each KPI of `kpis/catalogue.yaml`, by id.
fn catalogue() -> &'static BTreeMap<String, String> {
    static UNITS: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    UNITS.get_or_init(|| {
        let doc: Value = serde_norway::from_str(CATALOGUE).expect("kpis/catalogue.yaml is YAML");
        crate::yaml::seq(doc.get("kpis"))
            .iter()
            .filter_map(|r| Some((str_at(r, &["id"])?.into(), str_at(r, &["unit"])?.into())))
            .collect()
    })
}

/// The catalogue's unit of a KPI, `None` when the catalogue has no such id.
pub fn unit(id: &str) -> Option<&'static str> {
    catalogue().get(id).map(String::as_str)
}

/// Seconds since 1970 of a UTC time written `YYYY-MM-DDTHH:MM:SS[.fraction]Z`; `None` for any
/// other form or a date that does not exist.
pub fn utc(t: &str) -> Option<f64> {
    let t = t.strip_suffix('Z')?;
    let (date, time) = t.split_once('T')?;
    let (hms, frac) = match time.split_once('.') {
        Some((a, f)) if !f.is_empty() && f.bytes().all(|b| b.is_ascii_digit()) => (a, f),
        Some(_) => return None,
        None => (time, ""),
    };
    let field = |s: &str, len: usize| -> Option<i64> {
        (s.len() == len && s.bytes().all(|b| b.is_ascii_digit()))
            .then(|| s.parse().ok())
            .flatten()
    };
    let d: Vec<&str> = date.split('-').collect();
    let h: Vec<&str> = hms.split(':').collect();
    let ([y, mo, day], [hh, mi, ss]) = (d.as_slice(), h.as_slice()) else {
        return None;
    };
    let (y, mo, day) = (field(y, 4)?, field(mo, 2)?, field(day, 2)?);
    let (hh, mi, ss) = (field(hh, 2)?, field(mi, 2)?, field(ss, 2)?);
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let days_in = match mo {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return None,
    };
    if day < 1 || day > days_in || hh > 23 || mi > 59 || ss > 59 {
        return None;
    }
    let fraction: f64 = if frac.is_empty() {
        0.0
    } else {
        format!("0.{frac}").parse().ok()?
    };
    let secs = days_from_civil(y, mo, day) * 86_400 + hh * 3600 + mi * 60 + ss;
    Some(secs as f64 + fraction)
}

/// Days since 1970-01-01 of a date of the proleptic Gregorian calendar.
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The violations of one document: its form rule, and the subject a fault of form names.
struct Found {
    form: &'static str,
    subject: String,
    out: Vec<Violation>,
}

impl Found {
    fn new(form: &'static str, doc: &Value, fallback: &str) -> Self {
        let subject = str_at(doc, &["architecture"])
            .filter(|s| !s.is_empty())
            .unwrap_or(fallback)
            .to_owned();
        Found {
            form,
            subject,
            out: Vec::new(),
        }
    }

    fn add(&mut self, rule: &'static str, subject: &str, path: &str, message: String) {
        self.out.push(Violation {
            rule,
            gate: true,
            message: format!("{path}: {message}"),
            subject: subject.into(),
            port: None,
            path: path.into(),
            journey: None,
            part: None,
            reason: None,
        });
    }

    /// A fault of form at `path`.
    fn bad(&mut self, path: &str, message: impl Into<String>) {
        let subject = self.subject.clone();
        self.add(self.form, &subject, path, message.into());
    }

    /// Every field of the mapping `v` at `path` outside `known`.
    fn fields(&mut self, v: &Value, path: &str, known: &[&str]) {
        for (k, _) in entries(Some(v)) {
            if !known.contains(&k) {
                let at = if path.is_empty() {
                    k.to_owned()
                } else {
                    format!("{path}.{k}")
                };
                let what = if path.is_empty() {
                    "a top-level field".to_owned()
                } else {
                    format!("a field of {path}")
                };
                self.bad(&at, format!("{what} the form does not declare"));
            }
        }
    }

    /// A text: required (`must`) or, when present, non-empty.
    fn text(&mut self, v: &Value, key: &str, path: &str, must: bool) {
        match v.get(key) {
            None if must => self.bad(path, "required, a text"),
            None => {}
            Some(x) if x.as_str().is_some_and(|s| !s.trim().is_empty()) => {}
            Some(_) => self.bad(path, "a text, not empty"),
        }
    }

    /// A UTC time `YYYY-MM-DDTHH:MM:SS[.fraction]Z`: its seconds, when it is one.
    fn time(&mut self, v: &Value, key: &str, path: &str, must: bool) -> Option<f64> {
        match v.get(key) {
            None if must => {
                self.bad(path, "required, a UTC time YYYY-MM-DDTHH:MM:SSZ");
                None
            }
            None => None,
            Some(x) => {
                let t = x.as_str().and_then(utc);
                if t.is_none() {
                    self.bad(
                        path,
                        format!(
                            "{} is no UTC time YYYY-MM-DDTHH:MM:SS[.fraction]Z",
                            crate::yaml::text(x).unwrap_or_default()
                        ),
                    );
                }
                t
            }
        }
    }

    /// `kpi_unknown` when the catalogue has no KPI `kpi`; its unit otherwise.
    fn kpi(&mut self, kpi: &str, path: &str) -> Option<&'static str> {
        let u = unit(kpi);
        if u.is_none() {
            self.add(
                "kpi_unknown",
                kpi,
                path,
                format!("{kpi} is no KPI of kpis/catalogue.yaml"),
            );
        }
        u
    }

    /// The subjects of the document: `overall` and each `<kind>.<id>` of [`SUBJECTS`], with what
    /// it holds; a subject that is no mapping is a fault of form.
    fn subjects<'a>(&mut self, doc: &'a Value) -> Vec<(String, &'a Value)> {
        let mut out = Vec::new();
        match doc.get("overall") {
            None => {}
            Some(v) if v.is_mapping() => out.push(("overall".to_owned(), v)),
            Some(_) => self.bad("overall", "a mapping"),
        }
        for (kind, _) in SUBJECTS {
            let Some(v) = doc.get(kind) else { continue };
            let Some(m) = v.as_mapping() else {
                self.bad(kind, format!("a mapping from the id of each of the {kind}"));
                continue;
            };
            for (id, x) in m {
                let Some(id) = id.as_str().filter(|s| !s.is_empty()) else {
                    self.bad(kind, "each id is a text, not empty");
                    continue;
                };
                let p = format!("{kind}.{id}");
                if x.is_mapping() {
                    out.push((p, x));
                } else {
                    self.bad(&p, "a mapping");
                }
            }
        }
        out
    }
}

/// The POSIX form of a variable name, `[A-Z_][A-Z0-9_]*`.
fn variable(name: &str) -> bool {
    let mut b = name.bytes();
    b.next()
        .is_some_and(|c| c.is_ascii_uppercase() || c == b'_')
        && b.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == b'_')
}

/// The violations of a `cloudspec-kpi-binding/1` document.
pub fn binding(doc: &Value) -> Vec<Violation> {
    let mut c = Found::new("kpi_binding_form", doc, "kpi-binding");
    c.fields(
        doc,
        "",
        &[
            "format",
            "architecture",
            "summary",
            "environments",
            "overall",
            "journeys",
            "parts",
            "routes",
        ],
    );
    c.text(doc, "architecture", "architecture", true);
    c.text(doc, "summary", "summary", false);
    match doc.get("environments") {
        None => {}
        Some(v) if v.is_mapping() => {
            for (env, e) in entries(Some(v)) {
                let p = format!("environments.{env}");
                if !e.is_mapping() {
                    c.bad(&p, "a mapping {url_variable}");
                    continue;
                }
                c.fields(e, &p, &["url_variable"]);
                let vp = format!("{p}.url_variable");
                match str_at(e, &["url_variable"]) {
                    Some(n) if variable(n) => {}
                    Some(n) => c.bad(
                        &vp,
                        format!("{n} is no variable name of the POSIX form [A-Z_][A-Z0-9_]*"),
                    ),
                    None => c.bad(
                        &vp,
                        "required: the variable that holds the query engine's URL",
                    ),
                }
            }
        }
        Some(_) => c.bad("environments", "a mapping from an environment label"),
    }
    let mut bound = 0;
    for (path, kpis) in c.subjects(doc) {
        for (kpi, e) in entries(Some(kpis)) {
            bound += 1;
            let p = format!("{path}.{kpi}");
            c.kpi(kpi, &p);
            if !e.is_mapping() {
                c.bad(&p, "a mapping {query, language, reason}");
                continue;
            }
            c.fields(e, &p, &["query", "language", "reason"]);
            c.text(e, "query", &format!("{p}.query"), true);
            c.text(e, "language", &format!("{p}.language"), true);
            c.text(e, "reason", &format!("{p}.reason"), false);
        }
    }
    if bound == 0 {
        c.bad(
            "overall",
            "the binding binds no KPI: none overall and none for a journey, part or route",
        );
    }
    c.out
}

/// The violations of a `cloudspec-measured/1` snapshot.
pub fn measured(doc: &Value) -> Vec<Violation> {
    let mut c = Found::new("measured_form", doc, "measured");
    c.fields(
        doc,
        "",
        &[
            "format",
            "architecture",
            "environment",
            "binding",
            "load",
            "summary",
            "read_at",
            "window",
            "overall",
            "journeys",
            "parts",
            "routes",
        ],
    );
    for k in ["architecture", "environment", "binding", "load"] {
        c.text(doc, k, k, true);
    }
    c.text(doc, "summary", "summary", false);
    c.time(doc, "read_at", "read_at", true);
    match doc.get("window") {
        None => c.bad(
            "window",
            "required: the window the figures were measured in",
        ),
        Some(w) if w.is_mapping() => window(&mut c, w),
        Some(_) => c.bad("window", "a mapping {start, end, ...}"),
    }
    let mut figures = 0;
    for (path, s) in c.subjects(doc) {
        c.fields(s, &path, &["figures", "no_field"]);
        match s.get("no_field") {
            None => {}
            Some(n) if n.is_mapping() => {
                for (name, gap) in entries(Some(n)) {
                    no_field(&mut c, &format!("{path}.no_field.{name}"), gap);
                }
            }
            Some(_) => c.bad(
                &format!("{path}.no_field"),
                "a mapping from a figure the load format has no field for to its gap",
            ),
        }
        match s.get("figures") {
            None => {}
            Some(f) if f.is_mapping() => {
                for (kpi, x) in entries(Some(f)) {
                    figures += 1;
                    figure(&mut c, &format!("{path}.figures.{kpi}"), kpi, x);
                }
            }
            Some(_) => c.bad(&format!("{path}.figures"), "a mapping from a KPI id"),
        }
    }
    if figures == 0 {
        c.bad(
            "overall",
            "the snapshot holds no figure: none overall and none for a journey, part or route",
        );
    }
    c.out
}

/// One figure the load format has no field for, at `path`: its gap or reason, a text; or
/// `{reason, value?, unit?}`, a figure measured before a KPI of the catalogue names it, its value
/// a number with its unit, both or neither.
fn no_field(c: &mut Found, path: &str, gap: &Value) {
    if let Some(g) = gap.as_str() {
        if g.trim().is_empty() {
            c.bad(path, "the gap or the reason, a text");
        }
        return;
    }
    if !gap.is_mapping() {
        c.bad(
            path,
            "the gap or the reason, a text, or {reason, value, unit}",
        );
        return;
    }
    c.fields(gap, path, &["reason", "value", "unit"]);
    c.text(gap, "reason", &format!("{path}.reason"), true);
    match (gap.get("value"), gap.get("unit")) {
        (None, None) => {}
        (Some(_), None) => c.bad(
            &format!("{path}.unit"),
            "required with a value, the unit of the value",
        ),
        (None, Some(_)) => c.bad(&format!("{path}.value"), "required with a unit, a number"),
        (Some(v), Some(_)) => {
            if !v.is_number() {
                c.bad(&format!("{path}.value"), "a number");
            }
            c.text(gap, "unit", &format!("{path}.unit"), true);
        }
    }
}

/// A figure of a snapshot with a value and no KPI yet: a `no_field` figure with a `value`.
pub struct NoKpi {
    /// `None` for `overall`, else the kind of subject of [`SUBJECTS`] and its id.
    pub kind: Option<&'static str>,
    pub id: String,
    pub name: String,
    pub value: f64,
    pub unit: String,
    pub reason: String,
}

/// The figures of a snapshot with a value and no KPI yet, `overall` first, then by kind of
/// subject in the order of [`SUBJECTS`].
pub fn no_kpi(doc: &Value) -> Vec<NoKpi> {
    let mut out = Vec::new();
    let mut add = |kind: Option<&'static str>, id: &str, s: &Value| {
        for (name, gap) in entries(s.get("no_field")) {
            if let Some(value) = gap.get("value").and_then(Value::as_f64) {
                let text = |k: &str| str_at(gap, &[k]).unwrap_or_default().to_owned();
                out.push(NoKpi {
                    kind,
                    id: id.to_owned(),
                    name: name.to_owned(),
                    value,
                    unit: text("unit"),
                    reason: text("reason"),
                });
            }
        }
    };
    if let Some(o) = doc.get("overall") {
        add(None, "", o);
    }
    for (kind, _) in SUBJECTS {
        for (id, s) in entries(doc.get(kind)) {
            add(Some(kind), id, s);
        }
    }
    out
}

/// The window of a snapshot.
fn window(c: &mut Found, w: &Value) {
    c.fields(
        w,
        "window",
        &[
            "start",
            "end",
            "length_s",
            "timezone",
            "local",
            "picked",
            "data_from",
            "reason",
        ],
    );
    let start = c.time(w, "start", "window.start", true);
    let end = c.time(w, "end", "window.end", true);
    if let (Some(s), Some(e)) = (start, end) {
        if e <= s {
            c.bad("window.end", "the window ends at or before its start");
        } else if let Some(l) = w.get("length_s") {
            match l.as_f64() {
                Some(l) if (l - (e - s)).abs() < 1e-6 => {}
                Some(l) => c.bad(
                    "window.length_s",
                    format!("{l} is not the length from start to end, {}", e - s),
                ),
                None => c.bad("window.length_s", "a number of seconds"),
            }
        }
    }
    c.text(w, "timezone", "window.timezone", false);
    c.text(w, "reason", "window.reason", false);
    c.time(w, "data_from", "window.data_from", false);
    match w.get("local") {
        None => {}
        Some(l) if l.is_mapping() => {
            c.fields(l, "window.local", &["start", "end"]);
            c.text(l, "start", "window.local.start", true);
            c.text(l, "end", "window.local.end", true);
        }
        Some(_) => c.bad("window.local", "a mapping {start, end} in local time"),
    }
    match w.get("picked") {
        None => {}
        Some(p) if p.is_mapping() => {
            c.fields(
                p,
                "window.picked",
                &["how", "query", "language", "value", "reason"],
            );
            c.text(p, "how", "window.picked.how", true);
            c.text(p, "query", "window.picked.query", false);
            c.text(p, "language", "window.picked.language", false);
            c.text(p, "reason", "window.picked.reason", false);
            if let Some(v) = p.get("value") {
                if !(v.is_string() || v.is_number()) {
                    c.bad("window.picked.value", "a text or a number");
                }
            }
        }
        Some(_) => c.bad(
            "window.picked",
            "a mapping {how, query, language, value, reason}",
        ),
    }
}

/// One figure of a snapshot at `path`: `{not_measured: <reason>}` alone, or `measured: true`
/// with a `value` and its `unit`, the catalogue's.
fn figure(c: &mut Found, path: &str, kpi: &str, f: &Value) {
    let known = c.kpi(kpi, path);
    let Some(m) = f.as_mapping() else {
        c.bad(path, "a figure is a mapping");
        return;
    };
    if let Some(n) = f.get("not_measured") {
        if m.len() != 1 {
            c.bad(
                path,
                "a figure not measured holds not_measured alone, its reason",
            );
        } else if n.as_str().is_none_or(|s| s.trim().is_empty()) {
            c.bad(&format!("{path}.not_measured"), "the reason, a text");
        }
        return;
    }
    if f.get("measured").and_then(Value::as_bool) != Some(true) {
        c.bad(
            path,
            "a figure is either {not_measured: <reason>} or measured: true with value and unit",
        );
        return;
    }
    c.fields(
        f,
        path,
        &[
            "measured", "value", "unit", "raw", "query", "language", "window", "read_at", "reason",
        ],
    );
    if !f.get("value").is_some_and(Value::is_number) {
        c.bad(&format!("{path}.value"), "required, a number");
    }
    let up = format!("{path}.unit");
    match f.get("unit").and_then(Value::as_str) {
        Some(u) if !u.trim().is_empty() => {
            if let Some(want) = known.filter(|w| *w != u) {
                c.add(
                    "kpi_unit_mismatch",
                    kpi,
                    &up,
                    format!("{u} is not the unit of {kpi} in kpis/catalogue.yaml, {want}"),
                );
            }
        }
        _ => c.bad(&up, "required, the unit of the value"),
    }
    for k in ["raw", "query", "language", "reason"] {
        c.text(f, k, &format!("{path}.{k}"), false);
    }
    c.time(f, "read_at", &format!("{path}.read_at"), false);
    if let Some(w) = f.get("window") {
        let interval = w
            .as_str()
            .and_then(|s| s.split_once('/'))
            .and_then(|(a, b)| {
                let (a, b) = (utc(a)?, utc(b)?);
                (a < b).then_some(())
            });
        if interval.is_none() {
            c.bad(
                &format!("{path}.window"),
                "an ISO interval <start>/<end> of two UTC times, the start first",
            );
        }
    }
}
