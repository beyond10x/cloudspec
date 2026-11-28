---
format: aep.planning-md/3
id: story:frontend-digest-required
kind: story
status: implemented
title: A frontend package names its digest
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T20:40:49Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T20:40:49Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T20:40:49Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:building-blocks`: a frontend package names its digest, as an image does.

## Context

- A catalogue-translating consumer (request C6, 2026-11-28): `image_digest_missing` covers images only; a frontend package without a digest passes the check.

## Acceptance

- A frontend package without a digest is refused by name (a rule beside `image_digest_missing`, named in docs/layers.md).
- Example architectures with frontends carry digests; one broken fixture.
