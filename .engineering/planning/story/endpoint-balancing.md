---
format: aep.planning-md/3
id: story:endpoint-balancing
kind: story
status: draft
title: 'Load balancing on an endpoint and a link: method, affinity, draining, the balancer health check'
relations:
- decomposes: epic:resilience-and-networking
- serves: vision:cloudspec
- depends_on: story:ingress-routes
- depends_on: story:service-discovery
scope:
- confidence: inferred
  path: architectures/broken/balance_check_unknown.yaml
- confidence: inferred
  path: architectures/broken/balance_form.yaml
- confidence: inferred
  path: architectures/broken/balance_key_unreadable.yaml
- confidence: inferred
  path: blocks/0-protocols/shared.yaml
- confidence: inferred
  path: blocks/7-edge/edge.yaml
- confidence: inferred
  path: blocks/9-composition/architecture.yaml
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
  path: crates/cloudspec/src/simulate.rs
- confidence: inferred
  path: crates/cloudspec/src/translate/kubernetes.rs
- confidence: inferred
  path: crates/cloudspec/tests/arch
- confidence: inferred
  path: crates/cloudspec/tests/kubernetes_in
- confidence: inferred
  path: crates/cloudspec/tests/simulate
- confidence: inferred
  path: docs/cli.md
- confidence: inferred
  path: docs/layers.md
- confidence: inferred
  path: fixtures/kubernetes/balancing
- confidence: inferred
  path: fixtures/simulate
revision: 3
---
## Epic

Decomposes `epic:resilience-and-networking` (scope: load balancing).

## Order

After `story:ingress-routes`: an ordering edge of the epic (load balancing after routes and endpoint naming); a balancer spreads the requests of routes over the instances of their targets, and both stories change the endpoint fields and the Service the kubernetes generator writes.

## Context

- An endpoint, and a link to a workload of several instances, spread calls over the instances,
  but nothing says how. The load model of `cloudspec simulate` treats each part as one queue with
  `replicas x concurrency` servers (`docs/layers.md` § Simulate), which is the best case of a
  balancer that sends each call to a free instance.
- A workload declares its own checks (`checks`, `ready`, `alive`, `startup`,
  `cloud.workloads.Process.checks`); a balancer may use one of them or a check of its own.
- C2 `edge` leaves routing to ready backends to the runtime edge (`docs/platform-ports.md` § C2).

## Layer

Layer 7 (edge) for the type and the endpoint field; layer 9 for the link field. The type
`cloud.edge.Balancing` names only values and `cloud.shared.RequestKey` (layer 0);
`cloud.edge.Endpoint` (7) holds it, and `cloud.architecture.Link` (9) holds it as it already holds
`cloud.edge.Port`. The layer rule allows both.

## Construct

- blocks/:
  - `blocks/0-protocols/shared.yaml`: `cloud.shared.RequestKey {from: ClientAddress | Header |
    Cookie, name?}`, a value two blocks use (this one and `story:endpoint-protection`).
  - `blocks/7-edge/edge.yaml`: `cloud.edge.BalanceMethod` (`RoundRobin`, `Random`,
    `LeastRequests`, `Hash`), `cloud.edge.Affinity {on: cloud.shared.RequestKey, ttl_seconds}`,
    `cloud.edge.BalancerHealth {check?, kind?, path?, port?, interval_seconds?, unhealthy_after?,
    healthy_after?}`, `cloud.edge.Balancing {method?, hash_on?, affinity?, drain_seconds?,
    health?}`; field `cloud.edge.Endpoint.balancing`.
  - `blocks/9-composition/architecture.yaml`: field `cloud.architecture.Link.balancing`.
- Format: `blocks.endpoints.fields.balance` and `link.balance`:
  `{method?, hash_on?, affinity?: {on, ttl_s}, drain_s?, health?: {check} | {kind: http | tcp,
  path?, port?, interval_s, unhealthy_after, healthy_after}}`.

## Check rules, each with one broken example

Each example is `architectures/broken/<rule>.yaml`, refused for that rule alone.

| rule | refuses | broken example |
|---|---|---|
| `balance_form` | another method; `hash` without `hash_on`, `hash_on` without `hash`; `affinity` with `hash`; a header or cookie key without `name`; a `ttl_s`, `drain_s`, `interval_s`, `unhealthy_after` or `healthy_after` below 1; `health` with both `check` and `kind`; a field it does not declare | `balance: {method: hash}` on an endpoint |
| `balance_key_unreadable` | a header or cookie key (in `hash_on` or `affinity`) on an endpoint of `layer: l4` or a link of protocol `tcp` or `udp`, which carry no request to read | `balance: {method: hash, hash_on: {from: cookie, name: session}}` on an `l4` endpoint |
| `balance_check_unknown` | `health.check` naming no check of a target: of each workload a link from the endpoint reaches, or of the target of the link | `health: {check: ready}` toward a workload with no `ready` check |

## Simulate

- No `balance`, or `least_requests`: one queue with `replicas x concurrency` servers, as today;
  every known answer stays.
- `round_robin`, `random`, `hash`, and any `affinity`: one queue per instance with `concurrency`
  servers. A call goes to the next instance in turn, to one drawn from the seeded stream, or by a
  hash of its request number (keys spread evenly; skew is not modelled).
- `drain_s` and `health` change nothing without faults; `story:failure-domain-faults` reads them.
- Known answer: `fixtures/simulate/mmc.yaml` (1500 per second, exponential 2 ms, 4 servers) with
  `balance: {method: random}` on its link waits a mean within 5 % of four M/M/1 queues at 375 per
  second each, 6.0 ms; `round_robin` waits between the M/M/c mean (1.0189 ms) and that.

## Generate targets

- kubernetes: no method, `random` or `round_robin`: the Service, mapped with loss (the cluster
  picks the instance); `affinity` on the client address: `sessionAffinity: ClientIP` with
  `timeoutSeconds` the `ttl_s`; `drain_s`: the target pod `terminationGracePeriodSeconds` raised to
  at least it, mapped with loss; `health: {check: ready}`: mapped (a Service follows readiness).
  `least_requests`, `hash`, a header or cookie key, a health check of its own or naming another
  check: refused by name (`balance_unmapped`), naming the field; the rest of the part is written.
  `translate kubernetes` reads `sessionAffinity: ClientIP` back as the affinity of each endpoint
  and link that reaches the selected workload.
- systemd: refused by name (`balance_no_systemd_form`): a host runs one instance of a process.
- weft: refused by name (`weft_balance_unsupported`).

## Runtime ports

None of its own (`ports_note` on each field): balancing is the routing to ready backends that the
runtime keeps behind `edge` (a public endpoint) or `endpoints` (an internal one), and between
instances of a link target behind `network`, ports the endpoint and the link already need.

## Docs

`docs/layers.md`: a new section Load balancing beside § Endpoints below HTTP, § Checks (the
balancer check beside `ready`, `alive`, `startup`), § Simulate (the model); `docs/cli.md`
§ generate kubernetes, § generate systemd, § generate weft, § Rules of the check.

## Domain relations

- Link -> Component (caller, target), which the balancer of a link spreads over: inferable
  (`blocks/9-composition/architecture.yaml`, `cloud.architecture.Link` relations `caller`,
  `target`).
- The workload behind a component, whose check `health.check` names: inferable
  (`cloud.architecture.ComponentWorkload` relations `component` and `workload`;
  `blocks/5-workloads/workloads.yaml`, `cloud.workloads.Process.checks`).
- Balancing -> Endpoint and Balancing -> Link: a value held by the entity and gone with it, as
  `cloud.workloads.Workload.spread` holds `cloud.workloads.Spread`; no relation of its own.

## Acceptance

`cloudspec simulate` on the M/M/c fixture with `balance: {method: random}` on its link answers a
mean wait within 5 % of 6.0 ms while every existing known answer is unchanged, `generate
kubernetes` writes client-address affinity as `sessionAffinity: ClientIP` and refuses `hash` by
`balance_unmapped`, and each of the three broken examples is refused by its own rule alone.

Observable outcomes:

- The known-answer test in `crates/cloudspec/tests/simulate/` for random and round robin passes
  over seeds 1 to 20 within the stated bounds.
- A golden fixture `fixtures/kubernetes/balancing` holds the Service with its affinity and the
  raised grace period.
- The systemd and weft coverage refuse each balancing field by name.
- Each new test runs under 60 s and the test step stays within 120 s.

