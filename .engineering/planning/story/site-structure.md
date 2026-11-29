---
format: aep.planning-md/3
id: story:site-structure
kind: story
status: implemented
title: The documentation site has structure, a block reference and drawn architectures
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T02:11:10Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T02:11:10Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T02:11:10Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

The documentation site has structure: no page carries the whole format, every building block has a
generated reference entry, and the site shows rendered architectures.

## Acceptance

- `docs/layers.md` (2552 lines) is split into a section of pages, each of one topic: the stack and
  the layer rule; one page per layer or layer group (protocols, contracts, infrastructure and
  scope, resources, workloads and their ports, platform, edge and ingress, services, composition
  with groups and journeys, runtimes and bindings, translation, evaluation, actors); hosts;
  rendered Kubernetes manifests; rendering; derived runtime ports. No page over about 400 lines.
  Text is moved, not rewritten. The sidebar groups them in categories. Every link in the
  repository to an old anchor of `layers.md` points to its new page (`task check:links` green).
  `scripts/check-layers.sh` reads the stack table from its new file.
- A generated "Building blocks" reference: one page per layer, one entry per block, listing its
  entities with fields and types, lifecycle states and moves, commands with actor and outcomes,
  events, and its kinds from `crates/cloudspec/format/format.json`. Generated from the compiled
  IR of `blocks/` by a tool in the repository language (Rust, or POSIX sh with the `ess` CLI), run
  by `task site`, so it never disagrees with `blocks/`. A test of the generator runs in
  `task check` within the test budget.
- Rendered architectures: `task site` renders every `architectures/*.yaml` that passes the check
  with `cloudspec render html` (with its `.binding.yaml` where one exists) and the site has an
  "Architectures" gallery page with one entry per architecture: its name, one line of what it
  shows, the rendered page embedded, and a link to the YAML source. The landing page and getting
  started show one rendered architecture.
- The CI docs job builds the same site (generator and renders included); `task site` stays within
  the pool's 10-minute job limit.
