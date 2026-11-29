---
format: aep.planning-md/3
id: story:checked-replica-kpis
kind: story
status: implemented
title: Checked KPIs that move with replicas
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T13:24:47Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T13:24:48Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T13:24:48Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

`cloudspec check` answers KPIs that move with a part's replicas, so a search over replica counts
ranks its variants on the checked front, not only on the simulated one: more replicas cost more and
survive more.

Found 2026-11-29 by the shared search over architectures/journeys.yaml: 12 points, every one with
the same checked KPIs (single_point_of_failure 3, the rest 0), so all tie.

## Acceptance

- `requested_cpu` and `requested_memory`: the sum over workloads of replicas times the resources one
  replica requests (lower is better), with a part without requests counted 0 and named in a note.
- `spread_headroom`: per workload, the replicas left when the node, zone or pool holding the most
  of them is lost (`replicas - max per failure domain`); the KPI is the sum over workloads (the minimum is 0 wherever one workload runs a single instance, so it ranks nothing)
  (higher is better), with the failure domain the check already uses for
  single_point_of_failure.
- Each KPI has a direction in kpis/catalogue.yaml, a row in docs/cli.md, and appears in
  `check --json` under `/kpis`; the batch answers carry them per variant.
- A test on journeys.yaml: search.replicas 3 and 6 give different values of all three; the golden
  answers of existing architectures change only by the added keys.
- Tests red first; no test over 60 s.
