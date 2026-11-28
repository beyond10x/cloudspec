---
format: aep.planning-md/3
id: story:disruption-budget
kind: story
status: draft
title: Disruption budget, vertical sizing and cluster rights
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 2
---
## Epic

Decomposes `epic:building-blocks`.

## Context

- A consumer mapped a rendered production stack (518 objects, 342 of them custom resources) into cloudspec on 2026-11-28 and found generic-block gaps. The owner's rule: the lower layers are vendor-free; a Kubernetes or vendor kind is only translator input or a binding. Design agreed with the consumer on 2026-11-28. Fixtures are synthetic and neutral; the consumer keeps its real render as a private acceptance test.
- Gap G10: placement by node pool per environment uses `placement: {pool}` with the pool name in the binding; disruption budgets; role bindings become the `cluster_api` need with a scope of rights; vertical sizing is a primitive (owner, 2026-11-28), with the recommender in the binding.

## Acceptance

- A workload accepts `availability: {min_available}`; `generate kubernetes` writes a PodDisruptionBudget.
- A workload accepts `sizing: {mode: recommend | auto, min: {cpu_millis, memory_mib}, max: {...}, controlled: requests | limits}` beside `scale`; a vertical autoscaler kind maps to it; `generate kubernetes` writes the target form the binding names, else maps with loss.
- A `cluster_api` need accepts `rights: [...]`; `generate kubernetes` writes a ServiceAccount, Role and RoleBinding only for it.
- A ServiceAccount maps to the workload's identity (layer 6) beside the `cluster_api` rights.
