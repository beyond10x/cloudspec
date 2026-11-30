---
format: aep.planning-md/3
id: story:accelerators-to-devices
kind: story
status: implemented
title: translate carries a unit's accelerator claims as devices
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T16:25:40Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T16:25:40Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T16:25:40Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

`translate` carries an agenticspec unit's `claims.accelerators` into the cloudspec architecture as
devices, so a unit that needs an accelerator keeps it through translation instead of being written
with only its cpu and memory claims.

## Acceptance

- A unit with `claims.accelerators: N` (N > 0) translates to a workload with
  `devices: [{kind: accelerator, count: N}]` (`docs/layers/workloads.md` § Devices), and the
  architecture passes `cloudspec check`.
- The coverage entry for that claim is `mapped` (no longer `not_expressed` with reason
  `accelerators_unsupported`); a unit whose translated part kind cannot hold devices stays
  `not_expressed` with a reason naming the part kind.
- `generate kubernetes` of the translated architecture requests the accelerator the way it does
  for a hand-written `devices` entry; a test covers a fixture with a model unit end to end.
- `accelerators_unsupported` is removed from or kept in `translation/accepts.yaml` and the docs to
  match what the translator can still write; the gate (`task check`, `check:spec`, `check:state`,
  `check:ui`, ratchet) passes.
