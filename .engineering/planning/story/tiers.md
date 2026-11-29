---
format: aep.planning-md/3
id: story:tiers
kind: story
status: implemented
title: 'Tiers of an architecture: links flow down, drawn as bands'
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T13:24:47Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T13:24:47Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T13:24:47Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

An architecture can order its parts in logical tiers (for example edge, application, domain,
data), and the check keeps every link flowing one way: from a tier to the same tier or a lower one.
`render html` draws the tiers as bands in their order, so the direction can be read off the
drawing. A tier has no runtime meaning, like a group.

## Acceptance

- The document may declare `tiers`, an ordered list of names, top first, each with a `summary`.
  A part (workload, frontend, external, group) may name one with `tier:`; a group's tier is the
  default for the parts in it, and a part's own `tier` wins.
- Rule `tier_direction`: a link whose `from` part sits in a lower tier than its `to` part is
  refused at the link, naming both tiers (`links[3]: api (application) -> web (edge) goes up`).
  A link between parts of one tier, or to a part with no tier, passes.
- Rule `unknown_value` for a `tier:` that names no declared tier; `unknown_field` for `tiers` in a
  form the table does not declare. Each rule has a broken example
  `architectures/broken/<rule>.yaml` refused for it alone, a row in docs/cli.md and in
  kpis/catalogue.yaml.
- The name is `tier`, not `layer`: "layer" already names the 14 layers of the building blocks.
- `render html` draws one band per tier in the declared order, parts in their tier's band, groups
  and scopes nested inside as today; with no `tiers` the drawing is unchanged (golden outputs of
  every existing architecture byte for byte).
- The generators ignore tiers (output byte for byte the same with and without them).
- `architectures/journeys.yaml` (or one example) declares tiers and passes; docs/layers/composition.md
  gets a section Tiers; the format table declares the fields.
- Tests red first; `slot task format`, `slot task fixtures`, `slot task check`, `task site` and
  `task check:ui` green, no test over 60 s.
