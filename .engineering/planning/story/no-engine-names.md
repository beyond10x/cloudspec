---
format: aep.planning-md/3
id: story:no-engine-names
kind: story
status: implemented
title: The public repository names no engine, server or cluster tool
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T13:30:41Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T13:30:41Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T13:30:41Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

The public repository names no engine, server or cluster tool: examples use neutral names, so the
owner rule that cloudspec names no product, image, binary, engine or tool holds outside the
formats cloudspec reads and writes.

## Acceptance

- No engine or tool name appears in docs, fixtures, architectures, code or planning bodies; the
  examples use `engine-a`, `engine-b`, a neutral cache path and "a local cluster".
- Citations of another repository keep their line numbers without naming the tool.
- Format names cloudspec reads or writes stay.
