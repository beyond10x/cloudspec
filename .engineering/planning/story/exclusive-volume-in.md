---
format: aep.planning-md/3
id: story:exclusive-volume-in
kind: story
status: implemented
title: exclusive_volume reads volumes in a workload
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T20:40:50Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T20:40:50Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T20:40:50Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:building-blocks`: the single-point-of-failure rule reads a volume `in` a workload as it reads a volume `per` it.

## Context

- The production-stack consumer, 2026-11-28 (gap N21, at cloudspec 90e1939): `exclusive_volume` reads only volumes `per` a workload, so a read-write-once claim now written as a volume `in` its workload gives no warning; the consumer expects one per environment for a database it runs this way.

## Acceptance

- `exclusive_volume` fires for a `read_write_once` volume `in` a workload, naming the volume and the workload, with the same severity and `--strict` behaviour as for `per`.
- A `read_write_many` volume `in` a workload does not fire.
- Tests for both, and the journeys reading in `check --json` names the volume.
