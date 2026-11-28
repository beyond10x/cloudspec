---
format: aep.planning-md/3
id: story:weft-daemon-user
kind: story
status: implemented
title: generate weft runs workloads as the daemon's user, no privileged prestart
relations:
- decomposes: epic:realization
- serves: vision:cloudspec
revision: 6
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T20:40:50Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-28T20:40:50Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-28T20:40:50Z", actor: "human:operator", revision: 5, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:realization`: `generate weft` refuses what weft refuses today on a real node: a `run_as` other than the user the runtime's daemon runs as and a privileged prestart.

## Context

- weft main a280b18 refuses by name, at start, a `run_as` other than the user the runtime's daemon runs as and a `privileged: true` prestart. That is weft's current behaviour; the owner has not decided whether it is the rule (open question D-P1, 2026-11-28).
- cloudspec's host-daemon example has a node-daemon part with `run_as: build` and a privileged prestart. Whether that example changes waits on D-P1.

## Acceptance

- `generate weft` refuses as a whole part, by name, a process whose `run_as` is a named user other than the deployer and a process with a privileged prestart; the note says weft refuses it today.
- The host-daemon example is not changed in this story; its node-daemon is refused for weft. Changed golden sha256 values go to weft.
- `generate systemd` and `generate kubernetes` keep their mappings.
- docs/layers.md §11 lists the two refusals; the doc test holds it to runs.rs.
