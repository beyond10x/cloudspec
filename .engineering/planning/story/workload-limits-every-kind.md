---
format: aep.planning-md/3
id: story:workload-limits-every-kind
kind: story
status: implemented
title: Limits on every workload kind that runs a process
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T13:23:49Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T13:23:49Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T13:23:49Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:building-blocks`: a resource ceiling is declared the same way on every workload kind that runs a process.

## Context

- `limits: {cpu_millis?, memory_mib?, open_files?}` shipped in 59129eb (story:systemd-unit-fidelity) for kind `process` only. A production-stack consumer's 34 workloads of kind `service` are refused `unknown_field` (`parts.<p>.limits: a field block workloads of kind service does not declare`); with it, its coverage goes from 89 to 106 mapped.

## Acceptance

- `limits` is declared for workload kinds `service`, `agent` and `job` as well as `process`, in `crates/cloudspec/format/table.yaml` and `blocks/5-workloads/workloads.yaml`.
- `generate kubernetes` writes `resources.limits` (cpu in millis, memory in Mi) from `limits`, and `claims` stay `resources.requests`; `open_files` has no Kubernetes form and is listed mapped with loss.
- `generate systemd` and the weft table keep their current behaviour for each kind; a broken fixture shows a malformed `limits` on a service refused `unknown_value`.
