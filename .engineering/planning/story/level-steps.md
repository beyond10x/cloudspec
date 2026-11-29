---
format: aep.planning-md/3
id: story:level-steps
kind: story
status: implemented
title: Level steps refuse a scale request and bind Pending sessions
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T08:52:00Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T08:52:00Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T08:52:00Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

Two rules that need a runtime to act on every matching row are written as ESS level steps (ess/38):
a pool scale request is refused when its pool has a failed machine, and a credential pool binds its
Pending sessions. The interpreter runs both in simulation; a runtime runs them in production or
refuses the step by name.

## Acceptance

- The repository runs ess 0.99.18 (format ess/38) in the local gate and in CI, from one pinned
  version.
- Scale refusal: a view in scheduling lists every open ScaleRequest whose node pool has a failed
  machine; a level step calls RecordScaleRefused for each row; the scenario
  `infrastructure-machine-failed-refuses-scale` runs green.
- Credential pool: a view lists Pending sessions only; a level step calls BindSession per row; a
  scenario shows a Pending session bound without an explicit call, and a refused row stays Pending.
- The OPENs that waited for level steps are removed; docs name both steps and the 64-round stop.
- Layer check, format, fixtures and check green.
