---
format: aep.planning-md/3
id: story:weft-host-paths
kind: story
status: implemented
title: generate weft maps host paths, deployer placeholders and data links
relations:
- decomposes: epic:realization
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T19:56:05Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T19:56:05Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T19:56:05Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:realization`: `generate weft` maps host paths, deployer placeholders and data links once weft applies them.

## Context

- weft story slot-node-host-paths (weft integration/2026-11-28-10, 064bf0d; not on weft main on 2026-11-28): host-path volumes (mount `same` on isolation None), `run_as: deployer` with `${home}`, `${runtime_dir}` and `${instance}` resolved per node at instance creation, data links recorded with AddLink (direction push or pull).
- cloudspec refuses these today (`weft_process_placeholder_unsupported`, host-path and data-link rows of `generate/weft/runs.rs`).

## Acceptance

- After weft sends the main sha of slot-node-host-paths, `generate weft` maps host-path volumes, the three placeholders and data links as weft's apply route reads them; the matching refusals go; a part whose host path or placeholder weft cannot resolve stays refused as a whole part.
- The goldens pass weft's reader at that revision; changed sha256 values go to weft for its lock.
