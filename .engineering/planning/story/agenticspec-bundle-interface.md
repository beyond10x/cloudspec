---
format: aep.planning-md/3
id: story:agenticspec-bundle-interface
kind: story
status: implemented
title: translate agenticspec reads the bundles agenticspec 033f7f9 writes
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T23:31:53Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T23:31:53Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T23:31:53Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

`translate agenticspec` and `generate kubernetes --from <bundle>` read the bundles agenticspec
main 033f7f9 writes: a unit's `ports` (the `Interface` ports of an ingress export, each
`{port, part, instances, settings: {ingress, protocol}}`), an environment value
`{served_names: host_port}`, and `ui.<ui>.upstream.secret`. Older bundles still translate as
before.

## Acceptance

- A bundle written by agenticspec 033f7f9 translates with no member listed as not read that the
  bundle uses for these three forms; each maps to the cloudspec construct that carries the same
  fact (a served port of the part, an environment value from served names, a secret reference),
  or is refused by a named rule when cloudspec has no such construct.
- A unit's `ports` that disagree with its ingress entries are refused by a named rule.
- The fixtures under `fixtures/agenticspec/` gain or regenerate at least one bundle written by
  agenticspec 033f7f9; `task fixtures` writes the translated architectures and manifests, and the
  tests compare bytes.
- `docs/layers.md` and `docs/cli.md` say what is read and what is refused.
