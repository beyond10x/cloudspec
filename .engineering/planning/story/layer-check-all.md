---
format: aep.planning-md/3
id: story:layer-check-all
kind: story
status: implemented
title: The layer check sees every dependency in blocks/ and contracts/
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T02:00:39Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T02:00:39Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T02:00:39Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

The layer check sees every dependency in `blocks/` and `contracts/`, and every upward one it finds
is turned around, none listed as known.

## Acceptance

- `scripts/check-layers.sh` reads, beside typed references: `external:` and summary texts, domain
  records, shared value types, conversions, `components.yaml` (above the stack; every name declared)
  and undeclared domains; the contract packs under `contracts/` are layer 1.
- Each new source has a fixture in `scripts/test-layers.sh`, seen failing against the old check.
- Every upward reference found is fixed in `blocks/`: the volume, filesystem and bucket deletes move
  to `cloud.claims` (renames recorded), with scenarios for a claimed unit refused and an unclaimed
  one deleted.
- Stale layer comments in the domain files carry the stack's numbers; `docs/layers.md` lists every
  contract pack.
