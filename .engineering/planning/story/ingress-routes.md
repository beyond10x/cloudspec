---
format: aep.planning-md/3
id: story:ingress-routes
kind: story
status: draft
title: 'Routes from a border endpoint to any border part and port: match, port, protocol, TLS'
relations:
- decomposes: epic:resilience-and-networking
- serves: vision:cloudspec
- depends_on: story:endpoint-names
- supersedes: story:edge-routes
scope:
- confidence: inferred
  path: architectures/broken/route_endpoint_unknown.yaml
- confidence: inferred
  path: architectures/broken/route_form.yaml
- confidence: inferred
  path: architectures/broken/route_off_border.yaml
- confidence: inferred
  path: architectures/broken/route_overlap.yaml
- confidence: inferred
  path: architectures/broken/route_port_unserved.yaml
- confidence: inferred
  path: architectures/broken/route_protocol_mismatch.yaml
- confidence: inferred
  path: architectures/broken/route_tls_form.yaml
- confidence: inferred
  path: architectures/broken/route_without_link.yaml
- confidence: inferred
  path: architectures/routes.binding.yaml
- confidence: inferred
  path: architectures/routes.yaml
- confidence: inferred
  path: blocks/9-composition/architecture.yaml
- confidence: inferred
  path: crates/cloudspec/format/ports.yaml
- confidence: inferred
  path: crates/cloudspec/format/table.yaml
- confidence: inferred
  path: crates/cloudspec/src/arch/binding.rs
- confidence: inferred
  path: crates/cloudspec/src/arch/mod.rs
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
  path: crates/cloudspec/tests/binding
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

Decomposes `epic:resilience-and-networking` (scope: ingress). Supersedes `story:edge-routes`
(draft, `epic:building-blocks`), split three ways: the match, target and TLS of a route here; its
`rewrite`, `redirect` and `respond` in `story:route-actions`; its rate and body limits in
`story:endpoint-protection`. Its `exposure: internal | public` is the `visibility` of
`cloudspec-architecture/2` already, and its listener certificate is the endpoint `certificate`
already.

## Context

- The format has a route only on a frontend (`crates/cloudspec/format/table.yaml:166`, `route`
  from `cloud.architecture.Route`), while `cloud.architecture.Route`
  (`blocks/9-composition/architecture.yaml:365`) is a record of the composition: host and path of
  an endpoint sent to one border component on one port.
- `translate kubernetes` puts the workloads behind an Ingress on the border and loses its hosts
  and paths (`docs/layers.md:1336`).
- An endpoint reaches a workload by a link today (`{from: <endpoint>, to: <workload>}`). A link
  stays the allowed call (default deny, `cloud.architecture.Link`); a route says which requests of
  the endpoint take it.

## Layer

Layer 9 (composition). A route names an endpoint (`cloud.edge.Endpoint`, layer 7) and a component
of the formation (layer 9); only the composition knows both, so the route is the composition
record and the edge names no route (the comment at `cloud.architecture.Route`). The layer rule
allows it.

## Construct

- blocks/, `cloud.architecture.Route` gains: `path_match` (new enum
  `cloud.architecture.PathMatch`: `Prefix`, `Exact`; absent, prefix, which settles the OPEN on
  `path`), `methods` (list of method names), `headers` (list of a new struct
  `cloud.architecture.HeaderMatch {name, value}`), `protocol` (new enum
  `cloud.architecture.RouteProtocol`: `Http`, `Grpc`, `Websocket`), `tls` (new enum
  `cloud.architecture.RouteTls`: `Terminate`, `Passthrough`), and `to_port` (a port by name)
  beside `port`, at most one of the two, as on `cloud.architecture.Link`.
- Format: a top-level `routes` list (document field, beside `links`), a new `route` section of the
  table like `link`: `{endpoint, path?, path_match?, methods?, headers?, to, port? | to_port?,
  protocol?, tls?}`, each field citing its `cloud.architecture.Route` field. The frontend `route`
  field stays as it is.

## Check rules, each with one broken example

Each example is `architectures/broken/<rule>.yaml`, refused for that rule alone.

| rule | refuses | broken example |
|---|---|---|
| `route_form` | an entry that is no mapping, without `endpoint` or `to`, with a field the table does not declare, a `path` not starting with `/`, a method that is no upper-case token, both `port` and `to_port`, another value of `path_match`, `protocol` or `tls` | a route with `path: api` |
| `route_endpoint_unknown` | an `endpoint` that names no part of kind `endpoint` | a route with `endpoint: gateway`, a workload |
| `route_off_border` | a route whose endpoint or target is not in `border` (`cloud.architecture.NotOnBorder`) | a route to `cart`, which is not on the border |
| `route_without_link` | a route with no link from its endpoint to its target | a route to `web` with no link `{from: edge, to: web}` |
| `route_port_unserved` | a `port` or `to_port` the target serves under no number (published, else served) or name; no port when the target serves none or several | a route with `port: 9999` to a workload serving 8080 |
| `route_overlap` | two routes of one endpoint with the same path, path match, methods and headers | two routes `{endpoint: edge, path: /api}` to different targets |
| `route_protocol_mismatch` | a route `protocol` the listener of its endpoint does not carry (`docs/layers.md` § 0 Protocols, transport), and a path, method, header or protocol on an endpoint of `layer: l4`, which reads no request | `protocol: grpc` on an endpoint of `protocol: websocket` |
| `route_tls_form` | `tls: passthrough` with a path, method or header match (the request is encrypted), `tls: terminate` on an endpoint of `layer: l4` | `tls: passthrough, path: /api` |

`certificate_missing` (`--binding`) also refuses a route with `tls: terminate` whose endpoint has
no certificate in the architecture or the binding.

## Simulate

No effect on the load model: a journey walks links, and every route has its link
(`route_without_link`).

## Generate targets

- kubernetes: mapped. One Ingress (`networking.k8s.io/v1`, no class, no annotations) per public
  endpoint, its rule host the endpoint host (`story:endpoint-names`), one path per route
  (`Prefix` or `Exact`) to the Service of the target on the number callers name; `tls: terminate`
  writes `spec.tls` with the host and the secret `<endpoint>-tls`, its issuance left to the
  cluster, so the target adds `certificates` to the ports it serves. A route with `methods`,
  `headers` or `protocol: grpc` is written as a Gateway API `HTTPRoute` or `GRPCRoute`
  (`gateway.networking.k8s.io/v1`) whose parent is the gateway the binding names
  (`gateway: {name, namespace}`), else refused by name (`route_needs_gateway`); `tls: passthrough`
  is refused by name (`route_tls_passthrough_unmapped`). A route on an internal endpoint is
  refused with its endpoint (`block_unmapped`), as today. A frontend Ingress is unchanged.
- systemd: refused by name (`route_no_systemd_form`), beside its endpoint (`block_no_systemd_form`).
- weft: refused by name (`weft_network_unsupported`), the message naming the route.
- `translate kubernetes`: each path of an Ingress becomes a route on the endpoint of its host,
  with its path type (`ImplementationSpecific` read as prefix, with loss), the backend port as the
  number callers name, `spec.tls` as `tls: terminate` and the endpoint `certificate: entry-point`;
  an `HTTPRoute` or `GRPCRoute` gives its matches the same way (its filters are a loss until
  `story:route-actions`). The class and annotations of an Ingress are a loss. The row of
  `docs/layers.md:1336` says the hosts and paths are kept.

## Runtime ports

A route on a public endpoint needs `edge`, one on an internal endpoint `endpoints`; `tls:
terminate` needs `certificates` (table `route` section, `needs` and `value_needs`). The kubernetes
target serves `certificates` from this story on; systemd and weft do not.

## Docs

- `docs/layers.md`: a new section Routes beside § Endpoints below HTTP; § Bindings in the check
  (`gateway`); § Rendered Kubernetes manifests (the Ingress row); § Derived runtime ports.
- `docs/cli.md`: § generate kubernetes, § translate kubernetes, § Rules of the check.

## Domain relations

- Route -> Endpoint: many-to-one, references; the formation owns its routes; inferable
  (`blocks/9-composition/architecture.yaml`, `cloud.architecture.Route` relation `endpoint`;
  `cloud.architecture.Formation` relation `routes`, owns, many).
- Route -> Component: many-to-one, references, the target a border component; inferable
  (`cloud.architecture.Route` relation `component`; `cloud.architecture.Component.on_border`;
  error `cloud.architecture.NotOnBorder`).
- Link -> Component (the endpoint as caller, the target): inferable (`cloud.architecture.Link`
  relations `caller` and `target`).
- EdgeCertificate -> Endpoint, for `tls: terminate`: inferable (`blocks/7-edge/edge.yaml`,
  `cloud.edge.EdgeCertificate` relation `endpoint`).

## Acceptance

An architecture with a public endpoint and routes by path, method and header to two border
workloads passes `cloudspec check`, `generate kubernetes` writes the Ingress and, with a gateway in
the binding, the `HTTPRoute` for it, `translate kubernetes` of that output gives the same routes
back, and each of the eight broken examples is refused by its own rule alone.

Observable outcomes:

- `architectures/routes.yaml` (with `routes.binding.yaml`) passes the check; its golden fixture
  `fixtures/kubernetes/routes` holds one Ingress with `spec.tls` and one `HTTPRoute`.
- Without the gateway in the binding the coverage refuses the method route as
  `route_needs_gateway`; the systemd and weft coverage refuse each route by name.
- The kubernetes coverage of the fixture has no `port_not_served` for `certificates`.
- The `translate kubernetes` round-trip test names no loss for a host, path or match.
- Each new test runs under 60 s and the test step stays within 120 s.
