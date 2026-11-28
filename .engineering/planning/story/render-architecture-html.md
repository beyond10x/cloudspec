---
format: aep.planning-md/3
id: story:render-architecture-html
kind: story
status: implemented
title: 'cloudspec render html: one self-contained page per architecture, in agenticspec''s visual language'
summary: Scopes as regions, parts by block, ports, links by carries, refusals and coverage on the page; look shared with agenticspec-render
relations:
- decomposes: epic:studio
- serves: vision:cloudspec
- informed_by: story:workload-ports
- informed_by: story:checker-json
- informed_by: story:port-resolution-check
scope:
- confidence: cited
  path: crates/cloudspec/src/render/
- confidence: cited
  path: fixtures/render/
revision: 6
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T08:38:29Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-28T08:38:29Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-28T08:38:39Z", actor: "human:operator", revision: 5, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:studio`: the first static view of an architecture, before the app.

## Context

- A consumer asked, on its owner's order of 2026-11-28, for one self-contained HTML page per
  `cloudspec-architecture/1` document. It should look like agenticspec's architecture page:
  inline CSS, JS and SVG, the model embedded as JSON, no network, and the output a function of the
  inputs.
- The look comes from one place, not a copy. The page shell, the stylesheet, the script and the
  graph layout are agenticspec's `crates/agenticspec-render` (`assets/page.css`, `assets/page.js`,
  `src/graph.rs`; agenticspec `main` at 1696df9).
  - cloudspec depends on that crate at a pinned revision, through an entry point that takes a
    neutral model (regions, nodes, ports, edges, marks) and knows no agenticspec term.
  - Until agenticspec exposes that entry point, the assets are vendored with a lock: the
    agenticspec commit and the SHA-256 of each file, checked in the gate. A change of look is then
    made once, in agenticspec.
- This is a view: no rule of the checker lives in the renderer. It draws the refusals the checker
  reports.

## Scope

- `crates/cloudspec` (`cloudspec render html`), `fixtures/render/` (a fixture architecture, its
  coverage file and the golden page).

## Acceptance

- `cloudspec render html --from <architecture> [--coverage <coverage.json>] [--check <check.json>]
  --out <page.html>` writes one HTML file. The file contains no `http://` or `https://` URL other
  than inside the embedded model, and the same inputs give the same bytes.
- On the fixture architecture, the page shows:
  - each scope as a region, with containment by `in` and `per`;
  - each part by block: workloads with kind, role, package, replicas and scale; stream parts; need
    parts with their contract; edge endpoints on the border;
  - each part's ports by kind and direction;
  - links labelled with `carries`, with parallel links of one contract collapsed into one edge with
    a count;
  - the binding's transport on each session port, when a binding is given.
- Given a check result, each refusal is drawn on the part or port it names. A `use` port with no
  link is drawn as unresolved and labelled `use_unresolved`.
- Given a coverage file, each source field is listed as mapped, mapped with loss or refused, next
  to the part it produced.
- The page's model equals a committed golden JSON. The test step makes no network call and stays
  within 120 s.
