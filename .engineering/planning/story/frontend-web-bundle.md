---
format: aep.planning-md/3
id: story:frontend-web-bundle
kind: story
status: implemented
title: 'A frontend workload: a static web bundle by digest on an edge route, with out use ports'
summary: kind frontend, package web_bundle (source, build, digest), route, out use ports; frontend_use_not_public
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
- depends_on: story:workload-ports
- informed_by: story:generate-out-kubernetes
- depends_on: story:contract-image-build
scope:
- confidence: cited
  path: crates/cloudspec/src/generate.rs
- confidence: cited
  path: crates/cloudspec/src/translate.rs
- confidence: cited
  path: docs/layers.md
- confidence: cited
  path: fixtures/
revision: 7
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T08:38:29Z", actor: "human:operator", revision: 4}
- {from: "proposed", to: "active", at: "2026-11-28T08:38:29Z", actor: "human:operator", revision: 5}
- {from: "active", to: "implemented", at: "2026-11-28T09:19:54Z", actor: "human:operator", revision: 7, decided_on: {"recorded":{"test_result":1}}}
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

## Bundle mapping and Kubernetes lowering

Agreed with agenticspec on 2026-11-28 for a consumer's R82:

- A bundle unit with `kind: service`, `code: {kind: static, archive, digest}` and a UI role
  (`operator-ui`, later `control-plane-ui`) translates to a workload of kind `frontend` with
  package `web_bundle`. The package's `digest` is the unit's `digest`, and `archive` is
  provenance. Its ingress (`port`, `bind`) gives the route.
- `upstream: {unit, port, path}` translates to a route on the same endpoint at `path`, forwarded to
  that unit's port, plus a `use` port linked to it. The proxy route exposes the upstream, so
  `frontend_use_not_public` does not apply to it.
- Kubernetes lowering, where no edge of cloudspec's serves files: the archive is put into an
  image through the `image_build` contract with build kind `static` (a stock static-file server
  plus the files; `story:contract-image-build`). The generator writes:
  - a Deployment of the built image digest that the binding names, and a Service on the ingress
    port;
  - the forward of `path` to the upstream Service.
  Without a provider and a built digest in the binding, the generator refuses
  `image_build_unprovided`, naming the unit.
- Acceptance: from a fixture bundle with a static UI unit, an upstream and a binding naming the
  built digest, the generator writes the Deployment, the Service and the forward, equal to golden
  files. Without the digest it refuses `image_build_unprovided`.
