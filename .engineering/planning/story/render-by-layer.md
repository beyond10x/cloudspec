---
format: aep.planning-md/3
id: story:render-by-layer
kind: story
status: implemented
title: Render the architecture page by layer
relations:
- decomposes: epic:studio
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T11:22:16Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T11:22:16Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T13:45:14Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:studio`: the architecture page laid out by cloudspec layer.

## Context

- The owner, 2026-11-28, relayed by a production-stack consumer: organize everything in the right layers. `render/map.rs` groups nodes as workload, stream, need, resource, actor, edge, other.
- The page is drawn by agenticspec's renderer crate; bands become top-level regions.

## Acceptance

- `cloudspec render html` draws one band per layer present (1 contracts, 3 scope, 4 resources, 5 workloads, 6 platform, 7 edge, 8 service instances, 10 binding when `--binding` is given, 13 actors), in layer order; each node sits in the band of its block's layer; scope regions nest inside the workload band; links cross bands.
- The coverage panel gives totals per layer.
- The model JSON names each node's layer; a test asserts the band of one node per layer on a fixture.
