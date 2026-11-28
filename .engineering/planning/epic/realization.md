---
format: aep.planning-md/3
id: epic:realization
kind: epic
status: draft
title: 'Realization: the ports an architecture needs, and adapters per target'
relations:
- serves: vision:cloudspec
- depends_on: epic:building-blocks
- depends_on: epic:runtimes
revision: 4
---
## Outcome

Given an architecture and a configuration, cloudspec lists the ports and operations a runtime must
serve to realize it. weft is that runtime: it realizes a cloudspec specification on a placement
(local, hosts, aws, kubernetes, memory) with an adapter per port; a runtime serves the node layer on
a host. Files for other orchestrators are the outbound generators of `epic:translation`, not this
epic. Serves objective 5 of `vision:cloudspec`.

## Scope

- The port model in `docs/platform-ports.md` (moved from weft with its history): node-layer ports
  N1-N7 and cloud-layer ports C1-C9, each with its operations, refusals, idempotency and
  observation (§ 2, § 5, § 6); the rules every port follows (keyed by identity, observed not
  claimed, recorded through the specification, named refusals, one adapter per port, default deny;
  § 3); the adapter of each placement, or "not served" (§ 8). The port definitions live here; weft
  keeps the wiring of its adapters and the adapter and code stories of its `epic:platform-ports`
  (§ 12, § 13).
- Ports declared in `blocks/`, with the workarounds of that design until ESS closes its gaps 26-29
  (E7-E10 in `docs/boundary.md`): port names in `external:` texts (S4), a step block per port (S5),
  and the record of a machine the place refused (S3), each in the block its domain moves to
  (`docs/platform-ports.md` § 9). S1 and S2 stay weft's.
- The runtime gaps of the node layer (`docs/platform-ports.md` § 10) and the connectors gaps
  (§ 11) kept in the design; each runtime gap names the story in the planning store of the runtime
  that serves it or its maintainers' recorded answer.
- A command that reads an architecture and a configuration and prints the ports and operations it
  needs, per block, and the ones a named placement does not serve.
- The placements of weft's lowering (`weft:docs/domain-sketch.md:711-718`, adapters in
  `docs/platform-ports.md` § 8): local, hosts, aws, kubernetes; and `memory`, every port in one
  process, served by `epic:memory-runtime`.

## Out of Scope

- Writing adapters for every vendor: weft serves its own adapters; cloudspec specifies the ports.
- Holding vendor credentials: adapters reach vendor APIs through connectors.
- Target files for other orchestrators: `epic:translation`.

## Acceptance

- For the architecture of the multi-tenant example weft runs and the placement `local`, the port
  listing names exactly the ports the platform-ports design marks as served by the first build,
  and names the others as not served.
- For the same architecture and `kubernetes`, the listing matches the design's adapter table row
  by row; for `memory`, every port is served.
- Each of ESS gaps 26-29 is filed in ESS's store, and its id named in `docs/boundary.md`.

## Ambiguities

- The configuration format: inferable from ESS's `ess-realization/2` once read.
