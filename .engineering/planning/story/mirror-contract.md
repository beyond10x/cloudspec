---
format: aep.planning-md/3
id: story:mirror-contract
kind: story
status: implemented
title: A mirror to an outside repository is a contract
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T10:47:16Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T10:47:16Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T10:47:16Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A one-way copy of refs from a source repository to a repository outside is a contract, `mirror`, so
a runtime can push the day's changes to an outside service in one batch on a schedule or on a
trigger, report how far the outside lags, and refuse, never overwrite, when the outside rejects.

Lands in: layer 1 (contracts), pack `ci`, `contracts/ci/mirror.yaml`.
Depends on: build-3 (`source_repository`: refs, `list_refs`, `fetch`).

## Acceptance

- `contracts/ci/mirror.yaml`, format `cloudspec-contract/1`, `contract: mirror`, `version: 1`,
  operations inline:
  - `configure`: the source repository, the ref patterns to copy, the outside repository by
    address, the secret it authenticates with (by name, layer 6, never a value), and when it runs:
    a schedule (an interval) or a trigger (a source event, `pushed` or `merged`); emits
    `configured`;
  - `run`: pushes every matching ref that moved since the last run, in one push; emits `pushed`
    with each ref, its old and new value on the outside; refusals `outside_rejected` (naming the
    ref and the outside's reason, as a non-fast-forward or a protected ref there),
    `outside_unreachable`, `credential_refused`;
  - `status`: per ref, the source value, the outside value and since when they differ.
- `guarantees`, each list weakest first:
  - `direction: [one_way]` (nothing is read back from the outside into the source);
  - `on_rejection: [refused_never_forced]` (a ref the outside rejects stays as it is there and is
    reported; the mirror never forces);
  - `batch: [per_ref, atomic_set]` (`atomic_set`: one run moves all its refs on the outside or
    none, where the outside supports it);
  - `ref_scope: [declared_patterns]`.
- The summary says the schedule is a duration, not a guarantee, and that a run with no moved ref
  pushes nothing.
- `kpis`: `mirror.lag` (pushed, age, s: the age of the oldest source update not yet on the
  outside), `mirror.runs` (run, count, runs), `mirror.refusals` (run, count, refusals, by name),
  `mirror.bytes` (pushed, sum, bytes), `mirror.refs_behind` (run, gauge, refs).
- Listed in the `contracts` row of `docs/layers.md`, the pack table of
  `docs/layers/contracts.md` and the pack list of `crates/cloudspec/tests/contracts/mod.rs`;
  `cloudspec check` reports the document valid; the layer check passes.
- `docs/layers/contracts.md` § Source, review and mirror gets its row and a paragraph: a daily
  batch is a schedule of one day; an outside service that refuses a ref leaves the copy behind,
  visible in `mirror.lag` and `mirror.refs_behind`, until a person acts.
- No product, tool, vendor or forge name in the document or the docs it adds.
- The test step stays within its budget: no test over 60 s, the step under 120 s.
