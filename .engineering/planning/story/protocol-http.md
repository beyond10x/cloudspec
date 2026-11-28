---
format: aep.planning-md/3
id: story:protocol-http
kind: story
status: draft
title: 'The http protocol block: transport, framing, addressing, security options, a listener'
relations:
- serves: vision:cloudspec
- decomposes: epic:protocols
- depends_on: story:blocks-skeleton
scope:
- confidence: inferred
  path: blocks/0-protocols/http.yaml
- confidence: inferred
  path: blocks/0-protocols/shared.yaml
- confidence: inferred
  path: blocks/ess-inputs.yaml
- confidence: inferred
  path: blocks/system.yaml
revision: 2
---
## Epic

Decomposes `epic:protocols`: the protocol most endpoints speak.

## Context

`docs/layers.md` § 0: name `http`; transport `tcp`; framing a start line, headers and a body with a
length, or HTTP/2 frames; addressing a URI with scheme `http` or `https`, host, port and path;
security options none, TLS, mutual TLS, bearer token, default deny; exchange request and response;
a listener.

## Scope

- `blocks/0-protocols/http.yaml`; its identifiers and value types in
  `blocks/0-protocols/shared.yaml`; the domain in `blocks/system.yaml` and `blocks/ess-inputs.yaml`.
  Those three files are shared by every block story; such stories merge one after another.

## Acceptance

- Given `blocks/` at this story's commit, `ess specify validate --path blocks --strict-requires`
  exits 0, and `ess specify compile --path blocks --format json` lists the domain `cloud.http` with
  its listener entity, its transport referring to `cloud.tcp`, and the refusal of a listener whose
  security option `http` does not declare, where before no `cloud.http` existed.
- `cloud.http` names no block outside layer 0.
