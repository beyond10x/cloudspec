---
format: aep.planning-md/3
id: story:sessions-compare-and-figures
kind: story
status: implemented
title: Held-session figures are compared, sessions may be unlimited, and non-KPI figures keep value and unit
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T17:17:37Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T17:17:37Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T17:17:37Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

Held-session figures are compared like every other simulated figure, a part may hold sessions
without a stated limit, and a measured figure that is not yet a KPI keeps its value and unit so a
later KPI can take it up.

Found 2026-11-29 by an SRE consumer after adopting held sessions and `compare` (gaps N29, N30,
N31): simulate's mean held sessions landed within 1 % of its measured mean, but `compare` reads no
`per_session`; parts that state no capacity cannot be held; and figures without a KPI keep only a
name and text.

## Acceptance

- `compare` reads `per_session.<part>.<kpi>` and compares a measured figure bound to a part's
  session KPI; a test with a handwritten simulate answer shows within and outside.
- `parts.<p>.sessions: unlimited` is accepted: the part holds sessions with no refusals and still
  reports held mean, p95 and max; the refused share is 0. `check --load` still refuses a held part
  with no `sessions` at all.
- In `cloudspec-measured/1`, a `no_field` figure may carry `value` and `unit` beside its name and
  reason; `check` refuses a value without a unit; `compare` lists such figures apart, as no KPI yet,
  never as a pass.
- Outputs for inputs without these fields are unchanged byte for byte.
