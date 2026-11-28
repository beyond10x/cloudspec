---
format: aep.planning-md/3
id: story:blocks-layers-clean
kind: story
status: implemented
title: blocks/ without a layer violation, held by the gate
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T11:32:50Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T11:32:50Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T11:32:50Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:building-blocks`: every reference in `blocks/` points to the same or a lower layer, and the gate holds it.

## Context

- The owner, 2026-11-28: "always verify/validate your layers, consider refactor if unclean". At fdcf7e8 `scripts/check-layers.sh --known scripts/layers-known.txt` accepted 78 violations: 67 upward references to `cloud.architecture` (layer 9), an infrastructure/inventory cycle in layer 2 (8), workloads to edge (3); `ess specify validate` printed one warning (ESS-ENTITY-019, `topology.yaml:74`).

## Acceptance

- `check:layers` reports 0 violations with no list of accepted ones, and fails on any.
- `check:spec` fails on a validate warning; `blocks/` validates with none.
- Every moved or renamed qualified name is listed in `docs/renames/2026-11-28-layers.json`, and `check:renames` verifies the list.
- A block below layer 9 names a formation, environment or component by its workload-identity path, never by the composition's ids; the rule is in `AGENTS.md`.
- The simulator reads only views `blocks/` declares, checked by a test against the vendored blocks.

## Result

- Branch `unit/layers-clean`, merged into integration-11: 78 to 0 violations (399 edges), 0 warnings, 17 renames, validate 0.23-0.26 s before and 0.16-0.17 s after.
