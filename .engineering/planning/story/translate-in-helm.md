---
format: aep.planning-md/3
id: story:translate-in-helm
kind: story
status: implemented
title: Inbound translator of a rendered Helm chart into a cloudspec architecture
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
- depends_on: story:architecture-format-constructs
revision: 9
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T15:14:23Z", actor: "human:operator", revision: 5}
- {from: "proposed", to: "active", at: "2026-11-28T15:14:23Z", actor: "human:operator", revision: 6}
- {from: "active", to: "implemented", at: "2026-11-28T16:06:04Z", actor: "human:operator", revision: 9, decided_on: {"recorded":{"test_result":1}}}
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

## Rendered Kubernetes input (2026-11-28)

Design D1, agreed with a production-stack consumer: the command is `cloudspec translate kubernetes
--from <directory of rendered manifests>`; a Helm chart is rendered before, outside the test.
Known custom-resource kinds map through `story:kubernetes-kinds-table`; only unknown kinds stay
`foreign`. Host network moves from a refusal here to the need `network: host`
(`story:l4-media-endpoints`); the ordered release steps above are `release_hooks`
(`story:service-shapes-and-release-hooks`). Every kind the stack uses gets a primitive or a story
(owner, 2026-11-28).

## First gap of the production-stack consumer (2026-11-28, at 0425a69)

- The consumer's own rule forbids new mapping logic in its interim translator (a shell and awk script), so every new Kubernetes field it needs is blocked until `cloudspec translate kubernetes` reads manifests itself. Its gap id arrives with its next change.
- Input: a directory of rendered manifests, plus a site file of host classes and instance hosts (the shape of `story:kubernetes-links-table` L3, `--links <file>`). Output: `cloudspec-architecture/1` and `cloudspec-coverage/1`.
- Built first, before the kinds and links tables are complete: Deployment, StatefulSet, DaemonSet, Job, CronJob, containers, probes, Service, Ingress, ConfigMap and Secret by name, PVC, resources and limits, ServiceAccount, NetworkPolicy, and `spread` read back from a required or preferred podAntiAffinity on the host name or a topologySpreadConstraint on the zone.
- Round trip: `generate kubernetes` of an architecture, then `translate kubernetes` of the output, gives back the same parts, links, `spread`, `limits`, `environment`, `args` and `secret_files` for every hand-written architecture the generator accepts; a test holds it.
- The consumer filed this as gap N8.
- Next round, after the first lands on main beside node pools (e9231cb): a nodeSelector or required node affinity on the architecture label reads back to `node.arch`, on a node-group label to `node.pool` (the consumer pins 4 workloads this way, two of them on node groups of 1 node); tolerations read back to `tolerations`.
