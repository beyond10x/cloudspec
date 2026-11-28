---
format: aep.planning-md/3
id: epic:realization
kind: epic
status: draft
title: 'Realization: the ports an architecture needs, and adapters per target'
relations:
- serves: vision:cloudspec
- depends_on: epic:building-blocks
revision: 1
---
## Outcome

Given an architecture and a configuration, cloudspec lists the ports and operations a target must
serve to realize it, and a target's adapters deploy it: plain Kubernetes, substrate on hosts, or a
vendor's managed services. Serves objective 5 of `vision:cloudspec`.

## Scope

- The port model from weft's platform-ports design (draft on weft's branch
  `story/platform-ports-design`, `docs/platform-ports.md`): node-layer ports N1-N7 and cloud-layer
  ports C1-C9, the rules every port follows (keyed by identity, observed not claimed, recorded
  through the specification, named refusals, one adapter per port, default deny), adapters per
  placement.
- Ports declared in `blocks/`, with the workarounds of that design (port names in `external:`
  texts, a step block per port) until ESS closes its gaps 26-29 (E7-E10 in `docs/boundary.md`).
- A command that reads an architecture and a configuration and prints the ports and operations it
  needs, per block, and the ones a named target does not serve.
- The targets of weft's lowering (`weft:docs/domain-sketch.md:711-718`): local, hosts, aws,
  kubernetes; substrate for the node layer (`substrate:README.md:3-8`); ESS's realization and
  projection commands where they fit.

## Out of Scope

- Writing adapters for every vendor: weft serves its own adapters; cloudspec specifies the ports.
- Holding vendor credentials: adapters reach vendor APIs through connectors.

## Acceptance

- For weft's architecture and the placement `local`, the port listing names exactly the ports the
  platform-ports design marks as served by the first build, and names the others as not served.
- For the same architecture and `kubernetes`, the listing matches the design's adapter table row
  by row.
- Each of ESS gaps 26-29 is filed in ESS's store, and its id named in `docs/boundary.md`.

## Ambiguities

- Whether the port model lives in cloudspec or stays in weft with cloudspec referencing it:
  requires-stakeholder-input; this epic assumes it moves.
- The configuration format: inferable from ESS's `ess-realization/2` once read.
