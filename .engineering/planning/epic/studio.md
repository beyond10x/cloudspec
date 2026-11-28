---
format: aep.planning-md/3
id: epic:studio
kind: epic
status: draft
title: 'Studio: explore, evaluate and search architectures in one app'
relations:
- serves: vision:cloudspec
- depends_on: epic:simulation-and-search
- depends_on: epic:memory-runtime
revision: 2
---
## Outcome

One app in which a user explores architectures, runs evaluations, watches a simulation and drives
a search, on top of the same operations an agent uses; the in-memory runtime (`epic:memory-runtime`)
is its live backend. Serves objective 6 of `vision:cloudspec`.

## Scope

- The studio's nouns as a second ESS system in `studio/` (drafts, studio sessions, evaluations),
  after agenticspec's studio (`agenticspec:studio/system.yaml`).
- One operation set for user and agent: query an architecture, apply a patch, check, simulate,
  search.
- The live page of weft-sim (`weft:tools/sim/src/serve.rs`, `page.html`) as the starting point of
  the simulation view.
- A UI document and its tests, measured by the organization's UI iteration loop.

## Out of Scope

- The engine, the KPIs and the ingestion: their own epics.

## Acceptance

- `ess specify validate --path studio --strict-requires` exits 0.
- In the app, a user opens an architecture lifted from a recorded cluster, runs one experiment and
  one search, and sees per-block KPIs; a browser test does the same on fixtures with no server of
  its own.
- The UI test step stays within 120 s.

## Ambiguities

- Whether the studio is a separate binary or a page of the CLI's server:
  requires-stakeholder-input.
