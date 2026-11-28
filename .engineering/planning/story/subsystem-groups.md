---
format: aep.planning-md/3
id: story:subsystem-groups
kind: story
status: implemented
title: Subsystems as grouping parts, rendered collapsed
relations:
- decomposes: epic:studio
- serves: vision:cloudspec
revision: 6
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T14:19:05Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-28T14:19:05Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-28T15:54:27Z", actor: "human:operator", revision: 6, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:studio`: a large architecture reads as a few subsystems, each opened on demand.

## Context

- The owner's decision D2 = A (2026-11-28, about 14:45 CET, relayed by the production-stack consumer): subsystems are grouping parts nested in one document. The consumer will write 6-8 subsystem parts over 65 workloads.
- At 562a5a6 no block groups parts without meaning: the format table's blocks are scope, workloads, resources, actors, endpoints and the layer-1 contracts. `in: <part>` may name any part (only `unknown_container` is checked), and a scope carries namespace and placement meaning.
- Grouping belongs to the composition (layer 9, `cloud.architecture`), beside Component.

## Acceptance

- A new block `group` (layer 9; declared in `blocks/9-composition/architecture.yaml` and the format table) takes `summary` and nothing that runs; parts and groups name it with `in:`. A group inside a scope, a scope inside a group and a group inside a group are accepted; a cycle of `in:` is refused (`container_cycle`).
- Generators ignore groups: `generate kubernetes`, `systemd` and `weft` give the same output with and without them (a test strips the groups and compares bytes); the scope of a part is still its innermost scope.
- `render html` draws each top-level group collapsed by default: one node per group, links between groups summed into one edge labelled with the count; opening a group shows its parts and its inner groups. Where the renderer lacks collapse or drill-down it is asked of agenticspec and the pin moves when it lands.
- A neutral fixture of about 40 parts in 6 groups pins the collapsed edge counts.
- Row wrapping: inside a band, region or open group the nodes wrap into rows to an aspect ratio (the renderer's W, asked of agenticspec), so a page with more than about 15 nodes per band opens readable; the pin moves when it lands.
- Scope (owner, D3 = A, relayed by the host operator 2026-11-28): the page moves to the downstream pack; cloudspec render html is kept, not extended. Hub badges, views by carries, a matrix and focus are dropped (story:render-hubs-and-views archived).

## Batch-6 re-pin (agenticspec, 2026-11-28)

- One collapsed region is open at a time among siblings; nested regions open independently inside it.
- Merged edges read "×<n>".
- A collapsed region with no node of its own is refused as `region_collapsed_empty`: cloudspec sets `collapsed: true` only on a group that holds at least one part.
