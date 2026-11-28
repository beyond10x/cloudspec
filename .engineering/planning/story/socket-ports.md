---
format: aep.planning-md/3
id: story:socket-ports
kind: story
status: implemented
title: Unix socket and FIFO ports
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T09:56:27Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-28T09:56:27Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-28T10:28:14Z", actor: "human:operator", revision: 5, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:building-blocks`: a unix socket and a FIFO as served ports (consumer gap 8, relayed 2026-11-28).

## Context

- A port today is a TCP number. A daemon serves clients on a unix socket and hands a jobserver FIFO to its jobs.

## Acceptance

- A port is `{tcp: <n>} | {unix: <path>} | {fifo: <path>}` in the blocks (the bare number stays the TCP form); `ess specify validate` exits 0.
- The architecture check accepts a link to a `unix` port only from a part in the same scope (`socket_cross_scope` otherwise).
- `generate kubernetes` refuses unix and fifo ports by name (`socket_no_kubernetes_form`).

## Consumer note (2026-11-28)

- A link to a `{unix}` or `{fifo}` port takes no protocol word: the protocol is the kind of the target port. The architecture check accepts such a link without `protocol`.
