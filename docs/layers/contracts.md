# 1. Contracts of managed services

A contract declares three things.

- **Operations**: the commands it accepts and the events it emits, each with its refusals by name.
  Every operation that reaches the world is a port (`epic:realization`): an intent and its reports.
- **Guarantees**: what holds for any service that plays it, as settings a service instance
  declares and a binding must meet: durability, ordering, consistency, delivery, expiry.
- **KPIs**: rows of `kpis/catalogue.yaml` with `block` set to the contract: throughput, latency
  percentiles, failure rate, and the contract's own (backlog age, recall, binding count).

A contract records that an operation happened, its key, digest and caller, never the bytes.

## Stores, one contract per store kind

The five store contracts are written so that one contract serves every source: agenticspec's
`store` block (`agentic.store`, kinds `record`, `artifact`, `key_value`, `semantic`, `graph`;
agenticspec `design/events-and-storage.md` E4, E5, E8, on its branch `design/ingress`) maps onto
them one to one. Shared by all five, from that block: entities `Store` (kind, retention, record
type) and `Record` (store, key, revision, content digest, `recorded_by`, `recorded_at`,
`derived_from`, `expires_at`; lifecycle `Present`, then `Superseded`, `Expired` or `Deleted`);
events `RecordPut`, `RecordSuperseded`, `RecordExpired`, `RecordDeleted`; ports `store.put`, `store.get`,
`store.query`, `store.expire`; retention `<duration> | run | forever`; deleting an unexpired record
needs approval.

| contract | agenticspec kind | operations | guarantees | KPIs |
|---|---|---|---|---|
| `record_store` (relational record store) | `record` | put (a new revision), get by key, query by a predicate over fields with order and limit, delete (a tombstone), expire | durability declared (`none`, `instance`, `zone`, `region`); revisions per key strictly increasing; consistency declared (`strong`: a get after an acknowledged put sees it; `eventual` with a bound); a query reads one consistent revision per key | put, get and query latency p50 and p99; operations per second; failure rate; revision conflicts; storage used |
| `key_value_store` | `key_value` | put, get, delete, compare-and-set, scan by key prefix, expiry per key | compare-and-set is atomic per key; a key is never returned after its expiry; durability declared (`none` for a cache) | get latency p99; operations per second; failure rate; compare-and-set conflict rate; hit ratio; evictions |
| `artifact_store` | `artifact` | put once, addressed by digest; get by id or digest; list by class or provenance | content required and never revised; get returns bytes whose digest is the address; provenance (`recorded_by`, `derived_from`) required; durability declared | put and get latency; bytes per second; failure rate; digest mismatches (gate, 0); storage used |
| `semantic_store` | `semantic` | put an item (vector supplied, or made over the store's model route), nearest k to a vector or a text with a filter over the payload, delete | one vector dimension and one embedding route per store; a put is visible to queries within a declared lag; a store that makes vectors has a model route (refused without one) | query latency p99; recall at k against an exact search; index lag; embedding calls; failure rate |
| `graph_store` | `graph` | assert a fact, retract a fact, match a pattern, traverse a path with a depth bound | an assert is visible to the next match of the same caller; consistency declared; a traversal stops at its depth bound | match and traverse latency p99; asserts per second; failure rate |

agenticspec's store scope maps onto the composition (layer 9): `per: <part>` is a store part with
`per`, one store per instance; `architecture` is one store part linked to its users; `external` is
an external dependency (`story:external-dependencies-and-kpi-ids`). A store part is a contract
need (§ Contract needs).

## Container registry

The owner's rule, 2026-11-28 about 03:36 CET (relayed by the host operator): cloudspec has a
generic container registry concept, because formations are submitted, managed services are
delivered by a deployment that pulls images, images can be the operator's own, and a deployment of
a runtime may start a registry and provide it.

| contract | operations | guarantees | KPIs |
|---|---|---|---|
| `container_registry` | push a blob and a manifest; pull by digest; resolve a tag to a digest; list tags; delete a tag | content-addressed and immutable by digest; a pull returns bytes whose digest is the address; access by right (`read`, `push`) per caller, default deny; signature or provenance recorded per manifest when declared; durability declared | pull and push latency p99; bytes per second; failure rate; digest mismatches (gate, 0); storage used |

It sits beside `artifact_store`: both are addressed by digest, but a registry holds manifests,
blobs and tags, and a tag is the one thing that moves. Access is granted per scope; the scope
(layer 3) holds the grant and names the registry need, the edge turned around. A workload's image
(layer 5) is a contract need on `container_registry` plus a digest; which registry serves it is a
binding (layer 10), like every other need.

In an architecture the need is `{contract: container_registry, image: <name>, digest, tag?}` in a
workload's `needs`, in place of `image`. The Kubernetes generator resolves it from the target the
binding declares:

- `target.registry: <host[:port]/prefix>`: the image is `<registry>/<name>@sha256:<digest>`;
- `target.images: local` (or `--image-pull never`): the local form `<name>:<tag>`, with the digest
  kept in the annotation `cloudspec/image-digest`;
- neither: the workload is refused, `registry_unbound`, naming it and the need.

A workload whose `image` is an address (a reference with a registry host, as a translated bundle
writes it) is resolved through `target.registry` too, when the binding declares one: the host is
dropped and named in the coverage report, and the entry is mapped with loss. Without
`target.registry` such an image is written as it is.

## Package registries

A build fetches its dependencies, and publishes what it made, through registries of one package
format each, beside the container registry: go modules, maven artifacts, npm packages, helm charts
and crates. The contract names the format by a generic word and no product.

| contract | operations | guarantees | KPIs |
|---|---|---|---|
| `package_registry` | `publish` (a name, a version and its content; the digest of the content is recorded; refused `version_exists` for a version published before, `access_denied`); `fetch` (by name and exact version, a withdrawn version too: bytes whose digest is the one recorded at publish; refused `version_unknown`, `upstream_digest_changed`, `access_denied`); `list_versions` (the versions of a name, each withdrawn one marked; refused `access_denied`); `resolve` (a version range or a tag to one published version, never a withdrawn one; refused `version_unresolved`, `access_denied`); `withdraw` (the version stays fetchable by its exact version for the builds that pinned it and is no longer resolved; refused `version_unknown`, `access_denied`) | a published version is never revised; access by right per caller (`read` to fetch, list and resolve, `publish` to publish, `admin` to withdraw), default deny (`access_denied`); `format` (`go_module`, `maven`, `npm`, `helm`, `crate`), one per registry; `upstream` (`none`, `mirror`: a mirror records the upstream digest of each version it copies and refuses a changed one, `upstream_digest_changed`, never replacing the bytes it holds); `durability` (`none`, `instance`, `zone`, `region`) | fetch and publish latency p99; digest mismatches (gate, 0) (each a row of `kpis/catalogue.yaml`, `status: planned`) |

The values of `format` are no order: a need names the one it needs apart from its floor. In an
architecture the need is `{contract: package_registry, format: <format>}` in a part's `needs` (or a
port of kind `need` with the same fields). `cloudspec check` refuses, `need_format`, a format the
contract does not list, a need on it that names none, and a `format` on a contract that declares
no guarantee `format`. A part that provides it states its format as a guarantee: `provides:
[{contract: package_registry, guarantees: {format: npm}}]`.

The managed-service catalog offers one kind per format and the container registry, all in the
category `development` ([Catalog categories](services.md#catalog-categories)).

## Image build

A unit's code may be a source archive by digest instead of an image. A frontend's `web_bundle` is
served as files; a `build_context` package (`{archive, build}`: an artifact digest of layer 4 and a
build kind, `static` or `container`) is built into an image.

| contract | operations | guarantees | KPIs |
|---|---|---|---|
| `image_build` | `build`: an archive digest and a declared build kind; returns the image digest, or a refusal by name: `build_failed`, `archive_unknown`, `build_kind_unsupported` | the same archive and build kind give the same image digest (reproducible) when the provider declares it; the image goes to the bound `container_registry` | build time p99; failure rate; cache hit ratio |

A runtime provides it, for example an operation of its API that takes an uploaded archive and
registers an image. The binding names the provider and the image digest each build returned
(`image_build: {provider, images: {<part>: <name>@sha256:<digest>}}`); cloudspec runs no build. A
`build_context` workload, or a frontend, with no provider or no built image in the binding is
refused by the Kubernetes generator, `image_build_unprovided`, naming the workload. A frontend
needs no build when the binding lowers it as files (§ 5 Frontends, The files lowering).

## Queue and pub/sub

| contract | operations | guarantees | KPIs |
|---|---|---|---|
| `queue` | enqueue, receive, acknowledge, reject (back to the queue or to a dead-letter queue), expire | delivery declared (`at_most_once`, `at_least_once`); order declared (`none`, `per_key`, `total`); a received message is invisible for a declared time, then delivered again; after a declared number of deliveries it goes to the dead-letter queue; retention declared; nothing lost within retention under `at_least_once` | enqueues and deliveries per second; backlog depth; age of the oldest message; enqueue-to-delivery latency p99; redelivery rate; dead-letter rate; lost messages (gate, 0, under `at_least_once`) |
| `pubsub` | publish to a topic, subscribe, unsubscribe | every message goes to every subscriber of its topic (fan-out), never to one of competing consumers; delivery declared (`at_most_once`, `at_least_once`); order declared (`none`, `per_key`); retention for late subscribers declared (`none`, or a duration: a new subscriber receives what was published within it); durability of subscriptions declared (`none`: a subscription ends with its subscriber's connection; or a durability level as for the stores) | publishes and deliveries per second; fan-out latency p99 (publish to the last subscriber's delivery); undelivered messages per subscriber; subscriber lag |

A queue hands each message to one of its consumers; pub/sub hands each message to all of its
subscribers. A part that needs both (a work queue fed by a topic) holds two needs.

agenticspec's explicit event channel (`channel` of kind `Event` with `bus.publish` and
`bus.deliver`, at least once, order per source, `may_lose`; its E1, E3, E8) maps onto `queue` with
`at_least_once`, order `per_key` keyed by source, and `may_lose` as a fault of the simulation. A
channel whose every event goes to each of several receiving parts (fan-out) maps onto `pubsub`
instead, with the same delivery and order and retention `none`. A channel with one receiver, or
with receivers that share the events between them, stays on `queue`. Unknown: which field of an
agenticspec channel says that it fans out; the translator reads it from the number of receiving
parts until that field is named.

## SIP services

| contract | operations | guarantees | KPIs |
|---|---|---|---|
| `sip_registrar` | register a contact for an address of record with an expiry, refresh, unregister, look up the contacts of an address, expire | names `sip` (layer 0); a register is authenticated (digest challenge, default deny); a lookup returns unexpired contacts only; a binding ends at its expiry; durability of bindings declared | registrations per second; registration failure rate by class (challenge, refused, error); lookup latency p99; active bindings; bindings expired without refresh |
| `sip_outbound_proxy` | route an outbound request to its next hop, keep a flow to a registered client alive, fail over to the next hop of a declared list | names `sip` and `sip_registrar` (lookup); transaction state declared (`stateless`, `transaction`); a request over its hop limit is refused; TLS to the next hop when declared; no request leaves without a route | requests per second; time to the first response p99; failure rate (error answers and timeouts); failovers; active flows |

## Stream and model endpoint

| contract | operations | guarantees | KPIs |
|---|---|---|---|
| `stream` (an ordered, replayable log with consumer offsets) | append a record under a partition key; read from an offset of a partition, with a limit; commit a consumer group's offset; expire records past retention | order per partition key: records of one key are read in the order they were appended, offsets strictly increasing per partition; replay: a read from any offset within retention returns the same records in the same order, for any number of consumer groups; delivery to a consumer group `at_least_once`: after a restart a group reads again from its last committed offset, so nothing past it is skipped; a record stays until retention ends, whether read or not; retention declared (a duration, a size, or `forever`); durability declared; refusals by name: a read below the start of retention (`offset_expired`), a commit past the end of a partition (`offset_beyond_end`), an append to a stream that does not exist (`stream_unknown`) | appends per second; bytes per second; append latency p99; append-to-read latency p99; consumer lag per group (records and age of the oldest unread record); failure rate; records lost within retention (gate, 0) |
| `model_endpoint` | invoke a model by name and version, request and response; invoke streaming (output in chunks as it is made, ending with a final event that carries the token counts); each invocation ends with `answered`, which carries its status class (`success`, `client_error`, `throttled`, `server_error`), its time to the first byte and its duration; list the models and versions served | a model is addressed by name and version, and an invocation is served by that version only; a timeout declared per invocation (time to the first token and total), after which the invocation ends with `timeout`; limits declared (invocations and tokens per minute, concurrent invocations, input and output tokens per invocation); refusals by name: a model or version not served (`model_unknown`), a limit reached (`limit_exceeded`, naming the limit), an input over the model's context (`input_too_large`), the timeout (`timeout`); token counts recorded per invocation, never the input or the output | time to the first token p50 and p99; latency p99; output tokens per second; invocations per second; failure rate by refusal name; timeouts; requests, and requests per status class (`success`, `client_error`, `throttled`, `server_error`), from `answered`; time to the first byte and duration p50 and p95; invocations in flight (each a row of `kpis/catalogue.yaml`, `status: planned`) |

A `stream` differs from `queue` and `pubsub` in what a read does: a queue removes a message when
it is acknowledged, pub/sub delivers each message once to each subscriber, and a stream keeps every
record until its retention ends while each consumer group keeps its own offset, so a new group
replays from the start of retention. A part that publishes events (`publish`, § 5 Workload ports)
and a part that reads them (`event`) both link to one `stream` need. An engine that plays it is a
binding (a cluster of a streaming engine, for example).

A `model_endpoint` need is bound to a runtime of the role `model-runtime` (`epic:runtimes`; a model
server such as vLLM) or to a hosted service; the architecture names the model and version, never
the server. Its guarantees declare their values weakest first like every other contract (a
timeout from the longest to the shortest, a limit from the lowest to the highest), so a contract
need can set a floor on them.

## Log, metric and trace stores

Logs, metrics and traces are kept in three stores, one contract per signal. A record (one log
line, one sample, one span) lives in the store and is never a row of a block; a binding picks the
engine that plays the store, and the contract names none.

| contract | operations | guarantees | KPIs |
|---|---|---|---|
| `log_store` (lines by stream: a line belongs to one stream, carries its time and the labels of its stream) | `append` (lines of a stream, each with its time; a stream is known from its first line; refused `line_too_large`); `read` (one stream from a time or an offset with a limit, with `follow` the lines as they arrive; refused `stream_unknown`, `offset_expired`); `query` (the lines of the streams a predicate over labels and text selects, in a time range, at most a limit; refused `query_invalid`); `expire` (lines past retention) | `order` (`none`, `per_stream`: the lines of one stream are read in the order they were appended); `delivery` (`at_most_once`, `at_least_once`); `durability` (`none`, `instance`, `zone`, `region`) | append latency p99; dropped lines; query latency p99; bytes stored |
| `metric_store` (samples by series: a series is a metric name with its labels and one kind, a sample one value of it at a time) | `write` (samples of series; a series is known from its first sample and keeps its kind; refused `sample_out_of_order`, `kind_mismatch`, `series_limit_reached`); `query` (a series selector, name and labels, over a window with an aggregation and a step: one value per step and group; refused `query_invalid`); `list_series` (by name and labels, each with its kind); `expire` (samples past retention) | `kinds` (`counter_gauge`, `counter_gauge_histogram`: the kinds of series the store keeps; a counter is read as a rate, a gauge as a value, a histogram as quantiles); `durability` as above | write latency p99; dropped samples; active series; query latency p99 |
| `trace_store` (spans by trace: a span is one step of one call in one part, a trace the spans of one request across the parts it crossed) | `write` (spans, each naming its trace, its parent span and its part; refused `span_invalid`); `get` (every span of one trace by its id; refused `trace_unknown`); `query` (traces by part, time range, error and duration range, at most a limit; refused `query_invalid`); `expire` (spans past retention) | `completeness` (`none`, `per_trace`: a trace is answered whole once its spans arrived within a declared delay); `durability` as above | write latency p99; dropped spans; query latency p99; traces stored |

Each KPI counts an operation of its own document. Retention is a field of the part, as for
`queue` and `stream`, and the delay of `per_trace` a value the store instance declares, not a
guarantee. A `stream` is not a log store: it keeps records for consumers by offset, while a log
store is read by stream and queried by time.

A collector is a part, not a contract: a workload that receives signals from instances and
forwards them holds a need on each store it writes to. An architecture names the place where each
signal is kept with a part of kind `log_store`, `metric_store` or `trace_store` and a need on it.

## Build pool

A slot is one unit of a pool's capacity, one job's share of the machine; a token is the claim on
one slot that a job holds from its admission until its release or its end.

| contract | operations | guarantees | KPIs |
|---|---|---|---|
| `build_pool` | `acquire` (a number of tokens and a time limit, none for the pool's default; events `queued`, then `admitted`; refused `tokens_over_pool`, `limit_invalid`); `release` (event `released` with the CPU seconds used while the tokens were held; refused `job_unknown`); `extend` (a limit above the ceiling counts as the ceiling; event `extended`; refused `job_unknown`, `ceiling_reached`); `status` (size, free tokens, the queue in admission order, each admitted job's tokens and deadline, free disk and the floor); `kill` (the pool ends a job at its deadline; event `killed`, the tokens free again, the job's record says it was killed at the limit) | `queue_order` (`none`, `fifo`: no job is admitted ahead of an older one); `token_accounting` (`exact`: the tokens held never exceed the size); `time_limit` (`enforced`: every admitted job has a deadline and ends there); `release_on_exit` (`none`, `enforced`: a job whose client ended without a release gives its tokens back); `disk_floor` (`none`, `admission_held`: below the floor no job is admitted and queued jobs wait); `status_view` (`snapshot`, `live`) | `queue_wait` (s); `queue_depth` (jobs); `slot_hours`; `killed_at_limit`; `held_slot_cpu` (CPU seconds used over token-seconds held); `disk_holds` |

The default time limit, the ceiling and the disk floor are values a pool instance declares, not
guarantees (§ Contract documents and packs); the wait in the queue does not count against a job's
limit.

A `job_runner` acquires the tokens a job holds from a `build_pool` and passes them on with the
job (its `submit` names the tokens); `job_runner` itself is unchanged. The pool holds the KPIs of
the whole pool (its queue, its slot-hours, the jobs it killed), the runner those of one job.

The state and rules of a pool are the ESS domain `cloud.builds` of layer 8
([Build pool](services.md#build-pool)): `queue_order: fifo`, `disk_floor: admission_held` and
`time_limit: enforced` for a job whose start is recorded. The contract document names no domain.

## Source, review and mirror

| contract | operations | guarantees | KPIs |
|---|---|---|---|
| `source_repository` (an object is content addressed by its digest, a commit is an object that names its parents, a ref is a name that points at one commit) | `push` (the objects the receiver lacks and ref updates `{ref, old, new}`; event `pushed`; refused `stale_ref`, `not_fast_forward`, `ref_protected` with the rule, `hook_refused` with the hook and its reason, `object_missing`, `digest_mismatch`); `fetch` (the objects reachable from the asked refs that the client lacks; refused `ref_unknown`); `list_refs` (by a name prefix); `update_refs` (a set of updates, all or none; event `refs_updated`; refusals as for `push`, the first refusing ref named); `protect` (a rule on a ref pattern: no deletion, only fast forwards, updates only through `change_review`; event `rule_changed`); a pre-receive hook sees a push before any ref moves and may refuse it, the post-receive event `pushed` names each ref, `old` and `new` after they moved | `objects` (`content_addressed`); `ref_update` (`per_ref`, `atomic_set`: several refs move all or none); `ref_compare` (`compare_and_set`: no ref moves unless its value is `old`); `protected_refs` (`none`, `enforced`); `hooks` (`none`, `post_receive`, `pre_receive`); `durability` (`none`, `instance`, `zone`, `region`) | push latency p99; bytes fetched; refused pushes; ref updates; hook time p99 |
| `change_review` | `open` (a source ref and a target ref; event `opened`; refused `ref_unknown`, `target_not_reviewed`: the target has no rule that routes updates through review); `update` (the head moves; event `head_moved`; the check results of an older head stop counting); `record_check` (a check's name, the head it ran on, `pending`, `passed` or `failed`; event `check_recorded`; refused `head_unknown`); `require` (the checks a target ref requires; event `rule_changed`); `merge` (moves the target through `source_repository` `update_refs` with compare and set; event `merged`; refused `required_check_missing` and `check_failed` naming the check, `head_moved`, `target_moved` where the target's rule asks for it, `conflict`); `close` (event `closed`) | `merge_gate` (`required_checks_passed`); `check_binding` (`head_digest`: a result counts only for the head it ran on); `target_update` (`compare_and_set`) | time to merge (from `opened`); check wait (from `head_moved` to the last required result); refused merges by name; stale rounds (checks run again because the head or the target moved); open changes |
| `mirror` | `configure` (the source repository, the ref patterns, the outside repository by address, the secret it authenticates with by name (layer 6, never a value), and a schedule, an interval, or a trigger, a source event `pushed` or `merged`; event `configured`); `run` (every matching ref that moved since the last run, in one push; event `pushed` with each ref's old and new value on the outside; refused `outside_rejected` naming the ref and the outside's reason, `outside_unreachable`, `credential_refused`); `status` (per ref the source value, the outside value and since when they differ) | `direction` (`one_way`: nothing is read back into the source); `on_rejection` (`refused_never_forced`: a rejected ref stays as it is outside and is reported); `batch` (`per_ref`, `atomic_set`: one run moves all its refs outside or none, where the outside supports it); `ref_scope` (`declared_patterns`) | lag (the age of the oldest source update not yet outside); runs; refusals by name; bytes pushed; refs behind |

`change_review` promises nothing about how many changes integrate at a time. One integration
branch at a time (changes merged one after another, each tested on the target as it will be) is a
policy a service instance declares; an architecture states it in the configuration of the part
that needs the contract, not as a floor.

A `mirror`'s schedule is a duration, not a guarantee, and the time of day it runs at is left to
the runtime; a daily batch is a schedule of one day. A run with no moved ref pushes nothing. An
outside service that refuses a ref leaves the copy behind, visible in `mirror.lag` and
`mirror.refs_behind`, until a person acts.

## Cluster API

A workload that calls the API of the cluster it runs on holds a need on `cluster_api`: `{contract:
cluster_api}` in its `needs`. Without that need a workload gets no cluster API credential. The
Kubernetes generator writes `automountServiceAccountToken: false` in every pod spec and `true` only
for a part that declares the need; the coverage report names, per workload, which it wrote. The
generator writes no service account and no role: the pod runs as the namespace's default account.

The `agenticspec-deployment/1` bundle has no field by which a unit declares that it calls the
cluster API, so no translated workload holds this need.

## Decision D6: who owns the store contracts (default A)

- **A. cloudspec owns them (default).** cloudspec knows agenticspec only as a deployment artifact
  (`boundary.md` § Roles), so the contracts are cloudspec's, and `story:translate-in-agenticspec`
  maps each store kind and the event channel onto them by the tables above. agenticspec keeps its
  block; a change of a store kind there is a change of the translator's table here.
- B. agenticspec owns them and cloudspec reads its `store` block. cloudspec would then know
  agenticspec as more than a deployment artifact.
- C. Each keeps its own, and both keep a mapping table. Two copies with no way to say which one is
  in force.

A is reversible: the contracts are documents `contracts/<pack>/<contract>.yaml` (format
`cloudspec-contract/1`, § Contract documents and packs), compiled into the CLI by
`crates/cloudspec/build.rs` and held to layer 1 by the layer check (`scripts/check-layers.sh`:
a contract names nothing above layer 1, and the stack, the pack table and the files list the
same contracts), and the mapping lives in one translator.

## Contract needs

The owner's rule, 2026-11-28 about 03:33 CET (relayed by the host operator): a part that needs a
key-value store, a queue, pub/sub or another managed service becomes in cloudspec a need for that
contract. The need starts unmapped and stays at the specification level ("I need a key-value
store; this engine no, that one yes"). Translation never turns it into an engine. Which engine
serves it is configuration of the runtime: a binding. A runtime may hold several engines per
contract. In tests the in-memory runtime binds it to memory.

A **contract need** is declared by a part and names one contract of this layer: a contract of a
pack, or one the architecture names (§ Contract documents and packs). It carries:

| field | what | example |
|---|---|---|
| contract | the contract needed, by block name | `key_value_store` |
| engines required | engine names of which the binding must pick one; empty means any | `[engine-a]` |
| engines refused | engine names the binding must not pick | `[engine-b]` |
| floor | the lowest value the part accepts for each guarantee the contract declares (durability, consistency, ordering, delivery, retention); a guarantee left out has no floor | `{durability: zone, consistency: strong}` |

- The value type `contract_need` (layer 1) is the form of a need, not a contract: it has no
  document in a pack and names the contracts of its own layer. Engines are named by value, never
  by reference: an engine is an entity of layer 8, and layer 1 names nothing above it.
- Each contract declares its guarantee values in order, weakest first (durability `none`,
  `instance`, `zone`, `region`; consistency `eventual`, `strong`; delivery `at_most_once`,
  `at_least_once`; order `none`, `per_key`, `total`; a retention by its duration), so a floor is
  met when the bound value is the same or later in that order. A floor that names a guarantee its
  contract does not declare, or a value outside the contract's list, is refused by name
  (`guarantee_unknown`, `guarantee_value`; § Contract documents and packs).
- An engine named both required and refused is refused by name (`need_engine_conflict`, § Contract
  documents and packs).
- In an architecture (layer 9) a need is a part whose block is a contract, with `engines` and
  `floor` as fields; the parts that use it link to it with the contract's operations
  (`carries: store.put`), and `per: <part>` gives each instance of that part a need of its own. A
  workload's image (layer 5) is a need on `container_registry` with the image's digest.
- Translation (layer 11) keeps every need with its contract, constraints and floor unchanged. A
  translator writes no binding and names no engine the source did not name as a constraint. A
  source that deploys an engine itself (a StatefulSet of a key-value engine in a chart) yields a
  workload, not a need.
- Services (layer 8): an offering or a service instance names the contracts it fulfils and, per
  contract, the guarantee values it meets, and its engine by name.
- Runtimes (layer 10): a runtime declares, per contract, the engines and offerings it can bind,
  several per contract if it holds several. A binding maps each need of a deployment to one of
  them. The architecture does not change when the binding does.
- Admission (layer 10) refuses, each by name in the admit report (`Refused(missing[])`):
  - a need with no binding, naming the contract and the part that needs it;
  - a binding to an engine the need refuses, or to one outside the engines it requires, naming
    the engine and the need;
  - a binding whose guarantees are below the floor, naming each guarantee, the floor and the
    value met.
- The in-memory runtime (`epic:memory-runtime`) binds every need to its in-memory provider of the
  contract by default, with no binding file; an explicit binding overrides the default for the
  needs it names. The in-memory provider models every guarantee value its contract declares, so a
  floor never refuses it; a need that refuses the engine `memory` is refused, not bound elsewhere.

## Contract documents and packs

A contract is written down as a **contract document**, format `cloudspec-contract/1`. cloudspec's
own contracts are grouped in **packs**: a pack is a directory `contracts/<pack>/` holding one
document per contract, `<contract>.yaml`. The packs are compiled into the CLI (`build.rs` of
`crates/cloudspec`); they are the built-in contracts, the one list the architecture check reads.

| pack | contracts |
|---|---|
| `core` | the contracts of this layer: `record_store`, `key_value_store`, `artifact_store`, `container_registry`, `package_registry` (one registry per package format, § Package registries), `semantic_store`, `graph_store`, `queue`, `pubsub`, `stream`, `model_endpoint`, `sip_registrar`, `sip_outbound_proxy`, `cluster_api`, `ess_runtime` (a runtime that runs an ESS system, § ESS systems), `log_store`, `metric_store`, `trace_store` (the stores of logs, metrics and traces, § Log, metric and trace stores) |
| `ci` | `job_runner` (one job, a command over a source tree, its exit code passed unchanged), `compile_cache` (compiler outputs by key), `artifact_cache` (build artifacts by digest), `build_pool` (shared build slots, § Build pool), `source_repository` (versioned source, refs and hooks), `change_review` (a change, its checks and its merge), `mirror` (a one-way copy of refs to a repository outside; the last three § Source, review and mirror); a runner farm, a hosted CI service or a local daemon plays them, as a binding |

A repository may also host a contract of its own, its API for example, as a document in its own
tree whose operations are an ESS domain of that repository; an architecture names it in
`contracts`.

| field | what | example |
|---|---|---|
| `format` | `cloudspec-contract/1` | |
| `contract` | the name, snake case, unique across the packs; a pack document is named after it | `job_runner` |
| `version` | `<major>[.<minor>[.<patch>]]` | `1` |
| `summary` | one or two sentences | |
| `operations` | by reference, `{system, domain, commands?, events?, views?}`: an ESS domain of the hosting repository and at least one of its commands, events or views, named, never copied; or inline, `[{name, summary, refusals?, events?}]` (an operation and the events it emits), while no ESS domain exists, as in the packs | `{system: example, domain: pool, commands: [SubmitJob], events: [JobQueued]}` |
| `refusals` | the refusal names, optional | `[job_unknown]` |
| `guarantees` | a map from a setting to its values, weakest first (the order a floor is met in), optional | `{order: [none, fifo]}` |
| `kpis` | `[{id, event, measure, unit}]`, optional; `event` is an event the document declares (by reference: one of `events` when it lists any; inline: an operation or one of its events) | `{id: job_runner.queue_wait, event: started, measure: duration, unit: s}` |
| `probes` | a map from a check (`alive`, `ready`, `startup`) to the absolute HTTP path a player answers it on without a caller, optional; a generator writes the probes of a player from it (`ess_runtime`: [ESS systems on Kubernetes](runtimes.md#ess-systems-on-kubernetes)) | `{alive: /livez, ready: /readyz}` |
| `trusted_caller` | the protocol a player accepts every other call by, optional: `{caller: {required, optional?, form}, secret, refusal: {status, summary}, proxy}`, the members of the one JSON object the caller header holds (snake-case names, each named once) and its form in a sentence, what the secret header holds, the answer to a call without both (a status from 400 to 499 and a sentence) and what the proxy in front does with both headers; the header names are the binding's (`ess_runtime`: [ESS systems on Kubernetes](runtimes.md#ess-systems-on-kubernetes)) | `{caller: {required: [actor], optional: [caller], form: ...}, secret: ..., refusal: {status: 403, summary: ...}, proxy: ...}` |
| `events` | the event delivery a player offers, optional: `{request, body: {members, form}, success, retry, delivery, state, consumers?}`, each a sentence but `members`, the members of the one JSON object a delivery carries (snake-case names, each named once); `consumers`, optional, how a player delivers to each of several consumers; what a binding names (the consumers, the events) is the binding's (`ess_runtime`: [Parts beside the runtime](runtimes.md#parts-beside-the-runtime)) | `{request: ..., body: {members: [format, event, component, log, position, fields], form: ...}, success: ..., retry: ..., delivery: ..., state: ...}` |
| `state` | the durable state a player keeps, optional: `{directory, one_runtime, components}`, each a sentence: what it keeps in the state directory it is given, that one player holds one directory (a second is refused by the player), and that which components are durable is the system's and the player's configuration; the directory is the binding's (`ess_runtime`: [Durable state](runtimes.md#durable-state)) | `{directory: <sentence>, one_runtime: <sentence>, components: <sentence>}` |

A guarantee that holds without a choice is a list of one value (`exit_code: [passed_unchanged]`).
A setting whose value is no member of a list (a duration, a limit) is not a guarantee of the
document; its summary or an operation says it.

An architecture uses contracts through three fields:

- `contracts` (top level): `[{name, version?, from}]`, the contracts outside the packs it uses.
  `from` is a path relative to the architecture file. `cloudspec check` reads the document and
  checks its form, and the operations it names against the hosting repository's ESS domain
  (§ Hosted contracts against their domain); no `ess` runs. The form
  `<repository>@<revision>:<path>` is resolved against a local clone with `--repositories
  <dir>`, never fetched, and refused without it. A pack contract is never named here.
- `provides`, on a workload of kind `service`, `agent` or `process` (the kinds that serve a
  port; a `frontend` serves files, a `snippet` runs to its end): `[{contract, port?, guarantees?:
  {<setting>: <value>}}]`. `contract` is `<name>` or `<name>/<major>`; `port` names one of the
  part's ports; each guarantee is one value of the contract's list.
- a need: a `needs` entry `{contract, floor?, format?, ...}` of a workload names a pack contract or one in
  `contracts`; a port of kind `need` (§ 5 Workload ports) names a pack contract, the published
  accepted contracts (`contract_not_accepted` otherwise). Either is written `<name>` or
  `<name>/<major>`; its `floor` names settings of the contract's `guarantees`, and its
  `format` one value of the guarantee `format`, required where the contract declares that guarantee
  (`need_format`, § Package registries).

A need resolves to a part of the architecture that provides its contract: the only one, or of
several the one the needing part links to. Otherwise it is left to the binding (§ Contract needs).
The coverage of `generate kubernetes` lists a resolved need as mapped, `to:
parts.<provider>.provides[<i>]`, with the providing part and its port named; any other need is
listed as before, bound or unbound by the binding. A `provides` entry is mapped and writes no
object.

`cloudspec check` refuses, each by name:

| rule | refused |
|---|---|
| `contract_form` | a `contracts` entry that is no `{name, version?, from}`, names a contract twice or a pack contract, has an absolute `from`, a document that cannot be read, is not YAML or fails the form above (the field named), or a document of another contract than the entry's `name` |
| `contract_remote_unsupported` | a `from` in the form `<repository>@<revision>:<path>` without `--repositories` |
| `contract_clone_missing`, `contract_revision_missing`, `contract_domain_missing`, `contract_operation_missing` | a hosted contract that cannot be read from its clone or whose operations its domain lacks (§ Hosted contracts against their domain) |
| `unknown_contract` | a need or a `provides` on a contract that is neither in a pack nor named in `contracts` |
| `contract_version` | a major (in a need, a `provides` or a `contracts` entry's `version`) other than the document's; so a `provides` whose major differs from a need's is refused |
| `guarantee_unknown` | a setting of a `provides` entry's `guarantees` or of a floor that the contract does not declare |
| `guarantee_value` | a value of such a setting outside the contract's list |
| `need_engine_conflict` | a need (a part whose kind is a contract, a `needs` entry or a port of kind `need`) that names one engine both in `engines.required` and in `engines.refused`, once per engine |
| `need_format` | a need whose `format` is no value of its contract's guarantee `format`, a need that names none on a contract declaring one (`package_registry`, § Package registries), or a `format` on a contract that declares none |

Given a contract document, `cloudspec check` checks its form alone and reports `contract` in
place of `architecture`. The architecture `architectures/hosted-contract.yaml` names a hosted
contract from a sibling file, one part provides it on a port and one needs it.

## Hosted contracts against their domain

`cloudspec check --repositories <dir>` (also with `--batch`) resolves a `from` of the form
`<repository>@<revision>:<path>` against the local clone `<dir>/<repository>`
(`crates/cloudspec/src/arch/remote.rs`). `<repository>` is the name of one directory, `<revision>`
anything `git rev-parse` takes for a commit (a full or short hash, a tag, a branch), `<path>` a
path from the repository's root. The document is read with git at that commit (`git rev-parse`,
`git cat-file`); git never fetches here: lazy fetching is off and every transport protocol is
refused. Without `--repositories` the form stays `contract_remote_unsupported`.

A contract whose operations are by reference (`{system, domain, commands?, events?, views?}`)
is then held to its ESS domain. The domain is read the way the ESS documents are written, with no
`ess` run and no compile: every `ess-inputs.yaml` of the repository (`git ls-tree` at the
revision; for a contract given by a relative `from`, `git ls-files` in the working tree of the git
repository holding the document), the files its `specification` lists, the one with `system:
<system>`, and in that specification the file with `domain: <system>.<domain>`. Each command,
event and view the contract names must be one of the `name`s of that file's `commands`, `events`
or `views` (written `<system>.<domain>.<Name>` there, `<Name>` in the contract). A relative
`from` is held to its domain only when its repository has the system: a document copied from
another repository names a system that is not in this one, as `architectures/hosted-contract.yaml`
does; such a contract is checked for its form alone.

| rule | refused | it names |
|---|---|---|
| `contract_clone_missing` | a remote `from` with `--repositories` whose `<dir>/<repository>` is no git repository of its own | the contract, the repository and the directory |
| `contract_revision_missing` | a remote `from` whose clone has no commit by that revision | the contract, the repository, the directory and the revision |
| `contract_domain_missing` | no ESS specification of the repository at the revision declares the system, or several do, or its specification has no file of the domain (for a relative `from`, only once the system is found) | the contract, the system or domain, and the revision |
| `contract_operation_missing` | a command, event or view the contract names that the domain does not declare | the contract, the operation, the domain, its file and the revision (`<repository>@<revision> (commit <hash>)`, or the working tree) |

A remote `from` whose repository is no name of one directory, whose revision starts with `-`,
or whose path is absolute or not in the tree at the revision, is `contract_form`.
