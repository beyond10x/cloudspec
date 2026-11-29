//! KPI bindings, measured snapshots and `cloudspec compare` (`story:measured-snapshots`,
//! `docs/layers/measured.md`): a `cloudspec-kpi-binding/1` document binds a KPI id of
//! `kpis/catalogue.yaml` per part, route or journey to an opaque query with a free-text language
//! label; a `cloudspec-measured/1` snapshot holds the window, the environment, the load profile
//! and per KPI a value and its unit, or why it was not measured; `check` refuses a KPI id the
//! catalogue lacks and a unit other than the catalogue's; `compare` prints per KPI the measured
//! and simulated figure, the difference and whether it is within its tolerance, lists a figure it
//! cannot compare as not comparable, never as within, and exits 1 when one is outside.
//!
//! The simulate answer `fixtures/measured/journeys.simulated.json` is a copy of what `simulate
//! --load architectures/journeys.load.yaml --seed 1 architectures/journeys.yaml` printed; one test
//! compares against a fresh run. Every query, label and value is made up.

use std::path::PathBuf;

use serde_json::Value;

use super::{cloudspec, fx, scratch};

const BINDING: &str = "measured/journeys.measured/binding.yaml";
const SNAPSHOT: &str = "measured/journeys.measured/2026-11-20T1700Z.yaml";
const SIMULATED: &str = "measured/journeys.simulated.json";
const TOLERANCE: &str = "measured/journeys.tolerance.yaml";

/// `cloudspec` with the arguments: exit code, stdout, stderr.
fn run(args: &[&str]) -> (Option<i32>, String, String) {
    let out = cloudspec(args);
    (
        out.status.code(),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

/// `cloudspec check --json` on the files: the exit code and the reports.
fn check(files: &[String]) -> (Option<i32>, Vec<Value>) {
    let mut args = vec!["check", "--json"];
    args.extend(files.iter().map(String::as_str));
    let (code, out, err) = run(&args);
    let reports: Value = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out}{err}"));
    (code, reports.as_array().unwrap().clone())
}

/// The rules of a report's violations.
fn rules(r: &Value) -> Vec<String> {
    r["violations"]
        .as_array()
        .unwrap_or_else(|| panic!("violations in {r:#}"))
        .iter()
        .map(|v| v["rule"].as_str().unwrap().to_owned())
        .collect()
}

/// A committed fixture with each `(from, to)` replaced once, written to the scratch directory of
/// the running test under its own file name.
fn variant(src: &str, name: &str, pairs: &[(&str, &str)]) -> String {
    let mut text = std::fs::read_to_string(fx(src)).unwrap();
    for (from, to) in pairs {
        assert!(text.contains(from), "{src}: {from}");
        text = text.replacen(from, to, 1);
    }
    let file = PathBuf::from(src).file_name().unwrap().to_owned();
    let path = scratch(name).join(file);
    std::fs::write(&path, text).unwrap();
    path.to_string_lossy().into_owned()
}

/// A file of the given text in the scratch directory of the running test.
fn written(name: &str, file: &str, text: &str) -> String {
    let path = scratch(name).join(file);
    std::fs::write(&path, text).unwrap();
    path.to_string_lossy().into_owned()
}

/// `cloudspec compare --json` with the arguments: the exit code and the document.
fn compare_json(args: &[&str]) -> (Option<i32>, Value) {
    let mut all = vec!["compare", "--json"];
    all.extend_from_slice(args);
    let (code, out, err) = run(&all);
    let doc = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out}{err}"));
    (code, doc)
}

/// The fixture snapshot against the fixture simulate answer, with more arguments.
fn compared(more: &[&str]) -> (Option<i32>, Value) {
    let (m, s) = (fx(SNAPSHOT), fx(SIMULATED));
    let mut args = vec!["--measured", m.as_str(), "--simulated", s.as_str()];
    args.extend_from_slice(more);
    compare_json(&args)
}

/// The entry of one KPI of one subject: `overall` has no id.
fn entry<'a>(doc: &'a Value, subject: &str, id: Option<&str>, kpi: &str) -> &'a Value {
    let at = match id {
        Some(id) => &doc[subject][id][kpi],
        None => &doc[subject][kpi],
    };
    assert!(at.is_object(), "{subject}.{id:?}.{kpi} in {doc:#}");
    at
}

fn num(v: &Value, k: &str) -> f64 {
    v[k].as_f64().unwrap_or_else(|| panic!("{k} in {v:#}"))
}

/// Every entry of a compare document as (subject, kpi, verdict), sorted.
fn verdicts(doc: &Value) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    let mut add = |subject: String, kpis: &Value| {
        for (kpi, e) in kpis.as_object().unwrap() {
            let v = e["verdict"].as_str().unwrap_or_default().to_owned();
            out.push((subject.clone(), kpi.clone(), v));
        }
    };
    if let Some(o) = doc.get("overall") {
        add("overall".into(), o);
    }
    for kind in ["journeys", "parts", "routes"] {
        for (id, kpis) in doc[kind].as_object().into_iter().flatten() {
            add(format!("{kind}.{id}"), kpis);
        }
    }
    out.sort();
    out
}

fn v3(s: &str, k: &str, v: &str) -> (String, String, String) {
    (s.into(), k.into(), v.into())
}

#[test]
fn the_example_binding_and_snapshot_check_valid_with_a_count_of_0_per_rule() {
    let files = [fx(BINDING), fx(SNAPSHOT)];
    let (code, reports) = check(&files);
    assert_eq!(code, Some(0), "{reports:#?}");
    assert_eq!(reports.len(), 2);
    for r in &reports {
        assert_eq!(r["valid"], true, "{r:#}");
        assert_eq!(rules(r), Vec::<String>::new(), "{r:#}");
        assert_eq!(r["warnings"], serde_json::json!([]), "{r:#}");
        let kpis = r["kpis"].as_object().unwrap();
        let mut want: Vec<&str> = super::arch::RULES.to_vec();
        want.sort_unstable();
        assert_eq!(kpis.keys().map(String::as_str).collect::<Vec<_>>(), want);
        assert!(kpis.values().all(|n| n == 0), "{r:#}");
    }
    let (code, out, _) = run(&["check", &files[0], &files[1]]);
    assert_eq!(code, Some(0), "{out}");
    assert_eq!(
        out.lines().filter(|l| l.ends_with(": valid")).count(),
        2,
        "{out}"
    );
}

#[test]
fn a_kpi_id_the_catalogue_lacks_is_refused_in_a_binding_and_in_a_snapshot() {
    let binding = variant(
        BINDING,
        "binding",
        &[("    cloud.latency_p50_ms:\n", "    cloud.latency_p90_ms:\n")],
    );
    let snapshot = variant(
        SNAPSHOT,
        "snapshot",
        &[(
            "cloud.latency_p50_ms: {measured: true, value: 68.0, unit: milliseconds}",
            "cloud.latency_p90_ms: {measured: true, value: 68.0, unit: milliseconds}",
        )],
    );
    let (code, reports) = check(&[binding, snapshot]);
    assert_eq!(code, Some(1));
    for r in &reports {
        assert_eq!(r["valid"], false, "{r:#}");
        assert_eq!(
            rules(r),
            ["kpi_unknown"],
            "the KPI alone, no unit judged: {r:#}"
        );
        let v = &r["violations"][0];
        assert_eq!(v["subject"], "cloud.latency_p90_ms", "{r:#}");
        let message = v["message"].as_str().unwrap();
        assert!(message.contains("journeys.browse"), "{message}");
        assert!(message.contains("kpis/catalogue.yaml"), "{message}");
        assert_eq!(r["kpis"]["kpi_unknown"], 1, "{r:#}");
    }
}

#[test]
fn a_snapshot_whose_unit_differs_from_the_catalogue_is_refused() {
    let snapshot = variant(
        SNAPSHOT,
        "seconds",
        &[(
            "{measured: true, value: 68.0, unit: milliseconds}",
            "{measured: true, value: 0.068, unit: seconds}",
        )],
    );
    let (code, reports) = check(&[snapshot]);
    assert_eq!(code, Some(1));
    let r = &reports[0];
    assert_eq!(rules(r), ["kpi_unit_mismatch"], "{r:#}");
    let v = &r["violations"][0];
    assert_eq!(v["subject"], "cloud.latency_p50_ms");
    let message = v["message"].as_str().unwrap();
    assert!(
        message.contains("seconds") && message.contains("milliseconds"),
        "names both units: {message}"
    );
}

/// A case of form: its name, the fixture, the replacement, the rule and the path it names.
type Case<'a> = (&'a str, &'a str, (&'a str, &'a str), &'a str, &'a str);

#[test]
fn the_forms_refuse_a_missing_label_unit_or_value_and_an_inverted_window() {
    let cases: [Case; 8] = [
        (
            "no-query",
            BINDING,
            (
                "    cloud.failure_rate:\n      query: 'sum(rate(failures{journey=\"checkout\"}[5m])) / sum(rate(requests{journey=\"checkout\"}[5m]))'\n",
                "    cloud.failure_rate:\n",
            ),
            "kpi_binding_form",
            "journeys.checkout.cloud.failure_rate.query",
        ),
        (
            "variable",
            BINDING,
            (
                "{url_variable: STAGING_QUERY_URL}",
                "{url_variable: staging-url}",
            ),
            "kpi_binding_form",
            "environments.staging.url_variable",
        ),
        (
            "binding-field",
            BINDING,
            ("environments:\n", "engine: example\nenvironments:\n"),
            "kpi_binding_form",
            "engine",
        ),
        (
            "no-unit",
            SNAPSHOT,
            (
                "{measured: true, value: 0.65, unit: ratio}",
                "{measured: true, value: 0.65}",
            ),
            "measured_form",
            "parts.search.figures.cloud.saturation.unit",
        ),
        (
            "both",
            SNAPSHOT,
            (
                "{not_measured: no series counts the busy servers of one journey}",
                "{not_measured: no series, value: 0.5}",
            ),
            "measured_form",
            "journeys.browse.figures.cloud.saturation",
        ),
        (
            "length",
            SNAPSHOT,
            ("  length_s: 3600\n", "  length_s: 1800\n"),
            "measured_form",
            "window.length_s",
        ),
        (
            "read-at",
            SNAPSHOT,
            (
                "read_at: '2026-11-21T08:15:00Z'\nwindow:",
                "read_at: '2026-11-21 08:15'\nwindow:",
            ),
            "measured_form",
            "read_at",
        ),
        (
            "no-environment",
            SNAPSHOT,
            ("environment: staging\n", ""),
            "measured_form",
            "environment",
        ),
    ];
    for (name, src, pair, rule, path) in cases {
        let file = variant(src, name, &[pair]);
        let (code, reports) = check(&[file]);
        let r = &reports[0];
        assert_eq!(code, Some(1), "{name}: {r:#}");
        let found = rules(r);
        assert!(
            !found.is_empty() && found.iter().all(|x| x == rule),
            "{name}: {rule} alone: {r:#}"
        );
        let messages: Vec<&str> = r["violations"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v["message"].as_str().unwrap())
            .collect();
        assert!(
            messages.iter().any(|m| m.starts_with(&format!("{path}:"))),
            "{name}: a message at {path}: {messages:?}"
        );
    }
}

#[test]
fn compare_prints_measured_simulated_difference_and_verdict_per_kpi() {
    let (code, out, err) = run(&[
        "compare",
        "--measured",
        &fx(SNAPSHOT),
        "--simulated",
        &fx(SIMULATED),
    ]);
    assert_eq!(code, Some(1), "one KPI is outside: {out}{err}");
    let lines: Vec<&str> = out.lines().collect();
    for want in [
        "overall cloud.throughput_rps: measured 47.9, simulated 44.964815, difference -2.935185, within (relative 0.25)",
        "overall cloud.latency_p99_ms: measured 290, simulated 315.542251, difference 25.542251, within (relative 0.25)",
        "journeys.checkout cloud.latency_p99_ms: measured 900, simulated 454.020187, difference -445.979813, outside (relative 0.25)",
        "journeys.browse cloud.saturation: not comparable, not measured: no series counts the busy servers of one journey",
        "routes.search cloud.latency_p99_ms: not comparable, simulate reports no per_route",
    ] {
        assert!(lines.contains(&want), "{want}\nnot in:\n{out}");
    }
    assert_eq!(
        lines.last(),
        Some(&"compare: 6 within, 1 outside, 3 not comparable"),
        "{out}"
    );
    assert_eq!(
        lines.len(),
        11,
        "one line per figure and the summary: {out}"
    );
}

#[test]
fn compare_exits_1_when_a_comparable_kpi_is_outside_and_0_when_every_one_is_within() {
    let (code, doc) = compared(&[]);
    assert_eq!(code, Some(1), "{doc:#}");
    assert_eq!(
        doc["counts"],
        serde_json::json!({"within": 6, "outside": 1, "not_comparable": 3}),
        "{doc:#}"
    );
    let e = entry(&doc, "journeys", Some("checkout"), "cloud.latency_p99_ms");
    assert_eq!(e["verdict"], "outside");
    assert_eq!(e["tolerance"], serde_json::json!({"relative": 0.25}));

    let tolerance = fx(TOLERANCE);
    let (code, doc) = compared(&["--tolerance", &tolerance]);
    assert_eq!(code, Some(0), "{doc:#}");
    assert_eq!(
        doc["counts"],
        serde_json::json!({"within": 7, "outside": 0, "not_comparable": 3}),
        "{doc:#}"
    );
    assert_eq!(doc["tolerance"], tolerance.as_str());
    let e = entry(&doc, "journeys", Some("checkout"), "cloud.latency_p99_ms");
    assert_eq!(e["verdict"], "within");
    assert_eq!(e["tolerance"], serde_json::json!({"relative": 0.6}));
    let e = entry(&doc, "journeys", Some("checkout"), "cloud.failure_rate");
    assert_eq!(e["tolerance"], serde_json::json!({"absolute": 0.001}));
    // A KPI the file does not name takes its default.
    let e = entry(&doc, "overall", None, "cloud.throughput_rps");
    assert_eq!(e["tolerance"], serde_json::json!({"relative": 0.25}));
}

#[test]
fn a_not_measured_figure_and_a_kpi_simulate_does_not_report_are_not_comparable_never_within() {
    // The tolerance of the file is wide enough that any compared value would be within.
    let wide = written(
        "wide",
        "wide.tolerance.yaml",
        "format: cloudspec-tolerance/1\ndefault: {relative: 1000}\n",
    );
    for more in [vec![], vec!["--tolerance", wide.as_str()]] {
        let (_, doc) = compared(&more);
        let e = entry(&doc, "journeys", Some("browse"), "cloud.saturation");
        assert_eq!(e["verdict"], "not_comparable", "{e:#}");
        assert!(
            e["reason"]
                .as_str()
                .is_some_and(|r| r.contains("no series counts the busy servers")),
            "{e:#}"
        );
        assert!(e.get("simulated").is_none(), "{e:#}");
        let e = entry(&doc, "parts", Some("search"), "requested_cpu");
        assert_eq!(e["verdict"], "not_comparable", "{e:#}");
        assert_eq!(num(e, "measured"), 600.0);
        assert!(
            e["reason"]
                .as_str()
                .is_some_and(|r| r.contains("simulate reports no requested_cpu")),
            "{e:#}"
        );
        assert_eq!(doc["counts"]["not_comparable"], 3, "{doc:#}");
    }
    // A snapshot of not-measured figures alone: nothing within, nothing outside.
    let only = variant(
        SNAPSHOT,
        "only-not-measured",
        &[(
            "parts:\n  search:\n    figures:\n      cloud.saturation: {measured: true, value: 0.65, unit: ratio}\n      requested_cpu: {measured: true, value: 600, unit: millicores}\n",
            "parts:\n  search:\n    figures:\n      cloud.saturation: {not_measured: the busy servers are not counted}\n",
        )],
    );
    let s = fx(SIMULATED);
    let (_, doc) = compare_json(&["--measured", &only, "--simulated", &s]);
    let e = entry(&doc, "parts", Some("search"), "cloud.saturation");
    assert_eq!(e["verdict"], "not_comparable", "{e:#}");
    let listed = verdicts(&doc);
    let not = listed
        .iter()
        .filter(|(_, _, v)| v == "not_comparable")
        .count();
    assert_eq!(doc["counts"]["not_comparable"], not, "{doc:#}");
}

#[test]
fn a_subject_simulate_does_not_report_is_not_comparable() {
    let snapshot = variant(
        SNAPSHOT,
        "billing",
        &[("parts:\n  search:\n", "parts:\n  billing:\n")],
    );
    let s = fx(SIMULATED);
    let (_, doc) = compare_json(&["--measured", &snapshot, "--simulated", &s]);
    for kpi in ["cloud.saturation", "requested_cpu"] {
        let e = entry(&doc, "parts", Some("billing"), kpi);
        assert_eq!(e["verdict"], "not_comparable", "{e:#}");
        assert!(
            e["reason"]
                .as_str()
                .is_some_and(|r| r.contains("simulate reports no part billing")),
            "{e:#}"
        );
    }
}

#[test]
fn a_route_figure_is_compared_once_simulate_reports_per_route() {
    let (_, doc) = compared(&[]);
    let e = entry(&doc, "routes", Some("search"), "cloud.latency_p99_ms");
    assert_eq!(e["verdict"], "not_comparable");
    assert_eq!(e["reason"], "simulate reports no per_route");
    // The answer of a simulate that reports routes: the route's figure is compared.
    let text = std::fs::read_to_string(fx(SIMULATED)).unwrap();
    let mut answer: Value = serde_json::from_str(&text).unwrap();
    // A route is named as the answer names it (the part it ends at); keys the snapshot does not
    // measure are read past, by name.
    answer["per_route"] = serde_json::json!({
        "search": {"cloud.latency_p99_ms": 280.0, "cloud.route_rate_rps": 39.9},
        "orders": {"cloud.latency_p99_ms": 61.0}
    });
    let s = written("routes", "routes.simulated.json", &answer.to_string());
    let m = fx(SNAPSHOT);
    let (_, doc) = compare_json(&["--measured", &m, "--simulated", &s]);
    let e = entry(&doc, "routes", Some("search"), "cloud.latency_p99_ms");
    assert_eq!(e["verdict"], "within", "{e:#}");
    assert_eq!(num(e, "simulated"), 280.0);
    assert_eq!(num(e, "difference"), 10.0);
    assert_eq!(doc["counts"]["not_comparable"], 2, "{doc:#}");
}

/// The route KPIs of the catalogue (`cloud.route_*`) are bound and measured per route, and
/// compared with the `per_route` of the answer simulate prints for a profile with requests:
/// `fixtures/simulate/golden/routes.json`, the answer at seed 1 of `fixtures/simulate/routes.yaml`.
#[test]
fn a_route_kpi_of_the_catalogue_is_checked_and_compared_with_simulates_per_route() {
    let (bound, measured) = ("route-binding", "route-snapshot");
    let binding = written(
        bound,
        "binding.yaml",
        "format: cloudspec-kpi-binding/1\n\
         architecture: routes\n\
         routes:\n\
         \x20 web-app:\n\
         \x20   cloud.route_latency_p99_ms:\n\
         \x20     query: 'quantile(0.99, rate(request_seconds{route=\"/\"}[5m])) * 1000'\n\
         \x20     language: example-ql\n\
         \x20 backend:\n\
         \x20   cloud.route_rate_rps:\n\
         \x20     query: 'sum(rate(requests{route=\"/backend\"}[5m]))'\n\
         \x20     language: example-ql\n",
    );
    let snapshot = written(
        measured,
        "snapshot.yaml",
        "format: cloudspec-measured/1\n\
         architecture: routes\n\
         environment: staging\n\
         binding: binding.yaml\n\
         load: ../../../simulate/routes.load.yaml\n\
         read_at: '2026-11-21T08:15:00Z'\n\
         window: {start: '2026-11-20T17:00:00Z', end: '2026-11-20T18:00:00Z', length_s: 3600}\n\
         routes:\n\
         \x20 web-app:\n\
         \x20   figures:\n\
         \x20     cloud.route_latency_p99_ms: {measured: true, value: 16, unit: milliseconds}\n\
         \x20 backend:\n\
         \x20   figures:\n\
         \x20     cloud.route_rate_rps: {measured: true, value: 20.0, unit: requests_per_second}\n",
    );
    let (code, reports) = check(&[binding, snapshot.clone()]);
    assert_eq!(code, Some(0), "{reports:#?}");
    for r in &reports {
        assert_eq!(r["valid"], true, "{r:#}");
        assert_eq!(rules(r), Vec::<String>::new(), "{r:#}");
        assert_eq!(r["kpis"]["kpi_unknown"], 0, "{r:#}");
        assert_eq!(r["kpis"]["kpi_unit_mismatch"], 0, "{r:#}");
    }
    let s = fx("simulate/golden/routes.json");
    let (code, doc) = compare_json(&["--measured", &snapshot, "--simulated", &s]);
    assert_eq!(code, Some(0), "{doc:#}");
    let e = entry(
        &doc,
        "routes",
        Some("web-app"),
        "cloud.route_latency_p99_ms",
    );
    assert_eq!(e["verdict"], "within", "{e:#}");
    assert_eq!(e["unit"], "milliseconds");
    assert_eq!(num(e, "measured"), 16.0);
    assert_eq!(num(e, "simulated"), 15.0);
    assert_eq!(num(e, "difference"), -1.0);
    let e = entry(&doc, "routes", Some("backend"), "cloud.route_rate_rps");
    assert_eq!(e["verdict"], "within", "{e:#}");
    assert_eq!(num(e, "simulated"), 20.188889);
    assert_eq!(
        verdicts(&doc),
        [
            v3("routes.backend", "cloud.route_rate_rps", "within"),
            v3("routes.web-app", "cloud.route_latency_p99_ms", "within"),
        ]
    );
}

#[test]
fn the_json_answer_is_a_cloudspec_compare_document() {
    let (m, s) = (fx(SNAPSHOT), fx(SIMULATED));
    let (code, doc) = compare_json(&["--measured", &m, "--simulated", &s, "--seed", "1"]);
    assert_eq!(code, Some(1));
    assert_eq!(doc["format"], "cloudspec-compare/1");
    assert_eq!(doc["architecture"], "journeys");
    assert_eq!(doc["environment"], "staging");
    assert_eq!(doc["load"], "../../../architectures/journeys.load.yaml");
    assert_eq!(doc["binding"], "binding.yaml");
    assert_eq!(doc["measured"], m.as_str());
    assert_eq!(doc["simulated"], s.as_str());
    assert_eq!(doc["tolerance"], Value::Null, "no file: the default");
    assert_eq!(doc["read_at"], "2026-11-21T08:15:00Z");
    assert_eq!(doc["window"]["start"], "2026-11-20T17:00:00Z");
    assert_eq!(doc["window"]["end"], "2026-11-20T18:00:00Z");
    assert_eq!(doc["seed"], 1);
    assert!(
        doc["cloudspec"].as_str().is_some_and(|v| !v.is_empty()),
        "{doc:#}"
    );
    let e = entry(&doc, "overall", None, "cloud.throughput_rps");
    assert_eq!(e["verdict"], "within");
    assert_eq!(e["unit"], "requests_per_second");
    assert_eq!(num(e, "measured"), 47.9);
    assert_eq!(num(e, "simulated"), 44.964815);
    assert_eq!(num(e, "difference"), -2.935185);
    assert_eq!(num(e, "ratio"), 0.938723);
    assert_eq!(
        verdicts(&doc),
        [
            v3("journeys.browse", "cloud.latency_p50_ms", "within"),
            v3("journeys.browse", "cloud.saturation", "not_comparable"),
            v3("journeys.browse", "cloud.throughput_rps", "within"),
            v3("journeys.checkout", "cloud.failure_rate", "within"),
            v3("journeys.checkout", "cloud.latency_p99_ms", "outside"),
            v3("overall", "cloud.latency_p99_ms", "within"),
            v3("overall", "cloud.throughput_rps", "within"),
            v3("parts.search", "cloud.saturation", "within"),
            v3("parts.search", "requested_cpu", "not_comparable"),
            v3("routes.search", "cloud.latency_p99_ms", "not_comparable"),
        ]
    );
    let (_, again) = compare_json(&["--measured", &m, "--simulated", &s, "--seed", "1"]);
    assert_eq!(doc, again, "the same inputs, the same answer");
}

#[test]
fn compare_refuses_a_snapshot_the_check_refuses_and_any_other_bad_input_with_exit_2() {
    let s = fx(SIMULATED);
    let m = fx(SNAPSHOT);
    let mismatch = fx("architectures/broken/kpi_unit_mismatch.yaml");
    let error = written("error", "error.json", "{\"error\": \"refused\"}\n");
    let unknown = written(
        "unknown",
        "unknown.tolerance.yaml",
        "format: cloudspec-tolerance/1\nkpis:\n  cloud.latency_p90_ms: {relative: 0.5}\n",
    );
    let binding = fx(BINDING);
    let cases: [(&str, Vec<&str>, &str); 6] = [
        (
            "refused",
            vec!["--measured", &mismatch, "--simulated", &s],
            "kpi_unit_mismatch",
        ),
        ("no simulated", vec!["--measured", &m], "--simulated"),
        (
            "error answer",
            vec!["--measured", &m, "--simulated", &error],
            "refused",
        ),
        (
            "unknown kpi",
            vec!["--measured", &m, "--simulated", &s, "--tolerance", &unknown],
            "cloud.latency_p90_ms",
        ),
        (
            "a binding",
            vec!["--measured", &binding, "--simulated", &s],
            "cloudspec-measured/1",
        ),
        (
            "flag",
            vec!["--measured", &m, "--simulated", &s, "--fast"],
            "--fast",
        ),
    ];
    for (name, args, said) in cases {
        let mut all = vec!["compare"];
        all.extend(args);
        let (code, out, err) = run(&all);
        assert_eq!(code, Some(2), "{name}: {out}{err}");
        assert_eq!(out, "", "{name}: nothing on stdout");
        assert!(err.contains(said), "{name}: stderr names {said}: {err}");
    }
}

#[test]
fn compare_reads_the_answer_simulate_prints_today() {
    let (code, answer, err) = run(&[
        "simulate",
        "--load",
        &fx("architectures/journeys.load.yaml"),
        "--seed",
        "1",
        &fx("architectures/journeys.yaml"),
    ]);
    assert_eq!(code, Some(0), "{err}");
    let s = written("fresh", "fresh.simulated.json", &answer);
    let m = fx(SNAPSHOT);
    let (code, doc) = compare_json(&["--measured", &m, "--simulated", &s]);
    assert!(matches!(code, Some(0 | 1)), "{doc:#}");
    let listed = verdicts(&doc);
    assert_eq!(listed.len(), 10, "every figure of the snapshot: {doc:#}");
    for (subject, kpi, verdict) in &listed {
        assert!(
            ["within", "outside", "not_comparable"].contains(&verdict.as_str()),
            "{subject} {kpi}: {verdict}"
        );
    }
    let e = entry(&doc, "overall", None, "cloud.throughput_rps");
    assert!(e["simulated"].is_number(), "{e:#}");
}

#[test]
fn the_formats_and_the_command_are_documented() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let page = std::fs::read_to_string(root.join("docs/layers/measured.md"))
        .expect("docs/layers/measured.md documents the formats");
    for format in [
        "cloudspec-kpi-binding/1",
        "cloudspec-measured/1",
        "cloudspec-tolerance/1",
        "cloudspec-compare/1",
    ] {
        assert!(
            page.contains(&format!("## `{format}`")),
            "{format}: a section of its own"
        );
    }
    assert!(
        page.contains("`{relative: 0.25}`"),
        "the page states the default tolerance"
    );
    let cli = std::fs::read_to_string(root.join("docs/cli.md")).unwrap();
    let section = cli
        .split("\n## compare\n")
        .nth(1)
        .expect("docs/cli.md has a section compare");
    let section = section.split("\n## ").next().unwrap();
    for flag in [
        "--measured",
        "--simulated",
        "--tolerance",
        "--seed",
        "--json",
    ] {
        assert!(section.contains(flag), "docs/cli.md § compare: {flag}");
    }
    let (code, _, err) = run(&[]);
    assert_eq!(code, Some(2));
    assert!(
        err.contains("cloudspec compare --measured <snapshot> --simulated <simulate.json>"),
        "the usage names compare: {err}"
    );
}

/// `cloudspec compare` of the example snapshot, text and `--json`, as the binary printed them
/// before held-session figures and figures without a KPI were compared:
/// `fixtures/measured/journeys.compare.txt` and `journeys.compare.json`, copies not regenerated;
/// the JSON names the paths and the version as `<snapshot>`, `<simulated>`, `<tolerance>` and
/// `<version>`.
#[test]
fn a_snapshot_without_session_figures_or_values_without_a_kpi_compares_to_the_same_bytes() {
    let (m, s, t) = (fx(SNAPSHOT), fx(SIMULATED), fx(TOLERANCE));
    let (code, out, err) = run(&["compare", "--measured", &m, "--simulated", &s]);
    assert_eq!(code, Some(1), "{err}");
    let want = std::fs::read_to_string(fx("measured/journeys.compare.txt")).unwrap();
    assert_eq!(out, want, "the text answer changed");
    let (code, out, err) = run(&[
        "compare",
        "--json",
        "--measured",
        &m,
        "--simulated",
        &s,
        "--tolerance",
        &t,
        "--seed",
        "1",
    ]);
    assert_eq!(code, Some(0), "{err}");
    let q = |v: &str| serde_json::to_string(v).unwrap();
    let mut out = out;
    for (k, v, mark) in [
        ("measured", m.as_str(), "<snapshot>"),
        ("simulated", s.as_str(), "<simulated>"),
        ("tolerance", t.as_str(), "<tolerance>"),
        ("cloudspec", env!("CARGO_PKG_VERSION"), "<version>"),
    ] {
        let from = format!("\"{k}\": {}", q(v));
        assert!(out.contains(&from), "{from} in {out}");
        out = out.replacen(&from, &format!("\"{k}\": \"{mark}\""), 1);
    }
    let want = std::fs::read_to_string(fx("measured/journeys.compare.json")).unwrap();
    assert_eq!(out, want, "the JSON answer changed");
}

const MEDIA: &str = "media";

/// A snapshot of `fixtures/simulate/sessions.yaml` whose part media holds `figures` (lines of
/// YAML at the indent of a figure).
fn session_snapshot(name: &str, figures: &str) -> String {
    written(
        name,
        "snapshot.yaml",
        &format!(
            "format: cloudspec-measured/1\n\
             architecture: sessions\n\
             environment: staging\n\
             binding: binding.yaml\n\
             load: ../../../simulate/sessions.load.yaml\n\
             read_at: '2026-11-21T08:15:00Z'\n\
             window: {{start: '2026-11-20T17:00:00Z', end: '2026-11-20T18:00:00Z', length_s: 3600}}\n\
             parts:\n\
             \x20 {MEDIA}:\n\
             \x20   figures:\n\
             {figures}"
        ),
    )
}

/// A handwritten simulate answer of the sessions architecture: media's own figures in
/// `per_part`, its held-session figures in `per_session` when given.
fn session_answer(name: &str, per_session: Option<Value>) -> String {
    let mut a = serde_json::json!({
        "kpis": {"cloud.throughput_rps": 20.0},
        "per_part": {MEDIA: {"cloud.saturation": 0.000313}},
        "per_journey": {"call": {"cloud.throughput_rps": 20.0}},
    });
    if let Some(p) = per_session {
        a["per_session"] = p;
    }
    written(name, "answer.json", &a.to_string())
}

#[test]
fn a_part_session_figure_is_compared_with_per_session_of_the_answer() {
    let binding = written(
        "session-binding",
        "binding.yaml",
        "format: cloudspec-kpi-binding/1\n\
         architecture: sessions\n\
         parts:\n\
         \x20 media:\n\
         \x20   cloud.sessions_held_mean: {query: 'avg_over_time(sum(channels_open{part=\"media\"})[1h])', language: example-ql}\n\
         \x20   cloud.sessions_refused_share: {query: 'sum(rate(channels_refused[1h])) / sum(rate(channels_offered[1h]))', language: example-ql}\n",
    );
    let snapshot = session_snapshot(
        "session-snapshot",
        "      cloud.sessions_held_mean: {measured: true, value: 17, unit: sessions}\n\
         \x20     cloud.sessions_refused_share: {measured: true, value: 0.02, unit: ratio}\n\
         \x20     cloud.saturation: {measured: true, value: 0.0003, unit: ratio}\n",
    );
    let (code, reports) = check(&[binding, snapshot.clone()]);
    assert_eq!(code, Some(0), "{reports:#?}");

    let held = serde_json::json!({MEDIA: {
        "cloud.sessions_held_max": 20.0,
        "cloud.sessions_held_mean": 16.8,
        "cloud.sessions_held_p95": 20.0,
        "cloud.sessions_refused_share": 0.16,
    }});
    let answer = session_answer("session-answer", Some(held));
    let (code, doc) = compare_json(&["--measured", &snapshot, "--simulated", &answer]);
    assert_eq!(code, Some(1), "the refused share is outside: {doc:#}");
    let e = entry(&doc, "parts", Some(MEDIA), "cloud.sessions_held_mean");
    assert_eq!(e["verdict"], "within", "{e:#}");
    assert_eq!(num(e, "simulated"), 16.8);
    assert_eq!(num(e, "difference"), -0.2);
    assert_eq!(e["unit"], "sessions");
    let e = entry(&doc, "parts", Some(MEDIA), "cloud.sessions_refused_share");
    assert_eq!(e["verdict"], "outside", "{e:#}");
    assert_eq!(num(e, "simulated"), 0.16);
    let e = entry(&doc, "parts", Some(MEDIA), "cloud.saturation");
    assert_eq!(
        e["verdict"], "within",
        "the part's own figure, from per_part: {e:#}"
    );
    assert_eq!(num(e, "simulated"), 0.000313);
    assert_eq!(
        doc["counts"],
        serde_json::json!({"within": 2, "outside": 1, "not_comparable": 0}),
        "{doc:#}"
    );
    let (_, out, _) = run(&["compare", "--measured", &snapshot, "--simulated", &answer]);
    assert!(
        out.lines().any(|l| l
            == "parts.media cloud.sessions_held_mean: measured 17, simulated 16.8, difference -0.2, within (relative 0.25)"),
        "{out}"
    );

    // An answer without per_session, and one whose per_session holds no media: not comparable.
    for (case, per_session, reason) in [
        ("no-per-session", None, "simulate reports no per_session"),
        (
            "other-part",
            Some(serde_json::json!({"signalling": {"cloud.sessions_held_mean": 16.8}})),
            "simulate reports no held part media",
        ),
    ] {
        let answer = session_answer(case, per_session);
        let (code, doc) = compare_json(&["--measured", &snapshot, "--simulated", &answer]);
        assert_eq!(
            code,
            Some(0),
            "{case}: nothing comparable is outside: {doc:#}"
        );
        for kpi in ["cloud.sessions_held_mean", "cloud.sessions_refused_share"] {
            let e = entry(&doc, "parts", Some(MEDIA), kpi);
            assert_eq!(e["verdict"], "not_comparable", "{case}: {e:#}");
            assert_eq!(e["reason"], reason, "{case}: {e:#}");
        }
        let e = entry(&doc, "parts", Some(MEDIA), "cloud.saturation");
        assert_eq!(e["verdict"], "within", "{case}: {e:#}");
    }
}

/// `fixtures/simulate/golden/sessions.json`: the answer of `simulate --seed 1` of
/// `fixtures/simulate/sessions.yaml` with its profile, media holding at most 20.
#[test]
fn a_session_figure_is_compared_with_the_per_session_simulate_prints() {
    let snapshot = session_snapshot(
        "golden-snapshot",
        "      cloud.sessions_held_mean: {measured: true, value: 16.9, unit: sessions}\n\
         \x20     cloud.sessions_held_max: {measured: true, value: 20, unit: sessions}\n",
    );
    let s = fx("simulate/golden/sessions.json");
    let (code, doc) = compare_json(&["--measured", &snapshot, "--simulated", &s]);
    assert_eq!(code, Some(0), "{doc:#}");
    let e = entry(&doc, "parts", Some(MEDIA), "cloud.sessions_held_mean");
    assert_eq!(e["verdict"], "within", "{e:#}");
    assert_eq!(num(e, "simulated"), 16.751878);
    let e = entry(&doc, "parts", Some(MEDIA), "cloud.sessions_held_max");
    assert_eq!(e["verdict"], "within", "{e:#}");
    assert_eq!(num(e, "difference"), 0.0);
}

/// The example snapshot with a figure the catalogue has no KPI for, kept with its value and unit
/// beside the gap of held sessions.
const BUSY: (&str, &str) = (
    "      held sessions: gap-held-sessions\n",
    "      held sessions: gap-held-sessions\n      busy channels: {reason: no KPI counts the busy channels yet, value: 12, unit: channels}\n",
);

#[test]
fn a_no_field_figure_keeps_its_value_and_unit_and_compare_lists_it_apart_never_as_a_pass() {
    let snapshot = variant(SNAPSHOT, "busy", &[BUSY]);
    let (code, reports) = check(std::slice::from_ref(&snapshot));
    assert_eq!(code, Some(0), "{reports:#?}");
    let s = fx(SIMULATED);
    let (code, out, err) = run(&["compare", "--measured", &snapshot, "--simulated", &s]);
    assert_eq!(code, Some(1), "{out}{err}");
    let lines: Vec<&str> = out.lines().collect();
    assert!(
        lines.contains(
            &"journeys.browse busy channels: no KPI yet, 12 channels (no KPI counts the busy channels yet)"
        ),
        "{out}"
    );
    assert!(
        !out.contains("held sessions"),
        "a gap without a value is not listed: {out}"
    );
    assert_eq!(
        lines.last(),
        Some(&"compare: 6 within, 1 outside, 3 not comparable, 1 no KPI yet"),
        "{out}"
    );

    // Wide enough that every comparable figure is within: the figure without a KPI is still no
    // pass, neither within nor counted among the compared figures.
    let wide = written(
        "wide",
        "wide.tolerance.yaml",
        "format: cloudspec-tolerance/1\ndefault: {relative: 1000}\n",
    );
    let (code, doc) = compare_json(&[
        "--measured",
        &snapshot,
        "--simulated",
        &s,
        "--tolerance",
        &wide,
    ]);
    assert_eq!(code, Some(0), "{doc:#}");
    assert_eq!(
        doc["counts"],
        serde_json::json!({"within": 7, "outside": 0, "not_comparable": 3, "no_kpi": 1}),
        "{doc:#}"
    );
    assert_eq!(
        doc["no_kpi"],
        serde_json::json!({"journeys": {"browse": {"busy channels": {
            "value": 12.0,
            "unit": "channels",
            "reason": "no KPI counts the busy channels yet",
        }}}}),
        "{doc:#}"
    );
    assert!(
        verdicts(&doc).iter().all(|(_, k, _)| k != "busy channels"),
        "listed apart from the compared figures: {doc:#}"
    );
}

#[test]
fn check_refuses_a_no_field_value_without_a_unit() {
    let at = "journeys.browse.no_field.busy channels";
    let cases = [
        (
            "no-unit",
            "{reason: no KPI yet, value: 12}",
            format!("{at}.unit"),
        ),
        (
            "no-value",
            "{reason: no KPI yet, unit: channels}",
            format!("{at}.value"),
        ),
        (
            "no-reason",
            "{value: 12, unit: channels}",
            format!("{at}.reason"),
        ),
        (
            "text-value",
            "{reason: no KPI yet, value: twelve, unit: channels}",
            format!("{at}.value"),
        ),
        (
            "field",
            "{reason: no KPI yet, value: 12, unit: channels, query: q}",
            format!("{at}.query"),
        ),
    ];
    for (name, form, path) in cases {
        let line = format!("      held sessions: gap-held-sessions\n      busy channels: {form}\n");
        let file = variant(SNAPSHOT, name, &[(BUSY.0, line.as_str())]);
        let (code, reports) = check(&[file]);
        let r = &reports[0];
        assert_eq!(code, Some(1), "{name}: {r:#}");
        assert_eq!(rules(r), ["measured_form"], "{name}: {r:#}");
        let message = r["violations"][0]["message"].as_str().unwrap();
        assert!(
            message.starts_with(&format!("{path}:")),
            "{name}: a message at {path}: {message}"
        );
    }
}
