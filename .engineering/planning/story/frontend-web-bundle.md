---
format: aep.planning-md/3
id: story:frontend-web-bundle
kind: story
status: draft
title: 'A frontend workload: a static web bundle by digest on an edge route, with out use ports'
summary: kind frontend, package web_bundle (source, build, digest), route, out use ports; frontend_use_not_public
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
- depends_on: story:workload-ports
- informed_by: story:generate-out-kubernetes
revision: 2
---
## Epic

Decomposes `epic:building-blocks`: the `frontend` workload kind and its `web_bundle` package.

## Context

- A consumer's owner decided on 2026-11-28 (relayed) that an app is a frontend plus a service.
  Today cloudspec has artifacts by digest (layer 4) and edge routes (layer 7), but no part that
  says "serve this bundle on this route", and no way for a frontend to declare what it calls.
- The construct, its fields and its rule are in `docs/layers.md` § 5 Frontends:
  - `package.kind: web_bundle`, with `package.source.{repository, commit}`,
    `package.build.{command, output}` and `package.digest`;
  - `route.{endpoint, path}`;
  - out `use` ports only;
  - the refusal `frontend_use_not_public`.

## Scope

- `blocks/` (the workload kind and package), `crates/cloudspec` (the architecture model, the
  checker rule, the Kubernetes lowering), `fixtures/`.

## Acceptance

- `ess specify validate --path blocks --strict-requires` exits 0 with the kind `frontend` and the
  package kind `web_bundle` declared.
- The architecture check accepts a fixture with one frontend whose route is on a public endpoint
  and whose `use` port links to a service's in port exposed by a `public_channel`. It refuses, by
  name, these variants:
  - the provider port not public (`frontend_use_not_public`);
  - a frontend with an in, `need` or `secret` port (`port_kind_direction`);
  - a frontend with no `package.digest`.
- `generate kubernetes` writes the frontend as a route to a static server holding the bundle by
  digest, equal to a committed golden file. `source` and `build` are kept as provenance
  annotations, and no build runs.
