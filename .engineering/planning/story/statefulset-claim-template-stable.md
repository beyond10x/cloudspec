---
format: aep.planning-md/3
id: story:statefulset-claim-template-stable
kind: story
status: implemented
title: A bundle change that leaves a volume as it is updates the StatefulSet in place
relations:
- decomposes: epic:realization
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T14:40:08Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T14:40:08Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T14:40:08Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:realization`: a bundle change that leaves a volume as it is updates the generated StatefulSet in place.

## Context

- The runtime consumer, 2026-11-28 at 721d24d: a bundle whose only change was one more egress destination of a unit produced a StatefulSet that differs in 4 lines: `cloudspec/source-digest` on the object's metadata, on the pod template's metadata and on `volumeClaimTemplates[0].metadata.annotations`, plus the pod template's `egress.cloudspec/destinations`. `kubectl apply` refused the StatefulSet ("updates to statefulset spec for fields other than 'replicas', 'ordinals', 'template', 'updateStrategy', 'persistentVolumeClaimRetentionPolicy' and 'minReadySeconds' are forbidden"); `kubectl diff` exited 2. The claim template's spec was equal.
- `crates/cloudspec/src/generate.rs`: the claim template metadata is built with the part's provenance (`provenance()`, `cloudspec/source-digest`), so it changes with every digest change.

## Acceptance

- A generated `volumeClaimTemplates[*].metadata` carries nothing derived from the source digest or source path: two architectures that differ only outside the volume (an egress destination, the digest) generate byte-equal `volumeClaimTemplates`.
- A test generates both and asserts the StatefulSet differs only under `metadata` and `spec.template`.
- A change of the volume itself (size, access mode, storage class) between two outputs is named as needing a replace: `check kubernetes --declared` (or the coverage) names the StatefulSet with the rule `claim_template_changed`; without a previous output, `docs/layers.md` states that such a change needs the StatefulSet replaced.
