---
format: aep.planning-md/3
id: story:generate-out-weft
kind: story
status: proposed
title: 'Outbound generator: the input weft runs, from a cloudspec architecture'
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
- depends_on: story:translate-in-helm
- depends_on: story:agent-workload-kind
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T08:50:43Z", actor: "human:operator", revision: 3}
---
## Epic

Decomposes `epic:translation`: the weft target. weft runs a cloudspec specification itself, so
the generator writes what weft takes as input and weft's realization does the rest.

## Context

- weft is the runtime that realizes a cloudspec specification on a placement through ports and
  adapters (`docs/boundary.md` § Roles). Until weft reads cloudspec's architecture format directly,
  its input is a weft formation document (`weft:docs/domain-sketch.md` § 3); this generator writes
  one, with each component's source.
- The generator's coverage names what weft does not run yet (for example a Service shape before
  weft's node runs long-lived processes) as refused by name.

## Scope

- `crates/` (the generator), golden outputs under `fixtures/`

## Acceptance

From the Helm fixture's architecture and from the example architecture with an agent workload, the
generator writes weft formation documents equal to committed golden files, every component
carrying its source; when weft reads cloudspec's format, the generator's output becomes the
architecture unchanged and this story's golden files are replaced.
