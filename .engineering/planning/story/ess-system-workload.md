---
format: aep.planning-md/3
id: story:ess-system-workload
kind: story
status: implemented
title: A workload kind for an ESS system run by a runtime
relations:
- decomposes: epic:runtimes
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T20:30:22Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T20:30:22Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T20:30:22Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:runtimes`: a workload kind for an ESS system run by a runtime.

## Context

- A catalogue-translating consumer (request C3, 2026-11-28, cloudspec 4b8d47c): its catalogue has components that are ESS systems a runtime runs. cloudspec answers `unknown_value` for such a kind, so the consumer maps them to the closest kind in format.json. epic:runtimes names the kind as planned.

## Acceptance

- A workload kind (named in docs/layers.md beside the other workload kinds) carries `package: {repository, ref, path, domain | system}`: exactly one of `domain` and `system`; `ref` is a full revision; `path` is relative. A missing or extra field is refused by name.
- Its ports follow § 5 like any workload; it needs a runtime that serves ESS systems, recorded as a contract need, not a transport.
- The format table, format.json, the rename list and blocks/ (where workload kinds are modelled) follow.
- `generate kubernetes`, `generate systemd` and `generate weft` refuse the kind by name until a target can run it.
- One example architecture and one broken fixture per new rule.
