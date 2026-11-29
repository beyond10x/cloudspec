---
format: aep.planning-md/3
id: story:build-pool-contract
kind: story
status: implemented
title: A shared pool of build slots is a contract
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T10:47:14Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T10:47:14Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T10:47:15Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A shared pool of build slots is a contract, `build_pool`, so a runtime can offer it as a managed
service and an architecture can need it: a job acquires tokens, waits in a queue until they are
free, runs under a time limit it may extend up to a ceiling, and releases them; the pool admits
nothing while free disk is below its floor.

Lands in: layer 1 (contracts), pack `ci`, `contracts/ci/build_pool.yaml`.
Depends on: none (story:contract-documents is implemented).

## Acceptance

- `contracts/ci/build_pool.yaml`, format `cloudspec-contract/1`, `contract: build_pool`,
  `version: 1`, operations inline (no ESS domain is named here; story build-2 writes one):
  - `acquire`: a job asks for a number of tokens and names a time limit (none: the pool's
    default); emits `queued`, then `admitted`; refusals `tokens_over_pool` (more tokens than the
    pool holds in all), `limit_invalid` (a limit of 0 or below);
  - `release`: a queued or admitted job gives its tokens back; emits `released` with the CPU
    seconds the job used while it held them; refusal `job_unknown`;
  - `extend`: an admitted job raises its time limit; a limit above the ceiling counts as the
    ceiling; emits `extended`; refusals `job_unknown`, `ceiling_reached` (the job's limit is the
    ceiling already);
  - `status`: the pool's size, its free tokens, its queue in admission order, each admitted
    job's tokens and deadline, free disk and the floor; refusal none;
  - the pool ends an admitted job at its deadline: event `killed`, its tokens free again, and the
    job's record says it was killed at the limit (an operation `kill` with that event, inline,
    so a KPI can name it).
- The summary states the settings that are durations, not guarantees (§ Contract documents and
  packs: a duration is no guarantee value): the default time limit, the ceiling, the disk floor,
  and that the wait in the queue does not count against a job's limit.
- `guarantees`, each list weakest first:
  - `queue_order: [none, fifo]` (`fifo`: no job is admitted ahead of an older one of the same
    pool);
  - `token_accounting: [exact]` (the tokens held never exceed the pool's size);
  - `time_limit: [enforced]` (every admitted job has a deadline, and the pool ends it there);
  - `release_on_exit: [none, enforced]` (a job whose client ended without a release gives its
    tokens back);
  - `disk_floor: [none, admission_held]` (below the floor no job is admitted; queued jobs wait);
  - `status_view: [snapshot, live]`.
- `kpis`, each `{id, event, measure, unit}` on an event the document declares:
  `build_pool.queue_wait` (admitted, duration, s), `build_pool.queue_depth` (queued, gauge,
  jobs), `build_pool.slot_hours` (released, sum, slot_h), `build_pool.killed_at_limit` (killed,
  count, jobs), `build_pool.held_slot_cpu` (released, ratio, cpu_s_per_slot_s: CPU seconds used
  over token-seconds held), `build_pool.disk_holds` (queued, count, holds).
- Listed in the three places the layer check compares (`scripts/check-layers.sh`,
  `contract-missing` and `contract-unlisted`): the `contracts` row of `docs/layers.md`, the pack
  table of `docs/layers/contracts.md`, and the document; and in the pack list of
  `crates/cloudspec/tests/contracts/mod.rs`. `cloudspec check contracts/ci/build_pool.yaml`
  reports it valid; the layer check passes.
- An architecture fixture with a need `{contract: build_pool, floor: {queue_order: fifo}}` passes
  the check; one with a floor value outside the list is refused `guarantee_value` (a broken
  example beside the existing ones).
- `docs/layers/contracts.md` gets a section § Build pool: the table row (operations, guarantees,
  KPIs) and how it sits beside `job_runner`: a job runner acquires the tokens a job holds from a
  build pool and passes them on; `job_runner` itself is unchanged.
- The document names no product, tool or vendor; the words "slot" and "token" are defined in
  its summary.
- The test step stays within its budget: no test over 60 s, the step under 120 s.
