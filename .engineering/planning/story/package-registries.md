---
format: aep.planning-md/3
id: story:package-registries
kind: story
status: implemented
title: Package registries for every package format a build uses
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T01:19:38Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T01:19:38Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T01:19:38Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

An architecture can need, and the managed-service catalog can offer, a package registry for each
package format a build uses: Go modules, Maven artifacts, npm packages, Helm charts and Rust
crates, beside the container registry that exists, so a build pool and a deployment fetch and
publish their dependencies from registries the cloud hosts.

Asked 2026-11-30 by the owner: artifact registries in the sense of a Go module proxy, a Maven
repository, an npm registry, a Helm chart repository and a crate registry, hosted or managed
services in the scheduler consumer; each one is built in-house, so the contract names no product.

## Acceptance

- A layer 1 contract `package_registry` (contracts/core/package_registry.yaml, listed in
  docs/layers/contracts.md and the pack table): operations publish a version (name, version,
  content; a published version is never revised, a second publish of it is refused
  `version_exists`), fetch a version by name and version (bytes whose digest is recorded at
  publish), list the versions of a name, resolve a range or tag to a version, and withdraw a
  version (it stays fetchable by exact version for builds that pinned it, and is no longer
  resolved); access by right per caller (`read`, `publish`, `admin`), default deny
  (`access_denied`); a guarantee `format` with the values `go_module`, `maven`, `npm`, `helm`,
  `crate`, one per registry; upstream mirroring declared as a guarantee (`none` or `mirror`, a
  mirror records the upstream digest and refuses a changed one, `upstream_digest_changed`);
  durability declared. KPIs: fetch and publish latency p99, digest mismatches (gate, 0), each a
  row of kpis/catalogue.yaml with `status: planned`.
- An architecture's need is `{contract: package_registry, format: <format>}`; the check refuses
  an unknown format by name.
- `cloud.services.OfferingKind` gains `go-proxy`, `maven-repository`, `npm-registry`,
  `helm-repository`, `crate-registry` and `container-registry`, in a new `OfferingCategory`
  `development`; each kind names the contract and format it serves in the block.
- Scenarios publish one offering of each new kind and read its category; the block, the contract
  and the docs name no product, vendor or upstream service.
