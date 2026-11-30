---
format: aep.planning-md/3
id: story:egress-host-names
kind: story
status: implemented
title: A unit with egress resolves names and reaches a host name by its binding address
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T01:19:37Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T01:19:37Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T01:19:37Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A unit that declares egress to a peer known by a host name can resolve the name and reach the
peer under the generated default-deny NetworkPolicies.

Found 2026-11-30 by the operations-platform adopter on its first deploy to a local cluster: a host
name destination gets no rule, the unit then has no egress rule at all, so it also gets no rule
for the cluster's resolver and cannot resolve anything.

## Acceptance

- A unit with any `egress` entry, whether or not the entry got a rule, may reach the cluster's
  resolver (UDP and TCP 53), so a name always resolves.
- A NetworkPolicy holds no host name, so the binding gives its address: a binding field (for
  example `network.addresses: {<host name>: <IP or CIDR>}`, named in `docs/layers/runtimes.md`)
  maps a host name to an address, and an egress entry to that host name becomes an `ipBlock` rule
  with its port, mapped with loss naming the host and the address the binding gave.
- A host name the binding gives no address keeps getting no rule, mapped with loss whose note
  names the binding field that would give one. The generator never widens a rule to any address.
- Goldens: a unit with an egress to `peer.example:5060` and a binding address for it shows the
  ipBlock rule and the resolver rule; without the binding address, only the resolver rule and the
  loss.
