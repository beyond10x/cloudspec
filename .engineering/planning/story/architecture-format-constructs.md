---
format: aep.planning-md/3
id: story:architecture-format-constructs
kind: story
status: draft
title: The architecture format holds the constructs a translated agent architecture needs (C1)
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
revision: 1
---
## Epic

Decomposes `epic:translation`; agenticspec request C1 (agenticspec `design/deployment.md`,
branch `design/ingress` at `a47e0c9`, § Requests to cloudspec; constructs of its K13). The
architecture format itself is planned in `epic:simulation-and-search` ("The architecture format of
cloudspec and its check"); this story makes sure it holds what a translated agent architecture
needs.

## Context

C1 asks for: component; package (an agent document with a runtime by digest, an ESS system, an
image); shape (service, job, schedule with an overlap rule); replicas; volume per replica; link
with protocol; endpoint and route; storage kinds; secrets by name; isolation level; checks (startup,
ready, alive). Today weft's specification has most of them (`weft:ess/4-applications/workloads.yaml`:
`PackageKind` :22-38, `ShapeKind` :43, `ScheduleSettings` :109-122 without an overlap rule, `Check`
:185), and the `foreign` element of `epic:translation` is new.

## Scope

- `blocks/` (the architecture's component, package, shape, link, endpoint, route, storage, secret,
  isolation and check types), `architectures/` (one example using each construct)

## Acceptance

`ess specify validate --path blocks --strict-requires` passes, and the architecture check accepts
an example architecture with one component of each package kind of C1, a schedule with overlap
`skip`, a stateful service with a volume per replica, a link with a protocol, a public route,
a named secret, an isolation level and three checks.
