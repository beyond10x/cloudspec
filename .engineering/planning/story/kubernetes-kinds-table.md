---
format: aep.planning-md/3
id: story:kubernetes-kinds-table
kind: story
status: implemented
title: A data table from Kubernetes kinds to generic constructs
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T15:14:23Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T15:14:23Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T16:06:04Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:translation`.

## Context

- A consumer mapped a rendered production stack (518 objects, 342 of them custom resources) into cloudspec on 2026-11-28 and found generic-block gaps. The owner's rule: the lower layers are vendor-free; a Kubernetes or vendor kind is only translator input or a binding. Design agreed with the consumer on 2026-11-28. Fixtures are synthetic and neutral; the consumer keeps its real render as a private acceptance test.
- Design D2: `translation/kubernetes-kinds.yaml` maps apiVersion and kind to a generic construct, a binding field, or `ignored` with a reason. `ignored` is only for a kind with no meaning in an architecture, never for a kind the stack uses as a primitive (owner, 2026-11-28: the stack is to be expressible in cloudspec primitives); each ignored row is listed in coverage. An unknown kind stays `foreign` and is refused by name. No vendor name enters blocks/.

## Acceptance

- `translate kubernetes` reads the table once per run; every kind of a synthetic fixture render is mapped, bound, ignored with its reason or refused as foreign, by name, in coverage.
- A test fails when the table names a construct the format table does not know.
