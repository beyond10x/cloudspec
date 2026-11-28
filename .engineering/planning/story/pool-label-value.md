---
format: aep.planning-md/3
id: story:pool-label-value
kind: story
status: implemented
title: A node pool declares the node-label value that selects it
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T20:40:50Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T20:40:50Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T20:40:50Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:translation`: a node pool declares the node-label value that selects it, so `translate kubernetes --node-group-label` maps a label value to a pool whose name differs.

## Context

- The production-stack consumer, 2026-11-28 (gap N20, at cloudspec 90e1939): `--node-group-label` writes the label value itself as `node.pool`. Its platform names a pool `<cluster>-<group>` while the label carries `<group>`, and the default pool's label value equals the scope name; the consumer maps value to pool from its own site data.

## Acceptance

- A node pool accepts an optional `label_value` (the value of the provider's node-group label that selects its nodes; defaults to the pool's name).
- `translate kubernetes --node-group-label <key> --pools <architecture or pools file>` maps a selector value to the pool whose `label_value` matches; a value no pool declares stays a loss naming the value.
- `generate kubernetes` writes the pool's `label_value` in the node selector where it writes the pool today.
- Format table, docs/layers.md and blocks/ (where NodePool is modelled) follow; tests for each line.
