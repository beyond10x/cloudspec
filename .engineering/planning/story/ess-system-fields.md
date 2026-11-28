---
format: aep.planning-md/3
id: story:ess-system-fields
kind: story
status: implemented
title: ess_system carries replicas, secrets, scale and configuration; public endpoints name a certificate
relations:
- decomposes: epic:runtimes
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T21:45:19Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T21:45:19Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T21:45:19Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:runtimes`: an `ess_system` workload carries replicas, secrets, scale and configuration, and a public endpoint names its certificate.

## Context

- A catalogue-translating consumer (request C7, 2026-11-28, cloudspec 4e37d13): its translation writes on `ess_system` `configuration` (name, type, required, the product's value), `secrets` by name, `replicas` and `scale` (max, signal, target), and on public endpoints `certificate: entry-point`; cloudspec answers `unknown_field` for each.

## Acceptance

- `ess_system` accepts `replicas`, `secrets` and `scale` with the same form and blocks fields as a `service` (`cloud.workloads.Service.replicas`, `cloud.secrets.Secret.name`, `cloud.workloads.Service.scale_rule`).
- `ess_system` accepts `configuration: [{name, type, required, value?}]`: `name` unique, `type` one of a stated list, `value` of that type and absent or allowed when `required`; a secret value is refused (secrets go through `secrets`). Each fault is refused by name; blocks/ and the format table follow.
- A public endpoint accepts `certificate` (`entry-point`, or a certificate name) where `certificate_missing` reads it, so the check with `--binding` and admission see the same field.
- docs/layers.md says where each field lives and why; tests for each.
