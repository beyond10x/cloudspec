---
format: aep.planning-md/3
id: story:node-address-endpoint
kind: story
status: implemented
title: A host-network part reached at its node address is on the border
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T19:13:41Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T19:13:41Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T19:13:41Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:building-blocks`: a host-network part that callers reach at its node's address is on the border, so a journey through it chains.

## Context

- The production-stack consumer, 2026-11-28 (gap N13): only Ingress and LoadBalancer put a part on the border. A signalling workload on the host network, reached by outside callers at its node's address on `tcp_udp` 5060, never gets there, so the inbound call journey cannot chain even with `network: host` read.

## Acceptance

- An endpoint accepts `kind: node_address` (with `layer: l4`): callers reach the linked host-network workload at the address of the node it runs on; the check refuses it on a workload without `network: host` (`node_address_without_host_network`, broken file).
- A journey may enter through such an endpoint; the single-point-of-failure rule judges the workload's nodes as its failure domain.
- `generate kubernetes` writes no object for it (the host port is the pod's own) and records it as mapped; `translate kubernetes` reads a host-network pod serving a port that no Service fronts as such an endpoint on the border.
- Tests for each line, including the journey actor -> node_address endpoint -> host-network signalling workload -> media workload.
