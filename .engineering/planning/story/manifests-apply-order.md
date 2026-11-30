---
format: aep.planning-md/3
id: story:manifests-apply-order
kind: story
status: implemented
title: Generated manifests apply in one run on an empty cluster
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T01:19:37Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T01:19:37Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T01:19:37Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

`kubectl apply -f <dir>` over the directory `generate kubernetes` writes succeeds on an empty
cluster in one run: each Namespace is created before the objects in it.

Found 2026-11-30 by the operations-platform adopter on its first deploy to a local cluster: the
file `namespace-<ns>.yaml` sorts after `configmap-*.yaml` and `deployment-*.yaml`, so the first
apply fails on objects whose namespace does not exist yet.

## Acceptance

- A Namespace's file is named `00-namespace-<ns>.yaml`, so it sorts before every other file; no
  other file name changes. `docs/layers/kubernetes-manifests.md` says why.
- A test asserts, for every golden directory and for every directory a test generates, that each
  Namespace's file sorts (byte order) before every file of an object in that namespace, and that
  no two files sort as equal.
- The golden directories and the coverage reports move with the new name.
