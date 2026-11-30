---
format: aep.planning-md/3
id: story:reference-runtime-contract-fields
kind: story
status: implemented
title: Every field of a contract document is on its reference page
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T05:33:52Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T05:33:52Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T05:33:53Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

The contract reference pages show every field a contract document declares, so a reader of the
`ess_runtime` contract sees its probes, trusted caller, event delivery and durable state there,
and the vision page lists only what cloudspec still lacks.

Found 2026-11-30 while shipping event delivery and durable state: the reference page of the
`ess_runtime` contract leaves out the fields `events` and `state`.

## Acceptance

- The generated reference page of a contract renders each top-level field its contract document
  declares (for `ess_runtime`: probes, trusted caller, events, state, and the rest), each with
  its text; a test fails when a declared field of any contract document is missing from its page.
- Each "Missing:" line of `docs/vision.md` is checked against the code: a line that names what
  is now built is removed or narrowed to what still is missing.
- Build output under any crate's `target/` directory is ignored by git (the root `.gitignore`
  ignores `target/` at every depth).
