---
format: aep.planning-md/3
id: epic:ingestion
kind: epic
status: draft
title: 'Ingestion: a live Kubernetes cluster becomes an architecture'
relations:
- serves: vision:cloudspec
- depends_on: epic:building-blocks
- informed_by: epic:translation
revision: 2
---
## Outcome

A live Kubernetes cluster becomes a cloudspec architecture document: its entry points, every
service, workload and job, its storage, databases and other hosted services, and the managed and
outside services it uses, each element citing the observed object it came from. Serves objective
4 of `vision:cloudspec`.

## Scope

- Input: `infra-ir` as `ess import kubernetes` writes it (`--context` for a live scan,
  `--path` for a recorded bundle; `docs/boundary.md` § ESS). cloudspec does not scan a cluster
  itself.
- The lifter is the inbound translator of a live cluster (`epic:translation`): it follows that
  epic's rules (deterministic, coverage report, a `foreign` element and a refusal for what it
  cannot express, no grant beyond the source), and its result passes the equivalence harness
  against the recorded cluster.
- A lifter from `infra-ir` to an architecture: namespaces to scopes, workloads to workload blocks,
  services, ingresses and gateways to endpoints and routes, claims to volumes, jobs and cronjobs
  to jobs and schedules, autoscalers to scale settings, configmaps and secrets to config and
  secret blocks (names only).
- Classification of hosted services (a statefulset running a database, a queue, a cache) by
  image and port, each classification with its evidence and a confidence.
- What `infra-ir` does not observe (E4: managed services, outside dependencies, call edges):
  marked unknown in the architecture, and filed as ESS stories.
- Remodelling: a diff between two architectures and its projection to Kubernetes changes, with
  the Kubernetes generator of `epic:translation` on top of `ess generate project kubernetes`.
- Fixtures: sanitized recorded bundles only (ESS's `examples/k3d-dev-cluster` is the first).

## Out of Scope

- Scanning a cluster or holding cluster credentials: ESS's scanner does that.
- Vendor APIs (a managed database's own API): a later epic, after E4.

## Acceptance

- On ESS's `examples/k3d-dev-cluster/observation.json`, the lifter writes an architecture that the
  architecture check accepts, with one element per workload, service, ingress and claim of the
  IR, and the 4 unresolved references of the IR shown as unknowns.
- The same input gives the same bytes twice.
- A diff of `observation.json` against `observation.drifted.json`, lifted, names the changes ESS's
  `ess infra infra diff` reports, at architecture level.
- The test step reads recorded bundles only, makes no network request, and stays within 60 s per
  test and 120 s for the step.

## Ambiguities

- How hosted services are classified (rules, a catalogue of images): requires-stakeholder-input.
- Whether weft's `weft.deployments.KubernetesKind` map (`weft:ess/6-delivery/deployments.yaml:117`)
  and the lifter share one table: inferable once `epic:building-blocks` moves `deployments`.
