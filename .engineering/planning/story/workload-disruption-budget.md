---
format: aep.planning-md/3
id: story:workload-disruption-budget
kind: story
status: draft
title: 'A disruption budget: how many instances of a workload may be down for planned work'
relations:
- decomposes: epic:resilience-and-networking
- serves: vision:cloudspec
- informed_by: story:disruption-budget
- depends_on: story:active-passive-failover
scope:
- confidence: inferred
  path: architectures/broken/disruption_blocks_drain.yaml
- confidence: inferred
  path: architectures/broken/disruption_form.yaml
- confidence: inferred
  path: blocks/5-workloads/workloads.yaml
- confidence: inferred
  path: crates/cloudspec/format/table.yaml
- confidence: inferred
  path: crates/cloudspec/src/arch/rules.rs
- confidence: inferred
  path: crates/cloudspec/src/generate.rs
- confidence: inferred
  path: crates/cloudspec/src/generate/systemd.rs
- confidence: inferred
  path: crates/cloudspec/src/generate/weft.rs
- confidence: inferred
  path: crates/cloudspec/src/translate/kubernetes.rs
- confidence: inferred
  path: crates/cloudspec/tests/arch
- confidence: inferred
  path: crates/cloudspec/tests/kubernetes_in
- confidence: inferred
  path: docs/cli.md
- confidence: inferred
  path: docs/layers.md
- confidence: inferred
  path: fixtures/kubernetes/disruption
- confidence: inferred
  path: translation/kubernetes-kinds.yaml
revision: 3
---
## Epic

Decomposes `epic:resilience-and-networking` (scope: disruption budget). Informed by
`story:disruption-budget` (draft, `epic:building-blocks`), whose first acceptance line
(`availability: {min_available}`, a PodDisruptionBudget) this story holds in full; that story
keeps vertical sizing and cluster rights.

## Order

After `story:active-passive-failover`: an ordering edge of the epic (the disruption budget after failover); no construct of that story is needed here.

## Context

How many instances of a workload may be down at once for planned work (a node drained, a pool
scaled in, an upgrade) is not declared. A production render mapped on 2026-11-28 carries
PodDisruptionBudgets that `translate kubernetes` does not read (gap G10 of
`story:disruption-budget`).

## Layer

Layer 5 (workloads): a field of `cloud.workloads.Workload`, a value like
`cloud.workloads.Workload.spread`, naming nothing. The layer rule allows it.

## Construct

- blocks/, `blocks/5-workloads/workloads.yaml`: `cloud.workloads.DisruptionBudget
  {min_available?, max_unavailable?}`, each a whole number or a percentage (`<n>%`), field
  `cloud.workloads.Workload.disruption`.
- Format: `disruption: {min_available} | {max_unavailable}` on the kinds `service`, `agent` and
  `ess_system`, shapes `service` and `daemon`.

## Check rules, each with one broken example

| rule | refuses | broken example |
|---|---|---|
| `disruption_form` | no mapping, both or neither of the two fields, a value that is no whole number of at least 0 or no percentage from 0 % to 100 %, a field it does not declare, a shape `job` or `schedule` | `architectures/broken/disruption_form.yaml`: `disruption: {min_available: 1, max_unavailable: 1}` |
| `disruption_blocks_drain` | a budget that lets no instance leave: `min_available` at or above `replicas` (100 % included), or `max_unavailable` 0 (0 % included); a node drain would never end | `architectures/broken/disruption_blocks_drain.yaml`: `replicas: 2, disruption: {min_available: 2}` |

## Simulate

No effect on the load model: planned work is not in a load run. The `drain` fault of
`story:failure-domain-faults` takes instances away within the budget.

## Generate targets

- kubernetes: mapped: a `PodDisruptionBudget` (`policy/v1`) named after the workload in its
  namespace, selecting its pods, with `minAvailable` or `maxUnavailable` as written.
  `translate kubernetes` reads a PodDisruptionBudget that selects the pods of exactly one workload
  as its `disruption`; one that selects several or none is a loss naming them. The kinds table
  (`translation/kubernetes-kinds.yaml`) gains the row `policy/v1 PodDisruptionBudget` with the
  construct `parts.<workload>.disruption`.
- systemd: refused by name (`disruption_no_systemd_form`): a host runs one instance.
- weft: refused by name (`weft_disruption_unsupported`).

## Runtime ports

None (`ports_note: "none: a bound the planned work of the runtime keeps; machines remove drains a
node within it"`).

## Docs

`docs/layers.md`: a new section Disruption budget after § Spread, § Rendered Kubernetes manifests
(the PodDisruptionBudget row), § The kinds table; `docs/cli.md` § Rules of the check, § generate
kubernetes, systemd and weft, § translate kubernetes.

## Domain relations

- DisruptionBudget -> Workload: a value held by the workload and gone with it, as
  `cloud.workloads.Workload.spread` holds `cloud.workloads.Spread`; no relation of its own.

## Acceptance

`generate kubernetes` writes a `PodDisruptionBudget` for a workload with `disruption:
{max_unavailable: 1}`, `translate kubernetes` of that output gives the same `disruption` back, and
each of the two broken examples is refused by its own rule alone.

Observable outcomes:

- A golden fixture `fixtures/kubernetes/disruption` holds the PodDisruptionBudget.
- The kinds-table test (`crates/cloudspec/tests/kubernetes_in/kinds.rs`) passes with the new row.
- The systemd and weft coverage name their refusal at `parts.<part>.disruption`.
- Each new test runs under 60 s and the test step stays within 120 s.

