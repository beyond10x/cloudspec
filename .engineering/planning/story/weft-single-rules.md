---
format: aep.planning-md/3
id: story:weft-single-rules
kind: story
status: implemented
title: generate weft maps limits, priority, env files, HUP reload and exec ready check
relations:
- decomposes: epic:realization
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T21:31:22Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T21:31:22Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T21:31:22Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:realization`: `generate weft` maps limits, priority, environment files, reload by HUP and the exec ready check once weft's real-node adapter serves them.

## Context

- weft#42 (2026-11-28, CI running; stories ports-node-workloads-local and slot-node-single-rules): workloads run as substrate host processes; cpu.max, memory.max and cpu.weight are written into the process's cgroup after its start; priority, environment files, reload by HUP and the exec ready check are served; open_files stays unserved; stop grace over 10 s or a kill other than group stays refused.
- cloudspec refuses these as members today (`weft_process_field_unsupported`, the MEMBERS table in `generate/weft/runs.rs`).

## Acceptance

- After weft sends the main sha of #42: `generate weft` maps limits, priority, environment files (required and optional, with `${home}` in the path where weft resolves it), reload by HUP and the exec ready check as weft's apply route reads them; the matching member and part refusals go; open_files and the stop rule stay refused by name.
- The slot consumer's remaining refusals are counted per rule before and after.
- Goldens pass weft's reader and its apply-route checks at that sha; changed sha256 values go to weft.
- docs/layers.md §11 follows; the doc test holds it to runs.rs.
