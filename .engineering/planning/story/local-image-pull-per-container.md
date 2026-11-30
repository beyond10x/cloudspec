---
format: aep.planning-md/3
id: story:local-image-pull-per-container
kind: story
status: implemented
title: Each container of a pod pulls as its own image requires
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T02:04:37Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T02:04:37Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T02:04:37Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A pod whose containers come from different places pulls each one as its own source requires: a
container whose image is local is never pulled, and every other container is pulled as usual.

Found 2026-11-30 by the adopter of `story:ess-runtime-companion`: one local image (a helper
beside the runtime) set `imagePullPolicy: Never` on every container of the pod, the runtime's
included, so the runtime image was never pulled.

## Acceptance

- `generate kubernetes` sets `imagePullPolicy` per container from that container's own image: a
  part named in the binding's `local_images` gets `Never`, any other container keeps the policy
  it had before (none written, or the binding's).
- In a pod of an `ess_system` part with parts beside it, the runtime container's policy follows
  the runtime image and each beside container's policy follows its own image.
- A test with a local image on one beside part and a pulled runtime image fails when the runtime
  container carries `Never`; the coverage names the policy per container.
