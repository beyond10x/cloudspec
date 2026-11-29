---
title: "Building blocks"
sidebar_label: "Building blocks"
sidebar_position: 0
slug: "/blocks"
lede: "Every block of blocks/ and every contract of contracts/, one page per layer, generated from the compiled blocks."
---

# Building blocks

One page per layer of the stack: each block of `blocks/` with the kinds a part of an architecture names it by, its entities with their fields and lifecycles, its commands with the actors that may run them and their outcomes, its events, types and views; each contract of `contracts/` (layer 1) with its operations, guarantees and KPIs. `task site` generates these pages with `cloudspec reference` from the compiled blocks (`ess specify compile`), the contract documents and `crates/cloudspec/format/format.json`, so they never disagree with `blocks/`.

| layer | blocks |
|---|---|
| [0. Base blocks](0-base.md) | [Shared](0-base.md#shared) |
| [1. Contracts blocks](1-contracts.md) | [`queue`](1-contracts.md#queue) |
| [2. Pools blocks](2-pools.md) | [Pools](2-pools.md#pools) |
| [13. Actors blocks](13-actors.md) | [Actors](13-actors.md#actors) |

## Kinds

The block of each kind a part of an architecture names.

| kind | block |
|---|---|
| `human` | [Actors](13-actors.md#actors), layer 13 |
| `node_pool` | [Pools](2-pools.md#pools), layer 2 |
| `queue` | [`queue`](1-contracts.md#queue), layer 1 |
