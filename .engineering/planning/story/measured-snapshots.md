---
format: aep.planning-md/3
id: story:measured-snapshots
kind: story
status: implemented
title: KPIs bind to queries, measured snapshots are stored and compared with simulate
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T15:27:36Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T15:27:37Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T15:27:37Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A KPI can be bound to the query that measures it, a dated measured snapshot of those KPIs can be
stored beside the architecture, and cloudspec compares a snapshot with a simulate result and says
per KPI whether the simulated figure is within the stated tolerance.

Found 2026-11-29 by an SRE consumer (gap N24): it keeps a measured file and a compare file of its
own because cloudspec has no format for either.

## Acceptance

- A format binds a KPI id of the catalogue (and the part, route or journey it is for) to a query:
  the query text is opaque, with a free-text language label; cloudspec runs no query and names no
  query engine.
- A measured snapshot format holds: the time window it was measured in, the environment label,
  the load profile it corresponds to, and per bound KPI a value and its unit.
- `cloudspec compare --measured <snapshot> --simulated <simulate json> [--tolerance <file>]` prints
  per KPI: measured, simulated, difference, within or outside, and exits 1 when one is outside;
  a KPI in the snapshot that simulate does not report is listed as not comparable, never as a
  pass.
- `check` refuses a binding to a KPI id the catalogue does not have, and a snapshot whose unit
  differs from the catalogue's.
- Tests use made-up query text and labels only.
