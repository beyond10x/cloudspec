---
format: aep.planning-md/3
id: story:udp-range-peer-by-pods
kind: story
status: implemented
title: A UDP range beside the runtime opens to pods by namespace and labels
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T04:55:12Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T04:55:12Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T04:55:13Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A UDP range beside the runtime opens only to the workloads that send to it, also when those
workloads run outside the architecture: a peer is given as pods by namespace and labels, so the
media range is not opened to a whole address block.

Found 2026-11-30 by the dialer adopter of `story:beside-udp-range`: its media senders are two
workloads of the cluster outside the architecture; an external peer could only be an address, so
the range opened to the whole pod address block.

## Acceptance

- An external part's reach (or the binding for it) may name pods: `{namespace, labels: {<key>: <value>}}`
  with at least one label; a link from such a part to a `{udp_range}` port beside the runtime
  gives an ingress peer with `namespaceSelector` (the namespace's name label) and `podSelector`
  (`matchLabels`), never an `ipBlock`.
- The same peer form works for a link to any other port a NetworkPolicy rule covers.
- Refused by name: empty labels, a label key or value that is no valid label, a namespace that is
  no valid name, and pods together with an address on the same part.
- The coverage records the peer as mapped; the network rules page documents the form beside the
  address form.
- A test fails when such a peer yields an `ipBlock` or a rule without the `podSelector`; the ess
  goldens show one range open to pods by labels.
