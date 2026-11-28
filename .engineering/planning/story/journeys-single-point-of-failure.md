---
format: aep.planning-md/3
id: story:journeys-single-point-of-failure
kind: story
status: implemented
title: Journeys, link criticality and single points of failure
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
- depends_on: story:workload-spread
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T14:47:13Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T14:47:13Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T14:47:13Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:building-blocks`: the check finds single points of failure on the paths users take, without a simulation.

## Context

- The owner's order (2026-11-28, relayed by the production-stack consumer): after subsystem groups, check rules with no simulation: `single_point_of_failure` and blast radius.

## Acceptance

- A link accepts `criticality: required | degraded | optional` (default required) and `on_failure: fail | retry | fallback | queue`; `fallback` names the part it falls back to.
- A top-level `journeys: [{name, from: <actor on the border>, path: [<link ref>...]}]` names a path from a border actor over links to parts; the check refuses a path whose links do not chain (`journey_broken`) or whose first part is not on the border.
- `single_point_of_failure`: a part reached by a `required` link on a journey is a finding when it has one instance, when all its instances share one failure domain (`spread` missing or not required, once failure domains exist), or when it holds an exclusive volume; a finding names the journey, the part and the reason. Findings are warnings by default and refusals with `--strict`.
- Blast radius: for each part, the journeys that fail when it fails (following `required` links, stopping at `degraded`/`optional` and at a `fallback`), listed in `cloudspec check --json` and in the rendered page's coverage panel.
- Failure domains (instance, node, zone) come from `workload-spread` and layer 2 when present; until then only instance count and exclusive volumes are judged, and the output says so.
- Fixtures: a neutral architecture with 2 journeys shows each finding kind once and none on a part with 2 spread instances.
