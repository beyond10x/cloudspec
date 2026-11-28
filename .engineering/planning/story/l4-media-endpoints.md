---
format: aep.planning-md/3
id: story:l4-media-endpoints
kind: story
status: implemented
title: UDP, SIP on one port, port ranges, own load balancer, host network as a need
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T15:41:56Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-28T15:41:56Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-28T15:41:57Z", actor: "human:operator", revision: 5, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:building-blocks`.

## Context

- A consumer mapped a rendered production stack (518 objects, 342 of them custom resources) into cloudspec on 2026-11-28 and found generic-block gaps. The owner's rule: the lower layers are vendor-free; a Kubernetes or vendor kind is only translator input or a binding. Design agreed with the consumer on 2026-11-28. Fixtures are synthetic and neutral; the consumer keeps its real render as a private acceptance test.
- Gap G3: 12 UDP ports, SIP on UDP and TCP on one port, a TURN endpoint on its own load balancer, RTP port ranges, 7 workloads that need the host network for media. Host network becomes a placement need the binding grants, not a translator refusal.

## Acceptance

- A port accepts `{udp: n}`, `{tcp_udp: n}` under one name and `{udp_range: [a, b]}`; an endpoint accepts `layer: l4` and `dedicated: true` (its own load balancer; a Service of type LoadBalancer maps to it).
- A workload accepts the need `network: host`; admission refuses it with `host_network_ungranted` unless the binding grants it.
- `generate kubernetes` writes UDP Service ports, a dedicated LoadBalancer Service, and hostNetwork only when granted; golden files.
- A journey (story:journeys-single-point-of-failure) can enter across an L4 border endpoint over UDP or a port range, and through a workload on the host network, so a call path over SIP and RTP is checked for single points of failure like an HTTP path; a test holds a journey actor -> L4 endpoint (udp) -> host-network workload -> media workload.
- `translate kubernetes` reads UDP ports, port ranges, a LoadBalancer Service and hostNetwork back (round trip).

## Priority (production-stack consumer, 2026-11-28)

First after translate kubernetes round 1, before story:workload-node-separation: without the inbound call journey, the single-point-of-failure check misses the telephony subsystem (11 to 14 workloads per environment).
