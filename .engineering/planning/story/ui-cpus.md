---
format: aep.planning-md/3
id: story:ui-cpus
kind: story
status: implemented
title: Two docs site UI checks on one host never share CPUs
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T10:47:18Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T10:47:18Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T10:47:18Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

Two runs of the docs site UI check on one host never run their timed step on the same CPUs, so neither goes over the 120 s step budget because of the other.

## Acceptance

- ux/test-step.sh takes a set of 4 logical CPUs (whole cores with their SMT siblings) that no other running UI check holds, through per-core lock files the kernel releases when the process ends (flock), in a runtime directory taken from the environment (no path of this machine in the repository).
- When no free set exists it waits; the wait is printed and is not part of `step check:ui:test`.
- On a runner with exactly 4 CPUs the behaviour is unchanged.
- scripts/test-gate-tools.sh (or the UI step's own test) proves: two sets taken at once are disjoint; a lock left by a dead process is free again; the 4-CPU case takes all 4.
