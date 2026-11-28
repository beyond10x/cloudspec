---
format: aep.planning-md/3
id: story:generate-kubernetes-network-rules
kind: story
status: implemented
title: 'Kubernetes generator: default-deny network rules from links and egress'
summary: One allow rule per link and per addressed egress destination, deny everything else; coverage names what got no rule
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
- depends_on: story:generate-out-kubernetes
- informed_by: epic:realization
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T08:38:29Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-28T08:38:29Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-28T08:38:39Z", actor: "human:operator", revision: 5, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:translation`: network rules in the Kubernetes outbound generator, after
`story:generate-out-kubernetes`.

## Context

- A consumer's requirement R76, relayed 2026-11-28: the next bundle packs several units (a server,
  a second long-running service, gateways, agent workloads), and they must be separated from each
  other on the cluster.
  - Observed at main f8b9930 with 1 unit, 44 external parts and 22 egress entries: no network rule
    is written.
- The port design names the mapping: a link becomes a NetworkPolicy (`docs/platform-ports.md`,
  N4 and C9).
- Default deny: a unit accepts traffic only from the units a link names. It reaches only those
  units and the egress destinations its parts declare. Everything else is denied. Nothing is
  granted that the input does not declare (`docs/boundary.md` § Translation).
- What the input must carry, per link and per egress entry:
  - Per link: the served port and protocol on the target unit. These come from agenticspec's
    served ports and ingress fields (`ingress[].{unit, part, port, bind}`). A link whose target has
    no served port gets a rule for the whole unit, mapped with loss.
  - Per egress entry: an address a NetworkPolicy can hold (a CIDR, or a namespace and labels
    inside the cluster). NetworkPolicy has no DNS names. An egress entry that is only a name, or a
    reach `{name}`, gets no rule and is mapped with loss, unless the binding resolves the name to
    an address.
  - Per target: whether its network plugin enforces NetworkPolicy, from the binding's
    `target.network_policy: enforced | not_enforced`, read when present.

## Scope

- `crates/cloudspec` (the generator and its coverage), golden manifests under `fixtures/`.

## Acceptance

- From a fixture bundle with three units, two links between them and two egress entries (one with
  an address, one by name only), the generator writes:
  - one default-deny NetworkPolicy per namespace;
  - one allow rule per link, on the target unit's served port;
  - one egress rule for the addressed destination;
  - DNS egress to the cluster's resolver;
  - output equal to committed golden files.
- The coverage report names each link and egress entry that got no rule, with the reason: no
  served port, or a destination with no address.
- With `target.network_policy: not_enforced`, every network rule is still written and mapped with
  loss ("the target does not enforce network rules").
- With `not_enforced`, admission refuses with `network_isolation_unmet` only when a part declares
  that it requires network isolation.
- The same input gives the same bytes. The test step makes no network call.
