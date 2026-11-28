---
format: aep.planning-md/3
id: story:contracts-outside-services
kind: story
status: draft
title: Contracts for an outside SIP trunk and an outside HTTP API
relations:
- decomposes: epic:service-contracts
- serves: vision:cloudspec
revision: 1
---
## Epic

Decomposes `epic:service-contracts`.

## Context

- The production-stack consumer, 2026-11-28 at 721d24d, after moving its external hosts to service instances, endpoints and a telemetry sink (0 actors left); every document passes the check.
- Gap K4: layer 1 has no contract for an outside SIP trunk (carrier) or a generic outside HTTP API, so workloads link straight to the external service instance; stores are reached through needs.

## Acceptance

- Contract documents `sip_trunk` (operations: register, invite, receive; guarantees: transport, codecs, channels) and `http_api` (operations by method and path, auth kind, rate limit) in `contracts/core`; `sip_outbound_proxy` is checked first and reused if it covers a trunk (decision recorded).
- A need on each resolves to an external service instance part; the check applies the floors; a neutral fixture links two workloads to each through needs.
