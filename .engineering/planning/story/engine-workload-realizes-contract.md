---
format: aep.planning-md/3
id: story:engine-workload-realizes-contract
kind: story
status: archived
title: A workload that realizes a contract (self-hosted engine)
relations:
- decomposes: epic:service-contracts
- serves: vision:cloudspec
revision: 3
transitions:
- {from: "draft", to: "archived", at: "2026-11-30T13:30:44Z", actor: "human:operator", revision: 3}
---
## Epic

Decomposes `epic:service-contracts`.

## Context

- A consumer mapped a rendered production stack (518 objects, 342 of them custom resources) into cloudspec on 2026-11-28 and found generic-block gaps. The owner's rule: the lower layers are vendor-free; a Kubernetes or vendor kind is only translator input or a binding. Design agreed with the consumer on 2026-11-28. Fixtures are synthetic and neutral; the consumer keeps its real render as a private acceptance test.
- Gap G6: self-hosted engines (document store, relational store, queue, key-value store, a clustered stream) play a contract. Consumers name the contract need; the binding decides managed or self-hosted (vision: classify a workload as a hosted database or queue).

## Acceptance

- A workload accepts `provides: [{contract, engine?, port?, guarantees?}]` (one spelling with `story:contract-documents`; it replaces `realizes`); the check refuses a contract that does not exist and a guarantee the contract does not declare.
- A binding that binds a need to such a workload admits when the declared guarantees meet the need's floor, and refuses `below_floor` otherwise.
