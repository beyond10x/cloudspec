---
format: aep.planning-md/3
id: story:weft-managed-services
kind: story
status: implemented
title: generate weft serves managed services
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T10:01:46Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T10:01:46Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T10:01:46Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

`generate weft` serves the runtime port `managed-services`: a contract need, or a contract part, that
the binding names a player for maps with `source: binding`, and one with no player is refused by
name.

## Acceptance

- `targets.weft` in `crates/cloudspec/format/ports.yaml` lists `managed-services`.
- With `needs.<contract>.<name>.engine` in the binding, the need or part is mapped and the player is
  written on it in the submission; coverage says `source: binding`.
- Without one, it is refused `contract_unbound`, with a broken example.
- A golden submission (`fixtures/weft/managed`) maps 8, refuses 0, with the runtime's engine names.
- docs/layers/translation.md § 11 and the runtime ports page say so.
