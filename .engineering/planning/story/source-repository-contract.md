---
format: aep.planning-md/3
id: story:source-repository-contract
kind: story
status: implemented
title: A source repository is a contract
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T10:47:15Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T10:47:15Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T10:47:15Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A repository service that holds versioned source is a contract, `source_repository`, so a runtime
can offer it as a managed service and an architecture can need it: clients push and fetch, refs move
one at a time or as an atomic set, protected refs refuse what their rules forbid, and hooks can
refuse a push or announce one.

Lands in: layer 1 (contracts), pack `ci`, `contracts/ci/source_repository.yaml`.
Depends on: none.

## Acceptance

- `contracts/ci/source_repository.yaml`, format `cloudspec-contract/1`,
  `contract: source_repository`, `version: 1`, operations inline. The summary defines the terms
  without a tool's words: an object is content addressed by its digest; a commit is an object that
  names its parents; a ref is a name that points at one commit.
  - `push`: the objects the receiver lacks and one or more ref updates `{ref, old, new}`; emits
    `pushed`; refusals `stale_ref` (a ref's current value is not `old`), `not_fast_forward` (a
    `new` that does not descend from `old`, where the ref's rules forbid it), `ref_protected`
    (naming the ref and the rule), `hook_refused` (naming the hook and its reason),
    `object_missing` (a `new` whose objects are neither sent nor held), `digest_mismatch`;
  - `fetch`: the objects reachable from the asked refs that the client does not hold; refusal
    `ref_unknown`;
  - `list_refs`: the refs and the commits they point at, filtered by a name prefix;
  - `update_refs`: a set of `{ref, old, new}` applied all or none; emits `refs_updated`;
    refusals as for `push`, the first refusing ref named;
  - `protect`: a rule on a ref pattern: no deletion, no update that is not a fast forward, updates
    only through `change_review` (story build-4); emits `rule_changed`;
  - hooks: a pre-receive hook sees a push before any ref moves and may refuse it; a post-receive
    event `pushed` names each ref, `old` and `new`, after they moved.
- `guarantees`, each list weakest first:
  - `objects: [content_addressed]`;
  - `ref_update: [per_ref, atomic_set]` (`atomic_set`: a push or update of several refs moves all
    or none);
  - `ref_compare: [compare_and_set]` (no ref moves unless its value is `old`);
  - `protected_refs: [none, enforced]`;
  - `hooks: [none, post_receive, pre_receive]`;
  - `durability: [none, instance, zone, region]`.
- `kpis`: `source_repository.push_latency_p99` (pushed, latency_p99, ms),
  `source_repository.fetch_bytes` (fetch, sum, bytes), `source_repository.refused_pushes`
  (push, count, refusals), `source_repository.ref_updates` (refs_updated, count, updates),
  `source_repository.hook_time_p99` (push, latency_p99, ms).
- Listed in the `contracts` row of `docs/layers.md`, the pack table of
  `docs/layers/contracts.md` and the pack list of `crates/cloudspec/tests/contracts/mod.rs`;
  `cloudspec check` reports the document valid; the layer check passes.
- `docs/layers/contracts.md` gets a section § Source, review and mirror with the row of this
  contract (stories build-4 and build-5 add theirs).
- No product, tool, vendor or forge name in the document or the docs it adds.
- The test step stays within its budget: no test over 60 s, the step under 120 s.
