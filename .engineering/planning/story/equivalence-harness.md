---
format: aep.planning-md/3
id: story:equivalence-harness
kind: story
status: draft
title: 'Equivalence harness: source and generated target pass the same simulation and structural check'
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
- depends_on: story:translate-in-helm
- depends_on: story:generate-out-kubernetes
revision: 1
---
## Epic

Decomposes `epic:translation`: the check a translation has to pass to count. Depends on the
in-memory runtime (`epic:memory-runtime`).

## Context

- codespec counts a translation when the original and every output print the same bytes on the
  same seeded inputs (`codespec:README.md`). cloudspec's form: the source and the generated target
  pass the same check.
- Two halves:
  - behaviour: both run on the in-memory runtime under the same seeded load; the KPI results agree
    within tolerances stated per KPI in `kpis/catalogue.yaml`;
  - structure: the same entry points, links, grants and claims, compared as sets after both are
    read back into cloudspec (the target through its inbound translator).
- agenticspec's K16 puts the equality test for its bundles here (agenticspec `design/deployment.md`,
  branch `design/ingress` at `a47e0c9`).

## Scope

- `crates/` (the harness, proposed `cloudspec-equivalence`), a test per translator and generator
  pair, tolerances in `kpis/catalogue.yaml`

## Acceptance

On the Helm fixture and its generated Kubernetes manifests the harness passes; with one link
removed from the generated manifests it fails and names the link; with a service's replicas halved
it fails on the throughput KPI and names it. Each harness run stays within 60 s.
