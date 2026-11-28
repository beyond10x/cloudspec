---
format: aep.planning-md/3
id: story:architecture-format-constructs
kind: story
status: draft
title: The architecture format holds the constructs of a deployable architecture, from any source
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
revision: 3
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
