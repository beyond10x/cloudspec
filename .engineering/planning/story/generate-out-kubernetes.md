---
format: aep.planning-md/3
id: story:generate-out-kubernetes
kind: story
status: draft
title: 'Outbound generator: Kubernetes manifests from a cloudspec architecture'
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
- depends_on: story:translate-in-helm
- depends_on: story:translate-in-agenticspec
revision: 1
---
## Epic

Decomposes `epic:translation`, first outbound generator.

## Context

- The reverse of `story:translate-in-helm`'s mapping, written as plain manifests, never applied
  (as ESS's `ess generate project kubernetes`, `ess:examples/k3d-dev-cluster/README.md:137`).
- A construct with no Kubernetes form (an agent unit's run feed, a sleep policy) is mapped with loss
  or refused by name in the generator's coverage report. Every manifest carries its source
  (`story:source-field`).

## Scope

- `crates/` (the generator), golden outputs under `fixtures/`

## Acceptance

From the architecture of the Helm fixture and of one agenticspec fixture, the generator writes
manifests equal to committed golden files, and every construct with no Kubernetes form is named in
the generator's coverage report.
