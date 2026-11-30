---
format: aep.planning-md/3
id: story:admission-contract-needs
kind: story
status: draft
title: Admission refuses an unbound contract need, a refused engine and a guarantee below the floor, each by name
relations:
- serves: vision:cloudspec
- decomposes: epic:runtimes
- depends_on: story:contract-needs
- informed_by: story:accepted-kinds-and-roles
scope:
- confidence: inferred
  path: architectures
- confidence: inferred
  path: blocks/10-runtimes/binding.yaml
- confidence: inferred
  path: blocks/10-runtimes/runtime.yaml
- confidence: inferred
  path: blocks/8-services/services.yaml
- confidence: inferred
  path: crates
revision: 3
---
## Epic

Decomposes `epic:runtimes`: admission of contract needs. Every need of a deployment is bound to an
engine or service the runtime holds, or the deployment is refused before anything starts.

## Context

- `docs/layers.md` § 1, § Contract needs; layers 8 and 10. A runtime declares, per contract, the
  engines and offerings it can bind (several per contract when it holds several); an offering or
  service instance (layer 8) names the contracts it fulfils, the guarantee values it meets per
  contract and its engine. A binding maps each need to one of them.
- The admit report is the one `epic:runtimes` names: `Admitted(plan)` or `Refused(missing[])`,
  each missing item by name. The refusal names follow the published vocabulary of
  `story:accepted-kinds-and-roles`, which lists them per source the same way.
- The need, its constraints and floor: `story:contract-needs`.

## Scope

- `blocks/10-runtimes/binding.yaml`: the binding entry of a contract need (need to engine or
  offering) and the three refusals below; `blocks/10-runtimes/runtime.yaml`: engines and offerings
  per contract. These are the contract-need parts of the Runtime and Binding domains of
  `epic:runtimes`; the role and workload-port parts are not this story's.
- `blocks/8-services/services.yaml`: contracts fulfilled and guarantees met per offering and
  instance.
- Admission in `crates/` and one refused example per refusal under `architectures/`.

## Acceptance

Given an example architecture with a `key_value_store` need on part `cache` (refusing `engine-b`,
floor durability `zone`) and a `pubsub` need on part `events`, used by a service part `api`, and a
runtime that holds two engines for `key_value_store` (`engine-a` meeting durability `zone`,
`engine-b` meeting `none`) and one for `pubsub`:

- a binding of `cache` to `engine-a` and `events` to the `pubsub` engine admits with a plan that
  lists both needs and the engine of each;
- a binding without an entry for `events` is refused with `unbound_need` naming the contract
  `pubsub`, the need `events` and the part `api` that uses it;
- a binding of `cache` to `engine-b` is refused with `engine_refused` naming the engine and the
  need, and also with `below_floor` naming the guarantee `durability`, the floor `zone` and the
  value met `none`;
- a binding of `cache` to an offering that meets durability `region` admits;
- the architecture document's digest is the same in every case; only the binding differs.

The test step stays within 60 s per test and 120 s for the step; a pool job over 10 minutes is
killed.
