---
format: aep.planning-md/3
id: story:failure-domain-faults
kind: story
status: draft
title: Faults of nodes, zones, the network and names in cloudspec simulate, against spread, standby, budgets and balancers
relations:
- decomposes: epic:resilience-and-networking
- serves: vision:cloudspec
- depends_on: story:fault-experiments
- depends_on: story:active-passive-failover
- depends_on: story:workload-disruption-budget
- depends_on: story:endpoint-balancing
- depends_on: story:link-breakers
scope:
- confidence: inferred
  path: architectures/broken/experiment_fault_unsupported.experiment.yaml
- confidence: inferred
  path: architectures/broken/experiment_target_kind.experiment.yaml
- confidence: inferred
  path: blocks/12-evaluation/experiment.yaml
- confidence: inferred
  path: crates/cloudspec/format/table.yaml
- confidence: inferred
  path: crates/cloudspec/src/arch/experiment.rs
- confidence: inferred
  path: crates/cloudspec/src/runtime.rs
- confidence: inferred
  path: crates/cloudspec/src/simulate.rs
- confidence: inferred
  path: crates/cloudspec/tests/runtime_ports
- confidence: inferred
  path: crates/cloudspec/tests/simulate
- confidence: inferred
  path: docs/cli.md
- confidence: inferred
  path: docs/layers.md
- confidence: inferred
  path: fixtures/simulate/zones.yaml
revision: 3
---
## Epic

Decomposes `epic:resilience-and-networking` (scope: fault injection: node loss, network
partition, DNS failure, and the faults that test failover and the disruption budget). The second
of three fault stories, after `story:fault-experiments`.

## Context

- `docs/layers.md` § Simulate: "Failure domains are not simulated; the check judges them". The
  check judges instance count, required spread, node pools and their zones
  (`single_point_of_failure`), but no run shows what a lost node or zone costs.
- The constructs these faults test: `spread` and node pool `zones`; `standby`
  (`story:active-passive-failover`); `disruption` (`story:workload-disruption-budget`); `balance`
  with `health` and `drain_s` (`story:endpoint-balancing`); `outlier`, `timeout`
  (`story:link-breakers`, `story:link-timeouts`).
- `region_loss` waits for `decision-blocker:region-model`; a `dns_failure` of a record (not of an
  endpoint host) waits for `decision-blocker:dns-name-owner`.

## Layer

Layer 12 (evaluation), the domain `cloud.experiment` of `story:fault-experiments`: value types
naming parts, links, node pools and zones by name. The layer rule allows it.

## Construct

- blocks/, `blocks/12-evaluation/experiment.yaml`: `cloud.experiment.Fault` gains `count?` (node
  loss), `peers?` (the other side of a partition) and `restart_seconds?` (drain).
- Format table, `experiment` section: the fields above and the ports of the five kinds.
- The simulate model places instances on failure domains: a workload with a required spread over
  `zone` on a pool of several zones gets its instances in turn over the zones of the pool; over
  `node`, each on a node of its own, the nodes in turn over the zones; with no required spread all
  its instances on one node in the first zone of its pool (the case the check finds
  `one_failure_domain`); a workload on the host network that serves a port as spread over nodes.

## Check rules, each with one broken example

| rule | refuses | broken example |
|---|---|---|
| `experiment_target_kind` | a fault target of a kind its fault does not take: `zone_loss` naming no zone of a node pool of the architecture; `node_loss` or `drain` naming an external part, an actor or a group; `dns_failure` naming a part that is no endpoint; a `partition` without `peers` | `architectures/broken/experiment_target_kind.experiment.yaml`, checked with `architectures/node-pools.yaml`: `{kind: dns_failure, targets: [gateway]}` where `gateway` is a workload |

`experiment_fault_unsupported` of `story:fault-experiments` and its broken example are removed:
every kind of `cloud.experiment.FaultKind` runs.

## Simulate

During `[at_s, at_s + for_s)`:

- `node_loss {targets: [<workload>], count}`: `count` of its nodes are lost, with every instance
  on them; `zone_loss {targets: [<zone>]}`: every instance in the zone is lost.
- A lost instance serves nothing and a call in service on it fails. A part with no instance left
  fails each call at once. A standby takes over `takeover_s` after the active instances are lost.
  On per-instance queues (`balance`), calls still go to a lost instance until its `health` marks it
  down (`interval_s x unhealthy_after`) or `outlier` ejects it; on the pooled queue the servers of
  the lost instances are gone at once.
- `partition {targets, peers}` (parts or zones): a call of a link with one end on each side fails,
  at `timeout.attempt_ms` when the link declares one, else at once.
- `dns_failure {targets: [<endpoint>]}`: every request entering through the endpoint fails at once.
- `drain {targets: [<node pool>], restart_s}`: the instances on the pool leave in turns, each turn
  as many as the `disruption` of their workload lets be away (one at a time without one), each away
  `restart_s`; a call in service on a leaving instance finishes when the balancer `drain_s` covers
  it, else fails.
- Known answers, `fixtures/simulate/zones.yaml` (one journey at a constant rate, a pool of three
  zones): a workload of 3 instances spread over zones loses no request to a `zone_loss` of 100 s
  and its saturation in the window rises by 3/2 within 0.05; the same workload with no spread fails
  every request in those 100 s (100/270 within 0.02); one active instance with a standby spread over
  zones and `takeover_s: 10` fails about 10/270 within 0.02; a `drain` of the pool with
  `disruption: {max_unavailable: 1}` and enough capacity for two instances fails none.

## Generate targets

No target generates an experiment. `cloudspec ports --experiment` names the ports of these faults
(below) with `needed_by` the fault, and for each target `port_not_served` on those it does not
serve: kubernetes serves all three (with `dns` from `story:endpoint-names`); systemd and weft
refuse `dns` for a `dns_failure` by name.

## Runtime ports

`node_loss`, `zone_loss` and `drain` need `machines` (C1 `remove`, `make`, `observe`); `partition`
needs `network` (C9 `revoke`, `allow`); `dns_failure` needs `dns` (C3 `remove`, `upsert`). No new
port.

## Docs

`docs/layers.md` § Simulate (failure domains simulated under an experiment, the placement rule),
§ Experiments (the five kinds), § Journeys and single points of failure (the run beside the
judgement); `docs/cli.md` § simulate, § ports, § Rules of the check.

## Domain relations

- NodePool -> Zone, the zones instances are placed over: many-to-many, references; inferable
  (`blocks/2-infrastructure/infrastructure.yaml`, `cloud.infrastructure.NodePool` relation
  `in_zones`).
- Zone -> Cloud: many-to-one, references; inferable (`cloud.infrastructure.Zone` relation
  `cluster`); one cloud per architecture, no region (`decision-blocker:region-model`).
- Experiment -> parts, node pools and zones: by name, as in `story:fault-experiments`; inferable,
  inferred from `crates/cloudspec/src/arch/load.rs:346`.

## Acceptance

`cloudspec simulate --experiment` on `fixtures/simulate/zones.yaml` loses no request to a zone loss
for a workload spread over three zones and every request of the window for the same workload not
spread, a standby with a 10 s takeover loses about 10/270, and the broken example is refused by
`experiment_target_kind` alone.

Observable outcomes:

- The four known answers are tests in `crates/cloudspec/tests/simulate/`; one runs over seeds 1
  to 20.
- `cloudspec ports --experiment` names `machines`, `network` and `dns` with their faults; the
  systemd answer names `port_not_served` for `dns`.
- Every answer without `--experiment` is unchanged byte for byte.
- Each new test runs under 60 s and the test step stays within 120 s.

