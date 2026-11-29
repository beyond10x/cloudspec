---
format: aep.planning-md/3
id: story:fault-experiments
kind: story
status: draft
title: 'Fault experiments: the experiment document, its check, and request-level faults in cloudspec simulate'
relations:
- decomposes: epic:resilience-and-networking
- serves: vision:cloudspec
- depends_on: story:link-breakers
scope:
- confidence: inferred
  path: architectures/broken/experiment_beyond_bound.experiment.yaml
- confidence: inferred
  path: architectures/broken/experiment_fault_unsupported.experiment.yaml
- confidence: inferred
  path: architectures/broken/experiment_form.experiment.yaml
- confidence: inferred
  path: architectures/broken/experiment_unknown_kpi.experiment.yaml
- confidence: inferred
  path: architectures/broken/experiment_unknown_target.experiment.yaml
- confidence: inferred
  path: blocks/12-evaluation/experiment.yaml
- confidence: inferred
  path: blocks/ess-inputs.yaml
- confidence: inferred
  path: blocks/system.yaml
- confidence: inferred
  path: crates/cloudspec/format/table.yaml
- confidence: inferred
  path: crates/cloudspec/src/arch/experiment.rs
- confidence: inferred
  path: crates/cloudspec/src/arch/mod.rs
- confidence: inferred
  path: crates/cloudspec/src/check.rs
- confidence: inferred
  path: crates/cloudspec/src/main.rs
- confidence: inferred
  path: crates/cloudspec/src/runtime.rs
- confidence: inferred
  path: crates/cloudspec/src/simulate.rs
- confidence: inferred
  path: crates/cloudspec/tests/arch
- confidence: inferred
  path: crates/cloudspec/tests/main.rs
- confidence: inferred
  path: crates/cloudspec/tests/runtime_ports
- confidence: inferred
  path: crates/cloudspec/tests/simulate
- confidence: inferred
  path: docs/cli.md
- confidence: inferred
  path: docs/layers.md
- confidence: inferred
  path: fixtures/simulate/outage.load.yaml
- confidence: inferred
  path: fixtures/simulate/outage.yaml
revision: 3
---
## Epic

Decomposes `epic:resilience-and-networking` (scope: fault injection), the first of three stories:
this one declares the experiment, checks it and runs its request-level faults in `cloudspec
simulate`; `story:failure-domain-faults` adds the faults of nodes, zones, the network and names;
`story:explorer-faults` the same faults in the specification explorer.

## Order

After `story:link-breakers`: an ordering edge of the epic (fault injection after link
protection); a fault meets the timeouts, breakers and bulkheads of a link when it declares them.

## Context

- `cloudspec simulate` runs an architecture under a load profile with no fault: a part fails only
  by its `error_rate` (`docs/layers.md` § Simulate). The stack names a block `experiment` in layer
  12 (`docs/layers.md` § The stack), and no block of layer 12 exists
  (`review-result:design-review-blocks-1`).
- `crates/cloudspec-sim/src/experiment.rs:149` has the explorer faults `duplicate`, `drop`,
  `node_loss` and `clock`, on the interpreted ESS model, not on the load model.
- What an experiment belongs to when it runs against a live deployment is not decided
  (`decision-blocker:experiment-subject`); this story declares the value types and the document,
  which name parts by name as a load profile does, and no entity.

## Layer

Layer 12 (evaluation): a new domain `cloud.experiment` in `blocks/12-evaluation/experiment.yaml`
of value types only, naming parts, links and journeys of an architecture by name (strings) and
KPIs by id. Layer 12 may name every layer below; nothing below names it. The layer rule allows it.

## Construct

- blocks/: `blocks/12-evaluation/experiment.yaml` (domain `cloud.experiment`, listed in
  `blocks/system.yaml` and `blocks/ess-inputs.yaml`): `cloud.experiment.FaultKind` with every
  kind of the epic (`Latency`, `Error`, `Abort`, `DependencyOutage`, `NodeLoss`, `ZoneLoss`,
  `Partition`, `DnsFailure`, `Drain`), `cloud.experiment.Fault {kind, targets, at_seconds,
  for_seconds, added_ms?, rate?, share?}`, `cloud.experiment.Hypothesis {kpi, over, at_most?,
  at_least?}`, `cloud.experiment.BlastRadiusBound {journeys}`, `cloud.experiment.AbortCondition
  {kpi, over, above?, below?, window_seconds}`. No entity.
- The document `cloudspec-experiment/1`, beside its architecture as
  `architectures/<name>.experiment.yaml`: `{format, experiment, summary, faults, hypothesis,
  bound, abort?}`; `over` is `architecture`, `journey:<name>` or `part:<name>`.
- Format table: a new `experiment` section (like `service`), each field citing its
  `cloud.experiment` type, each fault kind with its ports (`needs` or `ports_note`).
- This story runs `latency`, `error`, `abort` and `dependency_outage`; the check refuses the other
  five kinds by name until `story:failure-domain-faults` (`experiment_fault_unsupported`).

## Check rules, each with one broken example

`cloudspec check --load <profile> --experiment <file> <architecture>`. Each example is
`architectures/broken/<rule>.experiment.yaml`, checked with `architectures/journeys.yaml` and
`journeys.load.yaml`, refused for that rule alone.

| rule | refuses | broken example |
|---|---|---|
| `experiment_form` | another `format`; a field the document, a fault, a hypothesis, the bound or an abort does not declare; no fault; a time below 0 or past the run; a field its fault kind does not take; `rate` or `share` outside [0, 1]; `added_ms` below 0; a hypothesis with neither `at_most` nor `at_least` | a `latency` fault with `rate: 0.5` |
| `experiment_unknown_target` | a fault target, or an `over`, naming no part, link (`from->to`) or journey of the architecture | `targets: [basket]` |
| `experiment_unknown_kpi` | a `kpi` that is no row of `kpis/catalogue.yaml` with `status: simulated` | `kpi: cloud.latency_p42_ms` |
| `experiment_beyond_bound` | a fault whose target is in the blast radius of a journey not in `bound.journeys` (the blast radius of § Journeys and single points of failure) | an outage of `gateway` with `bound: {journeys: [checkout]}` (gateway fails `browse` too) |
| `experiment_fault_unsupported` | a fault of a kind this release does not run (until `story:failure-domain-faults`: the five failure-domain kinds) | a `zone_loss` fault |

## Simulate

`cloudspec simulate --load <profile> --experiment <file> --seed <n> <architecture>`; the check of
the experiment runs first, as for the profile.

- `latency {added_ms}`: each call of a target part holds its server `added_ms` longer during
  `[at_s, at_s + for_s)`.
- `error {rate}`: a call of a target fails with `rate` in place of its `error_rate`, drawn when its
  service ends, during the window.
- `abort {share}`: that share of the calls of a target fails at once, with no service.
- `dependency_outage`: every call of a target fails at once during the window.
- A failed call goes on as § Simulate says (`on_failure`, fallback, criticality); with the link
  protection of `story:link-timeouts` and `story:link-breakers` when present.
- `hypothesis`: each item is judged on the KPI value the answer reports for its `over`.
- `abort`: judged every `window_s` over the last window; once met, every fault ends then and the
  run goes on to its end.
- The answer gains `experiment: {held, hypothesis: [{kpi, over, value, held}], aborted_at_s}`
  (`null` when not aborted). Without `--experiment` the answer is byte for byte as before.
- Known answers, `fixtures/simulate/outage.yaml` with `outage.load.yaml` (one journey at a
  constant rate, the default run: 300 s with a warm-up of 30 s, a counted window of 270 s) and two
  experiments beside it: an outage of the payment part for 100 s keeps the journey failure rate at
  0 through the fallback of its link; the same outage on a link without a fallback fails 100/270 of
  the requests within 0.02; an abort on `cloud.failure_rate` above 0.1 over 5 s windows ends the
  outage within its first 10 s.

## Generate targets

No target generates an experiment (kubernetes, systemd and weft write none): an experiment is no
input of `generate`, and running one against a live deployment waits for
`decision-blocker:experiment-subject`. `cloudspec ports --experiment <file> <architecture>` adds
the ports its faults need, with `needed_by` naming the fault; the four kinds of this story need
none (`ports_note: "none: the data plane of the runtime delays, fails or cuts a call"`).

## Runtime ports

None for these four kinds; `story:failure-domain-faults` names the ports of the others.

## Docs

`docs/layers.md`: a new section Experiments after § Simulate (the document, the faults, the
hypothesis, the bound, the abort, the answer), the stack row of layer 12; `docs/cli.md` § check
(`--experiment`), § simulate (`--experiment`), § ports (`--experiment`), § Rules of the check.

## Domain relations

- Experiment -> parts, links and journeys of an architecture: by name, checked against the
  document as a load profile names its parts; inferable, inferred from
  `crates/cloudspec/src/arch/load.rs:346` (`load_unknown_part`); no ESS document declares a
  relation, and this story declares none.
- Experiment -> KPI: by id, checked against `kpis/catalogue.yaml`; a value, no relation.
- Experiment -> what it runs against: not decided, `decision-blocker:experiment-subject`; no
  entity is declared.

## Acceptance

`cloudspec simulate --experiment` on `fixtures/simulate/outage.yaml` answers a failure rate of 0
for a 100 s outage of the payment part behind its fallback and 100/270 within 0.02 without it,
with the hypothesis judged in the answer, while every answer without `--experiment` is unchanged byte for
byte, and each of the five broken examples is refused by its own rule alone.

Observable outcomes:

- `blocks/12-evaluation/experiment.yaml` passes `slot task check:spec` and `slot task
  check:layers`.
- The known answers are tests in `crates/cloudspec/tests/simulate/`; one runs over seeds 1 to 20.
- `cloudspec ports --experiment` on the same pair adds no port.
- Each new test runs under 60 s and the test step stays within 120 s.

