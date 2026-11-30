---
title: "1. Contracts blocks"
sidebar_label: "1. Contracts blocks"
sidebar_position: 2
slug: "/blocks/1-contracts"
lede: "The contracts of the packs of contracts/ of layer 1, generated from contracts/ by cloudspec reference; the layer and what it may depend on are in the stack of the architecture format."
source: "contracts/"
source_url: "https://example.org/demo/tree/main/contracts"
---

# 1. Contracts blocks

## `queue`

Pack `core`, version 1, written as `cloudspec-contract/1` in [`contracts/core/queue.yaml`](https://example.org/demo/tree/main/contracts/core/queue.yaml).

A queue hands each message to one of its consumers.

### Kinds

A part of an architecture names this block with `kind:`.

| kind | what |
|---|---|
| `queue` | contract of layer 1; not in blocks/ |

| field | kinds | declared by | what |
|---|---|---|---|
| `retention` | `queue` | not in blocks/ | how long a message is kept |

### Operations

| operation | what | refusals | events |
|---|---|---|---|
| `enqueue` | add a message |  | `enqueued` |
| `receive` | take a message, invisible to others for a declared time | `empty` |  |

### Refusals

The refusals a player answers by name: `empty`.

### Guarantees

| setting | values, weakest first |
|---|---|
| `delivery` | `at_most_once`, `at_least_once` |

### KPIs

| KPI | event | measure | unit |
|---|---|---|---|
| `queue.backlog_depth` | `enqueue` | gauge | messages |

## `runner`

Pack `core`, version 2, written as `cloudspec-contract/1` in [`contracts/core/runner.yaml`](https://example.org/demo/tree/main/contracts/core/runner.yaml).

A runner runs one job at a time; it answers its health paths without a caller and every other call only from a trusted caller.

### Operations

| operation | what | refusals | events |
|---|---|---|---|
| `start` | start one job | `busy` |  |

### Refusals

The refusals a player answers by name: `busy`.

### Probes

A player answers each check on its path without a caller.

| check | path |
|---|---|
| `alive` | `/healthz` |
| `startup` | `/started` |

### Trusted caller

A player accepts every other call only from a trusted caller, by this protocol; the binding names the caller header and the secret header.

| field | what |
|---|---|
| `caller` | required `subject`; optional `scope`, `level`. The caller header holds one JSON object with subject and, when present, scope and level, for example {"subject": "demo.Clerk", "scope": "s-1"}. |
| `secret` | The secret header holds the shared key of the runner and its gateway. |
| `refusal` | status 401: A call without both headers is refused and changes nothing. |
| `proxy` | The gateway in front of the runner strips both headers from each client request and sets them itself. |

### Events

A player delivers the events it publishes by this protocol; the binding names the consumers and the events.

| field | what |
|---|---|
| `request` | The runner POSTs each event of a finished job to the URL of its consumer. |
| `body` | members `job`, `status`. The body is one JSON object with job and status, for example {"job": "j-1", "status": "done"}. |
| `success` | Any 2xx status is success. |
| `retry` | A failed delivery is retried until it succeeds, in order. |
| `delivery` | At least once. |
| `state` | Delivery needs the runner's state to be durable. |

### State

A player keeps durable state by this protocol; the binding names the state directory.

| field | what |
|---|---|
| `directory` | Given a state directory, the runner keeps its jobs there across a restart. |
| `one_runtime` | One runner per directory; a second one started on it is refused. |
| `components` | Which jobs are durable is the runner's configuration. |

