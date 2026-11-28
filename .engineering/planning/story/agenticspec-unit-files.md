---
format: aep.planning-md/3
id: story:agenticspec-unit-files
kind: story
status: implemented
title: The agenticspec translator maps a unit's secret files and writable directories
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T20:30:22Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T20:30:22Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T20:30:23Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:translation`: the agenticspec translator maps a unit's secret files and its writable directories onto the workload.

## Context

- The runtime consumer (rows R121 and R118/R119, 2026-11-28): two service programs read their credential only from a file a flag or variable names; one writes run files under a fixed path. The workload forms exist: `secret_files` since 393e5a7, `scratch` in story:workload-scratch-directories. A bundle cannot state either yet: agenticspec takes the unit side as the consumer's rows R120 (secret-file entries in a unit's `config`: secret name, optional key, absolute path) and R118 (story:unit-scratch-directory, a writable per-instance directory, in its batch 7).
- Waits on agenticspec's revision that carries both forms; the pin moves then.

## Acceptance

- A unit's secret-file entries map onto the workload's `secret_files`, not listed as not read; the coverage names each Secret the cluster must hold, as it does for a secret in `environment`.
- A unit's writable directory maps onto the workload's `scratch` (path, size, medium as agenticspec spells them).
- The translator's fixtures gain one bundle with both; `generate kubernetes` of its translation mounts the secret files read-only and the scratch directories read-write; golden files.
- A form agenticspec spells differently from cloudspec is mapped field by field in the translator, never by renaming cloudspec's field.
