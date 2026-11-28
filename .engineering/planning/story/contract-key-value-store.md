---
format: aep.planning-md/3
id: story:contract-key-value-store
kind: story
status: draft
title: 'The key-value store contract: compare-and-set, prefix scan, expiry per key'
relations:
- serves: vision:cloudspec
- decomposes: epic:service-contracts
- depends_on: story:kpis-catalogue
scope:
- confidence: inferred
  path: blocks/0-protocols/shared.yaml
- confidence: inferred
  path: blocks/1-contracts/key_value_store.yaml
- confidence: inferred
  path: blocks/ess-inputs.yaml
- confidence: inferred
  path: blocks/system.yaml
revision: 2
---
## Epic

Decomposes `epic:service-contracts`: the contract agenticspec's store kind `key_value` maps onto
(D6 A), and the contract a cache plays with durability `none`.

## Context

`docs/layers.md` § 1, row `key_value_store`: put, get, delete, compare-and-set, scan by key prefix,
expiry per key; guarantees compare-and-set atomic per key, no key returned after its expiry,
durability declared; KPIs in `kpis/catalogue.yaml`.

## Scope

- `blocks/1-contracts/key_value_store.yaml`; identifiers and value types in
  `blocks/0-protocols/shared.yaml`; the domain in `blocks/system.yaml` and `blocks/ess-inputs.yaml`
  (shared by every block story; such stories merge one after another).

## Acceptance

- Given `blocks/` at this story's commit, `ess specify validate --path blocks --strict-requires`
  exits 0, and `ess specify compile --path blocks --format json` lists `cloud.key_value_store` with
  the six operations, its events, the durability setting with the value `none` allowed, and the
  refusal of a compare-and-set whose expected value differs, by name, where before none existed.
- Given `kpis/catalogue.yaml`, `task check:kpis` exits 0 with the `key_value_store` rows checked
  against the events the block now declares.
