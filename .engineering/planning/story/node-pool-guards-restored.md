---
format: aep.planning-md/3
id: story:node-pool-guards-restored
kind: story
status: draft
title: CreateNodePool guards restored once ess allows them
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 1
---
## Epic

Decomposes `epic:building-blocks`: `cloud.infrastructure.CreateNodePool` guards an unknown cloud and retired zones the way the design means, once ess allows it.

## Context

- story:node-pools-in-architecture (e9231cb) made `zones` a list. ess 0.99.2 to 0.99.15 then refuse two guards on `CreateNodePool`:
  - ESS-COMMAND-004 `conflicting_declaration`: a guard over the rows `input.zones` names beside `unknown-cluster: when_related: {via: input.cloud_id, exists: false}`. The guard was dropped; an OPEN comment sits at `blocks/2-infrastructure/infrastructure.yaml` above `CreateNodePool`. ess: report section on its story `a-guard-over-the-rows-a-list-of-references-names-shares-a-command-with-other-related-guards-its-missing-row` (active).
  - ESS-COMMAND-009 `unsupported_construct`: `predicate: state == Retired` over the rows of `input.zones`; replaced by a row-set guard. ess: draft story `a-when-related-predicate-may-test-each-row-a-list-of-references-names` (decisions LP-D1 to LP-D3 open).

## Acceptance

- When ess releases the first story, the `unknown-cluster` guard is back on `CreateNodePool`, the OPEN comment is gone, and `check:spec` stays clean; the `requires:` pin in `blocks/ess-inputs.yaml` moves to that release.
- When ess releases the second, `zone-retired` tests each named zone's state with a predicate instead of the row-set guard, if the predicate form reads clearer; otherwise this line is closed as kept.
