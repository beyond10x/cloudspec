---
format: aep.planning-md/3
id: story:secret-file-not-env
kind: story
status: draft
title: A Secret only mounted as a file is not also environment
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
revision: 1
---
## Epic

Decomposes `epic:translation`: a Secret a workload only mounts as a file is not also given to it as environment variables.

## Context

- story:agenticspec-unit-files (unit/batch7, 2026-11-28): a unit's `secrets` list becomes `envFrom: secretRef` for every Secret, so a Secret the unit also mounts as a file through `config.secret_files` reaches the process as environment variables too. The runtime consumer (rows R121, R120) wants the credential only in the file.

## Acceptance

- A Secret named in a unit's `secret_files` and in its `secrets` is mounted as the file and not added as `envFrom`; the coverage note says why.
- A Secret only in `secrets` keeps `envFrom`.
- `generate kubernetes` of the unit-files fixture has no `envFrom` for a Secret that is only mounted; golden files follow; tests for both cases.
