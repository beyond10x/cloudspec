---
format: aep.planning-md/3
id: story:data-links
kind: story
status: implemented
title: Data links with a direction, and a closed protocol list
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T09:56:27Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T09:56:27Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T10:28:14Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:building-blocks`: links that move data, with a direction (consumer gap 9, relayed 2026-11-28).

## Context

- A link carries a call on a protocol (`LinkProtocol` in `blocks/9-composition/architecture.yaml`, four values). A consumer syncs a tree to a build node over ssh and copies results back; both links were dropped.

## Acceptance

- `LinkProtocol` gains `ssh`; a link may declare `data: push | pull | both` and `carries` a named data set.
- The architecture check refuses a protocol outside the list (`unknown_protocol`) and `data` on a protocol that carries no data.
- Two links between the same scopes with opposite `data` both appear in coverage.
