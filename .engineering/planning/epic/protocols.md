---
format: aep.planning-md/3
id: epic:protocols
kind: epic
status: draft
title: 'Protocols: layer 0, the transports and ingresses a part speaks'
summary: 'shared and one block per protocol (tcp, udp, http, grpc, websocket, sip): transport, framing, addressing, security options, a listener'
relations:
- serves: vision:cloudspec
revision: 1
---
## Order

The owner, 2026-11-28 about 03:00 CET (dictated): cloudspec is layered; the lowest layer gives the
ingresses, one of them SIP, "the transport thing"; the SIP stuff is protocol stuff, whereas managed
services are contracts.

## Outcome

Layer 0 of the ESS system `cloud` exists in `blocks/0-protocols/`: `shared` and one block per
protocol (`tcp`, `udp`, `http`, `grpc`, `websocket`, `sip`). Each protocol block declares its name,
the protocol blocks it rides on (transport), framing, addressing, security options (default deny)
and exchange pattern, and a listener: an ingress open on an address and port with one protocol and
one security option. The pack has the layout orgspec and agenticspec share, so metaspec reads it.
Serves objective 1 of `vision:cloudspec`. Design: `docs/layers.md` § 0.

## Scope

- The pack skeleton: `blocks/system.yaml`, `blocks/ess-inputs.yaml`, `blocks/0-protocols/shared.yaml`
  and the transports `tcp` and `udp` (`story:blocks-skeleton`).
- `http` (`story:protocol-http`) and `sip` (`story:protocol-sip`); `grpc` and `websocket` follow
  as stories of this epic.
- The listener of each protocol, with its events of opening, closing and refusing.

## Out of Scope

- Endpoints and routes of an architecture (layer 7 `edge`) and the layer check:
  `epic:building-blocks`.
- Contracts of managed services (layer 1): `epic:service-contracts`.
- Wire codecs, parsers or any implementation of a protocol; adapters (`epic:realization`).

## Acceptance

- `ess specify validate --path blocks --strict-requires` exits 0 with `shared` and the six protocol
  blocks, and `task check` runs it.
- `ess specify compile --path blocks --format json` lists the domains `cloud.tcp`, `cloud.udp`,
  `cloud.http`, `cloud.grpc`, `cloud.websocket` and `cloud.sip`, each with a listener entity and the
  descriptor fields of `docs/layers.md` § 0.
- No protocol block names a block outside layer 0, and the transport references inside layer 0
  form no cycle (`tcp`, `udp`; `http`, `websocket`, `sip`; `grpc`).

## Ambiguities

- Whether `quic` and TLS are protocol blocks of their own or security and transport options:
  inferable; the first stories take TLS as a security option and leave `quic` out.
