---
format: aep.planning-md/3
id: story:generate-out-weft
kind: story
status: draft
title: 'Outbound generator: the input weft runs, from a cloudspec architecture'
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
- depends_on: story:translate-in-agenticspec
revision: 1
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

From one agenticspec fixture's architecture the generator writes a weft formation document equal to
a committed golden file, every component carrying its source; when weft reads cloudspec's format,
the generator's output becomes the architecture unchanged and this story's golden file is replaced.
