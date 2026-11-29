//! What a part emits and where each signal goes (`docs/observability.md` § 3,
//! `docs/layers/workload-ports.md` § Metric ports, `docs/layers/composition.md` § Telemetry):
//! `logs` and `traces` on a workload, `measure`, `unit`, `labels` and `from` on an out port of kind
//! `metric`, `trace` on a link, and `telemetry` on the document and on a scope, routing each signal
//! to a store part of that signal or a collector. The format table declares each field; the check
//! accepts the forms of the design and refuses each wrong one by its rule, and a frontend emits
//! nothing. Every case of a test is checked in one run of the CLI.

use std::path::PathBuf;

use serde_json::Value;

use super::{cloudspec, scratch};

/// A valid architecture with every telemetry field: the document routes logs and metrics to store
/// parts and traces to an external trace store with a ratio; the scope `edge` routes its logs and
/// traces to the collector, a service with need ports on the log and trace stores; `api` names a
/// log stream, its traces, a metric port and scales by it; a link carries the trace context.
const BASE: &str = "\
format: cloudspec-architecture/2
architecture: telemetry
summary: Every telemetry field of a part, a link, a scope and the document.
telemetry:
  logs: {to: logs, retention_days: 14}
  metrics: {to: metrics, retention_days: 30}
  traces: {to: traces, retention_days: 7, sampling: 0.05, keep_errors: true}
parts:
  platform:
    kind: scope
  edge:
    kind: scope
    telemetry:
      logs: {to: collector}
      traces: {to: collector, sampling: 0.5}
  logs:
    kind: log_store
    in: platform
  metrics:
    kind: metric_store
    in: platform
  traces:
    kind: trace_store
    external: true
  collector:
    kind: service
    in: platform
    replicas: 1
    image: registry.example/collector@sha256:1111111111111111111111111111111111111111111111111111111111111111
    isolation: container
    ports:
    - {name: logs, direction: out, kind: need, contract: log_store/1}
    - {name: spans, direction: out, kind: need, contract: trace_store/1}
  api:
    kind: service
    in: platform
    replicas: 2
    scale: {min: 2, max: 6, signal: api.routed}
    image: registry.example/api@sha256:2222222222222222222222222222222222222222222222222222222222222222
    isolation: container
    logs:
    - {stream: access, process: main, format: json}
    traces: {sampling: 0.1, keep_errors: true}
    ports:
    - 8080
    - {name: routed, direction: out, kind: metric, contract: api.routed, measure: counter, unit: requests, labels: [route, outcome]}
    - {name: upstream_time, direction: out, kind: metric, contract: api.upstream_duration, measure: histogram, unit: ms}
  front:
    kind: service
    in: edge
    replicas: 1
    image: registry.example/front@sha256:3333333333333333333333333333333333333333333333333333333333333333
    isolation: container
    ports:
    - 8081
  customer:
    kind: human
    external: true
links:
- {from: customer, to: front, carries: http, protocol: http, trace: propagate}
- {from: front, to: api, carries: http, protocol: http, trace: none}
border: [front]
";

/// An ESS system of the domain `credentials` of the specification in `blocks/` reading its
/// metrics from its domain: gauges of fields of the view `Members` by two of its fields, the
/// count of rows of `PendingSessions`, and a counter of the event `SessionMoved`.
const POOL: &str = "\
format: cloudspec-architecture/2
architecture: pool-metrics
summary: An ESS system reads its metrics from its domain.
parts:
  platform:
    kind: scope
  pool:
    kind: ess_system
    in: platform
    package:
      repository: https://git.example/example/specification.git
      ref: 0123456789abcdef0123456789abcdef01234567
      path: blocks
      domain: credentials
    replicas: 1
    scale: {min: 1, max: 3, signal: credentials.sessions_pending}
    logs:
    - {stream: decisions}
    traces: {keep_errors: true}
    ports:
    - {name: runtime, direction: out, kind: need, contract: ess_runtime/1}
    - {name: member_live, direction: out, kind: metric, contract: credentials.member_live, measure: gauge, unit: sessions, from: {view: Members, field: live, by: [member_id, model]}}
    - {name: pending, direction: out, kind: metric, contract: credentials.sessions_pending, measure: gauge, unit: sessions, from: {view: PendingSessions}}
    - {name: moved, direction: out, kind: metric, contract: credentials.sessions_moved, measure: counter, unit: sessions, from: {event: SessionMoved}}
border: []
";

/// A frontend beside the service of `minimal.yaml`, its fields in place of `EXTRA`.
const FRONTEND: &str = "\
format: cloudspec-architecture/2
architecture: frontend
summary: A frontend emits nothing.
parts:
  shop:
    kind: scope
  web:
    kind: frontend
    in: shop
    replicas: 1
    package:
      kind: web_bundle
      digest: sha256:2222222222222222222222222222222222222222222222222222222222222222
    isolation: container
    route: {port: 8081, bind: all, name: ui, protocol: ui, path: /}
EXTRA
  customer:
    kind: human
    external: true
links:
- {from: customer, to: web, carries: http, protocol: http}
border: [web]
";

/// `base` with each `(from, to)` replaced once, written as `<case>.yaml` in `dir`.
fn variant(dir: &std::path::Path, case: &str, base: &str, pairs: &[(&str, &str)]) -> String {
    let mut text = base.to_owned();
    for (from, to) in pairs {
        assert!(text.contains(from), "{case}: {from:?} is in the base");
        text = text.replacen(from, to, 1);
    }
    let path = dir.join(format!("{case}.yaml"));
    std::fs::write(&path, text).unwrap();
    path.to_string_lossy().into_owned()
}

/// `cloudspec check --json` on the files: the exit code and one report per file.
fn check(files: &[String]) -> (Option<i32>, Vec<Value>) {
    let mut args = vec!["check", "--json"];
    args.extend(files.iter().map(String::as_str));
    let run = cloudspec(&args);
    let out: Value = serde_json::from_slice(&run.stdout).unwrap_or_else(|e| {
        panic!(
            "{e}: {}{}",
            String::from_utf8_lossy(&run.stdout),
            String::from_utf8_lossy(&run.stderr)
        )
    });
    (run.status.code(), out.as_array().unwrap().clone())
}

/// A violation as `(rule, subject, path)`.
type Found<'a> = (&'a str, &'a str, &'a str);

/// A case: its name, the base it varies, the replacements, and the violations it gives.
type Case = (
    &'static str,
    &'static str,
    Vec<(&'static str, &'static str)>,
    Vec<Found<'static>>,
);

/// A case of the frontend: its name, the fields in place of `EXTRA`, and the violations.
type FrontendCase = (&'static str, &'static str, Vec<Found<'static>>);

/// Each violation of a report as `(rule, subject, path)`, the path read off the front of its
/// message.
fn violations(r: &Value) -> Vec<(String, String, String)> {
    r["violations"]
        .as_array()
        .unwrap_or_else(|| panic!("{r:#}"))
        .iter()
        .map(|v| {
            let m = v["message"].as_str().unwrap();
            (
                v["rule"].as_str().unwrap().to_owned(),
                v["subject"].as_str().unwrap().to_owned(),
                m.split(": ").next().unwrap().to_owned(),
            )
        })
        .collect()
}

#[test]
fn every_telemetry_field_in_its_written_form_is_accepted() {
    let dir = scratch("accepted");
    let files = vec![
        variant(&dir, "base", BASE, &[]),
        variant(&dir, "pool", POOL, &[]),
        // A default series of the load model and the rate the scale rules already name.
        variant(
            &dir,
            "busy",
            BASE,
            &[("signal: api.routed", "signal: cloud.busy")],
        ),
        variant(
            &dir,
            "rate",
            BASE,
            &[("signal: api.routed", "signal: cloud.requests_per_second")],
        ),
        // The ratio on the scope alone, or on the document alone, covers a part without its own.
        variant(
            &dir,
            "scope-ratio",
            BASE,
            &[("    traces: {sampling: 0.1, keep_errors: true}\n", "")],
        ),
        // A system of a specification outside this repository: its domain is not read.
        variant(&dir, "elsewhere", POOL, &[("path: blocks", "path: spec")]),
    ];
    let (code, reports) = check(&files);
    for r in &reports {
        assert_eq!(violations(r), Vec::new(), "{}", r["file"]);
        assert_eq!(r["valid"], true, "{r:#}");
    }
    assert_eq!(code, Some(0));
}

#[test]
fn each_wrong_telemetry_form_is_refused_by_its_rule() {
    let dir = scratch("refused");
    let cases: Vec<Case> = vec![
        (
            "route-to-nothing",
            BASE,
            vec![(
                "logs: {to: logs, retention_days: 14}",
                "logs: {to: nowhere}",
            )],
            vec![("telemetry_route_unknown", "telemetry", "telemetry.logs.to")],
        ),
        (
            "route-without-to",
            BASE,
            vec![(
                "logs: {to: logs, retention_days: 14}",
                "logs: {retention_days: 14}",
            )],
            vec![("telemetry_route_unknown", "telemetry", "telemetry.logs.to")],
        ),
        (
            "route-to-other-store",
            BASE,
            vec![(
                "metrics: {to: metrics, retention_days: 30}",
                "metrics: {to: logs}",
            )],
            vec![("telemetry_route_kind", "telemetry", "telemetry.metrics.to")],
        ),
        (
            "scope-route-to-no-collector",
            BASE,
            vec![("      logs: {to: collector}", "      logs: {to: api}")],
            vec![(
                "telemetry_route_kind",
                "edge",
                "parts.edge.telemetry.logs.to",
            )],
        ),
        (
            "collector-of-logs-only",
            BASE,
            vec![(
                "    - {name: spans, direction: out, kind: need, contract: trace_store/1}\n",
                "",
            )],
            vec![(
                "telemetry_route_kind",
                "edge",
                "parts.edge.telemetry.traces.to",
            )],
        ),
        (
            "measure-outside",
            BASE,
            vec![("measure: counter", "measure: meter")],
            vec![(
                "metric_measure_unknown",
                "api",
                "parts.api.ports[1].measure",
            )],
        ),
        (
            "from-on-a-service",
            BASE,
            vec![("unit: ms}", "unit: ms, from: {event: Routed}}")],
            vec![("metric_from_unknown", "api", "parts.api.ports[2].from")],
        ),
        (
            "from-no-view",
            POOL,
            vec![("from: {view: PendingSessions}", "from: {view: Waiting}")],
            vec![(
                "metric_from_unknown",
                "pool",
                "parts.pool.ports[2].from.view",
            )],
        ),
        (
            "from-no-field",
            POOL,
            vec![("field: live,", "field: spent,")],
            vec![(
                "metric_from_unknown",
                "pool",
                "parts.pool.ports[1].from.field",
            )],
        ),
        (
            "from-no-by",
            POOL,
            vec![("by: [member_id, model]", "by: [member_id, region]")],
            vec![(
                "metric_from_unknown",
                "pool",
                "parts.pool.ports[1].from.by[1]",
            )],
        ),
        (
            "from-no-event",
            POOL,
            vec![("from: {event: SessionMoved}", "from: {event: SessionLost}")],
            vec![(
                "metric_from_unknown",
                "pool",
                "parts.pool.ports[3].from.event",
            )],
        ),
        (
            "from-view-and-event",
            POOL,
            vec![(
                "from: {event: SessionMoved}",
                "from: {view: Members, event: SessionMoved}",
            )],
            vec![("metric_from_unknown", "pool", "parts.pool.ports[3].from")],
        ),
        (
            "no-ratio-for-the-collector",
            BASE,
            vec![(", sampling: 0.05, keep_errors: true}", "}")],
            vec![(
                "trace_sampling_missing",
                "collector",
                "parts.collector.traces",
            )],
        ),
        (
            "scale-by-no-metric",
            BASE,
            vec![("signal: api.routed", "signal: api.queued")],
            vec![("scale_signal_unknown", "api", "parts.api.scale.signal")],
        ),
        (
            "trace-sometimes",
            BASE,
            vec![("trace: none", "trace: sometimes")],
            vec![("unknown_value", "front->api:http", "links[1].trace")],
        ),
        (
            "log-format-xml",
            BASE,
            vec![("format: json", "format: xml")],
            vec![("unknown_value", "api", "parts.api.logs[0].format")],
        ),
        (
            "log-no-stream",
            BASE,
            vec![(
                "{stream: access, process: main, format: json}",
                "{process: main}",
            )],
            vec![("unknown_value", "api", "parts.api.logs[0]")],
        ),
        (
            "ratio-above-one",
            BASE,
            vec![("traces: {sampling: 0.1,", "traces: {sampling: 2,")],
            vec![("unknown_value", "api", "parts.api.traces.sampling")],
        ),
        (
            "signal-unknown",
            BASE,
            vec![(
                "  metrics: {to: metrics, retention_days: 30}\n",
                "  events: {to: logs}\n",
            )],
            vec![("unknown_value", "telemetry", "telemetry.events")],
        ),
        (
            "retention-zero",
            BASE,
            vec![("retention_days: 14", "retention_days: 0")],
            vec![(
                "unknown_value",
                "telemetry",
                "telemetry.logs.retention_days",
            )],
        ),
        (
            "sampling-on-logs",
            BASE,
            vec![(
                "      logs: {to: collector}",
                "      logs: {to: collector, sampling: 0.5}",
            )],
            vec![(
                "unknown_value",
                "edge",
                "parts.edge.telemetry.logs.sampling",
            )],
        ),
        (
            "labels-not-a-list",
            BASE,
            vec![("labels: [route, outcome]", "labels: route")],
            vec![("unknown_value", "api", "parts.api.ports[1].labels")],
        ),
        (
            "measure-on-a-need-port",
            BASE,
            vec![(
                "contract: log_store/1}",
                "contract: log_store/1, measure: counter}",
            )],
            vec![(
                "unknown_field",
                "collector",
                "parts.collector.ports[0].measure",
            )],
        ),
    ];
    let mut files = Vec::new();
    for (case, base, pairs, _) in &cases {
        files.push(variant(&dir, case, base, pairs));
    }
    let (code, reports) = check(&files);
    assert_eq!(code, Some(1));
    for ((case, _, _, want), r) in cases.iter().zip(&reports) {
        let want: Vec<(String, String, String)> = want
            .iter()
            .map(|(a, b, c)| (a.to_string(), b.to_string(), c.to_string()))
            .collect();
        assert_eq!(violations(r), want, "{case}: {r:#}");
        assert_eq!(r["valid"], false, "{case}");
    }
}

#[test]
fn a_frontend_emits_nothing() {
    let dir = scratch("frontend");
    let cases: Vec<FrontendCase> = vec![
        (
            "logs",
            "    logs:\n    - {stream: access}",
            vec![("unknown_field", "web", "parts.web.logs")],
        ),
        (
            "traces",
            "    traces: {sampling: 0.1}",
            vec![("unknown_field", "web", "parts.web.traces")],
        ),
        (
            "metric",
            "    ports:\n    - {name: clicks, direction: out, kind: metric, contract: web.clicks, measure: counter, unit: clicks}",
            vec![("port_kind_direction", "web", "parts.web.ports[0]")],
        ),
    ];
    let files: Vec<String> = cases
        .iter()
        .map(|(case, extra, _)| variant(&dir, case, FRONTEND, &[("EXTRA", extra)]))
        .collect();
    let (code, reports) = check(&files);
    assert_eq!(code, Some(1));
    for ((case, _, want), r) in cases.iter().zip(&reports) {
        let want: Vec<(String, String, String)> = want
            .iter()
            .map(|(a, b, c)| (a.to_string(), b.to_string(), c.to_string()))
            .collect();
        assert_eq!(violations(r), want, "{case}: {r:#}");
    }
}

/// `format/format.json`, compiled from the table.
fn format_json() -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("format/format.json");
    serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap()
}

/// A field of the table cites its declaration (`from`) or says why it has none (`note`), and says
/// which ports it needs or why none (`ports_note`).
fn declared(at: &str, f: &Value) {
    assert!(f.is_object(), "{at}: declared in the format table");
    assert!(
        f["from"].is_string() || f["note"].is_string(),
        "{at}: from or note"
    );
    assert!(
        f["ports_note"].is_string() || f["needs"].is_array(),
        "{at}: ports_note"
    );
}

#[test]
fn the_format_table_declares_each_telemetry_field() {
    let f = format_json();
    let kinds = &f["blocks"]["workloads"]["kinds"];
    for kind in ["service", "agent", "process", "snippet", "ess_system"] {
        for field in ["logs", "traces"] {
            let at = format!("workloads.{kind}.{field}");
            declared(&at, &kinds[kind]["fields"][field]);
        }
        assert_eq!(
            kinds[kind]["fields"]["logs"]["from"], "cloud.observability.LogStream",
            "{kind}"
        );
        assert_eq!(
            kinds[kind]["fields"]["traces"]["from"], "cloud.observability.TraceStream",
            "{kind}"
        );
    }
    for field in ["logs", "traces"] {
        assert!(
            kinds["frontend"]["fields"][field].is_null(),
            "frontend.{field}: a frontend emits nothing"
        );
    }
    declared("link.trace", &f["link"]["trace"]);
    assert!(
        f["document"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d == "telemetry"),
        "document: telemetry"
    );
    let document = &f["document_needs"]["telemetry"];
    declared("document.telemetry", document);
    assert_eq!(document["from"], "cloud.observability.TelemetryPolicy");
    let scope = &f["blocks"]["scope"]["fields"]["telemetry"];
    declared("scope.telemetry", scope);
    assert_eq!(scope["from"], "cloud.observability.TelemetryPolicy");
    for field in ["measure", "unit", "labels", "from"] {
        declared(&format!("metric_port.{field}"), &f["metric_port"][field]);
    }
    assert_eq!(
        f["metric_port"]["measure"]["values"],
        serde_json::json!(["counter", "gauge", "histogram"]),
        "measure: the variants of cloud.observability.MetricKind"
    );
}
