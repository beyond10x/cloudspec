---
format: aep.planning-md/3
id: story:scope-node-pools
kind: story
status: implemented
title: A scope allows several node pools, one of them its default
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T20:40:50Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T20:40:50Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T20:40:50Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:building-blocks`: a scope allows several node pools, one of them its default.

## Context

- The production-stack consumer, 2026-11-28 (gap N11): a scope holds exactly one pool (`placement.pool`), so an environment cannot declare an amd64 default pool plus an arm64 pool its arm64 workloads use; those workloads fail `node_arch_unmet` on the default, or `node_pool_outside_scope` when they name their own. Workaround: every workload names `node.pool` and the scope has no placement.

## Acceptance

- A scope accepts `placement.pools: [<pool>, ...]` (the first is the default) beside the single `placement.pool`; a workload's `node.pool` must be one of them (`node_pool_outside_scope` otherwise); a workload without `node.pool` runs on the default.
- A workload with `node.arch` and no `node.pool` is placed on the first allowed pool whose arch matches; `node_arch_unmet` only when none matches.
- Failure domains and `generate kubernetes` follow the chosen pool; `translate kubernetes` reads per-workload pools of one namespace back to the scope's `pools`.
- Rename list and blocks/ updated where the scope's placement is modelled; tests for each line.
