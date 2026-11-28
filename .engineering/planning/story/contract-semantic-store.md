---
format: aep.planning-md/3
id: story:contract-semantic-store
kind: story
status: draft
title: 'The semantic store contract: nearest k with a filter, embedding route, index lag'
relations:
- serves: vision:cloudspec
- decomposes: epic:service-contracts
- depends_on: story:kpis-catalogue
scope:
- confidence: inferred
  path: blocks/0-protocols/shared.yaml
- confidence: inferred
  path: blocks/1-contracts/semantic_store.yaml
- confidence: inferred
  path: blocks/ess-inputs.yaml
- confidence: inferred
  path: blocks/system.yaml
revision: 2
---
## Epic

Decomposes `epic:service-contracts`: the contract agenticspec's store kind `semantic` maps onto
(D6 A).

## Context

`docs/layers.md` § 1, row `semantic_store`: put an item (vector supplied, or made over the store's
model route), nearest k to a vector or a text with a filter over the payload, delete; guarantees
one vector dimension and one embedding route per store, a put visible to queries within a declared
lag, a store that makes vectors has a model route; KPIs in `kpis/catalogue.yaml`, among them recall
at k against an exact search.

## Scope

- `blocks/1-contracts/semantic_store.yaml`; identifiers and value types in
  `blocks/0-protocols/shared.yaml`; the domain in `blocks/system.yaml` and `blocks/ess-inputs.yaml`
  (shared by every block story; such stories merge one after another).
- The model route is a value (a name) here; the gateway or model block it will name is above layer
  1 and holds the identifier of the store instead (`docs/layers.md`, edge turned around).

## Acceptance

- Given `blocks/` at this story's commit, `ess specify validate --path blocks --strict-requires`
  exits 0, and `ess specify compile --path blocks --format json` lists `cloud.semantic_store` with
  its three operations, its events, the settings for dimension, embedding route and index lag, and
  the refusal of a text query on a store without a model route and of a vector of another
  dimension, by name, where before none existed.
- Given `kpis/catalogue.yaml`, `task check:kpis` exits 0 with the `semantic_store` rows checked
  against the events the block now declares.
