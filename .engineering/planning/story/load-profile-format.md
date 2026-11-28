---
format: aep.planning-md/3
id: story:load-profile-format
kind: story
status: implemented
title: A load-profile format and per-block service figures
relations:
- decomposes: epic:load-model
- serves: vision:cloudspec
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T19:56:04Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-28T19:56:04Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-28T19:56:04Z", actor: "human:operator", revision: 5, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:load-model`.

## Acceptance

- A `cloudspec-load/1` document names, per journey of the architecture, an arrival rate (requests per second), an arrival shape (`constant`, `poisson`, or steps over time), a run length and warm-up, and optional payload sizes; `cloudspec check --load <profile> <architecture>` refuses a journey the architecture does not declare, a negative or zero rate, and an unknown field, each with its rule and a broken file.
- A data table `translation/block-service.yaml` gives per block kind a default service time distribution (`fixed`, `exponential`, `lognormal {median, p99}`), concurrency per instance and error rate; a part overrides them under `service:` in the architecture, and the profile may override per part; the format table cites every field; a test fails when the table names a block the format table does not know.
- `docs/layers.md` documents both formats; a hand-written `architectures/shop.load.yaml` beside an architecture with journeys.
- A first `kpis/catalogue.yaml` (`cloudspec-kpis/1`, metaspec-kpis-1 rows: `id`, `block`, `measures`, `over`, `unit`, `summary`, `how`, `direction`, `gate`, `reads`, `status`) holds the six simulate KPIs with qualified ids `cloud.throughput_rps` (higher), `cloud.latency_p50_ms`, `cloud.latency_p95_ms`, `cloud.latency_p99_ms`, `cloud.failure_rate`, `cloud.saturation` (lower), `gate: false`; metaspec reads directions from it through the manifest's `kpis.path` (metaspec, 2026-11-28). story:kpis-catalogue adds the contract KPIs to the same file later.
