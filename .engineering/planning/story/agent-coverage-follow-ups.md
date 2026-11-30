---
format: aep.planning-md/3
id: story:agent-coverage-follow-ups
kind: story
status: implemented
title: Runtime digest checked with a binding, translator refusals listed, coverage reason and gap shown
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T16:25:39Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T16:25:39Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T16:25:39Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

Three gaps left by agent-workload-kind and coverage-not-expressed are closed: the check with a
binding refuses an agent whose runtime, given by role, has no digest in the binding; the
translator's refusal `agent_digest_missing` is listed among the refusal names of
`translation/accepts.yaml`; and the coverage table of `render html` shows the reason and the gap of
a `not_expressed` entry.

## Acceptance

- `cloudspec check --binding <b>` on an architecture with an agent whose `package.runtime` is a
  role the binding maps to an image without a digest exits non-zero with `runtime_digest_missing`
  naming the part and the role; with a digest it passes. Without `--binding` the check is as before.
- A test reads the refusal names the translator can write and fails while one of them is missing
  from `translation/accepts.yaml`; `agent_digest_missing` is listed.
- `render html` of a coverage report holding a `not_expressed` entry shows its `reason` and, when
  present, its `gap` in the entry's row; a test pins both.
- `docs/cli.md` names the binding check; the gate (`task check`, `check:spec`, `check:state`,
  `check:ui`, ratchet) passes.
