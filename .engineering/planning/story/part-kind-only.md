---
format: aep.planning-md/3
id: story:part-kind-only
kind: story
status: implemented
title: A part names its kind alone (cloudspec-architecture/2)
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T00:27:12Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T00:27:12Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T00:27:12Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A part of an architecture names what it is with one field, `kind:`. The block is worked out from
the kind; `block:` is no longer written. Owner decision 2026-11-29 (option A).

## Design

- Every kind name is unique across blocks. Workloads: `service`, `process`, `agent`,
  `frontend`, `snippet`, `ess_system`; resources: `volume`; actors: `human`, `remote_agent` (the
  actor kind `agent` renamed, it clashed with the workload kind); endpoints: `endpoint`, its
  subtype in the field `visibility: public | internal | node_address` (owner decision: the word
  `kind` is not used for a subtype). A block without kinds (`scope`, `node_pool`, `group`, the
  contract blocks such as `queue` or `record_store`) has its block name as its kind.
- The format version moves to `cloudspec-architecture/2`. A `/2` document that writes `block:`
  on a part is refused by name (`part_block_removed`, the message naming the `kind:` to write); a
  `/1` document is refused with a rule that names the version and the change.
- The format table and `format.json` hold the one kind vocabulary, with the block each kind
  belongs to; a test fails when two blocks would give the same kind name.

## Acceptance

- Every architecture, fixture, broken example and golden in the repository is `/2` with `kind:`
  only; `task fixtures` regenerates the goldens.
- `check`, `simulate`, `generate` (kubernetes, systemd, weft), `render`, `translate agenticspec`
  and `translate kubernetes` read and write `kind:` only.
- `part_block_removed` and the `/1` refusal each have one broken example.
- `docs/layers.md`, `docs/cli.md`, `docs/getting-started.md` and `docs/examples.md` show `kind:`
  only; the site builds.
