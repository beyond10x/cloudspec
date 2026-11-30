---
format: aep.planning-md/3
id: story:render-hubs-and-views
kind: story
status: archived
title: Hubs as badges, views by what links carry
relations:
- decomposes: epic:studio
- serves: vision:cloudspec
revision: 3
transitions:
- {from: "draft", to: "archived", at: "2026-11-28T13:54:57Z", actor: "human:operator", revision: 2}
---
## Epic

Decomposes `epic:studio`: an architecture with a few hubs and hundreds of links reads as overview, subsystem and focus.

## Context

- The owner on the production-stack consumer's page (2026-11-28): "still like hell, figure out how such bad linking could be better visualized". At 721d24d its architecture (109 parts, 209 links) opens fitted at 3 % zoom: the 65 workloads of one band are laid out in one row.
- Measured by the consumer: 103 of 209 links go into 10 targets (in-degree 7 to 22); 63 links carry record_store (workload -> need -> instance). A graphviz probe that draws hubs and stores as badges on the caller leaves 52 edges and is readable.
- `story:subsystem-groups` gives the overview (collapsed groups); this story gives hubs, views by carries and focus. Renderer parts are asked of agenticspec: wrapping a band's nodes into rows (W), a matrix panel (V3), focus on a node (V4).

## Acceptance

- V1 hubs: a part with in-degree at or over a bound (default 6, `render html --hub <n>`) or marked `shared: true` is drawn once in its band; links into it become a badge on each caller (`uses: a, b, c`) and stay rows of the Links panel with `drawn: hub`; `--hub 0` draws every link.
- V2 views by carries: `render html --view calls | data | messaging | media | external | all` (default all) keeps the links of one class (calls: http, grpc, websocket; data: record_store, key_value_store, stream, graph_store, semantic_store, artifact_store; messaging: queue, pubsub, amqp, mqtt, the messaging engine protocols; media: sip, rtp; external: links to an external actor) and the parts they touch; one page per view with `--views` writing all into a directory with an index page.
- V3, W and V4 use the renderer's forms once agenticspec ships them, and the pin moves; until then the page says which are missing.
- A neutral fixture with 3 hubs (in-degree 8, 10, 12) and 60 links pins: drawn edges with `--hub 6` at most 40 % of the links, badges on every caller of a hub, the Links panel complete; each view keeps only its class.
