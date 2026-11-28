---
format: aep.planning-md/3
id: story:observation-contract
kind: story
status: draft
title: An observation contract a runtime fulfils, with a resumable feed of a workload's own records
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
- depends_on: story:source-field
- depends_on: story:agent-workload-kind
revision: 3
---
## Epic

Decomposes `epic:translation`: what any runtime reports back about an architecture it runs.

## Context

- The contract a runtime fulfils, per workload: the release state, desired and ready instances,
  instance health, exits and failures with their reason, drift; and a resumable feed per instance
  of a workload's own records (an agent runtime's run records, an ESS runtime's events), each row
  labelled with its source (`story:source-field`).
- The same contract for every runtime (weft, the in-memory runtime, a hosted runtime reached
  through connectors) and every source the workload came from.
- weft's side today: instance health (`weft:ess/4-applications/workloads.yaml:224-231`), drift
  (`weft:ess/6-delivery/deployments.yaml:730`); no feed of a workload's own records and no source
  label on observations.
- An agenticspec deployment design asked for an observation contract; it is the format's own and
  serves every source.

## Scope

- `blocks/` (the observation views of the contract and the feed, with a cursor), the in-memory
  runtime's implementation of it (`epic:memory-runtime`) as the reference

## Acceptance

On the in-memory runtime, the Helm fixture's architecture and the example architecture with an
agent workload report per workload their release state, desired and ready instances and health
through the contract's views, each row with its source; a reader of the feed that stops and
resumes with its cursor gets every record once and in order.
