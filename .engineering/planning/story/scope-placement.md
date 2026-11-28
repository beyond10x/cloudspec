---
format: aep.planning-md/3
id: story:scope-placement
kind: story
status: draft
title: 'A scope''s placement constraint: a host or a leased pool'
relations:
- decomposes: epic:building-blocks
revision: 1
---
## Epic

Decomposes `epic:building-blocks`: where a scope runs, declared at design time (consumer gap 6, relayed 2026-11-28).

## Context

- Node, NodePool and Zone exist in `blocks/2-infrastructure`, but a scope in `cloudspec-architecture/1` cannot name one. A consumer needs a scope on a given host, and a scope on a leased cloud machine with a lease end.
- Under D7 A the placement decision is a run-time record of the runtime; what cloudspec declares is the constraint: `placement: {host: <name>} | {pool: <name>, lease: {max_hours}}`. The runtime decides within it.

## Acceptance

- The blocks declare a scope placement constraint; `ess specify validate` exits 0.
- The architecture check accepts a scope with `placement: {host: workstation}` and one with `placement: {pool: build, lease: {max_hours: 8}}`, and refuses a placement naming both host and pool (`placement_form`).
- `generate kubernetes` maps a host placement to a node selector with loss noted, and a pool to a node affinity; golden files.
