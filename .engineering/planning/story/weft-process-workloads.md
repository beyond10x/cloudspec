---
format: aep.planning-md/3
id: story:weft-process-workloads
kind: story
status: draft
title: generate weft writes a process workload once weft applies one
relations:
- decomposes: epic:realization
- serves: vision:cloudspec
revision: 1
---
## Epic

Decomposes `epic:realization`: `generate weft` writes a process workload instead of refusing it, once weft applies one.

## Context

- The slot consumer, 2026-11-28: weft's story:slot-node-process (weft branch story/slot-node-process, 04f28b6, going to weft's integration branch) applies a part `block: workloads, kind: process` as package kind Process, shape Daemon, isolation None, `run_as` required; its `environment`, `prestart` (privileged passed through), `stop` {grace, kill main | group | mixed} and `restart` {policy, delay, keep_down_on_exit} reach the node agent.
- At e9231cb `generate weft` refuses these as `weft_process_unsupported`, `weft_process_environment_unsupported`, `weft_prestart_unsupported`, `weft_stop_unsupported` and `weft_restart_unsupported`: 10 of the 44 refusals on the consumer's architecture.
- Waits on that change reaching weft's main; the weft pin moves then. story:weft-environment-and-args moves the same pin and can ship with it.

## Acceptance

- After the pin moves, `generate weft` writes a process workload with `run_as`, `environment`, `prestart`, `stop` and `restart` in the form weft's schema at the pinned revision declares; the five rules above are removed for what weft takes, and a process without `run_as` is refused by name.
- A golden weft submission of a hand-written architecture with each of those fields, checked against weft's own schema or validator at the pinned revision.
- Placement, host paths, network and single-instance rules stay refused until weft takes them.
