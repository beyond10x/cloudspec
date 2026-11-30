---
format: aep.planning-md/3
id: story:contract-port-addresses
kind: story
status: implemented
title: A contract port of a workload has an address every target realizes the same way
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T08:20:37Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T08:20:37Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T08:20:37Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A contract port of a workload has an address that every target realizes the same way: the
architecture says which network the port is reachable on, a linked caller finds the port by one
documented form, and an out port to an external part is carried by the egress rules that part's
reach gives. A target that runs containers (Kubernetes today, weft with its container runtime
next) serves contract ports instead of refusing them.

Found 2026-11-30 by weft: `generate weft` refuses every contract port of `architectures/model-gateway.yaml`
(`weft_network_unsupported`), and no document says what address a contract port has, what a
network spans, how a linked caller finds the port, or how an out port to an external part is
carried.

## Acceptance

- `blocks/` declares the network a contract port is reachable on and the address of a port on
  it. Proposal, to be settled in review before code: a network per scope (`cloud.shared.NetworkId`,
  an entity of the topology block), every part placed in the scope on it, and a port's address
  the part's label and the port's number on that network; a link between parts of two scopes is
  carried by the egress and ingress rules the network rules already write.
- A part whose out port is linked to a contract in port gets the address of that port in one
  documented form (proposal: the variable `<PORT>_ADDRESS` = `host:port`, PORT the caller's port
  name upper-cased with `-` as `_`), and the coverage names it.
- An out port linked to an external part is carried by the egress rule of that part's reach
  (address, binding address, cluster-host token or pods), and its address is that reach.
- `generate kubernetes` realizes it (a Service port per contract in port, the variable on each
  linked caller), and the coverage of `generate weft` names the same construct, so weft's
  container runtime has one model to serve.
- Each new noun is declared in `blocks/` before code uses it; `check:spec` and `check:state` pass.
