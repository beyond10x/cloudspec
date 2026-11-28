---
format: aep.planning-md/3
id: story:contract-sip-outbound-proxy
kind: story
status: draft
title: 'The SIP outbound proxy contract: next hop, flows, failover, hop limit'
relations:
- serves: vision:cloudspec
- decomposes: epic:service-contracts
- depends_on: story:contract-sip-registrar
scope:
- confidence: inferred
  path: blocks/0-protocols/shared.yaml
- confidence: inferred
  path: blocks/1-contracts/sip_outbound_proxy.yaml
- confidence: inferred
  path: blocks/ess-inputs.yaml
- confidence: inferred
  path: blocks/system.yaml
revision: 2
---
## Epic

Decomposes `epic:service-contracts`: the outbound proxy, which looks up contacts at the registrar.

## Context

`docs/layers.md` § 1, § SIP services, row `sip_outbound_proxy`: route an outbound request to its
next hop, keep a flow to a registered client alive, fail over to the next hop of a declared list;
names `sip` and `sip_registrar`; transaction state declared (`stateless`, `transaction`); a request
over its hop limit is refused; TLS to the next hop when declared; no request leaves without a
route; KPIs in `kpis/catalogue.yaml`.

## Scope

- `blocks/1-contracts/sip_outbound_proxy.yaml`; identifiers and value types in
  `blocks/0-protocols/shared.yaml`; the domain in `blocks/system.yaml` and `blocks/ess-inputs.yaml`
  (shared by every block story; such stories merge one after another).

## Acceptance

- Given `blocks/` at this story's commit, `ess specify validate --path blocks --strict-requires`
  exits 0, and `ess specify compile --path blocks --format json` lists `cloud.sip_outbound_proxy`
  with its three operations, its events, references to `cloud.sip` and `cloud.sip_registrar`, the
  transaction-state setting, and the refusals of a request over its hop limit and of a request with
  no route, by name, where before none existed.
- `cloud.sip_outbound_proxy` names no block above layer 1.
- Given `kpis/catalogue.yaml`, `task check:kpis` exits 0 with the `sip_outbound_proxy` rows checked
  against the events the block now declares.
