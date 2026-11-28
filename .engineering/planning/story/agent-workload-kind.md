---
format: aep.planning-md/3
id: story:agent-workload-kind
kind: story
status: draft
title: An agent is a workload kind of its own in cloudspec and survives translation
relations:
- decomposes: epic:building-blocks
- serves: vision:cloudspec
- informed_by: epic:runtimes
revision: 1
---
# An agent is a workload kind of its own in cloudspec and survives translation

## Context

The owner, 2026-11-28 (relayed by the agentic operator): "cloudspec itself will then, as a
workload, just have an agent, just the same thing as an agenticspec agent; this is what we keep;
weft will have a runtime for this conceptual agent, and that will be Loom." An agenticspec agent
part must not become a generic process in cloudspec.

- The workload blocks (`epic:building-blocks`) carry the kind `agent` with its settings (the agent
  document by digest, the runtime by digest, task, model routes, bounds) and the shapes job,
  scheduled and persistent.
- `translate-in-agenticspec` maps an agent part to this kind; `generate-out-weft` hands it to
  weft as an `Agent` workload, which weft runs as a Loom agent (weft story `agent-loom-runtime`).
- Other targets (`generate-out-kubernetes`) lower it to a container running the runtime; that
  lowering is recorded as mapped with loss in the coverage report.

## Acceptance

Translating an agenticspec fixture bundle yields one cloudspec workload of kind `agent` per agent
part, none of kind process, and the coverage report lists every agent part as mapped.
