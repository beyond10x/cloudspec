---
format: aep.planning-md/3
id: story:host-path-volume
kind: story
status: active
title: A host directory mounted at its own path
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T09:56:27Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T09:56:27Z", actor: "human:operator", revision: 3}
---
## Epic

Decomposes `epic:building-blocks`: a host directory mounted at its own path (consumer gap 7, relayed 2026-11-28).

## Context

- The translator knows `HostPath` (`blocks/11-translation/deployments.yaml`); the architecture form does not. A build daemon reads the operating user's checkouts at the same path on every node.

## Acceptance

- A workload claim `volumes: [{host_path: <abs>, mount: same | <abs>, mode: ro|rw}]` validates in the blocks and in the architecture check; a relative path is refused (`host_path_relative`).
- `generate kubernetes` writes a `hostPath` volume, mapped with loss ("node-local data").
