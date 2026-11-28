---
format: aep.planning-md/3
id: story:protocol-media-session
kind: story
status: draft
title: 'Media-session ingress: a workload accepts a media session with control commands'
relations:
- decomposes: epic:protocols
- serves: vision:cloudspec
- depends_on: story:protocol-sip
revision: 1
---
# Media-session ingress: a workload accepts a media session with control commands

## Context

Decomposes `epic:protocols`. The owner, 2026-11-28 about 03:10 CET (relayed by the host
operator): media-session ingresses are transports beside HTTP and WebSocket: SIP with RTP, and a
WebSocket audio bridge where a telephony platform opens a WebSocket to a workload and streams one
call leg (session start and end with call metadata, audio both ways, control messages such as
hang-up). A workload declares that it accepts a media session with control commands; cloudspec
maps that onto the supported transports. Design: `docs/layers.md` § 0 Media sessions.

## Acceptance

With blocks `rtp`, `media_bridge` and `media_session` in `blocks/0-protocols/`, an example
architecture whose workload declares a `media_session` ingress (audio both ways, hang-up and
digits) admits with a binding to `media_bridge` and with a binding to `sip` + `rtp`, and a binding
to a transport without hang-up is refused at admission naming the missing control command.

## Scope

- blocks/0-protocols/rtp.yaml
- blocks/0-protocols/media_bridge.yaml
- blocks/0-protocols/media_session.yaml
- examples/ (one valid and one refused architecture)
