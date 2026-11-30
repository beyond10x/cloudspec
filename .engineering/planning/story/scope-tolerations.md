---
format: aep.planning-md/3
id: story:scope-tolerations
kind: story
status: implemented
title: Tolerations a scope gives every workload in it
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T14:15:22Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T14:15:22Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T14:15:22Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:building-blocks`: a toleration that a scope gives every workload in it, so a tainted pool is met without a toleration per workload.

## Context

- The production-stack consumer (gap N10, 2026-11-28, at e9231cb): its environments taint their pools with one environment taint (`no_schedule`), and an admission policy adds the matching toleration to every pod of the scope; the pod templates carry none. Declaring the taint on the pool today makes every workload of the environment (65 in one) `node_taint_unmet`, so the consumer leaves the taint out.
- Also seen: a node pool part's name collided with a scope part's name; the consumer prefixes pool names with the cluster. Part names are one namespace; the check's message for a duplicate name should say which two parts collide.

## Acceptance

- A scope accepts `tolerations` in the workload form; `node_taint_unmet` counts a scope's tolerations as the workload's own, for every workload placed in the scope.
- `generate kubernetes` writes the scope's tolerations into each workload's pod template by default; a binding field `scope_tolerations: admission` leaves them out (the cluster adds them at admission) and the coverage lists them as `mapped_by_binding`.
- `translate kubernetes` reads a toleration that every workload of a namespace carries back to the scope (round trip), and with `--scope-tolerations admission` takes the scope's tolerations from the site file instead of the pods.
- A duplicate part name is refused with a message naming both declarations (file position or block of each).
