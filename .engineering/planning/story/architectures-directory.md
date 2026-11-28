---
format: aep.planning-md/3
id: story:architectures-directory
kind: story
status: implemented
title: Architectures in architectures/, broken ones by rule
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T14:08:33Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T14:08:33Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T14:08:33Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:building-blocks`: hand-written architectures live where `docs/layers.md` § Layout promises, so a pack reader finds them without knowing the test layout.

## Context

- A downstream pack (its story cloudspec-manifest, dependency blocker cloudspec-architectures-dir; the owner's decision D3 = A moves the consumer page there) reads `architectures/*.yaml` and `architectures/broken/<rule_id>.yaml`, the layout `docs/layers.md` § Layout names. At 562a5a6 valid architectures sit only under `fixtures/cloudspec/` (mixed with bindings and generated translator outputs) and broken ones under `fixtures/cloudspec/broken/`.

## Acceptance

- Every hand-written architecture moves to `architectures/<name>.yaml` (with its binding beside it as `architectures/<name>.binding.yaml`, or bindings stay where they are, decided and documented), every broken one to `architectures/broken/<rule_id>.yaml`; generated translator outputs and goldens stay under `fixtures/`.
- Tests, `Taskfile.yml` (fixtures, check), `AGENTS.md` and `docs/layers.md` use the new paths; no file under `fixtures/cloudspec/` is a hand-written architecture any more (a test enforces it).
- A test checks every `architectures/*.yaml` valid and every `architectures/broken/<rule>.yaml` refused by exactly its rule; every rule of the check has one broken file (or is listed as covered elsewhere).
- Goldens are byte-identical after the move (only paths inside coverage notes may change, reviewed).
