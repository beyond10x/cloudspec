---
format: aep.planning-md/3
id: story:build-pool-block
kind: story
status: active
title: The build pool as an ESS domain, with its simulation
relations:
- serves: vision:cloudspec
revision: 3
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T11:56:05Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T11:56:05Z", actor: "human:operator", revision: 3}
---
## Outcome

The build pool's state and rules are an ESS domain in `blocks/`, so a runtime that offers the pool
and `cloudspec simulate` run one specification: a pool with its tokens and disk floor, the jobs that
wait, run and end, admission in arrival order by tokens, and the kill at the limit as a time step.
`cloudspec simulate` answers how queue wait, slot-hours and kills change with the pool's size.

Lands in: layer 8 (services), `blocks/8-services/build-pool.yaml`, domain `cloud.builds`, beside
the credential pool; its component and steps in `blocks/components.yaml`; the simulation in
`crates/cloudspec-sim` and the load format (layer 12).
Depends on: build-1 (`build_pool` contract), story:level-steps (implemented).
Shares its simulation mechanism (simulated clock, arrivals that send commands) with
story:simulate-credential-pool; whichever lands first builds it, the other reuses it.

## Acceptance

State and commands:

- Entities, each with a lifecycle:
  - `Pool`: `size` (tokens in all), `free`, `default_limit`, `ceiling`, `disk_free`,
    `disk_floor`; one state, `Active`.
  - `Job`: `pool_id`, `tokens`, `limit`, `queued_at`, `started_at`, `cpu_seconds`; states
    `Queued`, `Waiting` (no room, or disk below floor), `Running`, `Released`, `Killed`.
  - No row per slot: tokens are a counter on `Pool`, as live sessions are on a credential member
    (open question D2).
- Commands with a scenario for every outcome, each under `blocks/scenarios/builds-*.yaml` and
  listed in `blocks/ess-inputs.yaml`:
  - `OpenPool`, `ResizePool` (a machine joins or leaves and its slots are added or taken away;
    a shrink below the tokens held is refused by name);
  - `Acquire` (creates a `Queued` job; `tokens_over_pool` refused);
  - `AdmitJob`, run by a level step over a view of `Queued` jobs only: `Running` when the job's
    tokens fit in `free`, no older job of the pool is `Queued` or `Waiting`, and `disk_free` is
    at or above the floor; otherwise `Waiting`. Every row leaves the view, so the step ends
    (`docs/layers/runtime-ports.md` § Level steps, 64 rounds). An admission moves the pool's
    other `Waiting` jobs back to `Queued`, so a job held back only by an older one is judged
    again in the next round; a scenario admits more jobs in one burst than the round bound and
    shows the rounds end (or the bound is named in the docs as the burst a runtime must split);
  - `Release` (from `Queued`, `Waiting` or `Running`; raises `free` by the job's tokens in the
    same command and moves the pool's `Waiting` jobs back to `Queued`), `Extend` (clamped to the
    ceiling, `ceiling_reached` at it), `RecordDisk` (the runtime reports free disk; above the
    floor it moves `Waiting` jobs back to `Queued`);
  - the kill at the limit, a time step: a `Running` job whose `started_at` plus `limit` is past
    `now` moves to `Killed` and raises `free` by its tokens; the form is a periodic cause that
    marks overdue jobs and a level step that kills each marked one (open question D3).
- Scenarios name at least: admission in arrival order; a large job at the head holds back a
  smaller one behind it under `fifo`; a release admits the next job; an extend within and above
  the ceiling; a kill at the limit returns the tokens; a disk below the floor holds admission and
  a report above it releases it; a release of an unknown job; a shrink below the tokens held.
  `task check:spec` runs them green.
- Where ESS 0.99.18 cannot read the clock in a command value, the block takes the credential
  pool's form (an Optional instant the caller sends) and an `OPEN:` comment names the ESS story it
  waits on.
- `blocks/components.yaml` gets component `build-pool` that owns `cloud.builds` with its steps;
  `blocks/13-actors/actors.yaml` names who sends each command (an operator opens and resizes, an
  instance acquires, releases and extends, the pool's own steps admit and kill);
  `blocks/system.yaml` lists the domain; ids go to `blocks/0-protocols/shared.yaml`.
- The layer check passes: the block names nothing above layer 8; machines are named by their
  layer-2 name.

Simulation:

- A load profile may state build jobs per pool (optional section, `cloudspec-load/1`): arrivals
  (rate and shape as for journeys), tokens per job (a distribution), run time (a distribution,
  whose tail may pass the limit), the share of jobs that extend and by how much. A broken profile
  per new rule under `architectures/broken/`.
- The ESS interpreter runs the domain under the simulated clock and arrivals; the answer adds
  `build_pool.queue_wait` p50 and p99, `build_pool.slot_hours`, `build_pool.killed_at_limit`,
  `build_pool.held_slot_cpu` and pool utilisation, each with a direction in
  `simulate::DIRECTIONS` and a row in `kpis/catalogue.yaml`.
- Known answer: one-token jobs with Poisson arrivals and exponential run times far below the
  limit wait a mean within 5 % of the Erlang C mean wait for that pool size (as the M/M/c test of
  § Simulate).
- An experiment varies the pool size (`size: {value, vary}`); over three sizes the queue wait
  p99 does not rise as the size rises, and jobs whose run time passes the limit are counted as
  killed in every variant (test).
- The same seed gives the same bytes; the test step stays within its budget (60 s per test,
  120 s per step), and each new test is timed in the change.

Docs:

- `docs/layers/services.md` § Build pool (the table of items, as § Credential pool has);
  `docs/layers/runtime-ports.md` § Level steps (the new rows, and the periodic form if it is
  used); `docs/layers/evaluation.md` § Load profiles and § Simulate (the jobs section, the KPIs,
  the known answer).
