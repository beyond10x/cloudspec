---
format: aep.planning-md/3
id: story:telemetry-format-declarations
kind: story
status: implemented
title: Telemetry declarations in the format and the check
relations:
- serves: vision:cloudspec
- supersedes: story:observability-in-architecture
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T11:56:05Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T11:56:05Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T11:56:07Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

An architecture says what each part emits and where each signal goes: `logs` and `traces` on a
workload, `measure`, `unit`, `labels` and `from` on a `metric` out port, `trace` on a link, and
`telemetry` on the document and on a scope routing each signal to a store part or a collector
(docs/observability.md § 3). `cloudspec check` refuses each wrong form by name.

## Depends on

story obs-01-store-contracts (the store kinds a route names), story obs-02-block-entities (the
`from:` of each new field of the format table).

## Acceptance

- `crates/cloudspec/format/table.yaml` declares `logs`, `traces` (kinds `service`, `agent`,
  `process`, `snippet`, `ess_system`), the metric port fields, the link field `trace` and the
  document and scope field `telemetry`, each with `from` or a note and a `ports_note`; `task format`
  is green.
- The check refuses, each with one file `architectures/broken/<rule>.yaml` refused for that rule
  alone: `telemetry_route_unknown` (a route to no part), `telemetry_route_kind` (a part that is no
  store of that signal and no collector), `metric_measure_unknown`, `metric_from_unknown` (a view,
  field or event the system's domain lacks), `trace_sampling_missing` (traces routed with no ratio
  on the document, the scope or the part), `scale_signal_unknown` (a `scale.signal` naming no metric
  the part emits, default or declared).
- Every rule has a row in the rule table of `docs/cli.md` and in `kpis/catalogue.yaml`
  (`status: checked`); the tests that compare both pass.
- A `frontend` with `logs`, `traces` or a metric port is refused (`unknown_field`,
  `port_kind_direction`).
- `docs/layers/workload-ports.md` (metric port) and `docs/layers/composition.md` (`telemetry`)
  describe the fields; every existing architecture and fixture still checks unchanged.
- `slot task format`, `slot task fixtures` (tree unchanged) and `slot task check` exit 0, no test
  over 60 s, the test step within 120 s.
