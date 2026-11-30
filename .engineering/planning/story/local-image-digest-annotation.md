---
format: aep.planning-md/3
id: story:local-image-digest-annotation
kind: story
status: implemented
title: A local image keeps the digest its bundle states
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T03:31:25Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T03:31:25Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T03:31:26Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A local image whose bundle runtime states its digest keeps that digest: the generated workload
names it, so the bytes that run are pinned even though the target's own store resolves the image
by name and tag.

Found 2026-11-30 by the operations-platform adopter: its bundle runtime carries a digest for a
local image, but the coverage says "by name and tag, without a digest" and no
`cloudspec/image-digest` annotation is written.

## Acceptance

- Where a runtime of a translated bundle is a local image (`target.images local`) and the bundle
  states a `sha256:` digest for it in any form the bundle uses, translate keeps the digest and the
  coverage records it as mapped, not as the loss "without a digest".
- `generate kubernetes` writes the annotation `cloudspec/image-digest` with that digest on the
  workload of every container whose image is local and has a digest, the image reference itself
  staying `name:tag` with `imagePullPolicy: Never`.
- A local image with no digest keeps today's loss and gets no annotation.
- A test with a bundle that states the digest fails when the annotation is missing or when the
  coverage still says "without a digest".
