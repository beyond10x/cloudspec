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

Pack `core`, version 1, [`contracts/core/queue.yaml`](https://example.org/demo/tree/main/contracts/core/queue.yaml).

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

### Guarantees

| setting | values, weakest first |
|---|---|
| `delivery` | `at_most_once`, `at_least_once` |

### KPIs

| KPI | event | measure | unit |
|---|---|---|---|
| `queue.backlog_depth` | `enqueue` | gauge | messages |

