---
format: aep.planning-md/3
id: story:secret-encrypted-source
kind: story
status: draft
title: Secrets from an encrypted source form
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
revision: 1
---
## Epic

Decomposes `epic:translation`.

## Context

- A consumer mapped a rendered production stack (518 objects, 342 of them custom resources) into cloudspec on 2026-11-28 and found generic-block gaps. The owner's rule: the lower layers are vendor-free; a Kubernetes or vendor kind is only translator input or a binding. Design agreed with the consumer on 2026-11-28. Fixtures are synthetic and neutral; the consumer keeps its real render as a private acceptance test.
- Gap G8: sealed secrets map to a secret by name; values never; the sealing is the binding's.

## Acceptance

- `translate kubernetes` maps an encrypted-secret kind (through the kinds table) to `secret {name}` and records the source kind as a binding field; no value or ciphertext reaches the architecture or coverage.
