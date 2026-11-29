//! `cloudspec compare --measured <snapshot> --simulated <simulate.json> [--tolerance <file>]
//! [--seed <n>] [--json]` (`docs/layers/measured.md` § `cloudspec-compare/1`).
//!
//! The snapshot is checked first; one the check refuses is a usage error. Each figure of the
//! snapshot is compared with the figure the simulate answer reports for the same KPI and subject:
//! `overall` with `kpis`, a journey with `per_journey`, a part with `per_part` (its held-session
//! figures, `cloud.sessions_*`, with `per_session`), a route with `per_route` (each absent from
//! the answer until simulate reports routes or sessions). A figure not measured, and one simulate
//! does not report, is not comparable: listed with its reason, never within. A comparable figure
//! is within when |simulated - measured| is at most its tolerance's `absolute` or its `relative`
//! share of |measured|. A `no_field` figure with a value has no KPI yet: listed apart with its
//! value and unit, never compared, never within. Exit 0 when no comparable figure is outside, 1
//! when one is, 2 on a usage error with nothing on stdout.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::process::ExitCode;

use serde_json::{json, Map, Value as Json};
use serde_norway::Value;

use super::{COMPARE, MEASURED, SUBJECTS, TOLERANCE};
use crate::simulate::SESSION_KPIS;
use crate::yaml::{entries, str_at};

/// The key of the simulate answer that holds the figures of each part a session holds.
const PER_SESSION: &str = "per_session";

/// The tolerance of a KPI no tolerance file names (`docs/layers/measured.md`).
pub const DEFAULT: Tolerance = Tolerance {
    relative: Some(0.25),
    absolute: None,
};

/// How far a simulated figure may lie from the measured one: a share of the measured value, an
/// absolute amount in the KPI's unit, or either.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tolerance {
    relative: Option<f64>,
    absolute: Option<f64>,
}

impl Tolerance {
    fn within(&self, measured: f64, difference: f64) -> bool {
        let d = difference.abs();
        let eps = 1e-9;
        self.absolute.is_some_and(|a| d <= a + eps)
            || self.relative.is_some_and(|r| d <= r * measured.abs() + eps)
    }

    fn json(&self) -> Json {
        let mut m = Map::new();
        if let Some(r) = self.relative {
            m.insert("relative".into(), json!(r));
        }
        if let Some(a) = self.absolute {
            m.insert("absolute".into(), json!(a));
        }
        Json::Object(m)
    }

    fn text(&self) -> String {
        match (self.relative, self.absolute) {
            (Some(r), Some(a)) => format!("relative {r} or absolute {a}"),
            (Some(r), None) => format!("relative {r}"),
            (None, Some(a)) => format!("absolute {a}"),
            (None, None) => "none".into(),
        }
    }
}

struct Flags {
    measured: String,
    simulated: String,
    tolerance: Option<String>,
    seed: Option<u64>,
    json: bool,
}

fn usage(why: &str) -> String {
    format!("compare: {why}\n{}", crate::USAGE)
}

fn flags(args: &[String]) -> Result<Flags, String> {
    let mut given: BTreeMap<&str, &str> = BTreeMap::new();
    let mut json = false;
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        match a {
            "--json" => json = true,
            "--measured" | "--simulated" | "--tolerance" | "--seed" => {
                let v = args
                    .get(i + 1)
                    .filter(|v| !v.starts_with("--"))
                    .ok_or_else(|| usage(&format!("{a} needs a value")))?;
                given.insert(a, v);
                i += 1;
            }
            _ if a.starts_with("--") => return Err(usage(&format!("unknown flag {a}"))),
            _ => return Err(usage(&format!("unexpected argument {a}"))),
        }
        i += 1;
    }
    let need = |k: &str, what: &str| {
        given
            .get(k)
            .map(|v| (*v).to_owned())
            .ok_or_else(|| usage(&format!("missing {k} <{what}>")))
    };
    let seed = given
        .get("--seed")
        .map(|s| {
            s.parse::<u64>()
                .map_err(|_| usage(&format!("--seed {s}: a whole number")))
        })
        .transpose()?;
    Ok(Flags {
        measured: need("--measured", "snapshot")?,
        simulated: need("--simulated", "simulate.json")?,
        tolerance: given.get("--tolerance").map(|v| (*v).to_owned()),
        seed,
        json,
    })
}

/// One tolerance `{relative?, absolute?}` at `at`: at least one, each a number of 0 or more.
fn tolerance(v: &Value, at: &str) -> Result<Tolerance, String> {
    let m = v
        .as_mapping()
        .ok_or(format!("{at}: a mapping {{relative, absolute}}"))?;
    for (k, _) in m {
        let k = k.as_str().unwrap_or_default();
        if !["relative", "absolute"].contains(&k) {
            return Err(format!(
                "{at}.{k}: a tolerance holds relative and absolute only"
            ));
        }
    }
    let num = |k: &str| -> Result<Option<f64>, String> {
        match v.get(k) {
            None => Ok(None),
            Some(x) => match x.as_f64() {
                Some(n) if n >= 0.0 => Ok(Some(n)),
                _ => Err(format!("{at}.{k}: a number of 0 or more")),
            },
        }
    };
    let t = Tolerance {
        relative: num("relative")?,
        absolute: num("absolute")?,
    };
    if t.relative.is_none() && t.absolute.is_none() {
        return Err(format!("{at}: relative, absolute or both"));
    }
    Ok(t)
}

/// A `cloudspec-tolerance/1` file: its default (else [`DEFAULT`]) and its tolerance per KPI.
fn tolerances(path: &str) -> Result<(Tolerance, BTreeMap<String, Tolerance>), String> {
    let (doc, _) = crate::yaml::load(Path::new(path))?;
    if str_at(&doc, &["format"]) != Some(TOLERANCE) {
        return Err(format!(
            "--tolerance {path}: format {:?} is not {TOLERANCE}",
            str_at(&doc, &["format"])
        ));
    }
    for (k, _) in entries(Some(&doc)) {
        if !["format", "summary", "default", "kpis"].contains(&k) {
            return Err(format!(
                "--tolerance {path}: {k}: a top-level field the form does not declare"
            ));
        }
    }
    let default = match doc.get("default") {
        Some(v) => tolerance(v, &format!("--tolerance {path}: default"))?,
        None => DEFAULT,
    };
    let mut per = BTreeMap::new();
    match doc.get("kpis") {
        None => {}
        Some(k) if k.is_mapping() => {
            for (id, v) in entries(Some(k)) {
                if super::unit(id).is_none() {
                    return Err(format!(
                        "--tolerance {path}: kpis.{id}: {id} is no KPI of kpis/catalogue.yaml"
                    ));
                }
                per.insert(
                    id.to_owned(),
                    tolerance(v, &format!("--tolerance {path}: kpis.{id}"))?,
                );
            }
        }
        Some(_) => {
            return Err(format!(
                "--tolerance {path}: kpis: a mapping from a KPI id to its tolerance"
            ))
        }
    }
    Ok((default, per))
}

/// The simulate answer: `{"kpis", "per_part", "per_journey"}`, with `per_route` and
/// `per_session` when simulate reports routes and held sessions; an `{"error"}` answer is refused.
fn simulated(path: &str) -> Result<Json, String> {
    let answer = crate::read_json(path).map_err(|e| format!("--simulated {e}"))?;
    if let Some(e) = answer.get("error") {
        return Err(format!(
            "--simulated {path}: the simulate answer is an error: {}",
            e.as_str()
                .map(String::from)
                .unwrap_or_else(|| e.to_string())
        ));
    }
    for k in ["kpis", "per_part", "per_journey"] {
        if !answer.get(k).is_some_and(Json::is_object) {
            return Err(format!(
                "--simulated {path}: no object {k}; the answer of cloudspec simulate holds kpis, per_part and per_journey"
            ));
        }
    }
    for k in ["per_route", "per_session"] {
        if answer.get(k).is_some_and(|r| !r.is_object()) {
            return Err(format!("--simulated {path}: {k} is no object"));
        }
    }
    Ok(answer)
}

fn round6(x: f64) -> f64 {
    (x * 1e6).round() / 1e6
}

#[derive(Clone, Copy, PartialEq)]
enum Verdict {
    Within,
    Outside,
    NotComparable,
}

impl Verdict {
    fn word(self) -> &'static str {
        match self {
            Verdict::Within => "within",
            Verdict::Outside => "outside",
            Verdict::NotComparable => "not_comparable",
        }
    }
}

/// One figure compared: the subject as printed (`overall`, `journeys.<id>`), its kind and id,
/// the KPI, the verdict, the entry of the document and the line of the text answer.
struct Row {
    kind: Option<&'static str>,
    id: String,
    kpi: String,
    verdict: Verdict,
    entry: Json,
    line: String,
}

/// What the simulate answer holds for one subject, or why it holds nothing.
type Side<'a> = Result<&'a Map<String, Json>, String>;

/// Compare one figure of the snapshot with the subject's side of the simulate answer.
fn row(
    subject: &str,
    kpi: &str,
    figure: &Value,
    side: &Side,
    tol: Tolerance,
) -> (Verdict, Json, String) {
    let measured = figure.get("value").and_then(Value::as_f64);
    let unit = str_at(figure, &["unit"]);
    let not = |reason: String| {
        let mut e = Map::new();
        e.insert("verdict".into(), json!(Verdict::NotComparable.word()));
        e.insert("reason".into(), json!(reason));
        if let Some(m) = measured {
            e.insert("measured".into(), json!(m));
        }
        if let Some(u) = unit {
            e.insert("unit".into(), json!(u));
        }
        let line = format!("{subject} {kpi}: not comparable, {reason}");
        (Verdict::NotComparable, Json::Object(e), line)
    };
    if let Some(why) = figure.get("not_measured") {
        return not(format!(
            "not measured: {}",
            why.as_str().unwrap_or_default()
        ));
    }
    let Some(m) = measured else {
        return not("no measured value".into());
    };
    let side = match side {
        Ok(s) => s,
        Err(why) => return not(why.clone()),
    };
    let Some(s) = side.get(kpi).and_then(Json::as_f64) else {
        return not(format!("simulate reports no {kpi} for {subject}"));
    };
    let d = round6(s - m);
    let verdict = if tol.within(m, d) {
        Verdict::Within
    } else {
        Verdict::Outside
    };
    let ratio = if m == 0.0 {
        Json::Null
    } else {
        json!(round6(s / m))
    };
    let e = json!({
        "verdict": verdict.word(),
        "measured": m,
        "simulated": s,
        "difference": d,
        "ratio": ratio,
        "unit": unit,
        "tolerance": tol.json(),
    });
    let line = format!(
        "{subject} {kpi}: measured {m}, simulated {s}, difference {d}, {} ({})",
        verdict.word(),
        tol.text()
    );
    (verdict, e, line)
}

/// The singular of a kind of subject, as a message names one.
fn singular(kind: &str) -> &str {
    kind.strip_suffix('s').unwrap_or(kind)
}

/// `cloudspec compare ...`; `args` begins with `compare`.
pub fn cmd(args: &[String]) -> Result<ExitCode, String> {
    let f = flags(args.get(1..).unwrap_or(&[]))?;
    let (doc, _) =
        crate::yaml::load(Path::new(&f.measured)).map_err(|e| format!("--measured {e}"))?;
    if str_at(&doc, &["format"]) != Some(MEASURED) {
        return Err(format!(
            "--measured {}: format {:?} is not {MEASURED}",
            f.measured,
            str_at(&doc, &["format"])
        ));
    }
    let report = crate::arch::report(&f.measured, &doc);
    if !report.valid {
        let why: Vec<String> = report
            .violations()
            .iter()
            .map(|v| format!("{} ({})", v.message, v.rule))
            .chain(report.error.clone())
            .collect();
        return Err(format!(
            "--measured {}: the check refuses the snapshot: {}",
            f.measured,
            why.join("; ")
        ));
    }
    let answer = simulated(&f.simulated)?;
    let (default, per) = match &f.tolerance {
        Some(p) => tolerances(p)?,
        None => (DEFAULT, BTreeMap::new()),
    };
    let tol = |kpi: &str| per.get(kpi).copied().unwrap_or(default);

    let mut rows: Vec<Row> = Vec::new();
    let mut add = |kind: Option<&'static str>,
                   id: &str,
                   subject: &str,
                   s: &Value,
                   side: Side,
                   held: Option<Side>| {
        for (kpi, figure) in entries(s.get("figures")) {
            let side = match &held {
                Some(h) if SESSION_KPIS.contains(&kpi) => h,
                _ => &side,
            };
            let (verdict, entry, line) = row(subject, kpi, figure, side, tol(kpi));
            rows.push(Row {
                kind,
                id: id.to_owned(),
                kpi: kpi.to_owned(),
                verdict,
                entry,
                line,
            });
        }
    };
    if let Some(o) = doc.get("overall") {
        let side = answer["kpis"]
            .as_object()
            .ok_or_else(|| "simulate reports no kpis".to_owned());
        add(None, "", "overall", o, side, None);
    }
    for (kind, key) in SUBJECTS {
        for (id, s) in entries(doc.get(kind)) {
            let side = match answer.get(key).and_then(Json::as_object) {
                None => Err(format!("simulate reports no {key}")),
                Some(all) => all
                    .get(id)
                    .and_then(Json::as_object)
                    .ok_or_else(|| format!("simulate reports no {} {id}", singular(kind))),
            };
            // A part's held-session figures are `per_session.<part>`, each read by its id.
            let held = (kind == "parts").then(|| {
                match answer.get(PER_SESSION).and_then(Json::as_object) {
                    None => Err(format!("simulate reports no {PER_SESSION}")),
                    Some(all) => all
                        .get(id)
                        .and_then(Json::as_object)
                        .ok_or_else(|| format!("simulate reports no held part {id}")),
                }
            });
            add(Some(kind), id, &format!("{kind}.{id}"), s, side, held);
        }
    }
    let unkeyed = super::no_kpi(&doc);

    let count = |v: Verdict| rows.iter().filter(|r| r.verdict == v).count();
    let (within, outside, not) = (
        count(Verdict::Within),
        count(Verdict::Outside),
        count(Verdict::NotComparable),
    );
    if f.json {
        let mut out = Map::new();
        let text = |k: &str| json!(str_at(&doc, &[k]));
        out.insert("format".into(), json!(COMPARE));
        for k in ["architecture", "environment", "load", "binding", "read_at"] {
            out.insert(k.into(), text(k));
        }
        out.insert("measured".into(), json!(f.measured));
        out.insert("simulated".into(), json!(f.simulated));
        out.insert("tolerance".into(), json!(f.tolerance));
        let window = serde_json::to_value(doc.get("window")).map_err(|e| e.to_string())?;
        out.insert("window".into(), window);
        out.insert("cloudspec".into(), json!(env!("CARGO_PKG_VERSION")));
        out.insert("seed".into(), json!(f.seed));
        let mut counts = json!({"within": within, "outside": outside, "not_comparable": not});
        if !unkeyed.is_empty() {
            counts["no_kpi"] = json!(unkeyed.len());
            let mut listed = Map::new();
            for f in &unkeyed {
                let at = match f.kind {
                    None => listed
                        .entry("overall")
                        .or_insert_with(|| json!({}))
                        .as_object_mut(),
                    Some(kind) => listed
                        .entry(kind)
                        .or_insert_with(|| json!({}))
                        .as_object_mut()
                        .and_then(|m| {
                            m.entry(f.id.as_str())
                                .or_insert_with(|| json!({}))
                                .as_object_mut()
                        }),
                };
                if let Some(m) = at {
                    m.insert(
                        f.name.clone(),
                        json!({"value": f.value, "unit": f.unit, "reason": f.reason}),
                    );
                }
            }
            out.insert("no_kpi".into(), Json::Object(listed));
        }
        out.insert("counts".into(), counts);
        for r in &rows {
            let at = match r.kind {
                None => out
                    .entry("overall")
                    .or_insert_with(|| json!({}))
                    .as_object_mut(),
                Some(kind) => out
                    .entry(kind)
                    .or_insert_with(|| json!({}))
                    .as_object_mut()
                    .and_then(|m| {
                        m.entry(r.id.as_str())
                            .or_insert_with(|| json!({}))
                            .as_object_mut()
                    }),
            };
            if let Some(m) = at {
                m.insert(r.kpi.clone(), r.entry.clone());
            }
        }
        println!(
            "{}",
            serde_json::to_string_pretty(&Json::Object(out)).map_err(|e| e.to_string())?
        );
    } else {
        let mut text = String::new();
        for r in &rows {
            let _ = writeln!(text, "{}", r.line);
        }
        for f in &unkeyed {
            let subject = match f.kind {
                None => "overall".to_owned(),
                Some(kind) => format!("{kind}.{}", f.id),
            };
            let _ = writeln!(
                text,
                "{subject} {}: no KPI yet, {} {} ({})",
                f.name, f.value, f.unit, f.reason
            );
        }
        let apart = if unkeyed.is_empty() {
            String::new()
        } else {
            format!(", {} no KPI yet", unkeyed.len())
        };
        let _ = writeln!(
            text,
            "compare: {within} within, {outside} outside, {not} not comparable{apart}"
        );
        print!("{text}");
    }
    Ok(if outside > 0 {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    })
}
