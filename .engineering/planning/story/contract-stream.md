---
format: aep.planning-md/3
id: story:contract-stream
kind: story
status: draft
title: 'The stream contract: an ordered, replayable log with consumer offsets, order per partition key, at-least-once to a consumer group'
relations:
- decomposes: epic:service-contracts
- serves: vision:cloudspec
- depends_on: story:kpis-catalogue
scope:
- confidence: inferred
  path: blocks/0-protocols/shared.yaml
- confidence: inferred
  path: blocks/1-contracts/stream.yaml
- confidence: inferred
  path: blocks/ess-inputs.yaml
- confidence: inferred
  path: blocks/system.yaml
- confidence: inferred
  path: kpis/catalogue.yaml
revision: 2
---
## Epic

Decomposes `epic:service-contracts`: the stream, an ordered and replayable log with consumer
offsets, a contract of its own beside `queue` and `pubsub`. It answers the epic's open question
whether a log with replay is a mode of `queue`: it is not, because a read neither removes a record
nor delivers it once per subscriber.

## Context

- `docs/layers.md` § 1, § Stream and model endpoint, row `stream`: append under a partition key,
  read from an offset, commit a consumer group's offset, expire past retention; guarantees order
  per partition key, replay within retention for any number of consumer groups, `at_least_once`
  delivery to a consumer group, retention (duration, size or `forever`), durability; refusals
  `offset_expired`, `offset_beyond_end`, `stream_unknown`; KPIs appends and bytes per second,
  append latency p99, append-to-read latency p99, consumer lag per group, failure rate, records
  lost within retention (gate, 0).
- A consumer (the planning of a multi-tenant product) needs it as a managed service, and its
  `publish` and `event` workload ports meet through one `stream` need (`docs/layers.md` § 5
  Workload ports). The guarantee values are declared in order, weakest first, so a contract need
  can set a floor on them (`story:contract-needs`).

## Scope

- `blocks/1-contracts/stream.yaml`; identifiers and value types in
  `blocks/0-protocols/shared.yaml`; the domain in `blocks/system.yaml` and `blocks/ess-inputs.yaml`
  (shared by every block story; such stories merge one after another).
- The `stream` rows of `kpis/catalogue.yaml`.

## Acceptance

- Given `blocks/` at this story's commit, `ess specify validate --path blocks --strict-requires`
  exits 0, and `ess specify compile --path blocks --format json` lists `cloud.stream` with its four
  operations, its events (appended, read, offset committed, expired), the settings for retention
  and durability with their values in order, and the refusals `offset_expired`,
  `offset_beyond_end` and `stream_unknown` by name, where before none existed.
- A scenario that appends three records under one key and two under another, then reads with two
  consumer groups from offset 0, yields each key's records in append order to both groups; a group
  that commits offset 2 and reads again after a restart reads from offset 2.
- A scenario that reads below the start of retention is refused with `offset_expired`.
- Given `kpis/catalogue.yaml`, `task check:kpis` exits 0 with the `stream` rows checked against the
  events the block now declares.
- The test step stays within 60 s per test and 120 s for the step; a pool job over 10 minutes is
  killed.
