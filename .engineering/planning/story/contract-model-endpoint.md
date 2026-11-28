---
format: aep.planning-md/3
id: story:contract-model-endpoint
kind: story
status: draft
title: 'The model endpoint contract: invoke a model by name and version, request and response or streaming, with a declared timeout, limits and refusal names'
relations:
- decomposes: epic:service-contracts
- serves: vision:cloudspec
- depends_on: story:kpis-catalogue
scope:
- confidence: inferred
  path: blocks/0-protocols/shared.yaml
- confidence: inferred
  path: blocks/1-contracts/model_endpoint.yaml
- confidence: inferred
  path: blocks/ess-inputs.yaml
- confidence: inferred
  path: blocks/system.yaml
- confidence: inferred
  path: kpis/catalogue.yaml
revision: 2
---
## Epic

Decomposes `epic:service-contracts`: the model endpoint, invocation of a model by name and version
under a declared timeout and declared limits, played by a runtime of the role `model-runtime` or a
hosted service.

## Context

- `docs/layers.md` § 1, § Stream and model endpoint, row `model_endpoint`: invoke a model by name
  and version, request and response or streaming (chunks, then a final event with the token
  counts); list the models and versions served; guarantees: served by the named version only, a
  timeout declared per invocation (time to the first token and total), limits declared
  (invocations and tokens per minute, concurrent invocations, input and output tokens per
  invocation); refusals `model_unknown`, `limit_exceeded` (naming the limit), `input_too_large`,
  `timeout`; token counts recorded, never the input or the output; KPIs time to the first token
  p50 and p99, latency p99, output tokens per second, invocations per second, failure rate by
  refusal name, timeouts.
- A consumer (the planning of a multi-tenant product) needs it as a managed service through a
  `need` workload port (`docs/layers.md` § 5 Workload ports). The architecture names the model and
  version, never the server; which runtime serves it is a binding (`epic:runtimes`).

## Scope

- `blocks/1-contracts/model_endpoint.yaml`; identifiers and value types in
  `blocks/0-protocols/shared.yaml`; the domain in `blocks/system.yaml` and `blocks/ess-inputs.yaml`
  (shared by every block story; such stories merge one after another).
- The `model_endpoint` rows of `kpis/catalogue.yaml`.

## Acceptance

- Given `blocks/` at this story's commit, `ess specify validate --path blocks --strict-requires`
  exits 0, and `ess specify compile --path blocks --format json` lists `cloud.model_endpoint` with
  its operations (invoke, invoke streaming, list models), its events (invoked, chunk emitted,
  completed with token counts, refused), the settings for timeout and limits with their values in
  order, and the refusals `model_unknown`, `limit_exceeded`, `input_too_large` and `timeout` by
  name, where before none existed.
- A scenario that invokes a model version the endpoint does not serve is refused with
  `model_unknown`; one that invokes past the declared tokens per minute is refused with
  `limit_exceeded` naming that limit; a streaming invocation ends with one completed event that
  carries input and output token counts and no output text.
- Given `kpis/catalogue.yaml`, `task check:kpis` exits 0 with the `model_endpoint` rows checked
  against the events the block now declares.
- The test step stays within 60 s per test and 120 s for the step; a pool job over 10 minutes is
  killed.
