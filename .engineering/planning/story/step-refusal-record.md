---
format: aep.planning-md/3
id: story:step-refusal-record
kind: story
status: implemented
title: A scale-down is not refused; a refused step is one declared record
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T09:44:48Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T09:44:49Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T09:44:49Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A scale-down is never refused for a failed machine, and a runtime that does not run a level step
says so in one declared record a check can read.

## Acceptance

- `cloud.scheduling.ScaleRequestsOfFailedPools` lists only open requests that raise the pool's size;
  a scale-down of a pool with a recorded machine failure is not in the view and is not refused
  (scenario).
- The format names one record for a refused step: a JSON line
  `{"format": "cloudspec-step-refusal/1", "component", "view", "command", "actor", "every", "reason"}`
  that a runtime writes once at start for each level step it does not run; a JSON Schema for it
  is committed beside the format, and a fixture line validates against it.
- `docs/layers/runtime-ports.md` § Level steps says where the record goes (standard error at start,
  and the runtime's own status where it has one) and that a runtime runs each step or writes this
  record.
