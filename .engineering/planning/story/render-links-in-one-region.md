---
format: aep.planning-md/3
id: story:render-links-in-one-region
kind: story
status: draft
title: Render the links between parts of one scope
relations:
- decomposes: epic:studio
- serves: vision:cloudspec
- depends_on: story:render-by-layer
revision: 1
---
## Epic

Decomposes `epic:studio`: `cloudspec render html` draws the links of an architecture, including links between parts of one scope.

## Context

- A production-stack consumer, 2026-11-28: `cloudspec render html` of its architecture (68 parts, all in one scope, 83 links) draws no link. The 83 links are in the model's `edges` and in the `Links` panel only.
- Cause: `crates/cloudspec/src/render/map.rs:25` maps each scope to a region; the agenticspec renderer (`agenticspec-render`, pinned cf83d9e on the batch-4 unit) draws a node with a region inside the frame of its outermost region and draws no edge between two nodes of the same outermost region.
- `story:render-by-layer` (in work) arranges parts by layer; this story is about the edges and lands after it.

## Acceptance

- A region that holds every node of the page is not drawn as a frame: an architecture with one scope renders as if it had none, and its links are drawn as edges. A fixture with one scope and links between workloads and from a workload to a need shows each link as an edge in the rendered page (count of drawn edges = count of links).
- Links between two nodes inside one region of a multi-scope architecture are drawn as edges inside that frame once the renderer supports it; until then the `Links` panel lists them and the page says how many links it does not draw. The renderer change is asked of agenticspec, and the pin moves when it lands.
- The rendered page of the self architecture (`cloudspec.cloudspec.yaml`) draws at least as many edges as before.
