---
format: aep.planning-md/3
id: story:render-through-shared-renderer
kind: story
status: draft
title: Architectures draw through the one shared renderer, with typed connection slots
relations:
- serves: vision:cloudspec
revision: 1
---
## Outcome

cloudspec architectures draw through the one shared renderer, with typed connection slots on
each part, once that renderer has ports and slots. Parked 2026-11-30: the renderer step comes later.

## Acceptance

- cloudspec lifts ports, needs, provides and session ports into its parts-links document;
  the gallery and the embedded drawings draw through the shared renderer; the UI ratchet moves
  with a decision.
- Starts when the shared renderer releases ports and slots.

## Design

Status: draft 2026-11-30, from a sweep of 19 repositories (sources cited in the sweep report,
the sweep of 2026-11-30). Supersedes the cloudspec-only draft `design-render-lift.md`.

## What exists

- Two general renderers, with the same core written twice:
  - metaspec-layout: `parts-links/1` → `metaspec-graph/1` → `metaspec-scene/1` → SVG / web
    component; layouts rows, nested, matrix, lanes, cards, sides; hubs, collapse, groups, diff.
  - agenticspec-render: `agenticspec-render-model/1` page → HTML; layouts graph, bands; typed
    ports, marks, panels, in-page collapse.
  - Written twice: layered rows (barycentre + isotonic regression, `pava` in both), row wrapping,
    collapse roll-up, parallel-link bundling, badge sizing, text width, band by layer.
- Four specs already feed metaspec through a pack manifest (`metaspec/packs/*.yaml`): agenticspec,
  cloudspec, orgspec, topospec (musicspec through an implicit view). Each of them also keeps a
  drawing path of its own: agenticspec's page, cloudspec's `map.rs` onto agenticspec's page,
  orgspec's `draw.rs`, topospec's mermaid. Other specs draw trees of their own, and one
  specifies a graph and draws none.
- Shared concepts (2+ repos): node with a kind (colour, icon), badges, ports, labelled edges with
  roll-up counts, containment, bands, collapse with counts, check marks, panels and legend, zoom and
  pan, embedding, theme, byte determinism, variant diff.
- Typed ports (direction, contract) exist only in agenticspec's page. metaspec has attach points
  with no meaning (`route: direct`).

## Decision

**metaspec-layout is the one renderer.** Each spec lifts its document into metaspec's graph; no
spec draws a graph itself. What a spec knows (its blocks, kinds, ports) goes into the graph and the
pack manifest; what a drawing needs (positions, routes, slot order) stays in metaspec.

## The shared view: metaspec-graph with ports and shapes

1. **Ports on parts** (`parts-links/1` and `metaspec-graph/1`, additive):
   `parts.<id>.ports: [{name, direction: in|out|both, kind, contract?, open?}]`;
   `links[].from_port?`, `links[].to_port?`. A link without a port attaches to the part's
   implicit slot of its direction.
2. **Slots in the scene** (`metaspec-scene/1`, additive): each box gets
   `slots: [{port, side, at, edges, open}]`, and each edge `from_slot`/`to_slot`.
   - Side follows the flow: in on the side facing the rows above, out on the side facing below;
     inside one row left (in) and right (out); the manifest may pin a side per kind.
   - Order along a side by the far end's position (the barycentre the rows layout already has);
     stable for the same input.
   - A box is at least as wide as its busiest side's slots need.
   - Over a threshold (manifest, default 3) links sharing a slot, a carries and a far box are one
     edge with a count: the roll-up metaspec already does, applied per slot.
   - A port with no link is drawn hollow (`open: true`).
3. **Shapes per kind in the pack manifest**: `families.<f>.shape: card | cylinder | person | bar |
   region | dashed | strip` and `families.<f>.slot_sides`. Names only; metaspec draws them; no
   product icon.
4. **Marks on ports**: a finding may target `part.port` (agenticspec's page has it), so a check
   that refuses a port marks the slot.
5. **Host theme handshake and height message** in the web component (cloudspec's `--embeddable`
   has both today), so a docs site embeds `<metaspec-graph>` with no nested scroll.

## Each spec's lift

- cloudspec: architecture → `parts-links/1` with ports from `ports`, `needs`, `provides`, session
  ports; tiers or layers as rows; scopes and groups as `inside`/`per`; check result as findings.
  Its `map.rs` onto agenticspec's page is retired once the gallery draws through metaspec.
- agenticspec: architecture → `parts-links/1` (its pack does this); its page renderer keeps only
  what metaspec lacks (sim result sections, replay) until those move or become panels.
- orgspec: design → `parts-links/1` (its pack does this); seats as ports of a position; the
  transition slider becomes metaspec's variant diff over steps.
- topospec: `topospec-graph/1` is `parts-links/1` already; contracts as ports (`uses_contract`).
- specs that draw trees gain nothing from slots and keep their own drawing.

## Steps (one owner each)

1. metaspec: ports in graph and scene, slots in rows layout, shapes and slot sides in the manifest,
   marks on ports, host theme and height in the web component. Golden scenes for a cloudspec and an
   agenticspec fixture.
2. cloudspec: lift ports into its `parts-links/1`; gallery and embeds draw through metaspec;
   `render html` kept as a thin wrapper or retired; UI ratchet rebaselined with a decision.
3. agenticspec, orgspec, topospec: add ports to their lift; retire their own graph drawing where
   metaspec covers it.
4. Remove the duplicate core from agenticspec-render (rows, wrap, collapse, bundling, badges, text)
   once nothing draws a graph through it.

## Open

- Retiring agenticspec-render's graph code (step 4) is a change of another repository's
  architecture: its owner's and Timo's call.
- Whether sim result sections become metaspec panels or stay an agenticspec page around an
  embedded graph.
