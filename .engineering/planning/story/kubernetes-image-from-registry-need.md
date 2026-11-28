---
format: aep.planning-md/3
id: story:kubernetes-image-from-registry-need
kind: story
status: implemented
title: Kubernetes generator resolves a unit image through its container_registry need
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
- depends_on: story:contract-container-registry
- depends_on: story:generate-out-kubernetes
scope:
- confidence: cited
  path: crates/cloudspec/src/generate.rs
- confidence: cited
  path: crates/cloudspec/src/translate.rs
- confidence: cited
  path: fixtures/
revision: 6
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T08:38:29Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-28T08:38:30Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-28T09:19:54Z", actor: "human:operator", revision: 6, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:translation`: the Kubernetes generator resolves a unit's image through the
`container_registry` contract.

## Context

- A consumer's requirement R78, relayed 2026-11-28: a unit names its image as a need on
  `container_registry` plus a digest, never as an address (`docs/layers.md` § Container registry,
  § Contract needs).
- The generator resolves the need to the registry the target declares in the binding, for
  example `target.registry: <host[:port]/prefix>` or a registry offering bound to the need.
- A local cluster that holds its images uses the local form the generator already writes
  (`target.images: local` or `--image-pull never`, with `name:tag`).
- The runtime's half (a registry reachable on its placement) is the runtime's, for example weft's
  story container-registry.

## Scope

- `crates/cloudspec` (translate, generate kubernetes, coverage), `fixtures/`.

## Acceptance

- From a fixture whose unit has a `container_registry` need and a digest, and whose binding
  declares a registry, the image is written as `<registry>/<name>@sha256:<digest>`, equal to a
  golden file.
- The same fixture with `target.images: local` writes the local form.
- With neither a registry nor the local form, the generator refuses `registry_unbound`, naming the
  unit and the need.
- No image address in the architecture: a unit whose image carries a registry host is mapped with
  loss, and the host is reported as dropped.
