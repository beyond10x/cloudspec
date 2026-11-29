---
format: aep.planning-md/3
id: story:endpoint-protection
kind: story
status: draft
title: 'Endpoint protection: rate limits and quotas per caller, request size and connection limits'
relations:
- decomposes: epic:resilience-and-networking
- serves: vision:cloudspec
- depends_on: story:endpoint-balancing
- depends_on: story:route-actions
scope:
- confidence: inferred
  path: architectures/broken/load_payload_over_limit.load.yaml
- confidence: inferred
  path: architectures/broken/protection_form.yaml
- confidence: inferred
  path: architectures/broken/protection_key_unreadable.yaml
- confidence: inferred
  path: architectures/protected.load.yaml
- confidence: inferred
  path: architectures/protected.yaml
- confidence: inferred
  path: blocks/0-protocols/shared.yaml
- confidence: inferred
  path: blocks/6-platform/limits.yaml
- confidence: inferred
  path: blocks/7-edge/edge.yaml
- confidence: inferred
  path: blocks/9-composition/architecture.yaml
- confidence: inferred
  path: crates/cloudspec/format/table.yaml
- confidence: inferred
  path: crates/cloudspec/src/arch/load.rs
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
  path: crates/cloudspec/tests/load
- confidence: inferred
  path: crates/cloudspec/tests/simulate
- confidence: inferred
  path: docs/cli.md
- confidence: inferred
  path: docs/layers.md
revision: 3
---
## Epic

Decomposes `epic:resilience-and-networking` (scope: endpoint protection). Holds the rate and body
limits of `story:edge-routes`, which `story:ingress-routes` supersedes.

## Order

After `story:endpoint-balancing` (it declares `cloud.shared.RequestKey`, which this story extends) and after `story:route-actions` (both change `cloud.architecture.Route` and the `route` section of the table; the route protection needs the routes of `story:ingress-routes`).

## Context

- `cloud.limits.Rate` (`blocks/6-platform/limits.yaml`) is a run-time limit of a scope ("OPEN: is
  a rate per caller, per endpoint, or per scope as a whole? Taken: per scope as a whole"), and its
  comment says a rate is enforced per request in the data plane, at the edge for public endpoints.
  No construct of the architecture says what an endpoint takes from one caller.
- `story:endpoint-balancing` declares `cloud.shared.RequestKey` (client address, header, cookie).

## Layer

The value types in layer 6 (`cloud.limits`, "the limits a workload or an endpoint consumes"),
naming only values and `cloud.shared.RequestKey` (layer 0). The field on `cloud.edge.Endpoint`
(layer 7) and on `cloud.architecture.Route` (layer 9) names those types downward; layer 6 names no
endpoint and no route. The layer rule allows it. `cloud.limits.Rate` and its taken OPEN stay as
they are: this declares what an endpoint takes, the scope limit is a separate run-time record.

## Construct

- blocks/:
  - `blocks/0-protocols/shared.yaml`: `cloud.shared.RequestKey` gains `Principal` (the caller the
    edge authenticated).
  - `blocks/6-platform/limits.yaml`: `cloud.limits.RateLimit {max_requests, window_seconds,
    per?: cloud.shared.RequestKey}` (the names of `cloud.limits.Rate`), `cloud.limits.QuotaPeriod`
    (`Hour`, `Day`), `cloud.limits.Quota {max_requests, period, per}`,
    `cloud.limits.RequestLimits {max_request_bytes?, max_connections?}`, and
    `cloud.limits.Protection {rate?, quota?, limits?}`.
  - `blocks/7-edge/edge.yaml`: field `cloud.edge.Endpoint.protection`;
    `blocks/9-composition/architecture.yaml`: field `cloud.architecture.Route.protection`, which
    replaces the endpoint protection for the requests of that route.
- Format: `blocks.endpoints.fields.protect` and `route.protect`: `{rate?: {requests, window_s,
  per?}, quota?: {requests, period: hour | day, per}, request_bytes?, connections?}`.
- The load profile (`cloudspec-load/1`) gains `journeys.<name>.callers`, a whole number of at
  least 1 (default 1): the arrivals of the journey are spread in turn over that many caller keys.

## Check rules, each with one broken example

| rule | refuses | broken example |
|---|---|---|
| `protection_form` | no mapping, a field it does not declare, a number that is no whole number of at least 1, another `period`, a header key without `name` | `architectures/broken/protection_form.yaml`: `protect: {rate: {requests: 0, window_s: 1}}` |
| `protection_key_unreadable` | a header or principal key, a cookie key or `request_bytes` on an endpoint of `layer: l4` (no request to read); `connections` is allowed there | `architectures/broken/protection_key_unreadable.yaml`: an `l4` endpoint with `protect: {request_bytes: 1048576}` |
| `load_payload_over_limit` (with `--load`) | a journey that enters through a protected endpoint with `payload.request_bytes` above its `request_bytes`: every request of it would be refused | `architectures/broken/load_payload_over_limit.load.yaml`, checked with the new `architectures/protected.yaml` |

`load_unknown_field` and `load_form` take `callers` into account.

## Simulate

The endpoint is a part on the path of a journey; a request refused there fails, and no part past
it is called.

- `rate`: a token bucket of `requests` per `window_s` for each caller key; a request over it
  fails.
- `quota`: a key that sent `requests` in the current period fails the next ones; a period longer
  than the run counts from the start of the run.
- `request_bytes`: a request whose `payload.request_bytes` is above it fails.
- `connections`: at most that many requests that entered through the endpoint are in flight; one
  more fails at once.
- Known answers, `architectures/protected.yaml` with `protected.load.yaml`: one caller at twice
  its rate limit fails half its requests within 0.02; with `callers: 2` at the same total rate it
  fails none. Without `protect` every existing known answer is unchanged.

## Generate targets

- kubernetes: refused by name (`endpoint_protection_unmapped`), the member on the endpoint or the
  route: neither an Ingress nor the Gateway API has a standard form for it; the rest is written.
- systemd: refused with the endpoint (`block_no_systemd_form`).
- weft: refused with the endpoint (`weft_network_unsupported`), the message naming `protect`.

## Runtime ports

None of its own (`ports_note`): the edge of the runtime applies it behind `edge` (public) or
`endpoints` (internal), which the endpoint already needs.

## Docs

`docs/layers.md`: a new section Endpoint protection beside § Load balancing, § Load profiles
(`callers`, `load_payload_over_limit`), § Simulate; `docs/cli.md` § check, § Rules of the check,
§ generate kubernetes.

## Domain relations

- Protection -> Endpoint and Protection -> Route: values held by the entity and gone with it; no
  relation of their own.
- Route -> Endpoint, which a route protection overrides for its requests: inferable
  (`blocks/9-composition/architecture.yaml`, `cloud.architecture.Route` relation `endpoint`).
- A caller key names no entity: it is a value read from each request at run time.

## Acceptance

`cloudspec simulate` on `architectures/protected.yaml` fails half the requests of one caller sent
at twice its rate limit and none when the same rate comes from two callers, `generate kubernetes`
refuses the protection by `endpoint_protection_unmapped` and writes the rest, and each of the three
broken examples is refused by its own rule alone.

Observable outcomes:

- The two rate known answers and a request-size answer are tests in
  `crates/cloudspec/tests/simulate/`.
- `cloudspec check --load` names `load_payload_over_limit` with the journey as subject.
- Each new test runs under 60 s and the test step stays within 120 s.

