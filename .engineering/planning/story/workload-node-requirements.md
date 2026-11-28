---
format: aep.planning-md/3
id: story:workload-node-requirements
kind: story
status: draft
title: Node requirements per workload
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 1
---
## Epic

Decomposes `epic:building-blocks`.

## Context

- A production-stack consumer checked its first architecture (68 parts, 83 links) with cloudspec main 9aa52c3 on 2026-11-28; coverage of its 518 objects: 64 mapped, 143 mapped with loss, 311 left out.
- Gap N6: a node class (for example arm64) can be set only per scope; 2 workloads need it alone.

## Acceptance

- A workload accepts `node: {arch: amd64 | arm64, pool?}`; it narrows its scope's placement and the check refuses a pool its scope does not allow; `generate kubernetes` writes the node selector or affinity.
