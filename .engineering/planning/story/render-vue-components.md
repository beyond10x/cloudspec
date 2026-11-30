---
format: aep.planning-md/3
id: story:render-vue-components
kind: story
status: rejected
title: Vue components of the architecture drawing
relations:
- serves: vision:cloudspec
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T00:22:41Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "rejected", at: "2026-11-30T00:22:41Z", actor: "human:operator", revision: 3}
---
## Outcome

A product embeds cloudspec's architecture drawing as Vue 3 components instead of a framed HTML
page: it passes the render model `render html --model` writes, and the components show the same
layers, scopes, parts, ports, links, refusals and coverage per object, fetching no data
themselves.

Asked 2026-11-30 by the owner for adopters that build their own UI around cloudspec.

## Acceptance

- A package in this repository (its own directory, a `package.json` with a version, Vue 3 as a
  peer dependency) exports the drawing as components whose one input is the render model (the
  JSON of `render html --model`, `fixtures/render/golden/shop.model.json`); they make no request.
- The components follow the site's design tokens (`--b10x-color-*`, `--b10x-font-*`) as the
  embeddable page does, and fit their container's width with no inner scroll pane.
- A test mounts the components over `fixtures/render/golden/shop.model.json` and over the bare
  model, and compares the count of each object kind (layers, scopes, parts, ports, links,
  refusals, coverage totals per layer) with what `render html` draws from the same model; a
  missing object fails it.
- The render model's format is named and versioned (a `format` member) and documented beside
  `render html` in docs/cli.md; a model of another version is refused by the components with a
  visible message.
- The package builds and tests through the gate within the test budget; publishing it waits for
  the owner.
- The components build on no other tool's renderer: cloudspec reads agenticspec only as a
  deployment artifact, so it shares the design tokens, not the component code.

## Superseded

Dropped 2026-11-30: the generic renderer is built by metaspec (its story
`graph-renderer-embed`, one web component over a neutral graph document, drawing cloudspec
architectures in its epic `cloudspec-pack`). cloudspec builds no components of its own.
