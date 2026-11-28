---
format: aep.planning-md/3
id: story:contract-sip-registrar
kind: story
status: draft
title: 'The SIP registrar contract: authenticated bindings of contacts with an expiry'
relations:
- serves: vision:cloudspec
- decomposes: epic:service-contracts
- depends_on: story:kpis-catalogue
- depends_on: story:protocol-sip
scope:
- confidence: inferred
  path: blocks/0-protocols/shared.yaml
- confidence: inferred
  path: blocks/1-contracts/sip_registrar.yaml
- confidence: inferred
  path: blocks/ess-inputs.yaml
- confidence: inferred
  path: blocks/system.yaml
revision: 2
---
## Epic

Decomposes `epic:service-contracts`: the first protocol-bound contract.

## Context

`docs/layers.md` § 1, § SIP services, row `sip_registrar`: register a contact for an address of
record with an expiry, refresh, unregister, look up the contacts of an address, expire; names
`sip`; a register is authenticated (digest challenge, default deny); a lookup returns unexpired
contacts only; a binding ends at its expiry; durability of bindings declared; KPIs in
`kpis/catalogue.yaml`.

## Scope

- `blocks/1-contracts/sip_registrar.yaml`; identifiers and value types in
  `blocks/0-protocols/shared.yaml`; the domain in `blocks/system.yaml` and `blocks/ess-inputs.yaml`
  (shared by every block story; such stories merge one after another).

## Acceptance

- Given `blocks/` at this story's commit, `ess specify validate --path blocks --strict-requires`
  exits 0, and `ess specify compile --path blocks --format json` lists `cloud.sip_registrar` with
  its five operations, its events, a reference to `cloud.sip`, the durability setting, and the
  refusal of an unauthenticated register by name, where before none existed.
- `cloud.sip_registrar` names no block above layer 1.
- Given `kpis/catalogue.yaml`, `task check:kpis` exits 0 with the `sip_registrar` rows checked
  against the events the block now declares.
