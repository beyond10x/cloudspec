---
format: aep.planning-md/3
id: story:translate-in-helm
kind: story
status: draft
title: Inbound translator of a rendered Helm chart into a cloudspec architecture
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
- depends_on: story:architecture-format-constructs
revision: 2
---
## Epic

Decomposes `epic:translation`: one inbound translator; `story:translate-in-agenticspec` is another,
shaped the same way.

## Context

- weft's mapping of Kubernetes objects, which moves here (`weft:docs/domain-sketch.md:325-343`):
  Deployment to a service; StatefulSet to a stateful service; DaemonSet to a daemon; Job to a job;
  CronJob to a schedule; containers to processes; probes to checks; Service to an internal name and
  link targets; Ingress to border routes; ConfigMap to config; Secret to a secret by name (values
  never); PersistentVolumeClaim to a volume claim; limits and `nvidia.com/gpu` to claims;
  ServiceAccount to workload identity; HPA to a scale rule; PDB to a disruption budget;
  NetworkPolicy to links. Refused by name: privileged pods, host paths, host network, kernel
  capabilities beyond the isolation level. Custom resources are kept as `foreign` elements and
  refused.
- A chart is rendered with its values first (`helm template`, run by a fixture step, not by the
  test), then read as Kubernetes manifests; Helm hooks become ordered release steps.

## Scope

- `crates/` (the translator), `fixtures/helm/` (one chart, its values and its rendered manifests,
  committed with a digest)

## Acceptance

The fixture chart translates into an architecture with full coverage; a custom resource in it is a
`foreign` element and a refusal; the same input gives the same bytes twice; no test runs `helm`.
