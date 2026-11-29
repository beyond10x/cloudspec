---
format: aep.planning-md/3
id: story:observability-block-entities
kind: story
status: implemented
title: The observability block treats logs, metrics and traces alike
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T10:47:17Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T10:47:17Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T10:47:17Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

The `observability` block (layer 6) treats the three signals alike: a metric series has a kind and
a unit, a log stream and a series name the part they belong to, traces have an entity of their own
(`TraceStream`), and an alert rule selects series by name and part, so it survives a restart
(docs/observability.md § 1).

## Depends on

None. Runs beside story obs-01-store-contracts.

## Acceptance

- `cloud.observability.MetricKind` `[Counter, Gauge, Histogram]`; `MetricSeries` gains `kind` and
  `unit` (a newtype of String in `observability`).
- `LogStream` and `MetricSeries` gain `path: Optional<cloud.shared.WorkloadIdentity>` with an
  invariant that a series of an instance has one; their register and open commands take it.
- `cloud.observability.TraceStream` with the fields of docs/observability.md § 1 (`path`,
  `sampling_ratio`, `keep_error_traces`, lifecycle `Active` and `Retired`), invariants 0 to 1 on the
  ratio, its identifier `cloud.shared.TraceStreamId` in `blocks/0-protocols/shared.yaml`, commands
  `OpenTraceStream` and `RetireTraceStream`, a view per scope, and its events.
- `AlertRule` selects by `metric: MetricName`, `path` and `labels` in place of `metric_series_id`;
  the OPEN at `observability.yaml:317-319` is removed. The rename is listed in
  `docs/renames/<date>-observability.json`, and `scripts/check-renames.sh` passes.
- Scenarios under `blocks/scenarios/` prove: a trace stream with no ratio reads the policy's; a
  ratio above 1 is refused; an alert rule over a name and a path with no series yet is accepted.
- `ess specify validate --strict-requires` prints no warning; the layer check passes; `task format`
  regenerates `format.json`; `slot task format`, `slot task fixtures` (tree unchanged) and
  `slot task check` exit 0, no test over 60 s, the test step within 120 s.
