---
format: aep.planning-md/3
id: story:change-review-contract
kind: story
status: implemented
title: A change review is a contract
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T10:47:15Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T10:47:15Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T10:47:16Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A change proposed against a target ref, its checks and its merge are a contract, `change_review`,
so a runtime can offer review and merge as a managed service: a change merges only when every
required check passed on its current head, and how many changes integrate at once is the
instance's policy, not something the contract promises.

Lands in: layer 1 (contracts), pack `ci`, `contracts/ci/change_review.yaml`.
Depends on: build-3 (`source_repository`: refs, commits, `update_refs`).

## Acceptance

- `contracts/ci/change_review.yaml`, format `cloudspec-contract/1`, `contract: change_review`,
  `version: 1`, operations inline:
  - `open`: a source ref and a target ref; emits `opened`; refusals `ref_unknown`,
    `target_not_reviewed` (the target has no rule that routes updates through review);
  - `update`: the change's head moves to a new commit; emits `head_moved`; every check result of
    an older head stops counting;
  - `record_check`: a check's name, the head it ran on and its state (`pending`, `passed`,
    `failed`); emits `check_recorded`; refusal `head_unknown`;
  - `require`: the checks a target ref requires before a merge; emits `rule_changed`;
  - `merge`: moves the target ref through `source_repository` `update_refs` with compare and set;
    emits `merged`; refusals `required_check_missing` and `check_failed` (each naming the check),
    `head_moved` (the head is not the one the checks ran on), `target_moved` (the target moved
    since the checks ran, where the target's rule asks for that), `conflict`;
  - `close`: ends a change without a merge; emits `closed`.
- `guarantees`, each list weakest first:
  - `merge_gate: [required_checks_passed]`;
  - `check_binding: [head_digest]` (a result counts only for the head it ran on);
  - `target_update: [compare_and_set]`.
- No guarantee about how many changes integrate at a time. The summary and the docs say that one
  integration branch at a time (changes merged one after another, each tested on the target as
  it will be) is a policy a service instance declares, and that an architecture states it in the
  part's configuration, not as a floor (open question D10).
- `kpis`: `change_review.time_to_merge` (merged, duration, s; from `opened`),
  `change_review.check_wait` (check_recorded, duration, s; from `head_moved` to the last required
  result), `change_review.refused_merges` (merge, count, refusals, by name),
  `change_review.stale_rounds` (head_moved, count, rounds: checks run again because the head or
  the target moved), `change_review.open_changes` (opened, gauge, changes).
- Listed in the `contracts` row of `docs/layers.md`, the pack table of
  `docs/layers/contracts.md` and the pack list of `crates/cloudspec/tests/contracts/mod.rs`;
  `cloudspec check` reports the document valid; the layer check passes.
- `docs/layers/contracts.md` § Source, review and mirror gets its row and the paragraph on the
  integration policy.
- No product, tool, vendor or forge name in the document or the docs it adds.
- The test step stays within its budget: no test over 60 s, the step under 120 s.
