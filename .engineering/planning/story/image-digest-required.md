---
format: aep.planning-md/3
id: story:image-digest-required
kind: story
status: implemented
title: An image names its digest
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T13:23:48Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T13:23:48Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T13:23:49Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:building-blocks`.

## Context

- A production-stack consumer checked its first architecture (68 parts, 83 links) with cloudspec main 9aa52c3 on 2026-11-28; coverage of its 518 objects: 64 mapped, 143 mapped with loss, 311 left out.
- Gap N1: the check accepts an image with no digest and `generate kubernetes` writes the tag as it is, although a workload image is an artifact digest; 21 workloads are tag-only.

## Acceptance

- `cloudspec check` refuses a workload image without `@sha256:<64 hex>` (`image_digest_missing`, naming the part); a local tag stays a binding or command-line matter (`target.images: local`, `--image-tag`).
- Existing fixtures and translator outputs stay valid; a broken fixture shows the rule.
