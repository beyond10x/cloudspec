---
format: aep.planning-md/3
id: story:external-dependencies-and-kpi-ids
kind: story
status: draft
title: External dependencies with egress routes; KPI ids qualified by system (C6)
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
- depends_on: story:translate-in-agenticspec
revision: 1
---
## Epic

Decomposes `epic:translation`; agenticspec request C6 (agenticspec `design/deployment.md`, branch
`design/ingress` at `a47e0c9`, § Requests to cloudspec).

## Context

- External dependencies with egress routes: a hosted model route, an external tool or store is a
  named destination a component may reach, and nothing else (`docs/boundary.md` E4: `infra-ir` does
  not observe them; weft's grant rule `weft:docs/domain-sketch.md:364-365`).
- KPI ids qualified by system (`cloud.<kpi>`, `agentic.<kpi>`), and metric series labelled with the
  source, so a KPI of agenticspec and one of cloudspec do not collide (design § Risks: two KPI
  catalogues drift).

## Scope

- `blocks/` (an external dependency and its egress route), `kpis/catalogue.yaml` (qualified ids)

## Acceptance

An architecture with an external model route translates from a fixture bundle with the route as
an external dependency and an egress rule on exactly the units that name it; the KPI catalogue
check refuses an unqualified id.
