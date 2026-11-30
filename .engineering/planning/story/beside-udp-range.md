---
format: aep.planning-md/3
id: story:beside-udp-range
kind: story
status: implemented
title: A helper beside the runtime receives media on a UDP range under default deny
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T02:04:36Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T02:04:37Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T02:04:37Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A helper process beside an `ess_system` runtime can receive media on a range of UDP ports (RTP to
ephemeral ports) under the generated default-deny NetworkPolicies, so the adopter that runs a
dialer this way needs no hand-written policy.

Found 2026-11-30 by the adopter of `story:ess-runtime-companion`: its dialer ran end to end on a
local cluster, but inbound UDP to the helper's ephemeral ports was blocked, because a UDP range on
a part placed beside the runtime is refused ("a Service carries no range of UDP ports").

## Acceptance

- A `{udp_range}` port of a part placed beside an `ess_system` part is accepted: it becomes an
  ingress rule of the runtime pod's policy (`allow-<runtime part>`) on UDP with `port` and
  `endPort`, never open to any source by default. When links reach that port, the rule is open
  only to their peers: a part's link gives its pods (podSelector, and namespaceSelector as the
  network rules of links write it); a link from an external part whose `reach.address` is an IP
  or a CIDR, or a host name the binding's `network.addresses` maps, gives that `ipBlock`; an
  external peer with no address gets no peer entry and a loss naming it. When no link reaches
  it, `generate kubernetes` refuses the range by name, naming the port and saying that a link
  to it or `from: any` is missing, unless the port itself carries `from: any`; with `from: any`
  the rule is open to any source and the coverage records it as mapped with loss: "open to any
  source by the author's from: any". `from: any` is documented where the port forms are.
- It gets no Service port and no containerPort (neither holds a range); the coverage records
  that as mapped with loss, naming the range.
- A test and the ess goldens show a helper with a UDP range and the resulting rule; a planted
  defect (the rule not written) fails the test.
