---
format: aep.planning-md/3
id: story:socket-ports
kind: story
status: draft
title: Unix socket and FIFO ports
relations:
- decomposes: epic:building-blocks
revision: 1
---
## Epic

Decomposes `epic:building-blocks`: a unix socket and a FIFO as served ports (consumer gap 8, relayed 2026-11-28).

## Context

- A port today is a TCP number. A daemon serves clients on a unix socket and hands a jobserver FIFO to its jobs.

## Acceptance

- A port is `{tcp: <n>} | {unix: <path>} | {fifo: <path>}` in the blocks (the bare number stays the TCP form); `ess specify validate` exits 0.
- The architecture check accepts a link to a `unix` port only from a part in the same scope (`socket_cross_scope` otherwise).
- `generate kubernetes` refuses unix and fifo ports by name (`socket_no_kubernetes_form`).
