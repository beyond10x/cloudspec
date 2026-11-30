---
format: aep.planning-md/3
id: story:source-field
kind: story
status: implemented
title: Provenance on every object from any source (format, digest, object path), kept into target objects and observations
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
- depends_on: story:generate-out-kubernetes
- depends_on: story:translate-in-helm
revision: 6
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T13:30:43Z", actor: "human:operator", revision: 4}
- {from: "proposed", to: "active", at: "2026-11-30T13:30:43Z", actor: "human:operator", revision: 5}
- {from: "active", to: "implemented", at: "2026-11-30T13:30:43Z", actor: "human:operator", revision: 6, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:translation`: provenance, a construct of the format that every inbound translator
fills and every generator and runtime keeps.

## Context

- A runtime's observation maps back to nothing in the source unless the provenance survives
  translation and realization. The `source` value names the source format and its version (for
  example `helm`, `compose`, `kubernetes`, `ess`, `agenticspec-deployment/1`), the source
  document's digest, and the object path inside it (a manifest's kind, namespace and name; a
  Compose service; a bundle unit and its parts).
- The same value for every source; no translator adds fields of its own to it. An architecture
  written by hand carries the source `cloudspec` and the path of its own document.
- An agenticspec deployment design asked for a source field; it is the format's own and serves
  every source.

## Scope

- `blocks/` (a `source` value type on every architecture object and on every observation), the
  translators and generators of `epic:translation` (carry it), the observation contract
  (`story:observation-contract`)

## Acceptance

After translating the Helm fixture and generating Kubernetes manifests from the result, every
object of the architecture and every generated manifest carries the source format, digest and
object path it came from (an annotation in the manifests); the coverage test of every registered
inbound translator fails when one object lacks it.
