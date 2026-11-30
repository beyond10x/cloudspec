# 0. Protocols

`shared` holds every entity identifier and the value types more than one block uses, as in every
pack. An identifier counts as a dependency on the block whose entity it identifies.

A protocol block declares:

| field | what | example values |
|---|---|---|
| name | the protocol | `sip` |
| transport | what it rides on, by protocol block | `sip` over `udp`, `tcp`, `tcp`+TLS, `websocket`; `http` over `tcp`; `grpc` over `http` |
| framing | how one message is delimited on the transport | length-prefixed; start line, headers and body with a length; HTTP/2 frames; WebSocket frames; one datagram |
| addressing | what a peer is named by, and the default ports | host and port; a URI scheme (`http`, `https`, `sip`, `sips`); a service and method (`grpc`) |
| security options | what may protect it, default deny | none, TLS, mutual TLS, digest authentication, bearer token |
| exchange | the message pattern | request and response; datagram; stream; dialog (`sip`) |

Each protocol block also declares its **listener**: an ingress open on an address and port with
one protocol and one security option, and the events of opening, closing and refusing it. The edge
(layer 7) and the contracts (layer 1) name listeners; a protocol names nothing above it.

## Media sessions

The owner, 2026-11-28 about 03:10 CET (relayed by the host operator): media-session ingresses are
transports beside HTTP and WebSocket: SIP with RTP, and a WebSocket audio bridge, where a
telephony platform opens a WebSocket to a workload and streams one call leg.

- `rtp`: media over `udp`: payload type and codec, timing, sequence, the control channel (RTCP);
  security options none or SRTP. Negotiated by a `sip` dialog (session description).
- `media_bridge`: a media session carried over one `websocket`: session start with call metadata
  (caller, callee, call id, codec and rate), audio frames in both directions, control messages
  (the control commands of `media_session`), session end with a reason.
- `media_session`: the abstract ingress a workload declares, "I accept a media session with
  control commands": audio directions, codecs accepted, the control commands it handles
  (`digits`, `hang_up`, `hold`, `resume` off hold, `transfer`, `record_start`, `record_stop`,
  `bridge`, `add_party`, `remove_party`, `set_variable`), the metadata it needs. A service
  contract a workload provides over it (streaming speech-to-text) names it in its port's `over`.
  It names no transport. The binding (layer 10) maps it onto a supported
  transport: `sip` + `rtp`, or `media_bridge`; a binding to a transport that lacks a control
  command or codec the workload needs is refused at admission, naming what is missing.
- KPIs: setup time p99, sessions refused by class, one-way latency, jitter, packet or frame loss,
  sessions ended by reason.

Order inside the layer, no cycle: `shared`; `tcp`, `udp`; `http`, `websocket`, `sip`, `rtp`;
`grpc`, `media_bridge`, `media_session`.
First stories: `story:blocks-skeleton` (`shared`, `tcp`, `udp`, and `artifact_store` of layer 1),
`story:protocol-http`, `story:protocol-sip`, `story:protocol-media-session`; `grpc` and
`websocket` follow in `epic:protocols`.
