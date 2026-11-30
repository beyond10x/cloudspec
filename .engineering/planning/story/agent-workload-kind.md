---
format: aep.planning-md/3
id: story:agent-workload-kind
kind: story
status: implemented
title: An agent is a workload kind of its own in cloudspec and survives translation
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
- informed_by: epic:runtimes
revision: 7
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T15:45:16Z", actor: "human:operator", revision: 5}
- {from: "proposed", to: "active", at: "2026-11-30T15:45:16Z", actor: "human:operator", revision: 6}
- {from: "active", to: "implemented", at: "2026-11-30T15:45:16Z", actor: "human:operator", revision: 7, decided_on: {"recorded":{"test_result":1}}}
---
# An agent is a workload kind of its own in cloudspec and survives translation

## Context

The owner, 2026-11-28 (relayed by the agentic operator): "cloudspec itself will then, as a
workload, just have an agent, just the same thing as an agenticspec agent; this is what we keep;
weft will have a runtime for this conceptual agent, and that will be the agent runtime." About 02:35 CET:
"cloudspec should only know agenticspec as a sort of deployment artifact, in the same way as a
Docker Compose is a deployment artifact."

- `agent` is a workload kind of cloudspec's own, declared in the workload blocks
  (`epic:building-blocks`) with its settings (the agent document by digest, the runtime by digest,
  task, model routes, bounds) and the shapes job, scheduled and persistent. An agent never becomes
  a generic process in cloudspec.
- Any inbound translator whose source declares an agent maps it to this kind (an agenticspec
  deployment bundle, `story:translate-in-agenticspec`, is one such source); an architecture written
  by hand uses it directly.
- Which runtime serves an agent workload is a binding of the role `agent-runtime`
  (`epic:runtimes`). `generate-out-weft` hands it to weft as an `Agent` workload; other targets
  (`generate-out-kubernetes`) lower it to a container running the runtime, recorded as mapped with
  loss in the coverage report.
- cloudspec says nothing about how an agent is drawn; a product that shows one may embed another
  tool's rendering, and that is the product's concern.

## Acceptance

The architecture check accepts a hand-written example architecture with an agent workload in each
shape (job, scheduled, persistent), with no translator involved, and refuses an agent workload
without the digest of its agent document or of its runtime, naming the missing setting.
