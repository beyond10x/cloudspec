---
format: aep.planning-md/3
id: story:sim-cross-scope-writes
kind: story
status: draft
title: cloudspec-sim finds a command that writes another scope's row
relations:
- decomposes: epic:simulation-and-search
- serves: vision:cloudspec
revision: 2
---
## Epic

Decomposes `epic:simulation-and-search`. Adopted from weft's draft `story:sim-cross-account-writes`
(weft 6798e7d). Under D1 A the owner of a row is a scope, so the check is generic. weft's example
maps an account to a scope.

## Context

- In weft, two commands let a caller of one account write another account's row by its id (fixed
  in weft PR 21). The simulator did not find it: its isolation check reads placement views only,
  and exploration copies the caller's owner from the command's input.
- In cloudspec every owned entity carries `scope_id`, and guards compare `caller.scope_id`
  (`docs/boundary.md` § Moved).

## Scope

- `crates/cloudspec-sim/src/simulate.rs`, `src/explore.rs`, `tests/main.rs`.

## Acceptance

1. An invariant fails when an accepted command writes or moves a row whose `scope_id` differs from
   the caller's. Its count is the KPI `cross_scope_writes`.
2. Exploration sends commands as a caller of another scope than the one the input names, on every
   command an actor with `scope_id` may run.
3. On a fixture copy of a block with one guard removed, a run finds the cross-scope write.
4. On `blocks/`, a run names each command that still lacks a scope guard, or the report says why a
   command is not reached.
