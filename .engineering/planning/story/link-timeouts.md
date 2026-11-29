---
format: aep.planning-md/3
id: story:link-timeouts
kind: story
status: draft
title: A timeout per link and per attempt, and the retry policy declared in blocks
relations:
- decomposes: epic:resilience-and-networking
- serves: vision:cloudspec
- depends_on: story:endpoint-balancing
scope:
- confidence: inferred
  path: architectures/broken/link_timeout_form.yaml
- confidence: inferred
  path: architectures/broken/retry_beyond_total.yaml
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
  path: fixtures/simulate/timeouts.yaml
revision: 3
---
## Epic

Decomposes `epic:resilience-and-networking` (scope: link protection, timeouts and the retry
policy).

## Order

After `story:endpoint-balancing`: an ordering edge of the epic (link protection after load balancing); no construct of that story is needed here.

## Context

- A link says what its caller loses and does when the target fails (`criticality`,
  `on_failure`, `fallback`), and with `on_failure: retry | queue` how often it calls again,
  `retry: {attempts, backoff_ms?}` (`docs/layers.md` § Journeys and single points of failure).
  `retry` is a field of the format table only ("not in blocks/", `table.yaml` `link.retry`).
- Nothing bounds how long a caller waits: a part over capacity queues without bound, so a slow
  target never fails a call in the load model.

## Layer

Layer 9 (composition): fields of `cloud.architecture.Link`, values only. The layer rule allows it.

## Construct

- blocks/, `blocks/9-composition/architecture.yaml`: `cloud.architecture.LinkTimeout
  {attempt_ms?, total_ms?}` and `cloud.architecture.RetryPolicy {attempts, backoff_ms?}` (the
  existing `retry`, now declared), fields `cloud.architecture.Link.timeout` and
  `cloud.architecture.Link.retry`.
- Format: `link.timeout: {attempt_ms?, total_ms?}`; `link.retry` gains
  `from: cloud.architecture.Link.retry` and loses "not in blocks/".

## Check rules, each with one broken example

| rule | refuses | broken example |
|---|---|---|
| `link_timeout_form` | a timeout that is no mapping, has neither field or a field it does not declare, a value that is no whole number of at least 1, `attempt_ms` above `total_ms` | `architectures/broken/link_timeout_form.yaml`: `timeout: {attempt_ms: 500, total_ms: 200}` |
| `retry_beyond_total` | a link whose retry cannot run within its total: `attempts x attempt_ms + (attempts - 1) x backoff_ms` above `total_ms` | `architectures/broken/retry_beyond_total.yaml`: `on_failure: retry, retry: {attempts: 3, backoff_ms: 100}, timeout: {attempt_ms: 200, total_ms: 500}` |

The forms of `retry` and its place (only with `on_failure: retry | queue`, else `unknown_value`)
are unchanged.

## Simulate

- An attempt that has not ended `attempt_ms` after the call reached the target fails at that
  time. The server finishes the service it started, so the capacity stays spent; then the link
  `on_failure` acts as today.
- A call whose attempts and waits are still open at `total_ms` fails then, with no further
  attempt.
- A failed call counts in the failure rate; its time is the time at which it failed.
- Known answers, `fixtures/simulate/timeouts.yaml` (fixed 100 ms service, one server, a rate low
  enough that no call waits): `attempt_ms: 50` fails every call of a required link;
  `attempt_ms: 150` fails none; `attempt_ms: 150` with `total_ms: 120` fails every call. Every
  existing known answer is unchanged.

## Generate targets

- kubernetes: mapped with loss: the coverage entry of the link (`links[<i>]`) names `timeout`
  and `retry` with the reason that the caller applies them and no object written enforces them.
- systemd: mapped with loss, the same reason.
- weft: the member is refused by name (`weft_link_protection_unsupported`) and the link is kept.

## Runtime ports

None (`ports_note: "none: the caller applies it; read by the check and the simulation"`), as for
`retry` today.

## Docs

`docs/layers.md` § Journeys and single points of failure (the link fields), § Simulate (the
model and the known answers); `docs/cli.md` § Rules of the check, § generate weft.

## Domain relations

- Link -> Component (caller, target): many-to-one each, references; the formation owns its
  links; inferable (`blocks/9-composition/architecture.yaml`, `cloud.architecture.Link` relations
  `caller` and `target`; `cloud.architecture.Formation` relation `links`).
- Timeout and retry policy -> Link: values held by the link and gone with it; no relation of
  their own.

## Acceptance

`cloudspec simulate` on `fixtures/simulate/timeouts.yaml` fails every call with `attempt_ms: 50`
and none with `attempt_ms: 150` while every existing known answer is unchanged, `retry` is
declared in `blocks/`, and each of the two broken examples is refused by its own rule alone.

Observable outcomes:

- The three timeout known answers are tests in `crates/cloudspec/tests/simulate/`.
- `task format` compiles `link.timeout` and `link.retry` with their `from` in `blocks/`, and
  `slot task check:layers` passes.
- The weft coverage names `weft_link_protection_unsupported` at the link.
- Each new test runs under 60 s and the test step stays within 120 s.

