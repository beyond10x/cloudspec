---
format: aep.planning-md/3
id: epic:simulation-and-search
kind: epic
status: draft
title: 'Simulation and search: weft-sim moved, load profiles, search over block choices'
relations:
- serves: vision:cloudspec
- depends_on: epic:building-blocks
- depends_on: epic:kpis
- depends_on: epic:memory-runtime
revision: 3
---
## Outcome

An architecture is simulated under a load profile and faults on the in-memory runtime
(`epic:memory-runtime`), its KPIs are read from the run, and a search over its open choices finds
a better variant for a stated use case. weft-sim's engine moves here as the start of the in-memory
runtime and weft runs its experiments through it. Serves objective 3 of `vision:cloudspec`.

## Scope

- Move weft-sim's engine (`weft:tools/sim/src/`, 15 files): explore, simulate, search
  (`exhaustive`, `fit`), replay, relate, the served page.
- Lift what is weft's out of the engine (C4 in `docs/boundary.md`): the 17 `weft.*` names in
  `simulate.rs`, the default invariants (`main.rs:26`), the traffic routing; they become inputs of
  an experiment.
- A request-level load model per block (service time, queueing, saturation, error rate, retries)
  and load profiles, after agenticspec's profiles.
- Mutation points over block choices (managed or self-hosted, size, replicas, zones), not only
  variables and faults (`weft:tools/sim/src/simulate.rs:2068`).
- A use-case input: load, data, SLOs, budget; an objective over the KPI catalogue.
- The architecture format of cloudspec and its check.

## Out of Scope

- The KPI catalogue itself (`epic:kpis`); the studio (`epic:studio`).

## Acceptance

- weft's 6 experiments (`weft:sim/experiments/`) run through cloudspec's simulator with the KPIs
  and invariant counts weft's ratchet holds today (`weft:quality/ratchet.yaml`).
- The engine's source names no `weft.` identifier (`grep -c 'weft\.'` is 0).
- An experiment with a load profile reports per-block throughput, latency percentiles and failure
  rate; the same seeds give the same result at any thread count.
- A search over at least two block choices returns the best point and `replay` reproduces its KPIs.
- The test step stays within 60 s per test and 120 s for the step; an expensive result is cached
  by the digest of its sources.

## Ambiguities

- One engine over the interpreted ESS model (weft-sim) or a second, quantitative model per block
  (agenticspec-sim's form) for load: requires-stakeholder-input.

## Shared search (owner decision, 2026-11-28, relayed by the host operator)

The search loop moves out of this epic: metaspec runs it once for every pack (hill climbing, beam, bounded enumeration), recorded in metaspec as architecture-decision-record:shared-search and epic:shared-search. Parked here:

- The scope bullets "Mutation points over block choices" and "A use-case input ... an objective over the KPI catalogue", and the acceptance line "A search over at least two block choices returns the best point". cloudspec builds none of them.
- The search moved from weft-sim (`crates/cloudspec-sim/src/experiment.rs`: `Search`, `fn search`, modes `exhaustive` and `fit`) stays as it is and is not extended.

cloudspec keeps: `check --json` and `simulate` answering in JSON on one document; variable values written as `{value, vary}` in composed documents; a `direction` on each KPI; its own edit verbs, declared in its manifest. A batch scoring mode (many variants in one run) gets a story when metaspec specifies it.
