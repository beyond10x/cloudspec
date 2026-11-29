---
format: aep.planning-md/3
id: story:dead-outcome-pairs
kind: story
status: implemented
title: No command declares an outcome an earlier outcome always answers first
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T16:06:13Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T16:06:13Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T16:06:13Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

No command of the blocks declares an outcome that an earlier outcome always answers first, and the
gate refuses a new one, so a runtime never implements a refusal nobody can reach.

Found 2026-11-29 by the runtime team (gap 1 of the groups and storage gaps): RemoveGroup's
`no-such-group` (`when_related exists: false`) was the same case as `unknown_instance`, which
answers first. The groups-and-storage unit removed that pair for RemoveGroup and AddToBorder; 12
more architecture commands and `cloud.edge.RemoveEndpoint` carry it.

## Acceptance

- Each of the 13 commands loses its unreachable outcome (or makes it reachable where it means
  something different), with a scenario per command that pins the answer the runtime gives.
- A gate step finds, over `blocks/`, an outcome whose `when_related` on the subject's own row with
  `exists: false` sits behind an `unknown_instance` answer for the same row, and fails naming the
  command; it has a fixture test for both sides.
- check:state stays green.
