---
format: aep.planning-md/3
id: story:link-to-port-in-blocks
kind: story
status: implemented
title: The ESS Link carries a link to a named port, unix and FIFO included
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

Decomposes `epic:building-blocks`: the ESS Link entity carries a link to a named port, including a unix socket or a FIFO, as the architecture format already does.

## Context

- The slot consumer, 2026-11-28: in `blocks/9-composition/architecture.yaml` the Link entity has `protocol` and `port` (an integer) both required, so a link whose `to_port` names a unix or FIFO port (an agent session to a daemon's job socket) has no field to land in. weft (its story slot-node-network) keeps `to_port` in a hand-written table until the vendored Link has it.
- The architecture format (`crates/cloudspec/format/table.yaml`) already accepts `to_port` on a link and unix and fifo ports on a workload.

## Acceptance

- Link gains `to_port: Optional<String>` (the name of the served port); `protocol` and `port` become optional, and the spec states (guard or invariant) that a link names either a numeric `port` or a `to_port`, and that a `to_port` naming a unix or fifo port carries no `port`.
- The format table cites `to_port` on the entity instead of marking it "not in blocks/"; the rename list records the change if any field is renamed; `check:layers`, `check:spec` and `check:renames` stay clean.
- The commit goes to the slot consumer and weft for `task vendor-update`.
