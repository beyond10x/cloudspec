---
format: aep.planning-md/3
id: story:translate-strict-pools
kind: story
status: implemented
title: translate kubernetes refuses undeclared pool values and reads several pool labels
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T13:24:48Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T13:24:48Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T13:24:48Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A node selector value that no pool declares is refused when asked for, so a typo in a selector no
longer passes as a loss, and a cluster that selects nodes by more than one label is read.

## Acceptance

- `translate kubernetes --strict-pools`: a workload whose node selector names a value of the node
  group label that no pool of `--pools` declares is a refusal (`pool_undeclared`), listed with the
  workload, the label and the value; without the flag it stays a loss as today.
- `--node-group-label` may be given more than once; a workload is in the pool whose label and value
  match first, in the order given; a value of any given label that matches no pool is a loss, or a
  refusal under `--strict-pools`.
- Tests red first; golden outputs; docs (the Kubernetes source of the translation layer) say both.
- Generic names only in fixtures.
- When the check refuses the translated architecture as a whole, a file left at `--out` by an earlier run is removed (or the run says it is stale), so a consumer never reads an old architecture as the answer.
