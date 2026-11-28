---
format: aep.planning-md/3
id: story:workload-spread
kind: story
status: implemented
title: Spread a workload's instances over nodes
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T14:47:13Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T14:47:13Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T14:47:13Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:building-blocks`.

## Context

- A production-stack consumer checked its first architecture (68 parts, 83 links) with cloudspec main 9aa52c3 on 2026-11-28; coverage of its 518 objects: 64 mapped, 143 mapped with loss, 311 left out.
- Gap N5: a workload's instances must not share a node (required anti-affinity); 3 workloads.

## Acceptance

- A workload accepts `spread: {over: node | zone, required: true | false}`; `generate kubernetes` writes pod anti-affinity (required or preferred) or topology spread; the check refuses spread on a single-instance workload when required.
