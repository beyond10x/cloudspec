---
format: aep.planning-md/3
id: story:endpoint-names
kind: story
status: archived
title: An endpoint names its host; the kubernetes target serves dns; the endpoint concept named once
relations:
- decomposes: epic:resilience-and-networking
- serves: vision:cloudspec
- supersedes: story:endpoint-host
scope:
- confidence: inferred
  path: architectures/broken/endpoint_host_form.yaml
- confidence: inferred
  path: architectures/broken/endpoint_host_taken.yaml
- confidence: inferred
  path: crates/cloudspec/format/ports.yaml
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
  path: crates/cloudspec/tests/runtime_ports
- confidence: inferred
  path: docs/boundary.md
- confidence: inferred
  path: docs/cli.md
- confidence: inferred
  path: docs/layers.md
- confidence: inferred
  path: docs/platform-ports.md
- confidence: inferred
  path: fixtures/kubernetes/endpoint-host
- confidence: inferred
  path: fixtures/ports
revision: 3
transitions:
- {from: "draft", to: "archived", at: "2026-11-30T13:30:44Z", actor: "human:operator", revision: 3}
---
## Epic

Decomposes `epic:resilience-and-networking` (scope: ingress and DNS, endpoint naming). Supersedes
`story:endpoint-host` (draft, `epic:building-blocks`): it holds that acceptance whole and extends
it with the layer-review items on endpoints.

## Context

- `cloud.edge.Endpoint.host` is declared in `blocks/7-edge/edge.yaml` but not in the format table
  (`crates/cloudspec/format/table.yaml`, `blocks.endpoints.fields`), so the host of an endpoint can
  only be its part name.
- Layer review (main 08fb5d0), item 3: the endpoint concept has four names (the domain
  `cloud.edge`, the table block `endpoints`, the runtime ports N4 `endpoints` and C2 `edge`), and
  `docs/boundary.md` places endpoint and route in its layer 4. Item 11: a public endpoint of layer
  `l7` needs `dns` and `certificates` (`table.yaml`, field `layer`, `value_needs.l7`), and no
  generate target serves `dns` (`crates/cloudspec/format/ports.yaml`, `targets`).
- Written against `cloudspec-architecture/2` (`story:part-kind-only`, on
  `integration/2026-11-29-40`): an endpoint part is `kind: endpoint` with
  `visibility: public | internal | node_address`.

## Layer

Layer 7 (edge). The host is a field of `cloud.edge.Endpoint`, which names only
`cloud.scope.Scope` (layer 3) and `cloud.workloads.Box` (layer 5); the host is a value and names
nothing. The layer rule allows it.

## Construct

- blocks/: `cloud.edge.Endpoint.host` (exists, type `cloud.edge.Host`). Nothing new is declared.
- Format table: `blocks.endpoints.fields.host`, `from: cloud.edge.Endpoint.host`; a DNS name;
  absent, the part name (as today).

## Check rules, each with one broken example

| rule | refuses | broken example |
|---|---|---|
| `endpoint_host_form` | a host that is no DNS name (labels of `a-z`, `0-9` and `-`, 1-63 characters, not starting or ending with `-`, at most 253 characters, no trailing dot; `*.` only as the first label), and a host on an endpoint of `visibility: node_address` | `architectures/broken/endpoint_host_form.yaml`: `web: {kind: endpoint, visibility: public, host: Shop_Example..org}` |
| `endpoint_host_taken` | a second endpoint with the host of an earlier one (the part name counts as the host of an endpoint without one), as `cloud.edge.AddEndpoint` refuses with `cloud.edge.HostTaken` | `architectures/broken/endpoint_host_taken.yaml`: endpoints `web` and `api`, both `host: shop.example.org` |

## Simulate

No effect on the load model.

## Generate targets

- kubernetes: mapped. Each Ingress the generator writes for a part reached by a link from a public
  endpoint carries that endpoint host in its rule (`spec.rules[].host`); a dedicated endpoint (a
  Service of type `LoadBalancer`) carries it in the annotation `cloudspec/host`. The DNS records
  are left to the cluster and the coverage of the endpoint says so.
- systemd: refused by name, as every endpoint today (`block_no_systemd_form`).
- weft: refused by name, as every endpoint today (`weft_network_unsupported`), the message naming
  the host.
- `translate kubernetes`: each `host` of an Ingress rule becomes an endpoint
  `{kind: endpoint, visibility: public, host}` on the border, named after the host (dots as `-`),
  linked to the workloads its paths reach; the paths stay a loss until `story:ingress-routes`. A
  `LoadBalancer` Service with the annotation `cloudspec/host` gives its endpoint that host.

## Runtime ports

A public endpoint of layer `l7` needs `dns` and `certificates` by its layer (unchanged); `host`
names no port of its own (`ports_note`). The kubernetes target adds `dns` to the ports it serves
(`ports.yaml`, `targets.kubernetes.serves`): it writes the host, the records are the work of the
place it runs, which its coverage says. systemd and weft still do not serve `dns`.

## Docs

- `docs/layers.md`: the host in § Endpoints below HTTP; one paragraph naming the endpoint concept
  once: kind `endpoint` in a document, `cloud.edge.Endpoint` in blocks, the table block `endpoints`,
  and the runtime ports N4 `endpoints` (exposure on a node) and C2 `edge` (a public address) that
  serve it; § Rendered Kubernetes manifests, the Ingress row (`docs/layers.md:1336`), hosts kept;
  § Derived runtime ports, kubernetes serves `dns`.
- `docs/boundary.md`: endpoint in layer 7, route in layer 9.
- `docs/cli.md`: § generate kubernetes, § translate kubernetes, § Rules of the check.

## Domain relations

- Endpoint -> Scope: many-to-one, the endpoint references its scope, which outlives it; inferable
  (`blocks/7-edge/edge.yaml`, `cloud.edge.Endpoint`, relation `scope`).
- Endpoint -> host: one host per endpoint and one endpoint per host; inferable
  (`blocks/7-edge/edge.yaml`, `cloud.edge.Endpoint` field `host`, and `cloud.edge.AddEndpoint`
  outcome `host-taken` with error `cloud.edge.HostTaken`).

## Out of scope

Further names of an endpoint, zones, records, TTL and name failover: `decision-blocker:dns-name-owner`.

## Acceptance

An architecture whose public endpoint declares `host: shop.example.org` passes `cloudspec check`,
`generate kubernetes` writes that host into the Ingress rule with no `port_not_served` for `dns`,
`translate kubernetes` of the output gives the endpoint and its host back, and each of the two
broken examples is refused by its own rule alone.

Observable outcomes:

- `cloudspec check architectures/broken/endpoint_host_form.yaml` and `endpoint_host_taken.yaml`
  each exit 1 naming only their rule; every architecture under `architectures/` still passes.
- A golden fixture (`fixtures/kubernetes/endpoint-host`) shows an Ingress rule with the host and
  one with the part name as host (an endpoint without `host`).
- `cloudspec ports` and the kubernetes coverage on that fixture list `dns` as served; the systemd
  and weft coverage still refuse it by name.
- The `translate kubernetes` round-trip test names no loss for the host.
- Each new test runs under 60 s and the test step stays within 120 s.
