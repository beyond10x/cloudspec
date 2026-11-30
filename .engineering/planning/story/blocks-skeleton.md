---
format: aep.planning-md/3
id: story:blocks-skeleton
kind: story
status: archived
title: 'The pack skeleton: the ESS system cloud in blocks/ with layers 0 and 1 and one block each'
relations:
- serves: vision:cloudspec
- decomposes: epic:protocols
scope:
- confidence: inferred
  path: blocks/0-protocols/shared.yaml
- confidence: inferred
  path: blocks/0-protocols/tcp.yaml
- confidence: inferred
  path: blocks/0-protocols/udp.yaml
- confidence: inferred
  path: blocks/1-contracts/artifact_store.yaml
- confidence: inferred
  path: blocks/ess-inputs.yaml
- confidence: inferred
  path: blocks/system.yaml
revision: 3
transitions:
- {from: "draft", to: "archived", at: "2026-11-30T13:30:43Z", actor: "human:operator", revision: 3}
---
## Epic

Decomposes `epic:protocols`: the pack skeleton every later block lands in.

## Context

- The layout orgspec and agenticspec share, so metaspec reads cloudspec by it (`docs/layers.md`
  § Layout): `blocks/system.yaml`, `blocks/ess-inputs.yaml`, `blocks/<N>-<layer>/<block>.yaml`.
- One block per layer 0-1 proves the layout with a real dependency across layers: the transports
  `tcp` and `udp` in layer 0 (every other protocol rides on them), and `artifact_store` in layer 1
  (the smallest contract: put once by digest, get, list; `docs/layers.md` § 1).
- `task check:spec` already validates `blocks/` once `blocks/ess-inputs.yaml` exists
  (`Taskfile.yml`).

## Scope

- `blocks/system.yaml` (system `cloud`), `blocks/ess-inputs.yaml` (`ess-inputs/2`, `requires`
  the pinned `ess`).
- `blocks/0-protocols/shared.yaml`: the identifiers and value types of the blocks below.
- `blocks/0-protocols/tcp.yaml`, `blocks/0-protocols/udp.yaml`: descriptor fields of
  `docs/layers.md` § 0 and a listener each.
- `blocks/1-contracts/artifact_store.yaml`: `Store` and `Record` for kind `artifact`, put, get,
  list, the events of `docs/layers.md` § 1, the refusal of a second put under one digest with other
  content.
- Not here: the layer check (`epic:building-blocks`), the other protocol and contract blocks.

## Acceptance

- Given the tree before this story, `task check:spec` prints `blocks/ess-inputs.yaml absent`; given
  the tree at this story's commit, it runs `ess specify validate --path blocks --strict-requires`
  and exits 0.
- Given the same tree, `ess specify compile --path blocks --format json` lists the domains
  `cloud.shared`, `cloud.tcp`, `cloud.udp` and `cloud.artifact_store`, where none existed, and
  `cloud.artifact_store` declares the refusal of a second put under an existing digest by name.
- Every domain file lies in a numbered layer directory; `blocks/` holds no other YAML file than
  `system.yaml`, `ess-inputs.yaml` and those.
