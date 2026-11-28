---
format: aep.planning-md/3
id: story:render-batch7-references
kind: story
status: implemented
title: The render model names only nodes, ports and regions that exist
relations:
- decomposes: epic:studio
- serves: vision:cloudspec
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T20:30:22Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-28T20:30:22Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-28T20:30:22Z", actor: "human:operator", revision: 5, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:studio`: the render model passes agenticspec-render batch 7's stricter `Page::check`.

## Context

- agenticspec batch 7 (announced 2026-11-28, not merged): `Page::check` refuses three references the renderer drops silently today: `port_node_unknown` (a port whose node is no node), `mark_target_unknown` (a mark whose target is no node, or a port not declared on that node) and `node_region_unknown` (a node whose region is no region and no node; a region may still name a node).
- The batch-6 re-pin (unit/batch6, 59078c0) found no port naming a missing node (ports are built from parts, each a node) and added `render::every_port_names_a_node_of_its_page`. It noted that check-result marks whose subject is a scope were not looked at: a scope may be a region, not a node, so such a mark would be `mark_target_unknown`.

## Acceptance

- A test over every render page (each fixture under `fixtures/render/` and each architecture under `architectures/` the check accepts, with and without its check result and coverage) asserts that every mark target is a node or a port declared on that node, and every node's region is a region or a node; it fails on the current pin where it would fail on batch 7.
- A mark whose subject is a scope targets its region: agenticspec batch 7 accepts a region as a mark target (drawn on its frame label, or on its card when collapsed; agenticspec, 2026-11-28). Any other non-node subject goes on a node chosen by a written rule, never on a missing target.
- The pin moves to batch 7 when it lands; `Page::check` passes on every page.
