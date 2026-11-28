---
format: aep.planning-md/3
id: story:external-dependencies-and-kpi-ids
kind: story
status: draft
title: External dependencies with egress routes; KPI ids qualified by system
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
- depends_on: story:architecture-format-constructs
revision: 3
---
## Epic

Decomposes `epic:translation`: two constructs of the format, the same for every source.

## Context

- External dependencies with egress routes: a hosted model route, an external tool, store or API
  is a named destination a component may reach, and nothing else (`docs/boundary.md` E4:
  `infra-ir` does not observe them; weft's grant rule `weft:docs/domain-sketch.md:364-365`). Each
  inbound translator maps its source's outside references to it (for example a Kubernetes
  `ExternalName` service or an egress rule, a Compose `external` network, a bundle's external
  unit).
- KPI ids qualified by the system that defines them (`cloud.<kpi>` for cloudspec's own, the
  source system's prefix for a KPI a source brings), and metric series labelled with the source,
  so KPIs of two systems do not collide.
- An agenticspec deployment design asked for both; they are the format's own and serve every
  source.

## Scope

- `blocks/` (an external dependency and its egress route), `kpis/catalogue.yaml` (qualified ids)

## Acceptance

The architecture check accepts an architecture with an external model route as an external
dependency and an egress rule on exactly the components that name it, and refuses a component
that reaches an undeclared destination; the KPI catalogue check refuses an unqualified id.
