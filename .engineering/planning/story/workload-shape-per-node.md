---
format: aep.planning-md/3
id: story:workload-shape-per-node
kind: story
status: archived
title: 'Workload shape per_node: one instance per node of a pool'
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

- A production-stack consumer mapped its rendered stack into cloudspec on 2026-11-28 (design agreed; vendor-free lower layers; every kind the stack uses gets a primitive). Its per-kind table with counts stays in its private repository.
- Gap G12: one instance on each node of the scope's pool (for example a capture agent on the host network). Named `per_node`, not `daemon`: the existing shape `daemon` is a long-lived host process.

## Acceptance

- A workload accepts `shape: per_node`; the check refuses it without a scope placed on a pool or with `replicas`.
- `generate kubernetes` writes a DaemonSet with the pool's node affinity; `translate kubernetes` maps a DaemonSet to it; golden files.
