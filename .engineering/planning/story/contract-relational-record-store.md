---
format: aep.planning-md/3
id: story:contract-relational-record-store
kind: story
status: draft
title: 'The relational record store contract: revisions, query, durability and consistency'
relations:
- serves: vision:cloudspec
- decomposes: epic:service-contracts
- depends_on: story:kpis-catalogue
scope:
- confidence: inferred
  path: blocks/0-protocols/shared.yaml
- confidence: inferred
  path: blocks/1-contracts/record_store.yaml
- confidence: inferred
  path: blocks/ess-inputs.yaml
- confidence: inferred
  path: blocks/system.yaml
revision: 2
---
## Epic

Decomposes `epic:service-contracts`: the general database, the contract agenticspec's store kind
`record` maps onto (D6 A).

## Context

`docs/layers.md` § 1, row `record_store`: put (a new revision), get by key, query by a predicate
over fields with order and limit, delete (a tombstone; an unexpired record needs approval),
expire; the events `RecordPut`, `RecordSuperseded`, `RecordExpired`, `RecordDeleted`; guarantees
durability (declared level), revisions per key strictly increasing, consistency (declared,
`strong` or `eventual` with a bound); KPIs in `kpis/catalogue.yaml`.

## Scope

- `blocks/1-contracts/record_store.yaml`; identifiers and value types in
  `blocks/0-protocols/shared.yaml`; the domain in `blocks/system.yaml` and `blocks/ess-inputs.yaml`
  (shared by every block story; such stories merge one after another).

## Acceptance

- Given `blocks/` at this story's commit, `ess specify validate --path blocks --strict-requires`
  exits 0, and `ess specify compile --path blocks --format json` lists `cloud.record_store` with the
  five operations, the four events, the settings for durability and consistency, the lifecycle
  `Present`, `Superseded`, `Expired`, `Deleted`, and the refusal of a delete of an unexpired record
  without approval, where before none existed.
- Given `kpis/catalogue.yaml`, `task check:kpis` exits 0 with the `record_store` rows checked
  against the events the block now declares.
