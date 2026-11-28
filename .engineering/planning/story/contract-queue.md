---
format: aep.planning-md/3
id: story:contract-queue
kind: story
status: draft
title: 'The queue contract: delivery, order, visibility, dead letters, retention'
relations:
- serves: vision:cloudspec
- decomposes: epic:service-contracts
- depends_on: story:kpis-catalogue
scope:
- confidence: inferred
  path: blocks/0-protocols/shared.yaml
- confidence: inferred
  path: blocks/1-contracts/queue.yaml
- confidence: inferred
  path: blocks/ess-inputs.yaml
- confidence: inferred
  path: blocks/system.yaml
revision: 2
---
## Epic

Decomposes `epic:service-contracts`: the queue, the contract agenticspec's explicit event channel
maps onto (D6 A).

## Context

`docs/layers.md` § 1, § Queue: enqueue, receive, acknowledge, reject (back to the queue or to a
dead-letter queue), expire; guarantees delivery (`at_most_once`, `at_least_once`), order (`none`,
`per_key`, `total`), invisibility after receive for a declared time, a dead-letter queue after a
declared number of deliveries, retention; KPIs in `kpis/catalogue.yaml`, among them lost messages
as a gate under `at_least_once`.

## Scope

- `blocks/1-contracts/queue.yaml`; identifiers and value types in `blocks/0-protocols/shared.yaml`;
  the domain in `blocks/system.yaml` and `blocks/ess-inputs.yaml` (shared by every block story;
  such stories merge one after another).

## Acceptance

- Given `blocks/` at this story's commit, `ess specify validate --path blocks --strict-requires`
  exits 0, and `ess specify compile --path blocks --format json` lists `cloud.queue` with the five
  operations, its events (enqueued, delivered, acknowledged, rejected, dead-lettered, expired), the
  settings for delivery, order, visibility, maximum deliveries and retention, and the refusal of an
  acknowledgement of a message that is not in flight, by name, where before none existed.
- Given `kpis/catalogue.yaml`, `task check:kpis` exits 0 with the `queue` rows checked against the
  events the block now declares.
