---
format: aep.planning-md/3
id: story:link-breakers
kind: story
status: draft
title: Circuit breaker, bulkhead and outlier ejection on a link
relations:
- decomposes: epic:resilience-and-networking
- serves: vision:cloudspec
- depends_on: story:link-timeouts
- depends_on: story:endpoint-balancing
scope:
- confidence: inferred
  path: architectures/broken/breaker_form.yaml
- confidence: inferred
  path: architectures/broken/bulkhead_form.yaml
- confidence: inferred
  path: architectures/broken/outlier_form.yaml
- confidence: inferred
  path: architectures/broken/outlier_single_instance.yaml
- confidence: inferred
  path: blocks/9-composition/architecture.yaml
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
  path: crates/cloudspec/tests/arch
- confidence: inferred
  path: crates/cloudspec/tests/simulate
- confidence: inferred
  path: docs/cli.md
- confidence: inferred
  path: docs/layers.md
- confidence: inferred
  path: fixtures/simulate/breakers.yaml
revision: 2
---
## Epic

Decomposes `epic:resilience-and-networking` (scope: link protection: circuit breaker, bulkhead,
outlier ejection).

## Context

- After `story:link-timeouts` a link fails a call on an error or a timeout and then retries,
  falls back, queues or fails (`on_failure`). Nothing stops a caller from calling a target that
  fails every call, nothing bounds how many calls one caller holds open at a target, and nothing
  takes a failing instance out of the balancing of `story:endpoint-balancing`.

## Layer

Layer 9 (composition): fields of `cloud.architecture.Link`, values only. The layer rule allows it.

## Construct

- blocks/, `blocks/9-composition/architecture.yaml`: `cloud.architecture.CircuitBreaker
  {failures, window_ms?, open_ms, probes?}` (consecutive failures when `window_ms` is absent,
  one probe when `probes` is absent), `cloud.architecture.Bulkhead {max_concurrent,
  max_waiting?}` (0 waiting when absent), `cloud.architecture.OutlierEjection {errors, eject_ms,
  max_ejected_share?}` (0.5 when absent); fields `cloud.architecture.Link.breaker`,
  `.bulkhead`, `.outlier`.
- Format: `link.breaker`, `link.bulkhead`, `link.outlier`, each citing its field.

## Check rules, each with one broken example

Each example is `architectures/broken/<rule>.yaml`, refused for that rule alone.

| rule | refuses | broken example |
|---|---|---|
| `breaker_form` | no mapping, a field it does not declare, `failures`, `open_ms`, `window_ms` or `probes` not a whole number of at least 1 | `breaker: {failures: 0, open_ms: 1000}` |
| `bulkhead_form` | no mapping, a field it does not declare, `max_concurrent` below 1, `max_waiting` below 0 | `bulkhead: {max_concurrent: 0}` |
| `outlier_form` | no mapping, a field it does not declare, `errors` or `eject_ms` below 1, `max_ejected_share` outside (0, 1] | `outlier: {errors: 5, eject_ms: 30000, max_ejected_share: 1.5}` |
| `outlier_single_instance` | `outlier` on a link whose target has one instance: ejecting it ejects every instance | `outlier: {errors: 5, eject_ms: 30000}` toward a workload with `replicas: 1` |

## Simulate

- Breaker, per link: it counts the failed calls of the link (errors and timeouts). After
  `failures` in a row (or within `window_ms`) it opens for `open_ms`: each call fails at once,
  with no service at the target, and `on_failure` acts (a fallback runs; a retry against an open
  breaker fails at once). Then `probes` calls pass; if all answer it closes, else it opens again.
- Bulkhead, per link: at most `max_concurrent` calls of the link are at the target (waiting or in
  service) and `max_waiting` more wait at the caller; a call beyond both fails at once.
- Outlier ejection, per link, on the per-instance queues of `story:endpoint-balancing`: an
  instance that fails `errors` calls in a row takes no calls of the link for `eject_ms`, never
  more than `max_ejected_share` of the instances at once. On the pooled queue (no `balance`, or
  `least_requests`) it has no effect, and the instances fail alike unless an experiment fails one
  of them (`story:failure-domain-faults`).
- Known answers, `fixtures/simulate/breakers.yaml`: a target with `error_rate` 0.99 behind a
  breaker of 5 failures and a fallback receives no call while the breaker is open, and the
  journey failure rate is that of the fallback; a bulkhead of 2 before a target slower than its
  arrivals fails the calls beyond it at once and keeps the queue of the target at most 2. Every
  existing known answer is unchanged.

## Generate targets

- kubernetes and systemd: mapped with loss, on the coverage entry of the link, with the reason of
  `story:link-timeouts` (the caller applies it; no object enforces it).
- weft: the member refused by name (`weft_link_protection_unsupported`), the link kept.

## Runtime ports

None (`ports_note: "none: the caller applies it; read by the check and the simulation"`).

## Docs

`docs/layers.md` § Journeys and single points of failure (the link fields), § Simulate (the model
and the known answers); `docs/cli.md` § Rules of the check.

## Domain relations

- Link -> Component (caller, target): inferable (`blocks/9-composition/architecture.yaml`,
  `cloud.architecture.Link` relations `caller`, `target`).
- The instances of the target that outlier ejection counts: the `replicas` of the workload behind
  the target component; inferable (`cloud.architecture.ComponentWorkload` relations `component`
  and `workload`; `blocks/5-workloads/workloads.yaml`, `cloud.workloads.Service.replicas`).
- Breaker, bulkhead and ejection -> Link: values held by the link; no relation of their own.

## Acceptance

`cloudspec simulate` on `fixtures/simulate/breakers.yaml` shows the open breaker sending no call to
its failing target and the bulkhead bounding the queue of its target at 2, every existing known
answer is unchanged, and each of the four broken examples is refused by its own rule alone.

Observable outcomes:

- The two breaker and bulkhead known answers are tests in `crates/cloudspec/tests/simulate/`,
  read through `--detail` (`calls` of the target part).
- The weft coverage names `weft_link_protection_unsupported` for each of the three fields.
- Each new test runs under 60 s and the test step stays within 120 s.
