---
title: "13. Actors blocks"
sidebar_label: "13. Actors blocks"
sidebar_position: 4
slug: "/blocks/13-actors"
lede: "The blocks of layer 13, generated from blocks/13-actors/ by cloudspec reference; the layer and what it may depend on are in the stack of the architecture format."
source: "blocks/13-actors/"
source_url: "https://example.org/demo/tree/main/blocks/13-actors"
---

# 13. Actors blocks

## Actors

`demo.actors` in [`blocks/13-actors/actors.yaml`](https://example.org/demo/tree/main/blocks/13-actors/actors.yaml).

The operator, who runs the pools.

### Kinds

A part of an architecture names this block with `kind:`.

| kind | what |
|---|---|
| `human` | a person outside the architecture that calls in |

### Actors

| actor | wire name | may run and read |
|---|---|---|
| Operator | `operator` | `CreatePool`, `RetirePool`, `Pools` |

