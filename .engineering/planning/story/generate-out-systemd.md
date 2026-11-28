---
format: aep.planning-md/3
id: story:generate-out-systemd
kind: story
status: draft
title: Generate systemd units
relations:
- decomposes: epic:translation
revision: 1
---
## Epic

Decomposes `epic:translation`: a systemd unit generator (consumer gap 12, relayed 2026-11-28; named in README).

## Context

- A host daemon (story workload-process-daemon) on a placed scope (story scope-placement) has a natural target in systemd user or system units.

## Acceptance

- `cloudspec generate systemd --from <arch> --out <dir>` writes one `.service` per `process` workload (user or system per `run_as`), `ExecReload` for `upgrade: reload`, sockets as `.socket` units for unix ports, equal to golden files; every construct without a systemd form is refused by name in coverage.
