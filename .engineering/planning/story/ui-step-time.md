---
format: aep.planning-md/3
id: story:ui-step-time
kind: story
status: active
title: The docs site UI check's timed step runs well inside its budget
relations:
- serves: vision:cloudspec
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T13:48:37Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T13:48:37Z", actor: "human:operator", revision: 3}
---
## Outcome

The docs site UI check's timed step (`step check:ui:test`) runs well inside its 120 s budget again,
with room for the next tests: measured runs of 99.2, 108.9 and 110.6 s on 2026-11-29 left 9-21 s.

## Acceptance

- The ten slowest tests and the time per spec file are printed and kept in the evidence; the cost
  is attributed (page loads, hydration waits, axe runs, bot walks) with numbers before any change.
- The step ends at or under 80 s on three runs in a row under `ux/test-step.sh` (4 CPUs), with the
  same 238 tests or fewer only where a test is merged into another that checks the same thing; no
  test is dropped, no assertion weakened, no timeout raised, no worker added.
- The ratchet is not worse; `slot task check` stays green.
- Before and after times in the commit body.
