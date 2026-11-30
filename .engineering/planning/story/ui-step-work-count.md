---
format: aep.planning-md/3
id: story:ui-step-work-count
kind: story
status: implemented
title: The docs-site UI check is bounded by the work it causes
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T02:47:20Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T02:47:20Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T02:47:20Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

The docs-site UI check measures the work it causes, not only the wall time it takes, so a change
that makes the check heavier is caught on any host load, and a slow host is told apart from a
heavier change.

Found 2026-11-30: on a host at load 11 to 45 the step passed only on its one rerun (112.2 to
122.3 s), while the same tree on a quiet host took 78 to 96 s.

## Acceptance

- The test step records, per run, the instructions its processes retire (from the kernel's
  performance counters), and per page the bytes and requests the browser loaded; each is printed
  beside the wall time.
- `ux/baseline.json` ratchets those counts with a tolerance (the instructions of the whole step
  within a few percent, since the counter cannot split the process tree by page; bytes and
  requests per page exact); a count made worse beyond its tolerance fails the
  ratchet like any other value, and needs a decision id.
- A run whose host gives no performance counters says so and skips the instruction count without
  failing; bytes and requests are always counted.
- A hang guard stays: a test over 60 s is killed and fails.
- Locally the work count and the hang guard bound the step (~/beyond10x/AGENTS.md § Tests stay fast, browser step); the 120 s wall budget is enforced in CI only, so `ux/test-step.sh` fails on wall time only when it runs in CI.

