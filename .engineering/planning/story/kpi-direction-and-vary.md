---
format: aep.planning-md/3
id: story:kpi-direction-and-vary
kind: story
status: draft
title: KPIs carry a direction and variables take {value, vary} for metaspec's shared search
relations:
- decomposes: epic:simulation-and-search
- serves: vision:cloudspec
revision: 2
---
## Epic

Decomposes `epic:simulation-and-search`: cloudspec's documents and reports carry what metaspec's shared search reads (owner decision 2026-11-28, metaspec architecture-decision-record:shared-search).

## Context

- metaspec runs the search; a pack scores a candidate through `check --json` and `simulate` (JSON) on one document.
- metaspec reads the places a search may change as `{value, vary}` and the goal from each KPI's `direction` and `gate`.
- cloudspec-sim's KPIs (`crates/cloudspec-sim/src/`) carry no `direction` today (grep, 2026-11-28); variables are plain values.

## Acceptance

- Every KPI cloudspec-sim reports, and every KPI cloudspec declares in its manifest, has `direction` (a string in cloudspec's words: `minimize` or `maximize`; a per-mode `modes[].direction` where a KPI has modes) and `gate` (boolean, default false); a test fails when a KPI lacks `direction`.
- A variable in a composed architecture document is accepted as `{value, vary}` (a mapping of exactly `value` and `vary`; `vary` written as a list or `{min, max, step}`, as agenticspec writes it) beside a plain value; `check` validates `value` as the plain value; `generate` uses `value`; `check --json` and `simulate` answer on such a document.
- The field spellings follow metaspec main ecf4b05: `schema/metaspec-kpis-1.schema.json` (direction line 27, modes[].direction lines 37-38, gate line 43) and `schema/metaspec-graph-1.schema.json` `$defs/marker` (lines 64-75). The `vary` forms a search reads and the mapping of direction words to better or worse come in a later metaspec schema revision (epic:shared-search); the change moves to it when metaspec sends the revision.
