---
format: aep.planning-md/3
id: story:contract-needs
kind: story
status: implemented
title: 'Contract needs: a part needs a contract, with engine constraints and a guarantee floor, kept by every translator'
relations:
- serves: vision:cloudspec
- decomposes: epic:service-contracts
- depends_on: story:blocks-skeleton
- depends_on: story:checker-json
scope:
- confidence: inferred
  path: architectures
- confidence: inferred
  path: blocks/0-protocols/shared.yaml
- confidence: inferred
  path: blocks/1-contracts
- confidence: inferred
  path: blocks/ess-inputs.yaml
- confidence: inferred
  path: blocks/system.yaml
- confidence: inferred
  path: crates/cloudspec
revision: 6
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T13:30:41Z", actor: "human:operator", revision: 4}
- {from: "proposed", to: "active", at: "2026-11-30T13:30:41Z", actor: "human:operator", revision: 5}
- {from: "active", to: "implemented", at: "2026-11-30T13:30:41Z", actor: "human:operator", revision: 6, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:service-contracts`: how a part says that it needs a contract, without naming
what plays it.

## Context

- The owner's rule, 2026-11-28 about 03:33 CET (relayed): a part that needs a key-value store, a
  queue, pub/sub or another managed service becomes in cloudspec a need for that contract. The need
  starts unmapped and stays at the specification level. Translation never turns it into an engine;
  which engine serves it is a binding of the runtime. Design: `docs/layers.md` § 1, § Contract
  needs.
- A need names one contract and carries engines required, engines refused (by name) and a floor:
  the lowest value accepted per guarantee the contract declares (durability, consistency, order,
  delivery, retention). Each contract declares its guarantee values weakest first, so a floor is
  comparable.
- In an architecture a need is a part whose block is a contract, with `engines` and `floor`
  fields; the parts that use it link to it with the contract's operations. A store part of an
  agenticspec bundle is one.
- Consumers: `story:translate-in-agenticspec` writes a need for each `store` unit (its kind's
  contract) and for each event channel (`queue`, or `pubsub` when it fans out), with the
  constraints and floor the bundle declares and no binding. `story:translate-in-helm` keeps every
  need it writes unchanged; a chart that deploys an engine itself (a key-value engine's StatefulSet) yields a
  workload, not a need. Admission and binding of needs: `story:admission-contract-needs`.

## Scope

- `blocks/1-contracts/contract_need.yaml` (the value type: contract, engines required, engines
  refused, floor); the guarantee value order in each contract block that exists at this story's
  commit; identifiers and value types in `blocks/0-protocols/shared.yaml`; the domain in
  `blocks/system.yaml` and `blocks/ess-inputs.yaml` (shared by every block story; such stories
  merge one after another).
- The checker (`crates/cloudspec`, `story:checker-json`): a part whose block is a contract is a
  need; its `engines` and `floor` fields are checked against the contract. One broken architecture
  per new rule under `architectures/broken/`.
- The translation rule: a translator's coverage entry for a need records it as mapped unchanged;
  a test per first inbound translator compares the need's contract, constraints and floor in the
  source and the output.
- Out of scope: bindings and admission (`story:admission-contract-needs`), the in-memory default
  (`story:memory-binds-contracts`).

## Acceptance

- Given `blocks/` at this story's commit, `ess specify validate --path blocks --strict-requires`
  exits 0, and `ess specify compile --path blocks --format json` lists `cloud.contract_need` with
  the fields contract, engines required, engines refused and floor, and lists the guarantee values
  of each existing contract in order.
- An example architecture with a `key_value_store` need (`engines: {refused: [engine-b]}`,
  `floor: {durability: zone}`) linked to a service part gives `"valid": true` from
  `cloudspec check --json`.
- Each of these gives `"valid": false` with one violation of its own rule, whose message names the
  part and the offending item: a floor on a guarantee the contract does not declare
  (`floor: {recall: high}` on `queue`), a floor value outside the contract's list, an engine both
  required and refused, a need on a contract that does not exist.
- Given a translator fixture with a need carrying constraints and a floor, the translated
  architecture holds the same contract, constraints and floor byte for byte, and no binding.
- The test step stays within 60 s per test and 120 s for the step; a pool job over 10 minutes is
  killed.

## Settled 2026-11-30

Contract needs moved from ESS blocks to the contract documents of `contracts/` (story
contract-documents), so the first acceptance line reads against them: every contract document is
valid and lists the values of a shared guarantee weakest first (`tests/contracts/mod.rs:77`,
`:1561`, `:1589`). The example need passes (`:1621`); each fault is refused by its own rule naming
the part and the item (`:1633`, `:1748`): `guarantee_unknown`, `guarantee_value`,
`need_engine_conflict` (new), `unknown_contract`, `unknown_block`.

Not met here: the translator line. No inbound source format carries engine constraints or a
floor, so nothing can pass them through; story translator-keeps-need-constraints holds it until
a source does.
