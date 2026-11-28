---
format: aep.planning-md/3
id: story:workload-scratch-directories
kind: story
status: implemented
title: A workload's writable directory without a claim
relations:
- decomposes: epic:realization
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T15:31:37Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T15:31:37Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T15:31:38Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:realization`: a unit's writable directory without a claim is a scratch directory of the workload, lowered per target.

## Context

- The runtime consumer, 2026-11-28 (its row R119): a service unit writes run files under a fixed path while its `secret_files` are mounted read-only. The bundle side, a unit declaring such a directory, is asked of agenticspec (the consumer's row R118).
- At 0425a69 neither the format table nor the generators know a directory without a claim (no `emptyDir`, scratch or ephemeral form in `crates/` or `docs/`).

## Acceptance

- A service, agent or frontend workload accepts `scratch: [{path, size?, medium?: disk | memory}]`. The check refuses a relative path, a path given twice, or a path equal to or inside a `secret_files` path or a volume mount (`scratch_path_form`, `scratch_path_twice`, `scratch_path_overlaps`), each with a broken file.
- `generate kubernetes` lowers each entry to an `emptyDir` volume (`sizeLimit` from `size`, `medium: Memory` for memory) mounted read-write at the path.
- `generate systemd` lowers it to a private directory (`RuntimeDirectory=` or `StateDirectory=` per medium, or refuses by name where the path cannot be expressed); weft refuses it by name until weft takes it.
- `check kubernetes --declared` refuses a manifest whose emptyDir mounts differ from the declared scratch paths (`scratch_mount_differs`).
- The agenticspec translator maps the bundle's writable-directory field onto `scratch` once agenticspec's revision carries it; until then the translator is unchanged.
- `translate kubernetes` reads an emptyDir mount back to `scratch` (round trip).
