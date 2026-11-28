---
format: aep.planning-md/3
id: story:scope-parity
kind: story
status: active
title: A parity constraint between scopes
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T09:56:27Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T09:56:27Z", actor: "human:operator", revision: 3}
---
## Epic

Decomposes `epic:building-blocks`: a parity constraint between scopes (consumer gap 11, relayed 2026-11-28).

## Context

- A build pool runs a job on another node only when toolchain versions match (compiler commit, targets, other toolchains). The constraint is design-time; the check of it at run time is the runtime's.

## Acceptance

- The blocks declare `parity: {scopes: [a, b], facts: [<name>...]}` on an architecture; the architecture check refuses a parity naming an undeclared scope (`unknown_parity_scope`) or no facts.
- `generate kubernetes` maps it with loss ("checked by the runtime").
