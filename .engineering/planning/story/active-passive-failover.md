---
format: aep.planning-md/3
id: story:active-passive-failover
kind: story
status: draft
title: 'Failover between replicas and zones: active-passive standby beside active-active spread'
relations:
- decomposes: epic:resilience-and-networking
- serves: vision:cloudspec
- depends_on: story:link-breakers
scope:
- confidence: inferred
  path: architectures/broken/standby_form.yaml
- confidence: inferred
  path: architectures/broken/standby_same_domain.yaml
- confidence: inferred
  path: architectures/failover.yaml
- confidence: inferred
  path: blocks/5-workloads/workloads.yaml
- confidence: inferred
  path: crates/cloudspec/format/table.yaml
- confidence: inferred
  path: crates/cloudspec/src/arch/journeys.rs
- confidence: inferred
  path: crates/cloudspec/src/arch/rules.rs
- confidence: inferred
  path: crates/cloudspec/src/generate.rs
- confidence: inferred
  path: crates/cloudspec/src/generate/systemd.rs
- confidence: inferred
  path: crates/cloudspec/src/generate/weft.rs
- confidence: inferred
  path: crates/cloudspec/src/simulate.rs
- confidence: inferred
  path: crates/cloudspec/tests/journeys
- confidence: inferred
  path: crates/cloudspec/tests/simulate
- confidence: inferred
  path: docs/cli.md
- confidence: inferred
  path: docs/layers.md
revision: 3
---
## Epic

Decomposes `epic:resilience-and-networking` (scope: failover between replicas and zones,
active-passive and active-active). Failover between regions waits for
`decision-blocker:region-model`.

## Order

After `story:link-breakers`: an ordering edge of the epic (failover after link and endpoint protection); no construct of that story is needed here.

## Context

- Active-active over replicas and zones exists: `replicas` with a required `spread` over `node`
  or `zone` (`docs/layers.md` § Spread, § Node pools), judged by `single_point_of_failure`
  (`one_instance`, `one_failure_domain`). This story documents it as the active-active form and
  adds no field for it, so the construct is extended and not duplicated.
- Active-passive does not exist: a workload whose standby instances run but serve no request
  until an active one fails, and take over after a delay.

## Layer

Layer 5 (workloads): a field of `cloud.workloads.Workload`, a value like
`cloud.workloads.Workload.spread`. It names nothing; the failure domains it is judged on come from
`spread` (layer 5) and the zones of the node pool (layer 2). The layer rule allows it.

## Construct

- blocks/, `blocks/5-workloads/workloads.yaml`: `cloud.workloads.Standby {instances,
  takeover_seconds}`, field `cloud.workloads.Workload.standby`.
- Format: `standby: {instances, takeover_s}` on the kinds `service`, `agent` and `ess_system`
  (shape `service` only): `instances` of the `replicas` serve no request while the others run.

## Check rules, each with one broken example

| rule | refuses | broken example |
|---|---|---|
| `standby_form` | no mapping, a field it does not declare, `instances` below 1 or not below `replicas` (no active instance left), `takeover_s` below 0, a shape other than `service` | `architectures/broken/standby_form.yaml`: `replicas: 2, standby: {instances: 2, takeover_s: 30}` |
| `standby_same_domain` | a standby with no required `spread`: the standby may share the failure domain of the active instance and fail with it | `architectures/broken/standby_same_domain.yaml`: `replicas: 2, standby: {instances: 1, takeover_s: 30}` and no `spread` |

`single_point_of_failure` judges a workload with a standby on all its instances: one active
instance and a standby spread apart (required over `node`, or over `zone` on a pool of several
zones) is no `one_instance` finding. `resilience.note` says that a failure of the active instance
costs its journeys `takeover_s`.

## Simulate

Only active instances serve: the part has `(replicas - standby.instances) x concurrency` servers.
The takeover delay counts only under faults (`story:failure-domain-faults`). Known answer:
`replicas: 2, standby: {instances: 1}` has the saturation and the latency of `replicas: 1` on the
same profile and seed, byte for byte.

## Generate targets

- kubernetes: the member is refused by name (`standby_unmapped`): a Deployment runs every
  instance active, and which instance serves is not a form of it. The workload is written with
  all its replicas, each serving.
- systemd: refused by name (`standby_no_systemd_form`): a host runs one instance.
- weft: refused by name (`weft_standby_unsupported`).

## Runtime ports

None of its own (`ports_note: "none: which instances serve is the scheduling and the routing of
the runtime; workloads, by its shape, runs them"`).

## Docs

`docs/layers.md`: a new section Failover after § Spread (active-active as replicas with a
required spread, active-passive as `standby`, regions not yet), § Journeys and single points of
failure, § Simulate; `docs/cli.md` § Rules of the check, § generate kubernetes, systemd and weft.

## Domain relations

- Standby -> Workload: a value held by the workload and gone with it, as
  `cloud.workloads.Workload.spread` holds `cloud.workloads.Spread`; no relation of its own.
- NodePool -> Zone, the zones a standby is judged apart over: many-to-many, references; inferable
  (`blocks/2-infrastructure/infrastructure.yaml`, `cloud.infrastructure.NodePool` relation
  `in_zones`).

## Acceptance

`cloudspec simulate` answers the same bytes for `replicas: 2, standby: {instances: 1}` as for
`replicas: 1`, `cloudspec check` finds no `one_instance` for one active instance with a standby
spread over nodes, and each of the two broken examples is refused by its own rule alone.

Observable outcomes:

- `architectures/journeys.yaml` or a new `architectures/failover.yaml` shows one workload with a
  standby spread over zones on a pool of two zones, with no finding.
- The kubernetes, systemd and weft coverage each name their refusal at `parts.<part>.standby`.
- Each new test runs under 60 s and the test step stays within 120 s.

