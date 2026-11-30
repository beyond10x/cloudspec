---
format: aep.planning-md/3
id: story:coverage-not-expressed
kind: story
status: implemented
title: A coverage status for what is left out while the run goes on
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T15:45:15Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T15:45:15Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T15:45:16Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:translation`.

## Context

- The production-stack consumer, 2026-11-28 at 721d24d, after moving its external hosts to service instances, endpoints and a telemetry sink (0 actors left); every document passes the check.
- Gap K3: `cloudspec-coverage/1` has no status for an object left out on purpose while the run continues; the consumer writes `refused` with the gap as rule, which marks the step refused.

## Acceptance

- The coverage format gains status `not_expressed` (with `reason` and an optional `gap` id), counted apart and never failing a step; `check kubernetes` and the coverage readers treat it like `left_out`.
- The format version moves only if a reader would misread it (decided and documented); translators that list such objects today use it; a test pins that a step with only `not_expressed` entries is not refused.
