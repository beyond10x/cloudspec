---
format: aep.planning-md/3
id: story:workload-node-separation
kind: story
status: implemented
title: Workloads that must not share a node
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T14:15:22Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T14:15:22Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T14:15:22Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:building-blocks`: workloads that must not share a node are declared as such, across workloads.

## Context

- The production-stack consumer (gap N9, 2026-11-28): 3 pod anti-affinity rules keep pods of different workloads that share one label (a class of CPU-demanding workloads) off one node. Each of those workloads runs 1 instance, so `spread` (instances of one workload) cannot express it.

## Acceptance

- A service, agent or frontend workload accepts `node.apart: [<class>]`: two workloads that name a common class never run on one node. The class is a plain name, not a Kubernetes label.
- The check refuses a malformed class (`unknown_value`). It warns when the scope or pool of a class has fewer nodes than the class has instances, where the architecture states a node count.
- `generate kubernetes` writes a label per class on the pod template and a required pod anti-affinity on the host name against that label. The label key is cloudspec's own, under its prefix.
- `translate kubernetes` reads a required pod anti-affinity whose selector matches pods of other workloads back to `node.apart`, with the label value as the class (round trip).
- systemd and weft ignore `node.apart` for a single-host scope, and record it as a loss in the coverage.
