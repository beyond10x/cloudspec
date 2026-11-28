---
format: aep.planning-md/3
id: story:sim-own-kpis
kind: story
status: draft
title: 'task kpis prints the simulator''s own health: test step, slowest test, count, throughput, debug sections, ESS versions'
relations:
- decomposes: epic:simulation-and-search
- serves: vision:cloudspec
revision: 2
---
## Epic

Decomposes `epic:simulation-and-search`. Adopted from weft's draft `story:kpi-simulator` (weft
6798e7d): the simulator's own health, now measured in cloudspec.

## Outcome

`task kpis` prints, one line each, with value, unit and command:
- `sim.test-step-seconds` (gate 120);
- `sim.slowest-test-seconds` (gate 60);
- `sim.tests`;
- `sim.explore-steps-per-second` (higher is better);
- `sim.debug-sections` (gate 0, `readelf -S` on the binary);
- `sim.ess-revisions`: the `ess` CLI version against the ESS crates in `Cargo.lock`; gate 1.

## Context

- Baselines and definitions: weft's `story:kpi-simulator` at 6798e7d.
- `task kpis` measures, so it runs without `slot`. Builds inside it go through the cargo shim.
  Never part of `task check`.

## Scope

- `Taskfile.yml` (`kpis`), `scripts/kpis.d/` (POSIX sh), `crates/cloudspec-sim/tests/main.rs` (a
  test that each id has a command).

## Acceptance

- `task kpis` prints the six ids with a value each.
- A test fails when an id has no command.
- `sim.debug-sections` is 0 on this host's build.
