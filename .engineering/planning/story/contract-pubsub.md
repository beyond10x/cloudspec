---
format: aep.planning-md/3
id: story:contract-pubsub
kind: story
status: draft
title: 'The pub/sub contract: fan-out to every subscriber, delivery, order, retention for late subscribers'
relations:
- serves: vision:cloudspec
- decomposes: epic:service-contracts
- depends_on: story:kpis-catalogue
scope:
- confidence: inferred
  path: blocks/0-protocols/shared.yaml
- confidence: inferred
  path: blocks/1-contracts/pubsub.yaml
- confidence: inferred
  path: blocks/ess-inputs.yaml
- confidence: inferred
  path: blocks/system.yaml
- confidence: inferred
  path: kpis/catalogue.yaml
revision: 2
---
## Epic

Decomposes `epic:service-contracts`: publish and subscribe, the fan-out contract beside `queue`.
A fan-out event channel of agenticspec maps onto it (D6 A); a channel with one receiver stays on
`queue`.

## Context

`docs/layers.md` § 1, § Queue and pub/sub, row `pubsub`: publish to a topic, subscribe,
unsubscribe; every message goes to every subscriber of its topic, never to one of competing
consumers; guarantees delivery (`at_most_once`, `at_least_once`), order (`none`, `per_key`),
retention for late subscribers (`none` or a duration), durability of subscriptions; KPIs in
`kpis/catalogue.yaml`: publishes and deliveries per second, fan-out latency p99, undelivered
messages per subscriber, subscriber lag. The guarantee values are declared in order, weakest first,
so a contract need can set a floor on them (`story:contract-needs`).

## Scope

- `blocks/1-contracts/pubsub.yaml`; identifiers and value types in
  `blocks/0-protocols/shared.yaml`; the domain in `blocks/system.yaml` and `blocks/ess-inputs.yaml`
  (shared by every block story; such stories merge one after another).
- The `pubsub` rows of `kpis/catalogue.yaml`.

## Acceptance

- Given `blocks/` at this story's commit, `ess specify validate --path blocks --strict-requires`
  exits 0, and `ess specify compile --path blocks --format json` lists `cloud.pubsub` with its
  three operations, its events (published, subscribed, unsubscribed, delivered, expired), the
  settings for delivery, order, retention and subscription durability with their values in order,
  and the refusal of a publish to a topic that does not exist and of an unsubscribe of a
  subscription that does not exist, by name, where before none existed.
- `cloud.pubsub` declares no acknowledgement shared between subscribers and no receive by one of
  several consumers: a scenario with two subscribers on one topic and one publish yields one
  delivered event per subscriber.
- Given `kpis/catalogue.yaml`, `task check:kpis` exits 0 with the `pubsub` rows checked against
  the events the block now declares.
