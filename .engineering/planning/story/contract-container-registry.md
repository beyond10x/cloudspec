---
format: aep.planning-md/3
id: story:contract-container-registry
kind: story
status: draft
title: 'The container registry contract: push and pull by digest, tags, access by right, provenance per manifest'
relations:
- serves: vision:cloudspec
- decomposes: epic:service-contracts
- depends_on: story:contract-needs
- depends_on: story:kpis-catalogue
scope:
- confidence: inferred
  path: architectures
- confidence: inferred
  path: blocks/0-protocols/shared.yaml
- confidence: inferred
  path: blocks/1-contracts/container_registry.yaml
- confidence: inferred
  path: blocks/ess-inputs.yaml
- confidence: inferred
  path: blocks/system.yaml
- confidence: inferred
  path: kpis/catalogue.yaml
revision: 2
---
## Epic

Decomposes `epic:service-contracts`: the contract an image is pulled from, beside
`artifact_store`.

## Context

- The owner's rule, 2026-11-28 about 03:36 CET (relayed): cloudspec has a generic container
  registry concept, because formations are submitted, managed services are delivered by a
  deployment that pulls images, images can be the operator's own, and a deployment of a runtime may
  start a registry and provide it. Design: `docs/layers.md` § 1, § Container registry.
- Operations: push a blob and a manifest; pull by digest; resolve a tag to a digest; list tags;
  delete a tag. Guarantees: content-addressed and immutable by digest; a pull returns bytes whose
  digest is the address; access by right (`read`, `push`) per caller, default deny; signature or
  provenance recorded per manifest when declared; durability declared. KPIs: pull and push latency
  p99, bytes per second, failure rate, digest mismatches (gate, 0), storage used.
- A workload's image (layer 5) is a contract need on `container_registry` plus a digest
  (`story:contract-needs`); the binding picks the registry. The scope (layer 3) holds the access
  grant and names the registry need; layer 1 names nothing above it.

## Scope

- `blocks/1-contracts/container_registry.yaml`; identifiers and value types in
  `blocks/0-protocols/shared.yaml`; the domain in `blocks/system.yaml` and `blocks/ess-inputs.yaml`
  (shared by every block story; such stories merge one after another).
- The `container_registry` rows of `kpis/catalogue.yaml`.
- Not here: the workload's image field in `blocks/5-workloads/` and the scope's grant
  (`epic:building-blocks`).

## Acceptance

- Given `blocks/` at this story's commit, `ess specify validate --path blocks --strict-requires`
  exits 0, and `ess specify compile --path blocks --format json` lists `cloud.container_registry`
  with its five operations, its events (blob pushed, manifest pushed, pulled, tag resolved, tag
  deleted), the durability setting, and the refusals of a push or pull without the right, of a
  manifest whose bytes do not match its digest and of a second manifest under one digest, by name,
  where before none existed.
- `cloud.container_registry` names no block above layer 1.
- An example architecture with a `container_registry` need gives `"valid": true` from
  `cloudspec check --json`.
- Given `kpis/catalogue.yaml`, `task check:kpis` exits 0 with the `container_registry` rows checked
  against the events the block now declares.
