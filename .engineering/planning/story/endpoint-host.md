---
format: aep.planning-md/3
id: story:endpoint-host
kind: story
status: implemented
title: An endpoint names its host
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T15:27:38Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T15:27:38Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T15:27:38Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:building-blocks`.

## Context

- The production-stack consumer, 2026-11-28 at 721d24d, after moving its external hosts to service instances, endpoints and a telemetry sink (0 actors left); every document passes the check.
- Gap K2: `cloud.edge.Endpoint.host` is declared in `blocks/` but not in the format table, so an endpoint's host can only be its part name.

## Acceptance

- An endpoint part accepts `host: <dns name>` (format table citing `cloud.edge.Endpoint.host`); the check refuses a host that is not a DNS name and two endpoints on one host and path (name the rules).
- `generate kubernetes` writes the host into the Ingress rule (the part name stays the default); a fixture shows both.
