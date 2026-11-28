---
format: aep.planning-md/3
id: epic:memory-runtime
kind: epic
status: draft
title: 'In-memory runtime: any cloudspec architecture in one process, deterministic under a seed'
relations:
- serves: vision:cloudspec
- depends_on: epic:building-blocks
revision: 3
---
## Order

The owner, 2026-11-28 about 02:17 CET, typed in a session: "what must not be missing is an
in-memory runtime, which is also the thing we typically would use for the simulations."

## Outcome

A runtime that runs any cloudspec architecture in one process, deterministic under a seed. Serves
`vision:cloudspec` objective 8.

- Every component as a behavioural model: a queue with capacity and throughput, an endpoint with
  latency and failure rate, a store, a job, an agent workload.
- Every port served in memory: machines, exec, edge, objects, secrets (the port model of
  `epic:realization`).
- It is (1) the engine of simulations, load tests and hill-climb search
  (`epic:simulation-and-search`); (2) the reference runtime of the equivalence harness: source and
  generated target both run here and must give the same KPIs (`epic:translation`); (3) the
  studio's live backend (`epic:studio`); (4) the `memory` target among the outbound generators.

## Prior art

- `weft-sim simulate` runs an experiment's setup, traffic, faults and controllers on the
  interpreted model with the invariants checked after every step
  (`weft:tools/sim/src/simulate.rs:1-3`).
- weft-testkit's control host in the test's own process, where the test decides when the
  controllers and the bindings act (`weft:product/cloud/crates/weft-testkit/src/in_process.rs:1-4`).
- weft plans a `memory` placement (every port in-process) as its own story.

## Scope

- One seeded event scheduler; no wall clock, no thread timing in the result.
- A behavioural model per block kind, with its parameters in the block's profile.
- In-memory adapters for every port of the port model.
- An in-memory provider per contract, to which every contract need is bound by default with no
  binding file; an explicit binding overrides it (`story:memory-binds-contracts`).
- KPIs read from its events with the definitions of `epic:kpis`.
- weft-sim's engine (`docs/boundary.md` § weft after the cut) as its starting point.

Not in scope: a production runtime (weft's); a request-level model of a vendor's managed service
beyond its block's parameters.

## Acceptance

- One architecture with a queue, two services and a job runs under a seed; two runs with the same
  seed give byte-identical event logs and KPIs at any thread count.
- Every port of the port model has an in-memory adapter; a run starts no process, opens no socket
  and writes no file outside its output directory (checked by the test).
- weft's 6 experiments (`weft:sim/experiments/`) run on it with the KPIs weft's ratchet holds.
- The test step stays within 60 s per test and 120 s for the step.
