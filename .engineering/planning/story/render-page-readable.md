---
format: aep.planning-md/3
id: story:render-page-readable
kind: story
status: implemented
title: A readable page for a large architecture
relations:
- decomposes: epic:studio
- serves: vision:cloudspec
- depends_on: story:render-by-layer
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T13:23:50Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T13:23:50Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T13:45:14Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:studio`: the architecture page of a large architecture stays readable.

## Context

- A production-stack consumer rendered its 67-part, one-scope architecture with `cloudspec render html` at 9aa52c3 on 2026-11-28, at 1600 px:
  - R1: all 67 nodes sit in one horizontal row, 3 visible, the rest behind a horizontal scrollbar (taken by `story:render-by-layer` and agenticspec batch 5 `layout: bands`);
  - R2: no edges (taken by `story:render-links-in-one-region`);
  - R3: the `Parts` panel has 177 rows in a narrow right column, part names wrap to 3 lines, image references are cut at the edge, and the panel is longer than the graph;
  - R4: each workload card shows the badge `kind service`, the same on 60 cards; the legend shows 2 groups.
- Badges and panel rows come from `crates/cloudspec/src/render/map.rs:54` (`ON_CARD`) and `:110`; the panel placement is the agenticspec renderer's.

## Acceptance

- R4: a badge whose value is the same on every card of its group is not drawn on the cards; it is named once in the legend. Cards show what differs between parts (instances, ports, `provides`, contract of a need).
- R3: the `Parts` panel shows the rows of the selected node only (all nodes when none is selected), or sits full width under the graph; values are not cut (wrapped or with a full-value tooltip). Where this needs the renderer, it is asked of agenticspec and the pin moves when it lands.
- A rendering test on a fixture with 60 parts in one scope pins: no horizontal scrollbar at 1600 px once R1 lands, no repeated badge, the panel length bounded by the selected node's rows.
