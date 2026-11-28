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
- depends_on: story:agent-workload-kind
revision: 2
---
## Epic

Decomposes `epic:translation`, first outbound generator.

## Context

- The reverse of `story:translate-in-helm`'s mapping, written as plain manifests, never applied
  (as ESS's `ess generate project kubernetes`, `ess:examples/k3d-dev-cluster/README.md:137`).
- A construct with no Kubernetes form (an agent workload's run feed, a sleep policy) is mapped with
  loss or refused by name in the generator's coverage report; an agent workload is lowered to a
  container running its runtime (`story:agent-workload-kind`). Every manifest carries its source
  (`story:source-field`).

## Scope

- `crates/` (the generator), golden outputs under `fixtures/`

## Acceptance

From the architecture of the Helm fixture and from the example architecture with an agent workload,
the generator writes manifests equal to committed golden files, and every construct with no
Kubernetes form is named in the generator's coverage report.
