---
format: aep.planning-md/3
id: story:sim-report-kpi-fields
kind: story
status: draft
title: cloudspec-sim writes the per-run figures a search needs, and names the ones a spec cannot measure
relations:
- decomposes: epic:simulation-and-search
- serves: vision:cloudspec
revision: 2
---
## Epic

Decomposes `epic:simulation-and-search`. Adopted from weft's draft `story:kpi-sim-fields` (weft
6798e7d), whose work moved here with the simulator (`crates/cloudspec-sim`).

## Outcome

Every `result.json` of `cloudspec-sim simulate` carries the per-run figures a search needs:
- `crossings_per_message`;
- `unschedulable_requests`;
- `chain_missing`, so `gates: [chain-missing]` rejects a point whose chain stopped early;
- the run-time figures `instances_lost`, `placement_imbalance` and `node_hours_per_workload`, when
  the spec has the views they read. Under D7 A those views are a runtime's, such as weft's. A
  figure whose views are missing is listed by name as not measured, never written as 0.

## Context

- `crates/cloudspec-sim/src/simulate.rs` `struct Kpis`; `Kpis::get` reads a field by its KPI name;
  `fitness` makes a point infeasible when a `search.gates` KPI is not 0.
- The views each figure reads are listed in `crates/cloudspec-sim/src/needs.rs`, as for the
  invariants.
- The definitions are weft's (`weft:.engineering/planning/story/kpi-sim-fields.md` at 6798e7d),
  with `weft.` read as the loaded spec's system name.

## Scope

- `crates/cloudspec-sim/src/simulate.rs`, `src/needs.rs`, `tests/main.rs`.

## Acceptance

- On the fixtures, each figure equals a hand-computed value.
- A spec without the run-time views lists those 3 figures as not measured.
- A search with `gates: [chain-missing]` rejects a point whose chain stopped early.
- The test step stays within 120 s.
