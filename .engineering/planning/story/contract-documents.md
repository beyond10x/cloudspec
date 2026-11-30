---
format: aep.planning-md/3
id: story:contract-documents
kind: story
status: implemented
title: Contract documents a repository hosts, named by an architecture, provided by a part
relations:
- decomposes: epic:service-contracts
- serves: vision:cloudspec
- supersedes: story:blocks-skeleton
- supersedes: story:engine-workload-realizes-contract
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T10:39:48Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T10:39:48Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T11:02:03Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:service-contracts`: a contract a repository hosts itself, named by an architecture, provided by a part.

## Context

- The owner, 2026-11-28, relayed by a consumer: a system is built up from smaller blocks and exposes its own API through contracts; such contracts may be hosted by the system's own repository. A build-pool consumer hosts a contract `build_pool` whose operations are its own ESS domain, and needs `compile_cache`.
- Layer 1 in `docs/layers.md` describes a contract as operations, guarantees and KPIs, but `blocks/` has no contracts layer and the architecture check knows contracts only as a fixed list of names.
- Gap at main 9aa52c3: a need on an undeclared contract passes the check.
- One spelling for "this part provides a contract": `provides`. It replaces `realizes` in `story:engine-workload-realizes-contract`.

## Design

- A contract document `cloudspec-contract/1`: `{format, contract, version, summary, operations: {system, domain, commands, events, views}, refusals, guarantees: {<setting>: [values in order]}, kpis: [{id, event, measure, unit}]}`. Operations are named by reference to an ESS domain of the hosting repository; cloudspec does not copy them.
- An architecture names external contracts: top-level `contracts: [{name, version?, from}]`. `from` is a path relative to the architecture file. The form `<repository>@<revision>:<path>` is reserved and refused by name (`contract_remote_unsupported`) until a fetch-free resolution exists.
- A part declares what it provides: `provides: [{contract, port?, guarantees?: {<setting>: <value>}}]`.
- A need names a built-in contract (the layer 1 list) or one the architecture names; a need on any other contract is refused `unknown_contract`. A need resolves to a providing part of the architecture or is left to the binding.

## Acceptance

- `cloudspec check` loads each named contract document, validates its form (`contract_form`, naming the field), and refuses: `unknown_contract` for a need or a `provides` on a contract that is neither built in nor named; `contract_version` for a `provides` whose major differs from the need's; `guarantee_unknown` for a setting the contract does not declare; `guarantee_value` for a value outside its list.
- A fixture architecture names a hosted contract from a sibling file, has one part providing it on a port and one part needing it; the check gives valid true. Each refusal has a broken fixture.
- The coverage of `generate kubernetes` lists each need resolved to a providing part, by name.
- `docs/layers.md` documents the contract document form and the three fields.
