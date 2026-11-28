---
format: aep.planning-md/3
id: story:protocol-sip
kind: story
status: draft
title: 'The sip protocol block: transports, framing, URIs, security options, transactions and a listener'
relations:
- serves: vision:cloudspec
- decomposes: epic:protocols
- depends_on: story:blocks-skeleton
scope:
- confidence: inferred
  path: blocks/0-protocols/shared.yaml
- confidence: inferred
  path: blocks/0-protocols/sip.yaml
- confidence: inferred
  path: blocks/ess-inputs.yaml
- confidence: inferred
  path: blocks/system.yaml
revision: 2
---
## Epic

Decomposes `epic:protocols`: the ingress protocol of voice and messaging workloads, and the
protocol the SIP contracts (`story:contract-sip-registrar`, `story:contract-sip-outbound-proxy`)
name.

## Context

`docs/layers.md` § 0: name `sip`; transports `udp` and `tcp` (`websocket` is added with its block);
framing a start line, headers and a body with a length; addressing `sip` and `sips` URIs, an
address of record and a contact; security options none, TLS (`sips`), digest authentication,
default deny; exchange transactions (request, provisional and final responses) and dialogs; the
request methods and response classes as value types; a listener.

## Scope

- `blocks/0-protocols/sip.yaml`; its identifiers and value types in
  `blocks/0-protocols/shared.yaml`; the domain in `blocks/system.yaml` and `blocks/ess-inputs.yaml`.
  Those three files are shared by every block story; such stories merge one after another.

## Acceptance

- Given `blocks/` at this story's commit, `ess specify validate --path blocks --strict-requires`
  exits 0, and `ess specify compile --path blocks --format json` lists the domain `cloud.sip` with
  its listener entity, transports referring to `cloud.udp` and `cloud.tcp`, the value types of
  request methods and response classes, and the refusal of a listener whose security option `sip`
  does not declare, where before no `cloud.sip` existed.
- `cloud.sip` names no block outside layer 0.
