---
format: aep.planning-md/3
id: story:route-actions
kind: story
status: draft
title: 'Route actions: rewrite, redirect and a direct response at the endpoint'
relations:
- decomposes: epic:resilience-and-networking
- serves: vision:cloudspec
- depends_on: story:ingress-routes
scope:
- confidence: inferred
  path: architectures/broken/route_action_form.yaml
- confidence: inferred
  path: architectures/broken/route_redirect_loop.yaml
- confidence: inferred
  path: architectures/routes.yaml
- confidence: inferred
  path: blocks/9-composition/architecture.yaml
- confidence: inferred
  path: crates/cloudspec/format/table.yaml
- confidence: inferred
  path: crates/cloudspec/src/arch/rules.rs
- confidence: inferred
  path: crates/cloudspec/src/generate.rs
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
  path: fixtures/kubernetes/routes
- confidence: inferred
  path: translation/kubernetes-kinds.yaml
revision: 2
---
## Epic

Decomposes `epic:resilience-and-networking` (scope: ingress, where each request goes). Holds the
`rewrite`, `redirect` and `respond` of `story:edge-routes`, which `story:ingress-routes`
supersedes.

## Context

A route of `story:ingress-routes` sends a request to a target. A production render mapped on
2026-11-28 also rewrites paths, redirects to https and answers internal paths directly at the
edge (gap G2 of `story:edge-routes`).

## Layer

Layer 9 (composition): fields of `cloud.architecture.Route`. An action names nothing but values;
the route already names its endpoint (layer 7) and target (layer 9). The layer rule allows it.

## Construct

- blocks/, `cloud.architecture.Route` gains `action` (new struct `cloud.architecture.RouteAction`
  with exactly one of `rewrite {path_prefix}`, `redirect {scheme?, host?, path?, status}`,
  `respond {status, body?}`), and `component_id` becomes optional, defined unless the action is a
  redirect or a respond (an invariant, as `cloud.architecture.Link` holds one).
- Format: `routes[].rewrite`, `routes[].redirect`, `routes[].respond`, each citing its field.

## Check rules, each with one broken example

| rule | refuses | broken example |
|---|---|---|
| `route_action_form` | two actions on one route; `redirect` or `respond` with a `to`; `rewrite`, or no action, without a `to`; a redirect status other than 301, 302, 303, 307, 308; a respond status outside 100-599; a rewrite or redirect path not starting with `/`; any action on an endpoint of `layer: l4` or a route with `tls: passthrough` | `architectures/broken/route_action_form.yaml`: `{endpoint: edge, path: /internal, respond: {status: 404}, to: web}` |
| `route_redirect_loop` | a redirect whose scheme, host and path all equal those of the route itself (the endpoint host, `https` when `tls: terminate`, else `http`; the route path) | `architectures/broken/route_redirect_loop.yaml`: a route with `tls: terminate` and `redirect: {scheme: https, status: 301}` |

`route_without_link` and `route_port_unserved` do not apply to a route with `redirect` or
`respond`, which has no target.

## Simulate

No effect on the load model: journeys walk links.

## Generate targets

- kubernetes: `rewrite` and `redirect` are written as the `URLRewrite` and `RequestRedirect`
  filters of a Gateway API `HTTPRoute` with the binding gateway (`story:ingress-routes`), else
  refused by name (`route_needs_gateway`); `respond` has no form in an Ingress or an `HTTPRoute`
  and is refused by name (`route_respond_unmapped`). `translate kubernetes` reads the two filters
  of an `HTTPRoute` back as `rewrite` and `redirect`.
- systemd: refused with the route (`route_no_systemd_form`).
- weft: refused with the route (`weft_network_unsupported`).

## Runtime ports

None beyond the route: the edge of the runtime applies the action (`edge` on a public endpoint,
`endpoints` on an internal one); `ports_note` on each field.

## Docs

`docs/layers.md` § Routes (from `story:ingress-routes`); `docs/cli.md` § generate kubernetes,
§ translate kubernetes, § Rules of the check.

## Domain relations

- Route -> Component becomes zero-or-one: a redirect or a respond has no target. Inferable for the
  existing side (`blocks/9-composition/architecture.yaml`, `cloud.architecture.Route` relation
  `component`, one); the optional form is the change this story makes in that ESS document, held
  by an invariant that `ess specify validate` checks.
- Route -> Endpoint unchanged (`cloud.architecture.Route` relation `endpoint`).

## Acceptance

An architecture with a rewrite, a redirect to https and a direct 404 on one endpoint passes
`cloudspec check`, `generate kubernetes` with a gateway writes the rewrite and the redirect as
`HTTPRoute` filters and refuses the 404 by `route_respond_unmapped`, and each of the two broken
examples is refused by its own rule alone.

Observable outcomes:

- `architectures/routes.yaml` gains the three actions; its golden fixture holds both filters.
- The coverage names `route_respond_unmapped` at the path of the respond route.
- The `translate kubernetes` round-trip test names no loss for a rewrite or a redirect.
- Each new test runs under 60 s and the test step stays within 120 s.
