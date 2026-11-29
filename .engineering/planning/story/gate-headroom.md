---
format: aep.planning-md/3
id: story:gate-headroom
kind: story
status: implemented
title: The forge gate job has headroom under the 2-minute budget
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T02:00:40Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T02:00:40Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T02:00:40Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

The forge gate job has headroom under the 2-minute budget: on PR #43 it took 1m59s, of which the
`Run the gate` step took 91 s and, inside it, compiling the two workspace crates for tests took
69 s (`cargo nextest run --workspace --no-run`, "test profile [optimized + debuginfo]"; the
dependency cache was a full match). The tests themselves took 7 s and the script checks 14 s.

## Acceptance

- The forge builds tests without debug info, the same as the host's `[profile.dev] debug = false`;
  a test binary built by the gate's own command has no `.debug_*` section (`readelf -S`).
- The compile step of `check:rust` on the forge, with a full dependency cache hit, is measured
  before and after, and the whole gate job ends within 90 s on the pull request that lands this.
- Locally, `slot task check` on a tree where only one workspace source file changed is measured
  before and after; it does not get slower.
- `task check` prints the wall time of each of its steps, so the next slowdown names its step.
- No test, scenario or check is removed or skipped to reach the number.
