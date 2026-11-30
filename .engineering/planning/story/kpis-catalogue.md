---
format: aep.planning-md/3
id: story:kpis-catalogue
kind: story
status: implemented
title: kpis/catalogue.yaml with the KPIs of every contract, and a check of its form
relations:
- serves: vision:cloudspec
- decomposes: epic:service-contracts
- depends_on: story:blocks-skeleton
- informed_by: epic:kpis
scope:
- confidence: inferred
  path: Taskfile.yml
- confidence: inferred
  path: kpis/catalogue.yaml
- confidence: inferred
  path: scripts/check-kpis.sh
- confidence: inferred
  path: scripts/fixtures/kpis
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T13:30:42Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-30T13:30:43Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-30T13:30:43Z", actor: "human:operator", revision: 5, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:service-contracts`: the third part of every contract, its KPIs. The computation of
a KPI from events stays in `epic:kpis`; this story writes the catalogue and the check of its form.

## Context

- metaspec reads `kpis/catalogue.yaml` by layout (`docs/layers.md` § Layout): rows with `id`,
  `block`, `measures`, `over`, `unit`, `summary`, `how`, `direction`, `gate`, `reads`, `status`, as
  orgspec's `orgspec-kpis/1`.
- Ids are qualified, `cloud.<name>` (`story:external-dependencies-and-kpi-ids`).
- The KPIs per contract are listed in `docs/layers.md` § 1.

## Scope

- `kpis/catalogue.yaml` (`cloudspec-kpis/1`): the rows of `docs/layers.md` § 1 for all eight
  contracts, each with status `planned`.
- `scripts/check-kpis.sh` (POSIX sh with `jq`, no Python): every row has every field, ids are
  unique and `cloud.`-qualified, `direction` is `higher` or `lower`, `gate` is a boolean; a row
  whose block exists in `blocks/` reads only events that block declares (one
  `ess specify compile --format json` per run, never per row); a `planned` row may name a block of
  `docs/layers.md` that `blocks/` does not have yet.
- `scripts/fixtures/kpis/`: one broken catalogue per check; `task check:kpis` runs the check and
  each fixture must fail.
- The check runs inside `slot task check`; no test over 60 s, the step within 120 s, a pool job
  over 10 minutes is killed.

## Acceptance

- Given the catalogue at this story's commit, `task check:kpis` exits 0 and the catalogue holds at
  least a throughput, a latency and a failure-rate row for each of the eight contracts.
- Given each fixture under `scripts/fixtures/kpis/` (a missing field, a duplicate id, an unqualified
  id, an unknown block, an event the block does not declare), `scripts/check-kpis.sh` exits
  non-zero and names the row and the check.
