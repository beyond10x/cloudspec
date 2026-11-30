---
format: aep.planning-md/3
id: story:agenticspec-part-names-lowered
kind: story
status: implemented
title: A bundle's names that are no label translate to parts under their label
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T01:19:37Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T01:19:37Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T01:19:37Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A deployment bundle whose units carry names that are no RFC 1123 label (an `_`, an upper-case
letter) translates to an architecture whose parts are labels, as `translate kubernetes` already
does, so `generate kubernetes` writes its objects instead of refusing them.

Found 2026-11-30 by the operations-platform adopter on its first deploy to a local cluster: since
the part-name check (`part_name_form`), a bundle part `agent_callers` is refused.

## Acceptance

- `translate agenticspec` lowers each unit and part name to an RFC 1123 label by the same rule
  `translate kubernetes` uses (`crates/cloudspec/src/translate/kubernetes.rs`, one shared
  function): lower case, `_` and `.` to `-`, trimmed to 63; every reference to the name (links,
  `in`, needs, egress `to`, the binding keys it reads) follows it.
- Each lowered name is recorded in the coverage as mapped with loss, naming the source and the
  label; two names that lower to one label are refused (`part_name_collision`), naming both.
- A fixture bundle with a part `agent_callers` translates to `agent-callers`, and
  `generate kubernetes` over it writes `agent-callers` objects with 0 refused.
