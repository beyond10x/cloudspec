# 12. Evaluation

## Load profiles and service figures

The load model of `cloudspec simulate` (§ Simulate) reads two inputs beside the architecture:
what each part takes to answer one request, its **service figures**, and what arrives, a **load
profile**. `cloudspec check` checks both forms.

### Service figures

A figure has three fields, each cited in the `service` section of the format table
(`crates/cloudspec/format/table.yaml`, not in `blocks/`):

- `time_ms`: the service time of one request in milliseconds, one distribution:
  `{fixed: <ms>}`, `{exponential: <mean ms>}` or `{lognormal: {median: <ms>, p99: <ms>}}`, each
  number above 0 and `p99` above `median`;
- `concurrency`: the requests one instance serves at once, a whole number of at least 1; with the
  part's instances the servers of its queue;
- `error_rate`: the share of requests that fail, a number from 0 up to, not including, 1.

The figures of a part come from three places, the later one winning field by field:

1. `translation/block-service.yaml` (`cloudspec-block-service/1`): the defaults per block kind,
   `blocks: {<block>: <figure>}`, or `{<block>: {kinds: {<kind>: <figure>}}}` for a block with
   kinds; every default gives all three fields. A test fails when the table names a block or a
   kind the format table does not know. The numbers are orders of magnitude, no measurement of a
   product.
2. `service:` on a part of the architecture, any of the three fields. A group and a node pool take
   none (`unknown_field`): they have no runtime.
3. `parts: {<part>: {service: <figure>}}` in the load profile.

`service_form`, at `parts.<part>.service.<field>`, subject the part: a figure that is no mapping,
a field it does not declare, a distribution of another form, a concurrency below 1, an error rate
outside `[0, 1)`. In a load profile the same rule refuses an override of that form.

```yaml
payments:
  kind: service
  replicas: 2
  service: {time_ms: {lognormal: {median: 40, p99: 400}}, error_rate: 0.01}
```

### Load profiles

A load profile, format `cloudspec-load/1`, lies beside the architecture it was written for as
`architectures/<name>.load.yaml`, and is checked with it:
`cloudspec check --load <profile> <architecture>...`.

```yaml
format: cloudspec-load/1
load: evening
summary: ...
run: {length_s: 600, warm_up_s: 60}
journeys:
  browse:
    rate: 40
    shape: poisson
    payload: {request_bytes: 512, response_bytes: 16384}
  checkout:
    rate: 2
    shape:
      steps:
      - {at_s: 200, rate: 5}
      - {at_s: 400, rate: 8}
parts:
  ledger:
    service: {time_ms: {lognormal: {median: 30, p99: 250}}, concurrency: 4}
```

- `run` (optional): the run length `length_s`, a number of seconds above 0, and the warm-up
  `warm_up_s`, from 0 up to the run length; the KPIs count only what arrives after the warm-up.
  Without `run` the default run: 300 s with a warm-up of 30 s.
- `journeys`: per journey of the architecture (§ Journeys and single points of failure), at least
  one, its arrivals:
  - `rate`: requests per second, above 0;
  - `shape`: `constant` (one request every `1/rate` seconds), `poisson` (a Poisson stream of that
    mean rate) or `{steps: [{at_s, rate}...]}`: the journey's rate until the first step, then
    from each step's `at_s` on its own rate, a Poisson stream within each step; the steps start
    above 0, in order, before the end of the run;
  - `payload` (optional): `request_bytes` and `response_bytes`, whole numbers of at least 1;
  - `requests` (optional): the separate requests the journey's actor sends, at least one, each
    `{entry, share?, path?}`: `entry` the part it enters at, over the one link from the journey's
    `from` to it; `path` the links behind the entry, written as in a journey's path and chaining
    from the entry (without it the request calls its entry alone); `share` its part of the
    journey's `rate`, in (0, 1]. The shares of one journey sum to 1; when no request names one,
    the requests split the rate evenly. A page load at `web-app` and the API calls at `api`, both
    going on to `backend`, are two requests of one journey: each arrival is one of them, so
    `backend` gets the journey's rate once;
  - `session` (optional): the journey is a session kind of request, `{hold_s, holds}`. Each of
    its requests, once answered, holds one session on each part of `holds` for a time drawn from
    `hold_s`: seconds, in the forms of a service time (`{fixed: <s>}`, `{exponential: <mean s>}`
    or `{lognormal: {median: <s>, p99: <s>}}`), each number above 0. `holds` lists parts of the
    architecture, at least one, each once, and each needs a session capacity in `parts`. A call
    set up through `signalling` that holds a channel at `media` for minutes is such a journey.
  A journey of the architecture the profile does not name gets no requests.

```yaml
journeys:
  visit:
    rate: 20
    shape: poisson
    requests:
    - {entry: web-app, share: 0.25, path: [web-app->backend]}
    - {entry: api, share: 0.75, path: [api->backend]}
```

```yaml
journeys:
  call:
    rate: 20
    shape: poisson
    session: {hold_s: {exponential: 180}, holds: [media]}
parts:
  media:
    sessions: 2000
```

- `parts` (optional): per part, `service`, the service figures of the part, overriding the
  part's own and its block's, and `sessions`, the sessions one instance holds at once, a whole
  number of at least 1; times the part's replicas, its capacity in sessions held at once. At
  least one of the two. `sessions: unlimited` states no capacity: the part holds every session
  offered to it and refuses none, for a part whose limit is not known or not reached, and still
  reports the sessions it holds.

| `parts.<part>.sessions` | the part's capacity in sessions held at once | its refused share |
|---|---|---|
| a whole number n of at least 1 | n times its replicas | the share of sessions offered while it holds that many |
| `unlimited` | no limit | 0 |
| absent, on a part a session holds | refused by the check, `load_form` | no run |

- `load` names the profile, `summary` says what it is.

The rules, each with its broken profile `architectures/broken/<rule>.load.yaml`, checked with
`architectures/journeys.yaml`. The subject is the journey or the part, else the profile's
`load`; the message starts with the path in the profile behind `load.`, so it is never read as a
path of the architecture:

- `load_unknown_field`: a field the profile, `run`, a journey, a step, a payload, a request, a
  session or a part's override does not declare, named with its path
  (`load.journeys.browse.burst`);
- `load_unknown_journey`: a journey the architecture does not declare;
- `load_unknown_part`: an override of a part, the entry of a request or a part a session holds,
  the architecture does not declare;
- `load_rate_not_positive`: the rate of a journey or of a step is 0 or below;
- `load_form`: every other fault of form: a `format` other than `cloudspec-load/1`, a missing or
  malformed `run`, `journeys`, rate, shape, step or payload, a warm-up not shorter than the run,
  steps out of order or past the run, an override on a part of a block that takes no service
  figures; of `requests`: an empty list, a request with no entry part or one that no one link
  from the journey's actor reaches, a share outside (0, 1], shares named by some requests only or
  not summing to 1, a path link that names no one link or does not start where the path is; of a
  `session`: no mapping, a missing hold time or one of another form or not above 0, an empty
  `holds`, a part held twice, a held part with no `parts.<part>.sessions`; a `sessions` that is
  neither a whole number of at least 1 nor `unlimited`;
- `service_form`: an override of another form (§ Service figures).

`cloudspec check --json --load` adds the profile's violations to the object of each
architecture, after the architecture's own, and names the profile in `load`. A profile that
cannot be read or is not YAML gives each architecture the error object, `{file, load, valid:
false, error}`; `--load` without a value is a usage error (exit 2).

### KPIs

`kpis/catalogue.yaml` (`cloudspec-kpis/1`, § Layout) holds the KPIs `cloudspec simulate` computes,
each `gate: false` and `status: simulated`: `cloud.throughput_rps` (direction `higher`),
`cloud.latency_p50_ms`, `cloud.latency_p95_ms`, `cloud.latency_p99_ms`, `cloud.failure_rate` and
`cloud.saturation` (utilisation), each `lower`. Each is answered over the architecture, per
journey and per part. Per route (§ Simulate, `over: [route]`): `cloud.route_latency_p50_ms`,
`cloud.route_latency_p95_ms` and `cloud.route_latency_p99_ms` (`lower`), the latency of a part
and everything behind it, and `cloud.route_rate_rps` (`higher`). Per held part (§ Simulate,
`over: [part]`): `cloud.sessions_held_mean`, `cloud.sessions_held_p95` and
`cloud.sessions_held_max`, the sessions the part holds at once (`higher`: under one profile more
held is more of the offered sessions carried; the mean is the figure to compare with a measured
count of sessions held at once), and `cloud.sessions_refused_share` (`lower`).

A KPI a contract declares (`kpis` of a contract document, § Contract documents and packs) is a row
with `block` the contract, `status: planned`, `gate: false`, `reads` the event it is measured from
(`<system>.<domain>.<event>` for a hosted contract, `<contract>.<event>` for a pack contract) and
the unit of the contract: a runtime that plays the contract measures it, no command of cloudspec
computes it. A contract with one row has a row for each of its KPIs (`credential_pool`,
`model_endpoint`); a test fails otherwise.

The counts of `cloudspec check --json` (`kpis`, the findings per rule, violations and warnings)
are rows too, one per rule with the rule's name as `id`, `status: checked`, `block: architecture`,
direction `lower` and `gate: false`: `valid` decides whether a document passes, not a count.
Three more rows of `status: checked` are the KPIs the check measures on an architecture, each
`gate: false`: `requested_cpu` and `requested_memory` (the claims of every instance, `lower`) and
`spread_headroom` (the instances left when each workload's fullest failure domain fails,
summed, `higher`); [KPIs of the check](../cli.md#kpis-of-the-check) defines them. A
test fails when `check --json` or `simulate` reports a KPI with no row whose direction is `higher`
or `lower`. metaspec reads the goal of a search from `direction` and `gate`; the pack manifest
that maps the words `higher` and `lower` is metaspec's, not this repository's.

The simulator of an ESS model (`crates/cloudspec-sim`) names the direction of each number it
reports among its KPIs in `simulate::DIRECTIONS`: `higher` for the steps a run took, the states
and outcomes it reached and the leading commands of its chain, `lower` for the rest. A test fails
when a number has no direction.

### Simulate

`cloudspec simulate --load <profile> --seed <n> [--json] <architecture>` runs the load model of
the architecture under the profile and prints one answer, one line of JSON on stdout:

```json
{"kpis": {"cloud.failure_rate": 0.002076, "cloud.latency_p50_ms": 72.437716, "...": 0},
 "per_journey": {"browse": {"...": 0}, "checkout": {"...": 0}},
 "per_part": {"gateway": {"...": 0}, "search": {"cloud.saturation": 0.683759, "...": 0}}}
```

- The architecture is the last argument; `--json` is the only form and may be left out. The
  answer holds no timing and no path, and is the same bytes for the same architecture, profile
  and seed: the run is one thread.
- Exit 0 with an answer. A file that cannot be read, a document that is no architecture, and an
  architecture or a profile `cloudspec check --load` refuses answer `{"error": "<text>"}` with
  exit 1; the text names each violation with its rule. A usage error (no `--load`, no whole
  number after `--seed`, no architecture or more than one, an unknown flag) prints nothing on
  stdout and exits 2.
- `per_part` holds every part a journey calls, its links' targets and fallbacks; an actor is no
  queue. `per_journey` holds every journey the profile names.
- `per_route`, only when a journey of the profile lists `requests` (§ Load profiles), holds the
  same parts, each as an edge in front of it measures it: `cloud.route_latency_p50_ms`,
  `cloud.route_latency_p95_ms` and `cloud.route_latency_p99_ms`, the time from a request's first
  call of the part to its answer (the part, its waits and retries and every part after it), and
  `cloud.route_rate_rps`, the answered requests through the part per second, each request once
  however often it calls the part. A journey without `requests` is one route along its path.
  `per_part` stays a part's own time. Without `requests` the answer has no `per_route` and its
  bytes are those it had before `per_route` existed (`fixtures/simulate/golden/`).
- `per_session`, only when a journey of the profile declares a `session` (§ Load profiles), holds
  each part a session holds: `cloud.sessions_held_mean`, the sessions it holds at once over the
  window, weighted by how long it holds each number; `cloud.sessions_held_p95`, the smallest
  number it is at or below for 95 % of that time; `cloud.sessions_held_max`, the most it holds
  for any time in it; and `cloud.sessions_refused_share`, the sessions refused at its capacity
  over those offered to it by the requests that arrive in the window. Without a `session` the
  answer has no `per_session` and keeps its bytes (`fixtures/simulate/golden/`).
- `--detail` adds `detail.per_part`, `{calls, mean_wait_ms, mean_service_ms}` per part, outside
  the answer of the contract; the known-answer test reads it.
- `--batch <architecture>...` runs many architectures under the one profile and seed, for
  metaspec's search, and prints one line `{"results": [...]}`: one entry per path in argument
  order, each byte for byte the line a single run of that path prints. A refused document is its
  `{"error": ...}` entry and the others are still answered; an entry depends neither on its
  position nor on the batch size. Exit 0 when every entry is an answer, 1 otherwise; no path
  after `--batch` is a usage error (exit 2). The profile and the block-service table are read
  once for the batch. Like `check --batch`, the CLI sets no limit; metaspec's pack manifest
  declares one.

The model, a seeded discrete-event run:

- Requests of a journey arrive by its rate and shape from the start to the end of the run and
  walk the journey's links in order; each link is a call of its target. With `requests`, each
  arrival is one of them, drawn by its share, and walks the link from the actor to its entry and
  then its `path`.
- Each part is one queue, first come first served, with `replicas x concurrency` servers and the
  part's service time (§ Service figures: the default of its block kind, then its own `service`,
  then the profile's, field by field). A part over capacity queues without bound. A server is
  held for the part's own service time, not while the request goes on to the next part. A part
  with no figures (an external part of a foreign block) answers at once, with any number of
  servers, and never fails.
- A call fails with the part's `error_rate`, drawn when its service ends. Then the link's
  `on_failure`:
  - `retry`: the same part again after the link's `retry.backoff_ms`, up to `retry.attempts`
    calls in all (default 3 calls, no wait); `queue` does the same, a queue delivering again;
  - `fallback`: the part `fallback` names, once; when it answers the request goes on along the
    path;
  - `fail`, or a call that still fails: a `required` link (the default) fails the request; a
    `degraded` or `optional` one ends it as answered, and no part past it is called.
- A request of a journey with a `session`, once answered, takes one session on each part of
  `holds` and gives them back after its hold time, drawn on a stream of its own. A part holds at
  most its capacity, `parts.<part>.sessions` times its replicas, and any number with `sessions:
  unlimited`; when any held part is at its
  capacity the session is refused there and holds no part. A refused session leaves the request
  answered and every other figure as it was: a refusal is no queue and no failure.
- Failure domains are not simulated; the check judges them (§ Journeys and single points of
  failure).
- What counts: the requests that arrive between the warm-up and the end of the run, each followed
  to its end. Throughput: answered requests (answered calls, for a part) per second of that
  window. Latency: the nearest-rank percentile of the time from arrival to answer of the answered
  requests; for a part, of every call, wait and service. Failure rate: the failed share of the
  requests (of the calls, for a part). Saturation: a part's busy server time in the window over
  its capacity; for a journey the largest of the parts it calls, for the architecture of all
  parts. Numbers are rounded to 6 decimals.

`retry: {attempts, backoff_ms?}` is a field of a link with `on_failure: retry` or `queue`
(format table, not in `blocks/`): `attempts` a whole number of at least 2, `backoff_ms` a number of
at least 0. Another form, or the field on another link, is `unknown_value`.

Known answers and figures, each a test (`crates/cloudspec/tests/simulate/`):

- M/M/c: `fixtures/simulate/mmc.yaml` with `mmc.load.yaml` (Poisson arrivals of 1500 per second,
  an exponential service of mean 2 ms, 4 servers, utilisation 0.75, the default run) waits a mean
  within 5 % of the Erlang C mean wait, 1.0189 ms; over seeds 1 to 20 the error stayed within
  -2.5 % and +3.3 %.
- Another seed: on `architectures/journeys.yaml` with `journeys.load.yaml`, two seeds agree
  within 10 % on throughput and the 50th and 95th percentile, within 15 % on the 99th, and within
  0.02 on a share; over seeds 1 to 20 the 99th percentile spread 12.4 %, the others at most 7.1 %.
- Doubling the replicas of the busiest part of that pair (search) lowers the architecture's
  95th percentile and its saturation.
- `fixtures/simulate/failures.yaml` with `failures.load.yaml`: of calls that fail half the time,
  a failing link loses half the requests, three attempts an eighth, a fallback and an optional
  link none.
- `fixtures/simulate/routes.yaml` with `routes.load.yaml` (one journey of 20 requests per second,
  a quarter page loads at web-app and three quarters API calls at api, both going on to backend;
  fixed times of 5, 3 and 10 ms, no waiting): the backend route serves the sum of both requests'
  rates, the journey's rate once, not twice; the route latency of web-app is 15 ms and of api
  13 ms, the sum of the chain's times, within 1 %. Retried calls count once on a route.
- `fixtures/simulate/sessions.yaml` with `sessions.load.yaml` (Poisson calls of 20 per second,
  each holding one session at media for an exponential time of mean 1 s, λ·h = 20 sessions
  offered at once, a run of 1800 s with a warm-up of 20 s): with a capacity of 100000 the mean
  held is within 3 % of λ·h and its 95th percentile within one session of the Poisson quantile,
  28; with a capacity of 20 the refused share is within 0.015 of Erlang B(20, 20), 0.1589, the
  most held is 20 and the mean held within 3 % of λ·h·(1 - B), 16.82. Over seeds 1 to 20 the mean
  held at 100000 stayed within -1.9 % and +1.1 %, the refused share within -0.011 and +0.008 and
  the mean held at 20 within -0.8 % and +0.5 %. Two instances of 10 sessions hold 20. With
  `sessions: unlimited` the mean held is within 3 % of λ·h, the refused share is exactly 0, and
  the answer is byte for byte the one at a capacity of 100000.
- The answers of `journeys`, `mmc` (with `--detail`), `failures` and `mid-size`, seed 1, are byte
  for byte `fixtures/simulate/golden/<name>.json`, written by `task fixtures`; so is `routes`, a
  profile with `requests` and no `session`, and `sessions`, a profile with a session capacity.

Speed, `fixtures/simulate/mid-size.yaml` (30 parts, 3 journeys of 10 links, about 32 requests per
second) with `mid-size.load.yaml` at the default run, 30 runs of the whole command each (process
start, reading, the check and the run), on the shared host without `slot`, load average 11:

| binary | min | median | p90 | max |
|---|---|---|---|---|
| release | 14.6 ms | 16.0 ms | 16.7 ms | 22.0 ms |
| dev profile (`opt-level = 1`) | 18.3 ms | 19.6 ms | 24.0 ms | 26.5 ms |

`cloudspec check --load` on the same pair takes 3.8 ms (median, release), so the run itself takes
about 12 ms.

A batch costs about 12 ms per mid-size document (release, `--batch` with the same path n times;
wall time of the whole command, load average 10 to 15):

| n | runs | min | max |
|---|---|---|---|
| 16 | 5 | 181 ms | 210 ms |
| 64 | 5 | 710 ms | 838 ms |
| 128 | 5 | 1428 ms | 1592 ms |
| 144 | 17 | 1576 ms | 1984 ms |
| 152 | 17 | 1693 ms | 2700 ms |
| 160 | 17 | 1815 ms | 3547 ms |

144 is the largest batch whose every run finished under 2 s.
