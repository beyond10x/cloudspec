---
format: aep.planning-md/3
id: story:architecture-format-constructs
kind: story
status: draft
title: The architecture format holds the constructs of a deployable architecture, from any source
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
revision: 4
---
## Epic

Decomposes `epic:translation`. The architecture format itself is planned in
`epic:simulation-and-search` ("The architecture format of cloudspec and its check"); this story
makes sure it holds the constructs of a deployable architecture, whatever source it was translated
from (a Docker Compose file, a Helm chart, Kubernetes manifests, an ESS system, an agenticspec
deployment bundle) or whether it was written by hand.

## Context

- The constructs: component; package (an image, an ESS system, an agent document with a runtime
  by digest); shape (service, job, schedule of a job with an overlap rule); replicas; volume per
  replica; link with protocol; endpoint and route; storage kinds; secrets by name; isolation level;
  checks (startup, ready, alive). The workload kind `agent` is `story:agent-workload-kind`.
- weft's specification has most of them today (`weft:ess/4-applications/workloads.yaml`:
  `PackageKind` :22-38, `ShapeKind` :43, `ScheduleSettings` :109-122 without an overlap rule,
  `Check` :185); the `foreign` element of `epic:translation` is new.
- An agenticspec deployment design asked for these constructs; they are the format's own and serve
  every source.

## Scope

- `blocks/` (the architecture's component, package, shape, link, endpoint, route, storage, secret,
  isolation and check types), `architectures/` (one example using each construct)

## Acceptance

`ess specify validate --path blocks --strict-requires` passes, and the architecture check accepts
an example architecture with one component of each package kind, a schedule with overlap `skip`, a
stateful service with a volume per replica, a link with a protocol, a public route, a named
secret, an isolation level and three checks.

## Self-architecture of a runtime

The owner, 2026-11-28 about 03:49 CET (relayed): a runtime's own deployment is itself a cloudspec
architecture. weft's deployment, the multi-tenant compute cloud, is the first: three scopes
(operator and control plane, user space, shared services such as an image registry and global
seeding), rendered to a target by cloudspec's generators.

- The format expresses a control plane's own components (an API server, controllers, a console
  server) as workloads, each with contract needs (a `record_store` for its state, a
  `container_registry` for images) and its checks (startup, ready, alive).
- One architecture spans several scopes (layer 3); every part names its scope.
- Acceptance: the architecture check accepts an example architecture with three scopes, a control
  plane of three workloads each with a `record_store` need and three checks, and a shared-services
  scope holding a `container_registry` need.
