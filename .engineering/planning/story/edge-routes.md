---
format: aep.planning-md/3
id: story:edge-routes
kind: story
status: archived
title: Edge routes beyond host and path
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 2
transitions:
- {from: "draft", to: "archived", at: "2026-11-30T13:30:44Z", actor: "human:operator", revision: 2}
---
## Epic

Decomposes `epic:building-blocks`.

## Context

- A consumer mapped a rendered production stack (518 objects, 342 of them custom resources) into cloudspec on 2026-11-28 and found generic-block gaps. The owner's rule: the lower layers are vendor-free; a Kubernetes or vendor kind is only translator input or a binding. Design agreed with the consumer on 2026-11-28. Fixtures are synthetic and neutral; the consumer keeps its real render as a private acceptance test.
- Gap G2: 11 endpoints, 42 routes: host and path prefix, rewrite, redirect to https, direct responses for internal paths, rate and body limits, a certificate per listener, internal versus public endpoints.

## Acceptance

- A route accepts `match: {host, path_prefix}`, `rewrite`, `redirect: https`, `respond: {status}`, `limits: {rate, body}`; an endpoint accepts `exposure: internal | public` and a listener `certificate` by name.
- The check refuses a route with both `respond` and a target, and a public listener without a certificate (`certificate_missing`).
- `generate kubernetes` writes Gateway API routes; a construct the target lacks is mapped with loss by name; golden files.
