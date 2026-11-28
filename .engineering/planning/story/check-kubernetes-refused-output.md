---
format: aep.planning-md/3
id: story:check-kubernetes-refused-output
kind: story
status: implemented
title: check kubernetes refuses the output of a refused generate
relations:
- decomposes: epic:realization
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T13:23:50Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T13:23:50Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T13:23:50Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:realization`: `check kubernetes` refuses an output directory that a refused generate left behind.

## Context

- The runtime consumer's row R99 (2026-11-28, at 59129eb): after a refused `generate kubernetes` the output directory holds only `coverage.json`, and `check kubernetes --dir <dir> --declared <bundle>` prints `{"valid": true, "violations": []}`.

## Acceptance

- `check kubernetes --dir` refuses a directory whose `coverage.json` records a refusal (`generated_with_refusal`, naming each refused entry), and a directory with no `coverage.json` (`coverage_missing`).
- With `--declared`, it refuses a directory that lacks an object the declared bundle needs: each unit's workload object, its Service when it serves a port, the Ingress of a border route (`object_missing`, naming the part and the object kind).
- A test runs a refused generate and then the check on its directory and sees exit 1 with these rule names; a complete directory still checks valid.
