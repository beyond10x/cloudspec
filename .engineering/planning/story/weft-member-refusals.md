---
format: aep.planning-md/3
id: story:weft-member-refusals
kind: story
status: implemented
title: generate weft refuses members weft drops instead of whole parts
relations:
- decomposes: epic:realization
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T20:40:51Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T20:40:51Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T20:40:51Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:realization`: `generate weft` refuses a member weft would drop instead of the whole part, since weft applies nothing the coverage refuses.

## Context

- weft main a280b18 (weft#41, cloudspec-apply-args): the apply route reads the coverage's refused paths and applies nothing under them: refused parts, `links[n]`, ports, members inside a mapped part (volumes, environment, prestart, args) and border entries.
- cloudspec refuses whole parts today for fields weft did not serve (`weft_process_field_unsupported`: limits, priority, environment_files, upgrade.reload.new_pid, sockets), because weft used to apply the rest of the part.

## Acceptance

- Where dropping a refused member leaves a part that runs as written except for that member (and the coverage note says what is lost), `generate weft` refuses the member and maps the part; where dropping it changes what the part does (a missing command, an environment the command needs), the whole part stays refused, by name.
- The decision per field is a table in docs/layers.md §11, held to runs.rs by the doc test.
- The slot consumer's parts refused only for such members are mapped; the count is reported.
- Goldens pass weft's reader at a280b18; changed sha256 values go to weft.
