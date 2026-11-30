---
format: aep.planning-md/3
id: story:observability-in-architecture
kind: story
status: archived
title: Telemetry sinks, signals and policies in an architecture
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 2
transitions:
- {from: "draft", to: "archived", at: "2026-11-30T13:30:44Z", actor: "human:operator", revision: 2}
---
## Epic

Decomposes `epic:building-blocks`.

## Context

- The production-stack consumer, 2026-11-28 at 721d24d, after moving its external hosts to service instances, endpoints and a telemetry sink (0 actors left); every document passes the check.
- Gap K1: the format table has no block of layer 6 observability (`blocks/6-platform/observability.yaml`); a telemetry sink passes only as an external part, and its signals and a telemetry policy cannot be written.

## Acceptance

- Block `observability` with kinds `telemetry_sink` and `telemetry_policy` in the format table, each field citing its declaration in `blocks/6-platform/observability.yaml`; a policy names the parts or groups it covers by `in`-path and the sink it sends to.
- Links from a part to a sink carry the signals (`logs`, `metrics`, `traces`); the check refuses a signal the sink does not accept (name the rule).
- `generate kubernetes` lists sinks and policies as mapped with loss until a target form is chosen; a broken fixture per new rule.
