---
format: aep.planning-md/3
id: story:model-unit-kind
kind: story
status: implemented
title: translate accepts the agenticspec unit kind model
relations:
- serves: vision:cloudspec
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T18:20:45Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T18:20:45Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T18:20:45Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

`translate` accepts an agenticspec unit of kind `model`, so an architecture whose bundle has a model
unit deploys through cloudspec instead of being refused. agenticspec writes the kind when a binding hosts
a model part in a unit: stateless, code by role `model-server`, readiness `ready`, one accelerator.

## Acceptance

- `translation/accepts.yaml` lists `model` under `translators.agenticspec.unit_kinds`, mapped to a
  `service` workload (shape `service`), and lists role `model-server` with what it grants.
- A bundle with a `model` unit translates without refusal: the part is a stateless service (no
  volume), its readiness follows the unit's `ready`, and its `claims.accelerators` become
  `devices: [{kind: accelerator, count: N}]` with coverage `mapped`.
- The exact shape agenticspec writes, `code: {role: model-server}` with no `code.runtime`, translates:
  the service takes the image the bundle binds to that role, and `generate kubernetes` writes the
  role's `ready` check as the readiness probe.
- The translated architecture passes `cloudspec check`, and `generate kubernetes` writes the
  service with its accelerator limit; a fixture whose agenticspec input holds a `model` unit is
  pinned end to end (input, cloudspec and kubernetes goldens, coverage).
- The fixture `accelerator` uses a `model` unit where it used a `core` unit as a stand-in.
- `docs/cli.md` and the translation docs name the kind; the gate (`task check`, `check:spec`,
  `check:state`, `check:ui`, ratchet) passes.
