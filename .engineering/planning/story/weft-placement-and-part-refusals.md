---
format: aep.planning-md/3
id: story:weft-placement-and-part-refusals
kind: story
status: implemented
title: generate weft maps placement and per, and refuses parts weft would run otherwise
relations:
- decomposes: epic:realization
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T18:51:38Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T18:51:38Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T18:51:38Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:realization`: `generate weft` maps placement and `per`, and refuses as a whole part what weft would ignore.

## Context

- weft, 2026-11-28 (answer to the finding of unit/weft-pin): weft's apply route does not skip refused sub-objects.
  - limits, priority, environment_files, new_pid and sockets are not served by weft yet: cloudspec refuses the whole part, as it does for an isolation other than none.
  - placement and `per` are served since weft main b6642a6 (story slot-node-pool-placement): node_selector keys `weft.placement/{pool,host,per-pool,per-host}`, one instance per node, `${instance}` is the node name (the node id until `cloud.infrastructure.Node` has a name, story:node-name-and-placement-refusals). An unknown host or pool is refused by weft at apply (422 UnknownPlacementHost, UnknownPlacementPool, UnplacedPerScope).
  - Next on weft main: story slot-node-host-paths (host-path volumes on isolation None, run_as deployer with `${home}`/`${runtime_dir}` per node, data links recorded); keep refusing those until weft sends its sha.
- The slot consumer counts `weft_placement_unsupported` 2, `weft_per_instance_unsupported` 1, `weft_instance_unsupported` 1 on its architecture.

## Acceptance

- `generate weft` maps a placed scope (`placement.host`, `placement.pool`) and a part's `per` (pool or host) as weft's apply route reads them, and `${instance}` in a process command; the three refusals above are removed.
- A mapped part that carries `limits`, `priority`, `environment_files`, `new_pid` or a socket is refused as a whole part by name (one rule each or one rule naming the field), so weft never runs it otherwise than written.
- The host-daemon golden changes accordingly; the goldens pass weft's reader at the pinned weft revision; the changed sha256 values go to weft for its lock.
