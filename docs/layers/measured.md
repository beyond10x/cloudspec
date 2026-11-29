# Measured KPIs

A simulated figure is worth what its distance from the running system is worth. Four documents
close that loop. A binding names the query that measures each KPI. A snapshot keeps what those
queries answered over one window. A tolerance file states how far a simulated figure may lie
from the measured one. The answer of `cloudspec compare` sets the two side by side. cloudspec runs
no query and names no query engine: the query text is opaque and its language is a free-text
label. The command is in [compare](../cli.md#compare); the KPIs and their units are rows of
`kpis/catalogue.yaml` ([KPIs](evaluation.md#kpis)).

## Where the files lie

Beside an architecture `<dir>/<name>.yaml`, its binding and its snapshots lie in the directory
`<dir>/<name>.measured/`: `binding.yaml` and one snapshot per window, named by the start of the
window in UTC (`2026-11-20T1700Z.yaml`). A reader of `<dir>/*.yaml` takes none of them. The
worked example of this page is `fixtures/measured/`: the binding and a snapshot of
`architectures/journeys.yaml` in `journeys.measured/`, a simulate answer of that architecture
(`journeys.simulated.json`) and a tolerance file (`journeys.tolerance.yaml`).

## `cloudspec-kpi-binding/1`

One query per KPI, overall or for one journey, part or route of the architecture.

```yaml
format: cloudspec-kpi-binding/1
architecture: journeys
summary: The queries that measure the KPIs of the shop.
environments:
  staging: {url_variable: STAGING_QUERY_URL}
overall:
  cloud.throughput_rps:
    query: 'sum(rate(requests{edge="gateway"}[5m]))'
    language: example-ql
    reason: Every request the edge answered without failure.
journeys:
  checkout:
    cloud.latency_p99_ms:
      query: 'quantile(0.99, rate(request_seconds{journey="checkout"}[5m])) * 1000'
      language: example-ql
parts:
  search:
    cloud.saturation: {query: 'avg(busy_servers{part="search"})', language: example-ql}
routes:
  search:
    cloud.latency_p99_ms: {query: 'quantile(0.99, rate(request_seconds{route="/search"}[5m]))', language: example-ql}
```

| field | holds |
|---|---|
| `architecture` | the name of the architecture the binding is for; required |
| `summary` | free text |
| `environments.<label>.url_variable` | the name of the environment variable that holds the URL of the query engine of that environment, in the POSIX form `[A-Z_][A-Z0-9_]*`; never the URL itself |
| `overall.<kpi>` | the query of a KPI of the whole architecture |
| `journeys.<id>.<kpi>`, `parts.<id>.<kpi>`, `routes.<id>.<kpi>` | the query of a KPI of one journey, part or route |
| `<kpi>.query` | the query text, opaque to cloudspec; required |
| `<kpi>.language` | a free-text label of the query's language; required |
| `<kpi>.reason` | why this query measures this KPI |

Every `<kpi>` is an id of `kpis/catalogue.yaml`. A binding binds at least one KPI. A journey and
a part are named as in the architecture; a route by the id the simulate answer gives it in
`per_route`, the part it reaches.

## `cloudspec-measured/1`

What the queries of a binding answered over one window in one environment.

```yaml
format: cloudspec-measured/1
architecture: journeys
environment: staging
binding: binding.yaml
load: ../journeys.load.yaml
read_at: '2026-11-21T08:15:00Z'
window:
  start: '2026-11-20T17:00:00Z'
  end: '2026-11-20T18:00:00Z'
  length_s: 3600
  timezone: '+01:00'
  local: {start: '2026-11-20T18:00:00+01:00', end: '2026-11-20T19:00:00+01:00'}
  picked: {how: peak, query: 'max_over_time(sum(rate(requests[5m]))[7d:5m])', language: example-ql, value: '47.91'}
  data_from: '2026-11-13T00:00:00Z'
  reason: The busiest measured hour is the nearest counterpart of the load profile.
overall:
  figures:
    cloud.throughput_rps: {measured: true, value: 47.9, unit: requests_per_second, raw: '47.9104'}
journeys:
  browse:
    figures:
      cloud.saturation: {not_measured: no series counts the busy servers of one journey}
    no_field:
      held sessions: gap-held-sessions
```

| field | holds |
|---|---|
| `architecture`, `environment` | the architecture's name and a free-text label of the environment; required |
| `binding` | the binding whose queries were run, a path relative to the snapshot; required |
| `load` | the load profile (`cloudspec-load/1`) the window corresponds to, a path relative to the snapshot; required |
| `read_at` | when the queries ran, UTC; required |
| `window` | the window the figures were measured in; required, below |
| `summary` | free text |
| `overall`, `journeys.<id>`, `parts.<id>`, `routes.<id>` | `figures` and `no_field` of a subject, as in the binding |

A time in UTC is written `YYYY-MM-DDTHH:MM:SSZ`, with a fraction of a second if needed.

### The window

| field | holds |
|---|---|
| `start`, `end` | the window in UTC, the start first; required |
| `length_s` | its length in seconds; when given, it equals `end` less `start` |
| `timezone`, `local.start`, `local.end` | the local zone the window was chosen in and the window in local time, free text |
| `picked` | how the window was chosen: `how` (free text, required, such as `peak`), and the `query`, `language` and `value` that located it, and a `reason` |
| `data_from` | the oldest time of the data the window was chosen from, UTC |
| `reason` | why this window stands for the load profile |

### Figures

`figures.<kpi>` holds one figure per KPI id of the catalogue, in one of two forms:

- measured: `measured: true`, `value` (a number) and `unit`, the unit of the KPI's row in the
  catalogue; and, each optional, `raw` (the text the engine answered), `query` and `language`,
  `window` (an ISO interval `<start>/<end>` in UTC), `read_at` and `reason`;
- not measured: `not_measured: <reason>` and no other field.

`no_field.<figure>` names a figure the catalogue has no KPI for, in one of two forms:

- a text: the id of its gap or a reason;
- `{reason, value, unit}`: `reason` a text, required; `value` (a number) and `unit` (a text) of
  what was measured, both or neither. The value waits for a KPI of the catalogue to take it up;
  its unit is not checked against any row.

```yaml
    no_field:
      busy channels: {reason: no KPI counts the busy channels yet, value: 12, unit: channels}
```

A snapshot holds at least one figure.

## `cloudspec-tolerance/1`

How far a simulated figure may lie from the measured one, per KPI.

```yaml
format: cloudspec-tolerance/1
default: {relative: 0.25}
kpis:
  cloud.latency_p99_ms: {relative: 0.6}
  cloud.failure_rate: {absolute: 0.001}
```

A tolerance is `{relative, absolute}` with one of them or both, each a number of 0 or more. A
figure is within when the difference is at most `absolute`, in the KPI's unit, or at most
`relative` times the measured value. `kpis.<kpi>` sets the tolerance of one KPI of the catalogue;
`default` sets it for every other one. Without a file, or without `default` in it, the default
is `{relative: 0.25}`: within a quarter of the measured value.

## `cloudspec-compare/1`

The answer of `cloudspec compare --json`, a JSON object:

| field | holds |
|---|---|
| `format` | `cloudspec-compare/1` |
| `architecture`, `environment`, `load`, `binding`, `read_at`, `window` | as the snapshot gives them |
| `measured`, `simulated`, `tolerance` | the paths given to `--measured`, `--simulated` and `--tolerance` (`null` without a file) |
| `cloudspec` | the version of the `cloudspec` that compared |
| `seed` | the seed given to `--seed`, else `null` |
| `counts` | `{within, outside, not_comparable}`, and `no_kpi` when `no_kpi` is there |
| `overall.<kpi>`, `journeys.<id>.<kpi>`, `parts.<id>.<kpi>`, `routes.<id>.<kpi>` | one entry per figure of the snapshot |
| `no_kpi` | only when the snapshot has a `no_field` figure with a value: `overall.<figure>`, `journeys.<id>.<figure>`, `parts.<id>.<figure>`, `routes.<id>.<figure>`, each `{value, unit, reason}` |

An entry is `{verdict, measured, simulated, difference, ratio, unit, tolerance}` with `verdict`
`within` or `outside`, `difference` simulated less measured and `ratio` simulated over measured
(`null` when measured is 0), both rounded to six decimals. A figure it cannot compare is
`{verdict: not_comparable, reason}`, with `measured` and `unit` when the snapshot has a value. It
is not comparable when it was not measured, or when the simulate answer has no figure of that KPI
for that subject. A route is compared with `per_route.<id>` of the answer, each KPI read by its
id; while the answer has no `per_route`, each route's figure is not comparable, with the reason
`simulate reports no per_route`. A part's held-session figure (`cloud.sessions_held_mean`,
`cloud.sessions_held_p95`, `cloud.sessions_held_max`, `cloud.sessions_refused_share`) is compared
with `per_session.<part>` of the answer, each KPI read by its id; its other figures with
`per_part.<part>`. Without `per_session` such a figure is not comparable, with the reason
`simulate reports no per_session`; when `per_session` does not hold the part, `simulate reports
no held part <part>`.

A `no_field` figure with a value is listed apart, after the compared figures, as having no KPI
yet: never compared, never within, and no change to the exit code. The text answer gives one line
per such figure, `<subject> <figure>: no KPI yet, <value> <unit> (<reason>)`, and the last line
adds `, <n> no KPI yet`. A snapshot without one gives the answer it gave before such figures
existed, byte for byte (`fixtures/measured/journeys.compare.txt` and `journeys.compare.json`).

## Rules of the check

`cloudspec check` takes a binding and a snapshot like any document. It refuses:

- `kpi_binding_form`: a binding of another form, such as an unknown field, a KPI without `query`
  or `language`, or a URL variable outside the POSIX form;
- `measured_form`: a snapshot of another form, such as a time that is not UTC, a window that ends
  at or before its start, a `length_s` other than its length, a figure that is neither measured
  nor `not_measured` alone, or a `no_field` figure with a value and no unit;
- `kpi_unknown`: a KPI id `kpis/catalogue.yaml` does not have, in a binding or a snapshot;
- `kpi_unit_mismatch`: a measured figure whose unit is not its KPI's unit in the catalogue.

Each has its example under `architectures/broken/` ([Rules of the check](../cli.md#rules-of-the-check)).
