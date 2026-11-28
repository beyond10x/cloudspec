---
format: aep.planning-md/3
id: story:runtime-named-abstractly
kind: story
status: implemented
title: The design names the runtime abstractly
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T23:37:16Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T23:37:16Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T23:37:16Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

The design names the runtime abstractly: a runtime is whatever serves the ports the compiled
cloudspec specification yields. No runtime product is named in the design notes except as a
generator target (`generate weft`, `generate kubernetes`, `generate systemd`).

## Acceptance

- The node runtime product the design notes named before is renamed to "runtime" in every
  document, planning body and source file; a fact that was only that product's, and is no
  requirement on any runtime, is dropped.
- `task check:names` fails when the name appears outside `.engineering/evidence/`, in content or
  in a path; it runs in `task check` and as a gate step on every pull request, including one that
  changes only prose.
- `AGENTS.md` states the rule.
