---
format: aep.planning-md/3
id: story:telemetry-store-contracts
kind: story
status: implemented
title: Log, metric and trace stores are contracts of the core pack
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T10:47:16Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T10:47:16Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T10:47:17Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

The `core` pack holds three store contracts for telemetry, `log_store`, `metric_store` and
`trace_store`, with operations, guarantees and KPIs, so an architecture can name a place where each
signal is kept, and a binding picks the engine (docs/observability.md § 2).

## Depends on

None. First of the observability stories; runs beside story obs-02-block-entities.

## Acceptance

- `contracts/core/log_store.yaml`, `metric_store.yaml`, `trace_store.yaml` (`cloudspec-contract/1`)
  with the operations of docs/observability.md § 2 (`append`, `read`, `query`, `expire`; `write`,
  `query`, `list_series`, `expire`; `write`, `get`, `query`, `expire`), the guarantees as lists
  weakest first, and at least the four KPIs each names, each `{id, event, measure, unit}` with
  `event` an operation of its own document. No product named.
- The pack table of `docs/layers/contracts.md` and the stack row 1 of `docs/layers.md` list them;
  `scripts/check-layers.sh` passes (it refuses a contract the two lists do not name).
- The format table names the three as contract kinds (`needs: [managed-services]`, like
  `queue`), `task format` regenerates `format.json`, and `task check:format` is green.
- A test checks one architecture with a part of each kind and a workload `need` port on each:
  `cloudspec check` passes it; the building-block reference shows the three contracts (`task site`).
- `slot task format`, `slot task fixtures` (tree unchanged) and `slot task check` exit 0; no test
  over 60 s, the test step within 120 s.
