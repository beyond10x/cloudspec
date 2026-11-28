---
format: aep.planning-md/3
id: story:observation-contract
kind: story
status: draft
title: An observation contract a target fulfils, with a resumable feed of a workload's own records (C5)
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
- depends_on: story:source-field
revision: 1
---
## Epic

Decomposes `epic:translation`; agenticspec request C5 (agenticspec `design/deployment.md`, branch
`design/ingress` at `a47e0c9`, § Requests to cloudspec; K15 "What comes back").

## Context

- C5: an observation contract a target fulfils: per unit the release state, desired and ready
  instances, instance health, exits and failures with their reason, drift; and a resumable feed per
  instance of a workload's own records (an agent runtime's run records), each labelled with its
  source (`story:source-field`). weft fulfils it.
- weft's side today: instance health (`weft:ess/4-applications/workloads.yaml:224-231`), drift
  (`weft:ess/6-delivery/deployments.yaml:730`); no feed of a workload's own records and no source
  label on observations (design K15).

## Scope

- `blocks/` (the observation views of the contract and the feed, with a cursor), the in-memory
  runtime's implementation of it (`epic:memory-runtime`) as the reference

## Acceptance

On the in-memory runtime, a translated fixture bundle reports per unit its release state, desired
and ready instances and health through the contract's views, each row with its source; a reader of
the feed that stops and resumes with its cursor gets every record once and in order.
