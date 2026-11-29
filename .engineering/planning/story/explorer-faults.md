---
format: aep.planning-md/3
id: story:explorer-faults
kind: story
status: draft
title: 'The named faults in the specification explorer: zone loss, partition, outage, abort, latency'
relations:
- decomposes: epic:resilience-and-networking
- serves: vision:cloudspec
- depends_on: story:fault-experiments
scope:
- confidence: inferred
  path: crates/cloudspec-sim/src/experiment.rs
- confidence: inferred
  path: crates/cloudspec-sim/src/simulate.rs
- confidence: inferred
  path: crates/cloudspec-sim/tests/experiments
- confidence: inferred
  path: crates/cloudspec-sim/tests/main.rs
- confidence: inferred
  path: docs/layers.md
revision: 3
---
## Epic

Decomposes `epic:resilience-and-networking` (scope: fault injection, "the same faults in
`cloudspec simulate` and in the specification explorer"). The third of three fault stories, after
`story:fault-experiments`.

## Context

- The specification explorer (`crates/cloudspec-sim`) runs an experiment file
  (`cloudspec-sim-experiment/1`) on the interpreted ESS model, tick by tick. Its faults are
  `duplicate`, `drop`, `node_loss` and `clock` (`crates/cloudspec-sim/src/experiment.rs:149`,
  dispatched in `crates/cloudspec-sim/src/simulate.rs`); another kind is an error with no rule
  name. Its examples are under `crates/cloudspec-sim/tests/experiments/`.
- `story:fault-experiments` declares the fault vocabulary of the epic in
  `cloud.experiment.FaultKind` (`blocks/12-evaluation/experiment.yaml`).

## Layer

No new block. The explorer reads the names of `cloud.experiment.FaultKind` (layer 12); it is a
tool outside the blocks, which no block names (`docs/layers.md` § The stack, "Outside the
blocks"). The layer rule is untouched.

## Construct

The explorer experiment accepts, beside its own `duplicate`, `drop` and `clock`, the kinds of
`cloud.experiment.FaultKind` its model can express, under the same names:

| kind | in the explorer |
|---|---|
| `node_loss` | as today: the nodes of `silence` go silent from the tick on |
| `zone_loss` | `zone: <name>`: every node whose row names that zone goes silent, as `node_loss` |
| `partition` | `silence` and `peers`, two sets of nodes: for `ticks` no command of `silent_actor` naming a node of one set is delivered to the other side, then the partition heals |
| `dependency_outage` | `target`: the controller or the actor named is skipped for `ticks` (`drop` widened to an actor) |
| `abort` | `target`: the traffic or setup step with that label is not sent for `ticks` |
| `latency` | `target`, `ticks`: the traffic step with that label is sent `ticks` later |
| `error`, `dns_failure`, `drain` | refused by name: the interpreted model has no request outcome to force, no name resolution, and a drain is written as `steps` |

## Check rules, each with one broken example

The explorer reads and refuses an experiment file before the run; each example is
`crates/cloudspec-sim/tests/experiments/broken/<rule>.yaml`, refused for that rule alone.

| rule | refuses | broken example |
|---|---|---|
| `fault_kind_unsupported` | a kind that is neither an explorer kind nor one of the table, and the three kinds the table refuses, naming the kind and why | a fault `{at: 3, kind: dns_failure}` |
| `fault_form` | a field the kind does not take, a `partition` without `peers`, a `zone_loss` without `zone`, `ticks` below 1 | a `partition` with `silence` and no `peers` |

## Simulate

No effect on `cloudspec simulate` and its load model: this is the explorer only.

## Generate targets

None is involved: the explorer is no generate target, and no target (kubernetes, systemd, weft)
writes an explorer experiment.

## Runtime ports

None: the explorer runs the model in its own process.

## Docs

`docs/layers.md` § Experiments (from `story:fault-experiments`): a table of each fault kind in
`cloudspec simulate` and in the explorer, with the refusals.

## Domain relations

- A zone of a node row, which `zone_loss` silences: inferable
  many-to-one, references (`blocks/2-infrastructure/infrastructure.yaml`,
  `cloud.infrastructure.Node` relation `in_zone`).
- Fault -> node, controller, actor or step: names in the experiment file, read as the explorer
  reads `silence` and `target` today; inferable, inferred from
  `crates/cloudspec-sim/src/experiment.rs:149` (`Fault`); no relation in an ESS document.

## Acceptance

An explorer experiment that partitions two nodes for five ticks and then heals reaches convergence
within its `converge_within` after the heal, a `zone_loss` silences every node of its zone, and
each of the two broken examples is refused by its own rule alone.

Observable outcomes:

- `crates/cloudspec-sim/tests/experiments/partition.yaml` and `zone-loss.yaml` run with golden
  reports; `node-loss.yaml` and `duplicate-delivery.yaml` answer as before.
- The two broken examples exit non-zero naming their rule.
- Each new test runs under 60 s and the test step stays within 120 s.

