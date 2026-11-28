---
format: aep.planning-md/3
id: story:contract-secret-store
kind: story
status: draft
title: Contract secret_store
relations:
- decomposes: epic:service-contracts
- serves: vision:cloudspec
revision: 1
---
## Epic

Decomposes `epic:service-contracts`.

## Context

- A production-stack consumer mapped its rendered stack into cloudspec on 2026-11-28 (design agreed; vendor-free lower layers; every kind the stack uses gets a primitive). Its per-kind table with counts stays in its private repository.
- Gap G14: a `secret_store` contract (read a secret by path, lease, rotate), which a self-hosted engine workload may realize (`story:engine-workload-realizes-contract`).

## Acceptance

- `docs/layers.md` lists `secret_store` in layer 1 with operations read, lease, renew, rotate, refusals by name (`secret_unknown`, `lease_expired`, `right_missing`), guarantees and KPIs; the blocks declare it and `ess specify validate` exits 0.
- A workload `need` on `secret_store` validates in the architecture check, and an engine workload may declare `realizes: {contract: secret_store}`.
