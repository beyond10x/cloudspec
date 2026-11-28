---
format: aep.planning-md/3
id: story:cloudspec-source-without-translator
kind: story
status: implemented
title: A cloudspec source becomes a revision and a plan without a translator
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T10:50:19Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T10:50:19Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T11:07:14Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:translation`: a cloudspec submission becomes a revision and a plan without a translator.

## Context

- The owner picked R85 = A on 2026-11-28: the runtime reads cloudspec's documents unchanged and writes no translator. The runtime's decision D-R85-1 = B, relayed the same day: the blocks must not require a Translator or a Translation for a source of kind `Cloudspec`.
- At fdcf7e8, `blocks/11-translation/deployments.yaml`: `SubmitDeploymentSource` requires `translator_id` (guards `no-translator`, `translator-not-for-source`); `CreatePlan` requires `translation_id` (guards `no-such-translation`, `translation-of-other-scope`), and a new revision's formation revision comes from `TranslateSource`.
- Shape chosen: a separate command `PlanFromSource {source_id, environment_id}`, so `CreatePlan` keeps one meaning.

## Acceptance

- `SubmitDeploymentSource` takes `translator_id` as Optional. For `kind = Cloudspec` it is absent and the translator guards do not apply; for every other kind a missing translator is refused `translator-required`; a translator given with `Cloudspec` is refused `translator-not-allowed`.
- `PlanFromSource {source_id, environment_id}` turns a `Cloudspec` source into a formation revision (the submitted architecture copied) and a plan with no translation; it refuses a source of another kind (`source-not-cloudspec`), a source of another scope, and an unknown source or environment, each by name.
- The DeploymentSource of kind `Cloudspec` records the submission's `architecture_digest` and `binding_digest`, and the revision names its source, so a plan traces to both digests.
- `ess specify validate --path blocks --strict-requires` exits 0, the layer check passes, and the synthesis time of the subset of shared, scope, infrastructure, topology, artifacts and deployments does not grow by more than 10 % (both numbers recorded here).
