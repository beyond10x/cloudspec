# Observability: logs, metrics and traces

Logs, metrics and traces are three signals of one architecture. Each is declared where the part
that emits it is declared, routed to a store the architecture names, collected by a port of the
runtime, and read back by the simulator, the KPIs and the console under the same names. This note
designs that path and names what exists today, with `file:line`.

## What exists

- **Block.** `blocks/6-platform/observability.yaml` holds `LogStream` (:100), `TelemetrySink`
  (:160), `NotificationTarget` (:213), `MetricSeries` (:262), `AlertRule` (:323) and
  `TelemetryPolicy` (:374), the enum `Signal` `[Logs, Metrics, Traces]` (:50) and `SinkProtocol`
  `[Otlp, Syslog, Bucket]` (:56). There is no trace entity: traces appear only as the sampling and
  retention fields of a policy (:392-395, :401). Log lines, samples and spans are not rows (:11-14);
  the store that holds them is open (:15-16).
- **Metric metadata.** `MetricSeries` has a name and labels (:272-275) but no kind and no unit;
  the naming rule of `MetricName` is open (:68-72). A series belongs to one instance or node, so
  an alert rule over it ends with its instance (:317-319).
- **Format.** `crates/cloudspec/format/table.yaml` declares the fields of § 3: `logs` and
  `traces` on the emitting kinds (:98-99), the metric port fields (`metric_port`, :41), `trace` on
  a link (:36) and `telemetry` on a scope (:52) and the document (:319); the check's rules on them
  are `crates/cloudspec/src/arch/telemetry.rs`. Beside them a part says `checks` (`ready`,
  `alive`, `startup`; :84, :124, :167, :197) and `scale` with a signal (:91, :209;
  `architectures/ess-system.yaml:18` names `cloud.requests_per_second`); an out port of kind
  `metric` is accepted at `crates/cloudspec/src/arch/ports.rs:40` and used in
  `fixtures/render/shop.yaml:38`.
- **Ports.** `crates/cloudspec/format/ports.yaml` has `observe` on `node-facts` (:15),
  `workloads` (:21), `volumes`, `images`, `devices`, `machines`, `edge`, `dns`, `certificates`,
  `zone-volumes` and `managed-services`; `node-facts` also names a later `usage` (:14-15). No port
  collects or forwards telemetry. A process's output reaches a log stream through `workloads`
  ([Platform ports](platform-ports.md#n3-workloads-the-long-lived-processes-of-an-instance)).
- **Contracts.** `contracts/core/` and `contracts/ci/` hold no log, metric or trace store
  ([Contract documents and packs](layers/contracts.md#contract-documents-and-packs)). `stream`
  is a replayable log with consumer offsets (`contracts/core/stream.yaml:4`), not a store queried
  by time.
- **KPIs.** Each row of `kpis/catalogue.yaml` has `reads`, the events of the blocks it reads; every
  row has `reads: []` (for example :12). `cloudspec simulate` computes the six `cloud.*` rows
  (`crates/cloudspec/src/simulate.rs:61-68`).
- **Generators.** `generate kubernetes` writes checks as probes
  (`crates/cloudspec/src/generate.rs:1422-1425`);
  `generate systemd` writes no check (`crates/cloudspec/src/generate/systemd.rs:1560`); `generate
  weft` maps a `ready` check of kind `exec` (`crates/cloudspec/src/generate/weft.rs:376-396`). None
  writes anything for logs, metrics or traces.

## 1. Entities and records

Three tiers, each with one owner:

| tier | what | where it lives | example |
|---|---|---|---|
| declaration | what a part emits and where a signal goes | the architecture (layer 9) | the gateway counts requests by model |
| entity | the metadata of a signal: a stream, a series, a trace stream, a sink, a policy, a rule | a row of `observability` (layer 6) | the series `gateway.routed` of part `gateway` |
| record | one log line, one sample, one span | a store that plays a contract of layer 1 | one span of one call |

A record is never a row. An entity carries no record. A declaration names no instance.

Changes to `observability` (by story, not in this note):

- `MetricKind` `[Counter, Gauge, Histogram]` and a `unit` on `MetricSeries`. A series without
  them cannot be aggregated correctly: a counter is read as a rate, a gauge as a value, a
  histogram as quantiles.
- A `path` (`cloud.shared.WorkloadIdentity`, as `TelemetryPolicy.path` at :382-388) on
  `LogStream` and `MetricSeries`, so a series of a part is found across its instances.
  `AlertRule` then selects by name, path and labels instead of one `metric_series_id`.
- A new entity `TraceStream`: the traces of one part, keyed by its path.
- A row stored before these fields reads: `kind`, `unit` and `path` are Optional and no invariant
  demands them, so an old stream or series has none and closes or retires as before; an old
  `AlertRule` keeps its one `metric_series_id` and has no `metric`, `path` or `labels`.
  `OpenLogStream`, both commands that register a series and `CreateAlertRule` require them on
  every new row.

| field | type | what |
|---|---|---|
| `trace_stream_id` | `cloud.shared.TraceStreamId` (new, in `shared`) | identity |
| `scope_id` | `cloud.shared.ScopeId` | owner, as every row of the block |
| `path` | `cloud.shared.WorkloadIdentity` | the part whose spans it holds |
| `sampling_ratio` | `Optional<Binary64>`, 0 to 1 | absent: the ratio of the policy over the path |
| `keep_error_traces` | `Optional<Boolean>` | absent: the policy's |
| lifecycle | `Active`, `Retired` | retired when the part is removed |

A trace crosses parts, so its stream is per part, not per instance. A span names its trace and its
part; the store joins them. Whether `LogStream` and `MetricSeries` rows are written at design time
or by a running instance is open ([Boundary](boundary.md#d7-a-run-time-records-stay-in-weft),
lines 219-220). This design needs only that a part's declaration resolves to the same names in
both cases.

## 2. Contracts of layer 1

Three store contracts join the `core` pack. A contract names no product; a binding picks the
engine, as for every need ([Contract needs](layers/contracts.md#contract-needs)).

| contract | operations | guarantees | KPIs |
|---|---|---|---|
| `log_store` | `append` lines of a stream; `read` a stream from a time or offset, with `follow`; `query` streams by a predicate over a time range, with a limit; `expire` past retention | `order: [none, per_stream]`; `delivery: [at_most_once, at_least_once]`; `durability: [none, instance, zone, region]` | append latency p99; dropped lines; query latency p99; bytes stored |
| `metric_store` | `write` samples of series; `query` a series selector over a window with an aggregation and a step; `list_series` by name and labels; `expire` | `kinds: [counter_gauge, counter_gauge_histogram]`; `durability` as above | write latency p99; dropped samples; active series; query latency p99 |
| `trace_store` | `write` spans; `get` one trace by id; `query` traces by part, time, error and duration; `expire` | `completeness: [none, per_trace]` (per_trace: a trace is answered whole once its spans arrived within a declared delay); `durability` as above | write latency p99; dropped spans; query latency p99; traces stored |

**A collector is a part, not a contract.** It promises nothing a binding must meet beyond the
stores it writes to: it receives signals from instances and forwards them. By default the runtime
collects through its telemetry port (§ 4) and no part is written. An architecture that runs its
own collector writes it as a workload (a `daemon` on every node, or a `service`) with `need`
ports on the stores it forwards to; the parts that emit route to it like to any sink (§ 3).

## 3. The architecture format

### What a part emits

```yaml
gateway:
  kind: service
  logs:
  - {stream: access, process: main, format: json}
  traces: {sampling: 0.1, keep_errors: true}
  ports:
  - {name: routed, direction: out, kind: metric, contract: gateway.routed,
     measure: counter, unit: requests, labels: [model, upstream, outcome]}
```

- `logs` (kinds `service`, `agent`, `process`, `snippet`, `ess_system`): named streams beyond the
  defaults, each `{stream, process?, format?: text | json}`.
- `traces` (the same kinds): `{sampling?, keep_errors?}` for the part's `TraceStream`.
- A metric is the existing out port of kind `metric`. It gains `measure` (`counter`, `gauge`,
  `histogram`, the new `MetricKind`), `unit` and `labels`. `contract` stays the qualified metric
  name. A metric of an `ess_system` may be read from its domain instead of pushed:
  `from: {view, field?, by?}` (a gauge of a field per row, or the count of rows) or
  `from: {event}` (a counter of the event).
- A `frontend` emits nothing: its code runs in the caller's browser
  ([Frontends](layers/workload-ports.md#frontends)).
- On a link, `trace: propagate | none`: whether the trace context travels with the call.

### Where a signal goes

```yaml
telemetry:
  logs: {to: logs, retention_days: 14}
  metrics: {to: metrics, retention_days: 30}
  traces: {to: traces, retention_days: 7, sampling: 0.05, keep_errors: true}
```

- `telemetry` at the top of the document routes each signal of every part to one part: a contract
  part of kind `log_store`, `metric_store` or `trace_store`, inside or `external`, or a collector
  part. The same field on a `scope` part covers the parts in that scope and wins over the
  document's. Each resolves to a `TelemetryPolicy`; how a document and a scope map to the
  formation and environment segments of its path is unknown.
- How a signal reaches the sink (`Otlp`, `Syslog`, `Bucket`, `SinkProtocol` at :56) is the
  binding's choice and becomes a `TelemetrySink`. The architecture names no protocol.

### Defaults that need no writing

- **Logs.** One stream per process of every workload that runs one (`LogStreamKind.Process`), and
  one stream of the runtime's events per instance (`Events`: scheduled, started, check failed,
  restarted; :39-46).
- **Metrics.** Every part the load model serves (a workload, a contract part, an endpoint) has the
  request series below, labelled `part`, and with the caller's link where one is known:

  | name | measure | unit | what |
  |---|---|---|---|
  | `cloud.requests` | counter | requests | calls answered or failed, label `outcome` |
  | `cloud.request_duration` | histogram | ms | arrival at the part to answer, waiting included |
  | `cloud.busy` | gauge | servers | servers serving now |
  | `cloud.capacity` | gauge | servers | `replicas` times `concurrency` |

  Every instance and node also has the system series of `SeriesSource.System` (CPU, memory, disk,
  network, restarts; :247-248), and every check a gauge `cloud.check_passing`, labelled `check`.
- **Traces.** On a link whose protocol carries a header (`http`, `grpc`, `a2a`, a contract
  operation) `trace` is `propagate`; on `tcp`, `udp`, `ssh` and `schedule` it is `none`. A link to
  an external part propagates and gets no spans back.
- **Routing.** A signal with no route is kept by the runtime and forwarded nowhere, as an absent
  sink of a policy says (:403). Retention with no route is unknown (:122-124). Traces routed with
  no ratio anywhere are refused (`trace_sampling_missing`): there is no safe default ratio.

The check refuses, each by name with a broken architecture: a route to no part
(`telemetry_route_unknown`) or to a part that is no store of that signal and no collector
(`telemetry_route_kind`); a `measure` outside its form (`metric_measure_unknown`; a `unit` that is
no text is `unknown_value`); a `from` naming no view, field or event of the system's domain
(`metric_from_unknown`); traces routed with no ratio (`trace_sampling_missing`); a `scale.signal`
naming no metric the part emits (`scale_signal_unknown`).

### The telemetry plan

`cloudspec telemetry --json <architecture>` answers, per part, every log stream, metric (name,
measure, unit, labels) and trace stream with its ratio, the defaults filled in and each route
resolved to its sink part. Generators, the simulator, `cloudspec ports` and a console read this
one plan, so a name is decided once.

## 4. The telemetry port

A node port, N8 `telemetry`: the signals of the instances on a node, collected and forwarded.

| operation | what |
|---|---|
| `collect(instance, plan)` | take the output of each process as its log streams, the system series of the instance, and what the instance pushes to a node-local endpoint (custom metrics and spans), per the plan |
| `release(instance)` | stop collecting; streams close |
| `forward(signal, sink)` | deliver a signal to a sink by its protocol; a bucket sink goes through `objects` (C5), a store run as a managed service to the service instance that `managed-services` (C8) provisioned |
| `follow(stream, from)` | the lines of one stream as they arrive, for a console |
| `observe(sink)` | `Configured`, `Active` or `Failing` with the reason, the states of `TelemetrySink` (:199-205) |

Refusals: `SignalNotServed`, `ProtocolNotServed`, `SinkUnreachable`, beside the shared ones.

- It takes over `usage` of `node-facts` (`ports.yaml:14-15`): the usage of an instance is its
  system series. `node-facts` keeps `observe` (capacity and isolation).
- It takes over the process output `workloads` gives `OpenLogStream` today. `workloads` keeps
  start, stop and `observe` of process state. The output of an `exec` stays its result (N1).
- The `observe` operations of the other ports stay: they report the state of a resource to the
  runtime and are not telemetry. Whether `edge` reports request series for routes (:254-256) is
  unknown.
- A need on `telemetry` holds only when the signal is routed (`when: routed`, a new condition
  of the format table): a declaration costs a runtime nothing until a route asks for it.

## 5. Integration

### Generators

| target | logs | metrics | traces |
|---|---|---|---|
| `generate kubernetes` | containers write to their output, which the cluster keeps; a route adds the binding's collector as a DaemonSet | a metric port gets a named container port; how the cluster's collector finds it (annotations or an object) is the binding's | the node-local endpoint as environment variables the binding names |
| `generate systemd` | the host's journal: `SyslogIdentifier=<part>` and `LogExtraFields=` with part and scope | no form; the host's collector is the binding's (loss) | the same environment as `Environment=` lines |
| `generate weft` | the streams and the policy as rows of the submission | the series declarations | the trace streams with their ratio |

Each entry is a coverage entry, mapped or mapped with loss. `kubernetes` and `systemd` add
`telemetry` to the ports they serve; `weft` refuses a routed signal as `port_not_served` until it
declares the port.

### Simulation

`cloudspec simulate` emits the default metrics of each part, by the names above, with
`--metrics <file>`: counters, the gauges' time averages and the histogram buckets over the
measured window. The answer of `simulate` is unchanged byte for byte. A KPI row gains `metric`,
how it is derived from series:

| row | `metric` |
|---|---|
| `cloud.throughput_rps` | rate of `cloud.requests` with `outcome: answered` |
| `cloud.latency_p50_ms`, `p95`, `p99` | quantile of `cloud.request_duration` with `outcome: answered` |
| `cloud.failure_rate` | `cloud.requests` with `outcome: failed` over all |
| `cloud.saturation` | time average of `cloud.busy` over `cloud.capacity`, the largest of the parts |

`cloudspec kpis --measured <export> <architecture>` applies the same derivation to a recorded
`metric_store` export and answers `{kpis, per_part}` in the shape of `simulate`, so a simulated
and a measured KPI compare on one name. A measured quantile is read from buckets; the simulator's
is exact (`simulate.rs:38-39`), so the two agree within one bucket width. Per journey a measured
KPI needs traces: the root span names the journey's first link. Telling apart two journeys that
share a first link is unknown.

### Alert rules and level steps

A level step runs a command per row of a view ([Level steps](layers/runtime-ports.md#level-steps));
a sample is no row. A metric condition enters the model as a row: the runtime evaluates an
`AlertRule` over its series and records the change with a command on the rule (firing since,
cleared). A view of firing rules with an action, and a level step over it, run the action: a
scale request, a refusal, a notification. Whether a rule's firing state is a design-time field or a
run-time record like the trimmed `Alert` is unknown
([Boundary](boundary.md#d7-a-run-time-records-stay-in-weft)). A `scale.signal` names a metric the
part emits, default or declared, in place of the fixed variants of `ScaleMetric`
(`blocks/5-workloads/workloads.yaml:622-624`).

### The console of a runtime

A console shows, per part of the drawing, its series, its log streams and its traces. It reads
the telemetry plan for what exists and the stores' `query`, `read` and `get` for the records, and
follows a stream through the port's `follow`. `cloudspec render html` can take a measured answer
and draw each part's KPIs beside it. What a runtime's own console is, is unknown here.

### Derived ports

`logs`, `traces`, metric ports and routes name their needs in the format table: a routed signal
`telemetry`, a store part `managed-services` (as any contract part), a bucket sink `objects`.
`cloudspec ports` lists them with `needed_by` on the part and field, like every other port.

## 6. Worked example: the model gateway

`architectures/model-gateway.yaml`: a client calls the group `llm` (:63), which provides
`model_endpoint` through the gateway (:13-14); the gateway binds a session in the pool (:64) and
calls the hosted provider (:65) or the local model runtime (:66).

**Gateway metrics.** With no writing, `cloud.requests`, `cloud.request_duration`, `cloud.busy`
and `cloud.capacity` labelled `part: gateway`; capacity is `replicas: 1` (:18) times the
`service` concurrency of 32 (`translation/block-service.yaml:6`). Written as metric ports:

```yaml
- {name: routed, direction: out, kind: metric, contract: gateway.routed,
   measure: counter, unit: requests, labels: [model, upstream, outcome]}
- {name: upstream_time, direction: out, kind: metric, contract: gateway.upstream_duration,
   measure: histogram, unit: ms, labels: [upstream]}
- {name: tokens, direction: out, kind: metric, contract: gateway.tokens,
   measure: counter, unit: tokens, labels: [model, upstream]}
```

`routed` splits requests by the routes of :27-30; `tokens` counts what `model_endpoint` records
per invocation (`contracts/core/model_endpoint.yaml:4`).

**Traces.** One trace per invocation. The root span is the gateway's, opened on the link from
`client`; children are the call to `pool` (the wait for a member), then `provider` or
`local-models`. All four links propagate. `provider` is external: the context is sent, no span
returns, and the child span is the gateway's own measure of the call.

**Pool metrics.** The pool is an `ess_system` (:41-48) of the domain `credentials`. Its metrics
are read from its domain, so the pool pushes nothing:

```yaml
- {name: member_live, direction: out, kind: metric, contract: credentials.member_live,
   measure: gauge, unit: sessions, from: {view: Members, field: live, by: [member_id, model]}}
- {name: member_cap, direction: out, kind: metric, contract: credentials.member_cap,
   measure: gauge, unit: sessions, from: {view: Members, field: cap, by: [member_id, model]}}
- {name: member_remaining, direction: out, kind: metric, contract: credentials.member_remaining,
   measure: gauge, unit: tokens, from: {view: Members, field: remaining, by: [member_id, model]}}
- {name: pending, direction: out, kind: metric, contract: credentials.sessions_pending,
   measure: gauge, unit: sessions, from: {view: PendingSessions}}
- {name: moved, direction: out, kind: metric, contract: credentials.sessions_moved,
   measure: counter, unit: sessions, from: {event: SessionMoved}}
```

The fields are those of `Members` (`blocks/8-services/credentials.yaml:124-134`), the view is
`PendingSessions` (:150-157), the event `SessionMoved` (:119). `member_live` over `member_cap` is
the saturation of the pool's members; `cloud.capacity` of the pool says nothing about it, since
`block-service.yaml` gives `ess_system` no figures and the simulator serves such a part at once
(`simulate.rs:26-28`). `moved` is what the contract KPI `credential_pool.bound_sessions` counts
(`architectures/credential_pool.contract.yaml:13`).

**Routing and an alert.** Three store parts in `platform`, `logs` of kind `log_store`,
`metrics` of `metric_store` and `traces` of `trace_store`, and the `telemetry` block of § 3. An
alert rule: the minimum of `credentials.member_remaining` over 5 minutes below a threshold, for a
model; its action holds new sessions instead of binding them to a member about to run dry.

**What is open in the example.** It has no `journeys` and no load profile, so `simulate` does not
run it today; a journey from `client` through `gateway` to `provider` would give the simulated
and measured `cloud.*` figures of the gateway one name each.
