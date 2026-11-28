---
format: aep.planning-md/3
id: story:node-pools-in-architecture
kind: story
status: implemented
title: Autoscaled node pools and failure domains in an architecture
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T15:14:22Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T15:14:22Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T15:14:23Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:building-blocks`.

## Context

- The production-stack consumer, 2026-11-28 at 721d24d, after moving its external hosts to service instances, endpoints and a telemetry sink (0 actors left); every document passes the check.
- Gap K5: worker capacity is autoscaled node pools (instance families, arch amd64 or arm64, a CPU limit, zones, taints) plus one fixed group in one zone. At 721d24d `cloud.infrastructure.NodePool` holds one zone, one `machine_type` and min/max/desired size; the format table has no layer-2 block, so an architecture cannot name a pool. `story:journeys-single-point-of-failure` needs failure domains.

## Acceptance

- `cloud.infrastructure.NodePool` gains `instance_families`, `arch`, `limits {cpu, memory}`, `zones` (one or more), `taints` and `autoscaled`; a fixed pool keeps `machine_type` and sizes. Layer check and validate stay clean; the rename list records any change.
- A `node_pool` block in the format table; a scope or workload names its pool (`node.pool`, story:workload-node-requirements); the check refuses an arch or taint a workload cannot meet.
- Failure domains (node, zone) of a workload come from its pool's zones and `spread`, for the single-point-of-failure rule.
