---
format: aep.planning-md/3
id: story:workload-spread
kind: story
status: draft
title: Spread a workload's instances over nodes
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 1
---
## Epic

Decomposes `epic:building-blocks`.

## Context

- A production-stack consumer checked its first architecture (68 parts, 83 links) with cloudspec main 9aa52c3 on 2026-11-28; coverage of its 518 objects: 64 mapped, 143 mapped with loss, 311 left out.
- Gap N5: a workload's instances must not share a node (required anti-affinity); 3 workloads.

## Acceptance

- A workload accepts `spread: {over: node | zone, required: true | false}`; `generate kubernetes` writes pod anti-affinity (required or preferred) or topology spread; the check refuses spread on a single-instance workload when required.
