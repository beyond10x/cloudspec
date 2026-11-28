---
format: aep.planning-md/3
id: story:weft-node-network
kind: story
status: implemented
title: generate weft maps served ports, sockets, links by port, egress and border
relations:
- decomposes: epic:realization
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T20:40:50Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T20:40:50Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T20:40:51Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:realization`: `generate weft` maps served ports, sockets, links carried by a port, egress and border entries once weft applies them.

## Context

- weft main a280b18 (weft#41, slot-node-network): weft observes served ports on the node, carries links by a port, and applies egress and border entries.
- The slot consumer: 12 of its refusals at cloudspec 4510b4a are network and socket rows (served ports, unix and fifo sockets, links by port).

## Acceptance

- `generate weft` maps served ports, sockets weft serves, links carried by a port, egress and border entries as weft's apply route at a280b18 reads them; the matching refusals go; what weft does not serve stays refused by name.
- The slot consumer's architecture loses the network and socket refusals weft now serves; the count is reported per rule against the consumer's 12.
- Goldens pass weft's reader at a280b18 offline; changed sha256 values go to weft.
- docs/layers.md §11 follows; the doc test holds it to runs.rs.
