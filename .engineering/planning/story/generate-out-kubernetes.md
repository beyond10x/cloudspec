---
format: aep.planning-md/3
id: story:generate-out-kubernetes
kind: story
status: active
title: 'Outbound generator: Kubernetes manifests from a cloudspec architecture'
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
- depends_on: story:translate-in-helm
- depends_on: story:agent-workload-kind
scope:
- confidence: cited
  path: crates/cloudspec/src/
- confidence: cited
  path: fixtures/
revision: 7
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T08:50:43Z", actor: "human:operator", revision: 5}
- {from: "proposed", to: "active", at: "2026-11-28T08:50:43Z", actor: "human:operator", revision: 6}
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

Secret and egress references (a consumer's requirement R68, relayed 2026-11-28):

- The generator writes only the secret names and egress destinations its input declares per part,
  by name, never a value.
- A check of generated manifests (part of the generator's command, run on its own output and on a
  given manifest set) refuses, each case naming the manifest, the object path and the rule, never
  the refused value:
  - a reference to a secret the input does not declare, including a kustomize `secretGenerator`
    entry;
  - a secret value: `literals` of a `secretGenerator`, a `Secret` with `data` or `stringData`;
  - an egress destination the input does not declare;
  - an unknown key in the egress annotation namespace (a misspelled key is refused, not read as
    "no reference").
- One broken manifest set per case under `fixtures/`, each refused for that case alone; the
  refusal output of each holds no byte of the refused value.

Scopes as namespaces (the owner, 2026-11-28 about 03:49 CET, relayed): each scope (layer 3) of the
architecture becomes one namespace and every part lands in its scope's namespace; from an
architecture with three scopes the generator writes three namespaces.
