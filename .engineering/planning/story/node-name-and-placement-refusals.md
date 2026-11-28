---
format: aep.planning-md/3
id: story:node-name-and-placement-refusals
kind: story
status: implemented
title: Node names for placement, and plans that refuse an unknown placement
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T18:58:54Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T18:58:54Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T18:58:54Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:building-blocks`: a node has a name that placement and `${instance}` resolve to, and a plan refuses a placement that names nothing before it is made.

## Context

- The slot consumer, 2026-11-28, from weft's pool-placement work (weft story slot-node-pool-placement, 6d5b997): an architecture places a scope by `placement: {host: <name>}` and writes `${instance}` (a node of a pool) into a command; weft can match those only against the node id, because `cloud.infrastructure.Node` (`blocks/2-infrastructure/infrastructure.yaml`, line 227 at d3c4011) has no name field.
- `cloud.deployments.PlanFromSource` (`blocks/11-translation/deployments.yaml`) has no outcome for a placement naming no pool or host, so weft refuses it at apply (422 UnknownPlacementPool, UnknownPlacementHost, UnplacedPerScope) after a plan exists.
- weft vendors blocks/ (`task vendor-update`) and then moves `placement::node_name` and its refusal; the weft placement rules (`weft_placement_unsupported` 2, `weft_per_instance_unsupported` 1, `weft_instance_unsupported` 1 on the consumer's architecture) become mappable once weft merges its story.

## Acceptance

- `cloud.infrastructure.Node` gains `name` (unique within its cloud, a uniqueness the spec declares); the commands that make a node (pool provisioning, hand registration) take it; placement `host:` and `${instance}` are documented in `docs/layers.md` as resolving to the node name. `check:layers`, `check:spec` and `check:renames` stay clean.
- `cloud.deployments.PlanFromSource` gains outcomes `unknown-placement-pool`, `unknown-placement-host` and `unplaced-per-scope`, each with its error, guarded on the rows the source names, so a plan is refused before it exists; a scenario per outcome where the conformance suite covers the command.
- An ESS refusal of a guard form (as with ESS-COMMAND-004 on lists) is reported to ess and recorded here with the form used instead.
- The commit is sent to the slot consumer and to weft for `task vendor-update`.
