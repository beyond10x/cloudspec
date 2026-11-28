---
format: aep.planning-md/3
id: story:port-published
kind: story
status: implemented
title: A called port that differs from the served port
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

Decomposes `epic:building-blocks`.

## Context

- A production-stack consumer checked its first architecture (68 parts, 83 links) with cloudspec main 9aa52c3 on 2026-11-28; coverage of its 518 objects: 64 mapped, 143 mapped with loss, 311 left out.
- Gap N3: callers use port 80 while the workload serves 8082; 3 cases.

## Acceptance

- A served port accepts `published: <n>`; links and callers name the published port; `generate kubernetes` writes a Service port `published` with targetPort the served port; the check refuses two ports published on one number.
