---
format: aep.planning-md/3
id: story:link-protocols-extended
kind: story
status: draft
title: Link protocols for signalling, sockets and brokers
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 2
---
## Epic

Decomposes `epic:building-blocks`.

## Context

- A production-stack consumer checked its first architecture (68 parts, 83 links) with cloudspec main 9aa52c3 on 2026-11-28; coverage of its 518 objects: 64 mapped, 143 mapped with loss, 311 left out.
- Gap N7: the link protocol list is http, grpc, tcp, udp, ssh (plus a2a, schedule kept as extras); it cannot name sip, websocket or a broker, cache or database protocol; 30 of 83 links. Layer 0 is meant to hold the protocol blocks (review-result:design-review-blocks-1, finding 1).

## Acceptance

- LinkProtocol gains websocket, sip, rtp, amqp, mqtt, and the wire protocols of the common key-value, relational, document, log and messaging engines (named neutrally), and the extras a2a and schedule are declared; each value is a standard wire protocol, not a product.
- The check accepts each; `generate kubernetes` maps each to the port protocol it needs (TCP or UDP; sip on both when declared so).
