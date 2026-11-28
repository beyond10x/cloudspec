---
format: aep.planning-md/3
id: story:placement-row-guard
kind: story
status: active
title: Placement refusals as row-set guards, ess 0.99.14
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T20:54:36Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T20:54:36Z", actor: "human:operator", revision: 3}
---
## Epic

Decomposes `epic:building-blocks`: the plan refusals for an unknown placement pool or host are declared as row-set guards instead of `external:` branches.

## Context

- story:node-name-and-placement-refusals (main 4d32491) declared `unknown-placement-pool` and `unknown-placement-host` as `external:` branches, because ess 0.99.2 refused the tie between the source's scopes and the NodePool and Node rows (ESS-COMMAND-005).
- ess, 2026-11-28, checked on 0.99.14: the form `when_related: {entity: E, where: {exists: {in: input.<list>, as: x, that: name == x.<member>.<field>}}, exists: false}` expresses it today; ESS-COMMAND-004 ordering is documented (declaration order follows precedence steps 1 to 5; `before_row: true` answers at step 1).

## Acceptance

- The ess version `check:spec` uses is at least 0.99.14 (the pin moves in this story, and every scenario still passes).
- `unknown-placement-pool` and `unknown-placement-host` are row-set guards in the form above; the `external:` branches go; the scenarios that exercised them run against the interpreted model without an external answer.
- The declaration order follows the documented precedence steps.
