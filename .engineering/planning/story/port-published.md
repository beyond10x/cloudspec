---
format: aep.planning-md/3
id: story:port-published
kind: story
status: draft
title: A called port that differs from the served port
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 1
---
## Epic

Decomposes `epic:building-blocks`.

## Context

- A production-stack consumer checked its first architecture (68 parts, 83 links) with cloudspec main 9aa52c3 on 2026-11-28; coverage of its 518 objects: 64 mapped, 143 mapped with loss, 311 left out.
- Gap N3: callers use port 80 while the workload serves 8082; 3 cases.

## Acceptance

- A served port accepts `published: <n>`; links and callers name the published port; `generate kubernetes` writes a Service port `published` with targetPort the served port; the check refuses two ports published on one number.
