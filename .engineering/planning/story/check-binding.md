---
format: aep.planning-md/3
id: story:check-binding
kind: story
status: implemented
title: cloudspec check --binding runs the rules that need a binding
relations:
- decomposes: epic:runtimes
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T21:45:18Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T21:45:18Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T21:45:19Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:runtimes`: `cloudspec check --binding <file>` runs the rules that need a binding.

## Context

- A catalogue-translating consumer (request C2, 2026-11-28): `session_without_channel` and `certificate_missing` (docs/layers.md § 5) run only at admission, so a batch check cannot report them.

## Acceptance

- `cloudspec check [--json] --binding <file> <architecture>` reads the binding and reports `session_without_channel` and `certificate_missing` beside the other rules; without `--binding` the two are not run, and `check --json` says so in one field.
- `--batch` takes one `--binding` per run (applied to each entry) or a binding beside each architecture by a naming rule stated in docs/layers.md; the choice is in the commit.
- A binding that does not belong to the architecture (names a part it lacks) is refused by name.
- Tests for each rule with and without the flag.
