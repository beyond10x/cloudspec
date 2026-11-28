---
format: aep.planning-md/3
id: story:agenticspec-fixture-bundles
kind: story
status: archived
title: agenticspec fixture bundles vendored with a lock and a coverage test (C7)
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
revision: 3
transitions:
- {from: "draft", to: "archived", at: "2026-11-28T01:40:54Z", actor: "human:operator", revision: 3}
---
## Epic

Decomposes `epic:translation`; agenticspec request C7 (agenticspec `design/deployment.md`, branch
`design/ingress` at `a47e0c9`, § Requests to cloudspec; K16 "The equality test sits with
cloudspec").

## Context

agenticspec commits fixture bundles (`bundles/<architecture>.<binding>.yaml`, one per catalog
architecture with a test binding) and `bundles/sources.sha256`. cloudspec vendors them with a lock
(the agenticspec commit and each bundle's digest) and a coverage test: every fixture translates with
full coverage, every loss named. A new bundle format version gets a translator of its own.

## Scope

- `fixtures/agenticspec/` (the vendored bundles and `lock.yaml`), a POSIX sh or Rust tool that
  vendors them from a named commit, the coverage test

## Acceptance

The lock test fails when one byte of a vendored bundle changes; the coverage test fails when a
fixture translates with an unnamed loss or a refusal; the test step fetches nothing.

## Retired

Retired on 2026-11-28 without implementation. Its content moved into
`story:translate-in-agenticspec` as that translator's sample inputs (`fixtures/agenticspec/`,
committed with a digest, as `fixtures/helm/` holds a chart), with no lock on an agenticspec commit
and no vendoring tool: an agenticspec deployment bundle is one deployment artifact among others.
