---
format: aep.planning-md/3
id: story:workload-identity-unique
kind: story
status: implemented
title: A workload identity is held by one Defined workload per scope
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T08:52:00Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T08:52:00Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T08:52:00Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A workload identity is held by at most one Defined workload in a scope: DefineWorkload refuses an
identity a Defined workload already holds, and a changed revision retires the earlier workload
before it defines the new one.

## Acceptance

- `cloud.workloads.DefineWorkload` gains an outcome that refuses by name (`IdentityHeld`) when a
  workload in the same scope with the same `identity` is in state Defined; nothing is written.
- An invariant states that no two Defined workloads of one scope share an identity.
- The OPEN at the Workload entity is resolved: a new revision retires the old workload (an existing
  retire command) and then defines the new one; a scenario runs that order and one runs the refusal.
- Where ESS cannot express the guard, the gap goes to ESS as a story with the smallest example, and
  the OPEN names it; the refusal is not faked by a field nobody checks.
- The layer check stays green; the workloads page names the rule.
