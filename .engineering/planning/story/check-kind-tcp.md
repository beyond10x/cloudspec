---
format: aep.planning-md/3
id: story:check-kind-tcp
kind: story
status: draft
title: A TCP connect check
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 1
---
## Epic

Decomposes `epic:building-blocks`.

## Context

- A production-stack consumer checked its first architecture (68 parts, 83 links) with cloudspec main 9aa52c3 on 2026-11-28; coverage of its 518 objects: 64 mapped, 143 mapped with loss, 311 left out.
- Gap N2: checks have kinds http and exec only, and the generator treats every non-exec check as http; 6 probes on 3 workloads connect only.

## Acceptance

- A check accepts `kind: tcp` with `port`; the check refuses a tcp check with a path; `generate kubernetes` writes a tcpSocket probe; an unknown kind is refused (`unknown_value`).
