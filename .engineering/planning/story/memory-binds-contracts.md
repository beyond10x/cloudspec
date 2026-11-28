---
format: aep.planning-md/3
id: story:memory-binds-contracts
kind: story
status: draft
title: The in-memory runtime binds every contract need to an in-memory provider by default; an explicit binding overrides it
relations:
- serves: vision:cloudspec
- decomposes: epic:memory-runtime
- depends_on: story:admission-contract-needs
scope:
- confidence: inferred
  path: architectures
- confidence: inferred
  path: crates
revision: 2
---
## Epic

Decomposes `epic:memory-runtime`: in tests and simulations every contract need is served in
memory without anybody writing a binding.

## Context

- The owner's rule, 2026-11-28 about 03:33 CET (relayed): in tests the in-memory runtime binds a
  contract need to memory. Design: `docs/layers.md` § 1, § Contract needs, last item.
- The memory runtime holds one in-memory provider per contract, named by the engine `memory`. It
  models every guarantee value its contract declares (a fault of the simulation breaks one on
  purpose), so a floor never refuses it.
- With no binding file, every need is bound to that provider. An explicit binding overrides the
  default for the needs it names; the others keep the default. A need that refuses the engine
  `memory` is refused by admission (`story:admission-contract-needs`), never bound elsewhere.

## Scope

- The memory runtime's default binding in `crates/` (the in-memory runtime of
  `epic:memory-runtime`): one provider per contract that exists in `blocks/1-contracts/` at this
  story's commit, and the runtime's declaration of them as engines per contract.
- One example architecture under `architectures/` with a need on every such contract.

## Acceptance

- Given the example architecture and no binding file, a run on the memory runtime admits, and the
  plan lists every need bound to the engine `memory`; two runs with the same seed give
  byte-identical event logs.
- Given a binding that maps one need to another in-memory provider the runtime holds, the plan
  lists that need with that provider and every other need with `memory`.
- Given a need that refuses `memory` and no binding for it, admission is refused with
  `engine_refused` naming the need and `memory`, and nothing runs.
- Given a contract added to `blocks/1-contracts/` with no in-memory provider, the test fails
  naming the contract.
- A run starts no process and opens no socket; the test step stays within 60 s per test and 120 s
  for the step; a pool job over 10 minutes is killed.
