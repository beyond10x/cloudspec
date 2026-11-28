---
format: aep.planning-md/3
id: story:render-links-in-one-region
kind: story
status: implemented
title: Render the links between parts of one scope
relations:
- decomposes: epic:studio
- serves: vision:cloudspec
- depends_on: story:render-by-layer
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T11:22:16Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-28T11:22:16Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-28T13:45:14Z", actor: "human:operator", revision: 5, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:studio`: `cloudspec render html` draws the links of an architecture, including links between parts of one scope.

## Context

- A production-stack consumer, 2026-11-28: `cloudspec render html` of its architecture (68 parts, all in one scope, 83 links) draws no link. The 83 links are in the model's `edges` and in the `Links` panel only.
- Cause: `crates/cloudspec/src/render/map.rs:25` maps each scope to a region; `agenticspec-render` 9bb5998 (the pin on main) lands the edges of a node with a region on its outermost region card, so an edge inside one region has both ends on one card. agenticspec reports that cf83d9e (the batch-4 pin, in work) draws 83 of 83 such edges; it drops silently an end `node.port` with no such port and an end naming a region id with no node.
- `story:render-by-layer` (in work) arranges parts by layer; this story is about the edges and lands after it.

## Acceptance

- On the cf83d9e pin or later, a fixture with one scope and links between workloads and from a workload to a need shows each link as an edge in the rendered page (count of drawn edges = count of links).
- The page model writes no edge end the renderer drops: no `node.port` for an undeclared port, no region id without a node; from agenticspec batch 5 such an end is refused `edge_end_unknown`.
- The rendered page of the self architecture (`cloudspec.cloudspec.yaml`) draws at least as many edges as before.
