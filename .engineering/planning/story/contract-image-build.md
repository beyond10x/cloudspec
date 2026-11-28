---
format: aep.planning-md/3
id: story:contract-image-build
kind: story
status: implemented
title: 'Contract image_build: a source archive by digest becomes an image, provided by a runtime'
relations:
- decomposes: epic:service-contracts
- serves: vision:cloudspec
- depends_on: story:contract-container-registry
- informed_by: story:frontend-web-bundle
scope:
- confidence: cited
  path: crates/cloudspec/src/generate.rs
- confidence: cited
  path: crates/cloudspec/src/translate.rs
- confidence: cited
  path: docs/layers.md
- confidence: cited
  path: fixtures/
revision: 6
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T08:38:29Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-28T08:38:29Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-28T09:19:54Z", actor: "human:operator", revision: 6, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:service-contracts`: a contract for the step that turns a source archive into an
image, so a consumer writes no image definition.

## Context

- A consumer's requirement R79, relayed 2026-11-28: a unit's code may be a source archive by digest
  instead of an image. There are two forms:
  - a directory of static files served over HTTP: the `web_bundle` package of a `frontend`
    workload (`docs/layers.md` § 5 Frontends), served by the edge with no build;
  - a build context: package kind `build_context`, with `archive` (an artifact digest, layer 4)
    and the contract need below.
- Contract `image_build` (layer 1):
  - operation: `build`, taking an archive digest and a declared build kind; it returns an image
    digest or a refusal by name (`build_failed`, `archive_unknown`, `build_kind_unsupported`);
  - guarantees: the same archive and build kind give the same image digest (reproducible) when the
    provider declares it; the image goes to the bound `container_registry`;
  - KPIs: build time p99, failure rate, cache hit ratio.
  A runtime provides it, for example an API operation that takes an uploaded archive and
  registers an image (weft's R81).
- Kubernetes lowering: a `build_context` unit is generated only when the binding names a provider
  of `image_build` and the image digest it returned. Otherwise it is refused with
  `image_build_unprovided`, naming the unit. cloudspec runs no build itself.

## Scope

- `docs/layers.md` (layer 1 `image_build`, the package kind), `blocks/`, `crates/cloudspec`
  (translate, generate kubernetes), `fixtures/`.

## Acceptance

- `docs/layers.md` lists `image_build` in layer 1 with its operations, guarantees and KPIs.
- A `build_context` package validates in `blocks/`.
- From a fixture with a `build_context` unit and a binding naming a provider and the built
  digest, the generator writes the image by that digest.
- Without a provider, the generator refuses `image_build_unprovided`, naming the unit.
