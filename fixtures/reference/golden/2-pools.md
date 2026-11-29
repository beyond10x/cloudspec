---
title: "2. Pools blocks"
sidebar_label: "2. Pools blocks"
sidebar_position: 3
slug: "/blocks/2-pools"
lede: "The blocks of layer 2, generated from blocks/2-pools/ by cloudspec reference; the layer and what it may depend on are in the stack of the architecture format."
source: "blocks/2-pools/"
source_url: "https://example.org/demo/tree/main/blocks/2-pools"
---

# 2. Pools blocks

## Pools

`demo.pools` in [`blocks/2-pools/pools.yaml`](https://example.org/demo/tree/main/blocks/2-pools/pools.yaml).

Node pools: machines of one processor kind that a scope may lease.

### Kinds

A part of an architecture names this block with `kind:`.

| kind | what |
|---|---|
| `node_pool` | a pool of the target; a scope names it by placement.pool |

| field | kinds | declared by | what |
|---|---|---|---|
| `arch` | `node_pool` | `Pool.arch` | values `amd64`, `arm64`; the processor of every node \| one of two |
| `lease` | `node_pool` | not in blocks/ | {max_hours: &lt;n&gt;}; not in blocks/ |

### Entities

#### `pools.Pool`

A pool of nodes of one processor kind.

| field | type |
|---|---|
| `pool_id` (identity) | `shared.PoolId` |
| `name` | `string` |
| `arch` | `pools.Arch` |
| `zones` | `[string]` |
| `lease` | `pools.Lease?` |

| state | what |
|---|---|
| `Active` (initial) |  |
| `Retired` (terminal) |  |

| move | from | to |
|---|---|---|
| `retire` | `Active` | `Retired` |

### Commands

| command | name | actors | input | outcomes |
|---|---|---|---|---|
| `CreatePool` | Create a pool | Operator | `name`: `string`, `arch`: `pools.Arch`, `zones`: `[string]` | `name-taken`: refused, `pools.NameTaken`; `created`: emits `pools.PoolCreated` |
| `RetirePool` | Retire a pool | Operator | `pool_id`: `shared.PoolId` | `no-such-pool`: refused, `pools.NotFound`; `retired`: emits `pools.PoolRetired` |

### Events

| event | fields |
|---|---|
| `PoolCreated` | `pool_id`: `shared.PoolId`, `name`: `string` |
| `PoolRetired` | `pool_id`: `shared.PoolId` |

### Types

| type | definition |
|---|---|
| `pools.Arch` | enum: `Amd64`, `Arm64` |
| `pools.Lease` | struct: `max_hours`: `integer`, `renew`: `boolean?` |

### Views

| view | what |
|---|---|
| `Pools` | Every pool. |

