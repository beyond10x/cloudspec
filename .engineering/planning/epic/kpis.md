---
format: aep.planning-md/3
id: epic:kpis
kind: epic
status: draft
title: KPIs per block and component, one definition for simulated and observed runs
relations:
- serves: vision:cloudspec
- depends_on: epic:building-blocks
revision: 1
---
## Outcome

Every block and every component has its KPIs written down with a unit, a direction and the events
it reads, and the same definition is computed from a simulated run and from observed telemetry.
Serves objective 2 of `vision:cloudspec`.

## Scope

- `kpis/catalogue.yaml`, after `agenticspec-kpis/1`: per KPI the block, kind, unit, how it is
  computed, direction, gate or not, the events it reads, and whether it is simulated, observed or
  both.
- First KPIs per block: queue throughput and backlog age; endpoint request rate, failure rate and
  latency percentiles; workload restarts and saturation; node pool utilization and cost per hour;
  volume capacity used; release duration and rollback rate; placement imbalance; the invariant
  counts weft-sim reports today (`weft:tools/sim/src/simulate.rs:272-300`).
- A check of the catalogue against the blocks and the events they declare, in `task check`.
- The computation from the simulator's events and from the `observability` block's series.

## Out of Scope

- Repository and CI KPIs (weft's `quality/ratchet.yaml` keeps those for weft).
- Dashboards: `epic:studio`.

## Acceptance

- Every block of `blocks/` has at least one KPI in the catalogue; the catalogue check exits 0, and
  exits non-zero on a KPI that names an unknown block or event.
- Each KPI marked simulated is computed by the simulator on one experiment; each marked observed is
  computed from a recorded telemetry fixture; each marked both gives one value from each.

## Ambiguities

- Units and cost sources (a vendor's list price, a measured price): requires-stakeholder-input.
