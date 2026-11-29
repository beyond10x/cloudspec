# Layers: the building blocks, bottom up

Status: draft, 2026-11-28. The blocks moved from weft are in `blocks/` (`boundary.md` § Moved).
Citations as in [`boundary.md`](boundary.md).

The blocks are one ESS system, `cloud`, in `blocks/` (§ Layout below). A layer is a numbered
directory, `blocks/<N>-<layer>/<block>.yaml`, one domain per block. A block names only blocks of its
own layer or a lower one; inside a layer the references form no cycle. When a lower block would
name a higher one, the edge is turned around: the higher block holds the identifier of the lower
one.

Two kinds of block sit at the bottom:

- **Protocols** (layer 0) say how bytes reach a part: a transport or an ingress protocol, with its
  framing, addressing and security options. A protocol is not a service; it is what a service
  speaks.
- **Contracts** (layer 1) say what a managed service promises: its operations, its guarantees and
  the KPIs it is measured by. A contract names no product and no wire format of a product; which
  product or runtime plays it is a binding (layer 10). A contract that is protocol-bound (a SIP
  registrar) names its protocol block.

Everything above composes these two: workloads speak protocols and use contracts, edges open
ingresses on a protocol, a managed service instance fulfils a contract, a binding picks what
plays a contract on a placement. A part that uses a contract holds a **contract need**
(§ Contract needs): the contract, at the specification level, never an engine.

## Contents

- [The stack](#the-stack): the layers 0 to 13 and what each may depend on.
- [0. Protocols](#0-protocols) and [1. Contracts of managed services](#1-contracts-of-managed-services):
  the two kinds of block at the bottom; contract needs, contract documents and packs, hosted
  contracts against their domain.
- [2-13](#2-13): the layers above, from infrastructure to actors.
- [5. Workload ports](#5-workload-ports): in-kinds, out-kinds, links, the ports of an agenticspec
  unit, their rules, bindings in the check, frontends and ESS systems.
- [Container workloads](#container-workloads): images, limits, spread, node requirements, node
  pools, checks, published ports, environment and secrets, volumes, scratch directories.
- [Media below HTTP](#media-below-http): ports and endpoints below HTTP, node addresses, the host
  network.
- [Rendered Kubernetes manifests](#rendered-kubernetes-manifests): what `translate kubernetes`
  reads, and the kinds table.
- [Hosts](#hosts): process workloads, scope placement, host directories, sockets, data links,
  parity, systemd units.
- [11. Weft submission](#11-weft-submission): the document `generate weft` writes.
- [Groups](#groups), [Journeys and single points of failure](#journeys-and-single-points-of-failure).
- [Load profiles and service figures](#load-profiles-and-service-figures): the load model, its KPIs
  and `simulate`.
- [Rendering by layer](#rendering-by-layer): the page `render html` draws.
- [Derived runtime ports](#derived-runtime-ports): the ports a runtime must serve for an
  architecture, derived from the format table, and the ports each generate target serves.
- [Layout](#layout): the files of a pack, the check's answer, the coverage report, the manifest
  check.

## The stack

| # | layer | blocks | may depend on | epic |
|---|---|---|---|---|
| 0 | protocols | `shared`, `tcp`, `udp`, `http`, `grpc`, `websocket`, `sip`, `rtp`, `media_bridge`, `media_session` | layer 0 only | `epic:protocols` |
| 1 | contracts | the packs of `contracts/`: `core` (`record_store`, `key_value_store`, `artifact_store`, `container_registry`, `semantic_store`, `graph_store`, `queue`, `pubsub`, `stream`, `model_endpoint`, `sip_registrar`, `sip_outbound_proxy`, `cluster_api`, `ess_runtime`); `ci` (`job_runner`, `compile_cache`, `artifact_cache`) | 0-1 | `epic:service-contracts` |
| 2 | infrastructure | `infrastructure` (placement, zones, node pools, nodes, priority classes), `inventory`, `topology` | 0-2 | `epic:building-blocks`; placements: `epic:realization` |
| 3 | scope | `scope` (D1 A) | 0-3 | `epic:building-blocks` |
| 4 | resources | `resources` (volumes, snapshots, filesystems, buckets), `artifacts` | 0-4 | `epic:building-blocks` |
| 5 | workloads | `workloads` (with the kinds `agent` and `ess_system` and the workload ports), `claims` | 0-5 | `epic:building-blocks`, `story:agent-workload-kind`, `story:workload-ports`, `story:ess-system-workload` |
| 6 | platform | `scheduling`, `identity`, `secrets`, `observability`, `limits` | 0-6 | `epic:building-blocks` |
| 7 | edge | `edge` (endpoints, entry-point certificates) | 0-7 | `epic:building-blocks`; certificate port C4: `epic:realization` |
| 8 | services | `services` (engines, offerings, service instances, service bindings, backups, restores) | 0-8 | `epic:building-blocks`, `epic:service-contracts` |
| 9 | composition | `architecture` (architecture, revision, environment, component, link, config, scale setting, route, component workload, group) | 0-9 | `epic:simulation-and-search` (format and check), `epic:translation` (constructs) |
| 10 | runtimes | `runtime`, `binding` (role or contract to runtime or service, admission) | 0-10 | `epic:runtimes` |
| 11 | translation | `deployments` (translator, source, translation, coverage entry, plan, release, drift) | 0-11 | `epic:translation`, `epic:ingestion` |
| 12 | evaluation | `kpi`, `experiment` | 0-12 | `epic:kpis`, `epic:simulation-and-search` |
| 13 | actors | `actors` | 0-13 | `epic:building-blocks` |

Outside the blocks: the in-memory runtime (`epic:memory-runtime`), the port model and adapters
(`epic:realization`), the studio (`epic:studio`). They read the blocks; no block names them.

Where the blocks of layers 2-13 come from in weft: `boundary.md` § Domains. Against weft's layers
(`weft:docs/layers.md:51-60`): protocols and contracts are new at the bottom; `shared` sits in
layer 0 beside the protocols; tenancy is replaced by `scope`; endpoints and routes leave
`formations` for `edge`, and routes then move up into the composition (layer rule, 2026-11-28); the
composition (`architecture`) sits above everything it composes, as orgspec's `design` and
agenticspec's `architecture` do; runtimes and bindings get their own layer, because a binding names
both a component of the composition and a runtime.

## 0. Protocols

`shared` holds every entity identifier and the value types more than one block uses, as in every
pack. An identifier counts as a dependency on the block whose entity it identifies.

A protocol block declares:

| field | what | example values |
|---|---|---|
| name | the protocol | `sip` |
| transport | what it rides on, by protocol block | `sip` over `udp`, `tcp`, `tcp`+TLS, `websocket`; `http` over `tcp`; `grpc` over `http` |
| framing | how one message is delimited on the transport | length-prefixed; start line, headers and body with a length; HTTP/2 frames; WebSocket frames; one datagram |
| addressing | what a peer is named by, and the default ports | host and port; a URI scheme (`http`, `https`, `sip`, `sips`); a service and method (`grpc`) |
| security options | what may protect it, default deny | none, TLS, mutual TLS, digest authentication, bearer token |
| exchange | the message pattern | request and response; datagram; stream; dialog (`sip`) |

Each protocol block also declares its **listener**: an ingress open on an address and port with
one protocol and one security option, and the events of opening, closing and refusing it. The edge
(layer 7) and the contracts (layer 1) name listeners; a protocol names nothing above it.

### Media sessions

The owner, 2026-11-28 about 03:10 CET (relayed by the host operator): media-session ingresses are
transports beside HTTP and WebSocket: SIP with RTP, and a WebSocket audio bridge, where a
telephony platform opens a WebSocket to a workload and streams one call leg.

- `rtp`: media over `udp`: payload type and codec, timing, sequence, the control channel (RTCP);
  security options none or SRTP. Negotiated by a `sip` dialog (session description).
- `media_bridge`: a media session carried over one `websocket`: session start with call metadata
  (caller, callee, call id, codec and rate), audio frames in both directions, control messages
  (hang-up, transfer, hold, digits), session end with a reason.
- `media_session`: the abstract ingress a workload declares, "I accept a media session with
  control commands": audio directions, codecs accepted, the control commands it handles, the
  metadata it needs. It names no transport. The binding (layer 10) maps it onto a supported
  transport: `sip` + `rtp`, or `media_bridge`; a binding to a transport that lacks a control
  command or codec the workload needs is refused at admission, naming what is missing.
- KPIs: setup time p99, sessions refused by class, one-way latency, jitter, packet or frame loss,
  sessions ended by reason.

Order inside the layer, no cycle: `shared`; `tcp`, `udp`; `http`, `websocket`, `sip`, `rtp`;
`grpc`, `media_bridge`, `media_session`.
First stories: `story:blocks-skeleton` (`shared`, `tcp`, `udp`, and `artifact_store` of layer 1),
`story:protocol-http`, `story:protocol-sip`, `story:protocol-media-session`; `grpc` and
`websocket` follow in `epic:protocols`.

## 1. Contracts of managed services

A contract declares three things.

- **Operations**: the commands it accepts and the events it emits, each with its refusals by name.
  Every operation that reaches the world is a port (`epic:realization`): an intent and its reports.
- **Guarantees**: what holds for any service that plays it, as settings a service instance
  declares and a binding must meet: durability, ordering, consistency, delivery, expiry.
- **KPIs**: rows of `kpis/catalogue.yaml` with `block` set to the contract: throughput, latency
  percentiles, failure rate, and the contract's own (backlog age, recall, binding count).

A contract records that an operation happened, its key, digest and caller, never the bytes.

### Stores, one contract per store kind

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

### Container registry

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

### Image build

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

### Queue and pub/sub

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

### SIP services

| contract | operations | guarantees | KPIs |
|---|---|---|---|
| `sip_registrar` | register a contact for an address of record with an expiry, refresh, unregister, look up the contacts of an address, expire | names `sip` (layer 0); a register is authenticated (digest challenge, default deny); a lookup returns unexpired contacts only; a binding ends at its expiry; durability of bindings declared | registrations per second; registration failure rate by class (challenge, refused, error); lookup latency p99; active bindings; bindings expired without refresh |
| `sip_outbound_proxy` | route an outbound request to its next hop, keep a flow to a registered client alive, fail over to the next hop of a declared list | names `sip` and `sip_registrar` (lookup); transaction state declared (`stateless`, `transaction`); a request over its hop limit is refused; TLS to the next hop when declared; no request leaves without a route | requests per second; time to the first response p99; failure rate (error answers and timeouts); failovers; active flows |

### Stream and model endpoint

| contract | operations | guarantees | KPIs |
|---|---|---|---|
| `stream` (an ordered, replayable log with consumer offsets) | append a record under a partition key; read from an offset of a partition, with a limit; commit a consumer group's offset; expire records past retention | order per partition key: records of one key are read in the order they were appended, offsets strictly increasing per partition; replay: a read from any offset within retention returns the same records in the same order, for any number of consumer groups; delivery to a consumer group `at_least_once`: after a restart a group reads again from its last committed offset, so nothing past it is skipped; a record stays until retention ends, whether read or not; retention declared (a duration, a size, or `forever`); durability declared; refusals by name: a read below the start of retention (`offset_expired`), a commit past the end of a partition (`offset_beyond_end`), an append to a stream that does not exist (`stream_unknown`) | appends per second; bytes per second; append latency p99; append-to-read latency p99; consumer lag per group (records and age of the oldest unread record); failure rate; records lost within retention (gate, 0) |
| `model_endpoint` | invoke a model by name and version, request and response; invoke streaming (output in chunks as it is made, ending with a final event that carries the token counts); list the models and versions served | a model is addressed by name and version, and an invocation is served by that version only; a timeout declared per invocation (time to the first token and total), after which the invocation ends with `timeout`; limits declared (invocations and tokens per minute, concurrent invocations, input and output tokens per invocation); refusals by name: a model or version not served (`model_unknown`), a limit reached (`limit_exceeded`, naming the limit), an input over the model's context (`input_too_large`), the timeout (`timeout`); token counts recorded per invocation, never the input or the output | time to the first token p50 and p99; latency p99; output tokens per second; invocations per second; failure rate by refusal name; timeouts |

A `stream` differs from `queue` and `pubsub` in what a read does: a queue removes a message when
it is acknowledged, pub/sub delivers each message once to each subscriber, and a stream keeps every
record until its retention ends while each consumer group keeps its own offset, so a new group
replays from the start of retention. A part that publishes events (`publish`, § 5 Workload ports)
and a part that reads them (`event`) both link to one `stream` need. An engine that plays it is a
binding (a Kafka or Redpanda cluster, for example).

A `model_endpoint` need is bound to a runtime of the role `model-runtime` (`epic:runtimes`; a model
server such as vLLM) or to a hosted service; the architecture names the model and version, never
the server. Its guarantees declare their values weakest first like every other contract (a
timeout from the longest to the shortest, a limit from the lowest to the highest), so a contract
need can set a floor on them.

### Cluster API

A workload that calls the API of the cluster it runs on holds a need on `cluster_api`: `{contract:
cluster_api}` in its `needs`. Without that need a workload gets no cluster API credential. The
Kubernetes generator writes `automountServiceAccountToken: false` in every pod spec and `true` only
for a part that declares the need; the coverage report names, per workload, which it wrote. The
generator writes no service account and no role: the pod runs as the namespace's default account.

The `agenticspec-deployment/1` bundle has no field by which a unit declares that it calls the
cluster API, so no translated workload holds this need.

### Decision D6: who owns the store contracts (default A)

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

### Contract needs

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
| engines required | engine names of which the binding must pick one; empty means any | `[valkey]` |
| engines refused | engine names the binding must not pick | `[memcached]` |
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
- An engine named both required and refused is refused by name.
- In an architecture (layer 9) a need is a part whose block is a contract, with `engines` and
  `floor` as fields; the parts that use it link to it with the contract's operations
  (`carries: store.put`), and `per: <part>` gives each instance of that part a need of its own. A
  workload's image (layer 5) is a need on `container_registry` with the image's digest.
- Translation (layer 11) keeps every need with its contract, constraints and floor unchanged. A
  translator writes no binding and names no engine the source did not name as a constraint. A
  source that deploys an engine itself (a Valkey StatefulSet in a chart) yields a workload, not a
  need.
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

### Contract documents and packs

A contract is written down as a **contract document**, format `cloudspec-contract/1`. cloudspec's
own contracts are grouped in **packs**: a pack is a directory `contracts/<pack>/` holding one
document per contract, `<contract>.yaml`. The packs are compiled into the CLI (`build.rs` of
`crates/cloudspec`); they are the built-in contracts, the one list the architecture check reads.

| pack | contracts |
|---|---|
| `core` | the contracts of this layer: `record_store`, `key_value_store`, `artifact_store`, `container_registry`, `semantic_store`, `graph_store`, `queue`, `pubsub`, `stream`, `model_endpoint`, `sip_registrar`, `sip_outbound_proxy`, `cluster_api`, `ess_runtime` (a runtime that runs an ESS system, § ESS systems) |
| `ci` | `job_runner` (one job, a command over a source tree, its exit code passed unchanged), `compile_cache` (compiler outputs by key), `artifact_cache` (build artifacts by digest); a runner farm, a hosted CI service or a local daemon plays them, as a binding |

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
- a need: a `needs` entry `{contract, floor?, ...}` of a workload names a pack contract or one in
  `contracts`; a port of kind `need` (§ 5 Workload ports) names a pack contract, the published
  accepted contracts (`contract_not_accepted` otherwise). Either is written `<name>` or
  `<name>/<major>`; its `floor` names settings of the contract's `guarantees`.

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

Given a contract document, `cloudspec check` checks its form alone and reports `contract` in
place of `architecture`. The architecture `architectures/hosted-contract.yaml` names a hosted
contract from a sibling file, one part provides it on a port and one needs it.

### Hosted contracts against their domain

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

## 2-13

- **2 infrastructure**: where things run. Placements, zones, node pools, nodes, priority classes,
  resource classes and devices, the topology of nodes. A placement names no product.
- **3 scope**: the ownership and isolation boundary (D1 A). Every owned entity above carries
  `scope_id`.
- **4 resources**: volumes, snapshots, filesystems, buckets, artifacts by digest.
- **5 workloads**: a workload on three axes (package, shape, claims), its instances, services,
  jobs, schedules, sessions; the kind `agent` (`boundary.md` § Agents); what an instance holds
  (`claims`). A workload's image is a contract need on `container_registry` plus a digest. A
  workload declares its ports (§ 5 Workload ports).
- **6 platform**: placing instances on nodes and scaling (`scheduling`), workload identity,
  secrets, logs, metrics and alerts, and the limits a workload or an endpoint consumes.
- **7 edge**: endpoints of a scope, each on a listener of a protocol block, and the certificates
  of public entry points. An ingress of an architecture is an endpoint on its border; the route
  from an endpoint to a component is the composition's.
- **8 services**: managed services by name. An offering or a service instance names the
  contracts it fulfils, the guarantees it meets per contract and its engine; a service binding
  gives a workload access to it.
- **9 composition**: the architecture as data; the block behind the composed documents of
  `architectures/` (§ Layout). A part whose block is a contract is a contract need. It owns the
  records that tie lower blocks to its parts: the routes of its border and the workload that
  realizes a component in a revision and environment. Below it, a block names a formation,
  environment or component by its workload-identity path (`cloud.shared.WorkloadIdentity`),
  never by a record of the composition. A group (§ Groups) gathers parts of the document with no
  runtime meaning.
- **10 runtimes**: the runtimes, the roles and workload ports each serves, and the engines it can
  bind per contract (`epic:runtimes`); per deployment, the binding of each role, workload port and
  contract need to a runtime, service or engine, and of each session port to a transport;
  admission (§ Contract needs, § 5 Workload ports).
- **11 translation**: translators, sources, translations and their coverage, plans, releases,
  drift (`epic:translation`, `epic:ingestion`). A translator keeps every contract need, its
  constraints and its floor unchanged.
- **12 evaluation**: KPI measurements and experiments.
- **13 actors**: cloudspec's actor set.

## 5. Workload ports

A workload declares its **ports**: what it accepts (`in`) and what it needs from others (`out`).
A port names a contract and its version, never a transport, an engine or a provider: which
provider serves an out port is a link of the architecture (layer 9), and which transport carries
an in port is a binding of the deployment (layer 10). These are the workload ports `epic:runtimes`
names; a sub-specification of any source brings them unchanged with its source named.

| field | what | example |
|---|---|---|
| name | unique within the workload | `call`, `stt`, `api_key` |
| direction | `in` or `out` | `in` |
| kind | one of the kinds of its direction, below | `session` |
| contract | the contract the port speaks, by name and major version | `media_session/1` |
| required | `true` or `false`; an optional port that resolves to nothing is listed as unbound in the admit report and refuses nothing | `true` |

The format refuses an in port of an out-kind or the reverse (`port_kind_direction`), two ports of
one workload with one name (`port_name_duplicate`) and a port that names a transport
(`port_transport_named`).

`cloudspec check` runs these rules (`crates/cloudspec/src/arch/ports.rs`). A port of the table
above is an entry of a workload's `ports` with `direction`; the other entries are served ports
(§ Published ports). Each violation has `subject` the part and `port` the port's name:

| rule | what it refuses | it names |
|---|---|---|
| `port_kind_direction` | an in port of an out-kind or an out port of an in-kind; on a frontend, any port but an out `use` port (§ Frontends) | the part, the port, its direction and kind |
| `port_name_duplicate` | a port with the name of an earlier port of the same workload, served or not | the part, the port and the earlier one's path |
| `port_transport_named` | a port with a `transport` field | the part, the port and the transport |
| `unknown_value` | a `direction` other than `in` or `out`, a `kind` of neither direction | the field's path and the value |

### In-kinds

| kind | contract | what it accepts | layers |
|---|---|---|---|
| `session` | a session block of layer 0 (`media_session`, or a text or request session of the same form), or a service contract a workload provides over one (streaming speech-to-text over `media_session`) | one live session, transport-neutral: media both ways, text messages, or requests with responses; the control commands on the live session it handles (`transfer`, `hold`, `hang_up`, `leave`) and the metadata it needs, as the session block declares them | 0, 10 |
| `public_channel` | a protocol block of layer 0 (`http`, `grpc`, `websocket`, `sip`) | traffic by protocol from outside the architecture. Only on an edge workload, a part on the border: it becomes an endpoint of layer 7 on that protocol's listener, and an endpoint open to the public needs an entry-point certificate (layer 7) | 0, 7 |
| `command` | a command set by name and version, declared by the workload's own specification | typed commands from a gateway workload, grouped by caller role: each group names the roles that may call it | 5, 6 |
| `event` | event names, each with its version | events read from a `stream` as a consumer group | 1 |

The text and request sessions are blocks of layer 0 not yet in the stack: a text session carries
messages both ways (over `websocket`, for example), a request session requests and responses (over
`http` or `grpc`). Like `media_session` each names no transport and lists the control commands it
supports; `epic:protocols` adds them.

### Out-kinds

| kind | contract | what it needs | layers |
|---|---|---|---|
| `use` | a contract another workload provides: a command set, or a service contract a workload plays (streaming speech-to-text, for example) | an in port of a provider in the same architecture, reached through a link | 5, 9 |
| `publish` | event names, each with its version | events appended to a `stream` | 1 |
| `need` | a contract of layer 1 | the contract need of § Contract needs, unchanged: contract, engines required and refused, floor. A need is an out port of this kind, not a second construct beside it; the "mode" a managed service is needed in is its floor | 1, 9, 10 |
| `secret` | a secret by name | a secret of layer 6 (`secrets`) delivered by the runtime; the port holds the name, never a value | 6 |
| `usage` | the usage contract of a metering workload, with the metered items (name and unit) | metered items sent to a metering workload, which provides that contract on an in port; resolved like `use` | 5, 9 |
| `metric` | a series by qualified id (`cloud.<name>`), with its unit | a series emitted to observability (layer 6); a scale setting (layer 9) may name one as its signal | 6, 9 |

### Links and bindings

- **Link (layer 9).** An out `use` or `usage` port is connected by a link from the using part to
  the providing part, with `from_port` (the out port), `to_port` (an in port of kind `command`
  or `session` on the provider) and `carries` (the contract with its major version). The link
  holds only when both ports name the same contract and the same major version. `publish` and
  `event` ports do not link to each other: both parts link to one part that is a `stream` need,
  with `carries: stream.append` and `carries: stream.read`. A `need` port links to its need part as
  § Contract needs says. A `public_channel` port links to an endpoint on the border.
- **Binding (layer 10).** Per deployment the binding picks, for each `session` port, one
  transport the session block lists and the bound runtime or edge serves (`media_session` over
  `sip` + `rtp` or over `media_bridge` on `websocket`; a request session over `http`); for each
  `public_channel` port, the listener; for each `need`, an engine or offering (§ Contract needs).
  A workload never chooses a transport: a port has no transport field, and the same architecture
  deploys over another transport by changing only the binding.

### Ports of an agenticspec unit

A unit of an agenticspec deployment bundle lists the protocol ports of its parts under `ports`
(`{port, part, instances, settings}`). The served ports of its workload come from the bundle's
`ingress` alone (one entry per export, `{unit, part, ingress, protocol, port?, bind}`); a
protocol port stays in the unit's package, listed as mapped with loss.

From agenticspec 033f7f9 a unit that serves an export also lists its **Interface ports**, the
operations of the runtime UI interface (block `architecture`): `{port, part, instances: 1,
settings: {ingress, protocol}}`. An ingress entry gives its unit each port of `interface_ports`
in `translation/accepts.yaml` whose protocol is the entry's and whose operation kind the
ingress's interface has (`contract.document.ingress[].operations[].kind`):

| Interface port | export protocol | operation kind the interface needs |
|---|---|---|
| `architecture.actions` | `http` | `command` |
| `architecture.command` | `http` | `command` |
| `architecture.describe` | `http` | any |
| `architecture.feed` | `event_stream` | `feed` |
| `architecture.read` | `http` | `view` |

- A listed Interface port that an entry gives maps onto the served port of that entry,
  `parts.<unit>.ports[<k>]` (on a frontend its `route`): the operation and its protocol stay in
  the package. When the entry is bound to loopback with no port, nothing is served on the
  network, and the port is a loss.
- A listed Interface port that no entry of the unit gives (another part, ingress or protocol),
  and a port an entry gives that the unit does not list, are refused (`unit_ports_mismatch`),
  naming the unit, the port, its part and the export.
- A bundle that lists no Interface port is of an older agenticspec: its entries give none, and
  it translates as before.

### Rules, each refused by name

| refusal | where | what it refuses | it names |
|---|---|---|---|
| `use_unresolved` | the checker (`cloudspec check`) and admission | a required `use` or `usage` port with no link to an in port of a provider in the same architecture, or with a link whose ports differ in contract or major version | the part, the port, the contract and version |
| `session_without_channel` | the checker with `--binding` (§ Bindings in the check) and admission | a required `session` port for which the binding picks no transport, or picks one that does not offer the port's contract or lacks a control command or codec the port needs (§ 0 Media sessions) | the part, the port, the contract, and the transport with what it lacks |
| `contract_not_accepted` | the checker and admission | a `need` port whose contract is not on the published list of accepted contracts (`story:accepted-kinds-and-roles`) | the part, the port and the contract |
| `public_channel_off_edge` | the checker | a `public_channel` port on a part that is not on the border | the part and the port |
| `certificate_missing` | the checker with `--binding` (§ Bindings in the check) and admission | a `public_channel` port whose endpoint is public and has no entry-point certificate | the part, the port and the endpoint |

The checker reports each as a violation with `rule` set to the refusal name, `subject` the part
and `port` the port's name (§ Layout). Admission lists each in `Refused(missing[])`, beside the
refusals of § Contract needs. An optional port is never refused by these rules; it is listed as
unbound. A port without `required` is required.

What the checker reads for its three rules (`crates/cloudspec/src/arch/ports.rs`):

- `use_unresolved`: a link from the part with `from_port` the port's name, to a part whose
  contract port `to_port` is an in port on the same contract and major (`<name>/<major>`). Each
  link from the port that does not hold is named in the message with what its far port is (no
  in port, another contract or major). A frontend's `use` port with `exposed_by: forward`
  resolves through a `forward` entry of its part with the same `to` and `port` (§ Frontends).
- `contract_not_accepted`: the published list of accepted contracts is, until the accepted list
  of `story:accepted-kinds-and-roles` gains its `contracts` entry, the contract packs compiled
  into the CLI (§ Contract documents and packs). A `need` port on a contract the architecture
  names in `contracts` is refused; one on a contract named nowhere is `unknown_contract` alone.
  A `needs` entry is not a port and is not refused by this rule.
- `public_channel_off_edge`: the part's name is not in `border`.

### Bindings in the check

`cloudspec check [--json] [--strict] [--load <profile>] --binding <file> <architecture>...`
checks each architecture against one binding (layer 10) as well, and runs three rules that read
it (`crates/cloudspec/src/arch/binding.rs`). Without `--binding` they do not run: the report of an
architecture lists them in `not_run` (`["binding_unknown_part", "certificate_missing",
"session_without_channel"]`) and their counts in `kpis` stay 0; with it the report names the
binding in `binding` and has no `not_run`. A binding that cannot be read, is not YAML or is not a
mapping gives each file the error object, with `binding`. Admission has no code of its own for
these rules in this repository; the checker's are the one implementation.

The binding fields these rules read:

| field | what | example |
|---|---|---|
| `sessions` | the transport of each session port: `[{part, port, transport, codecs?}]`; `transport` a name or a list joined by `+`; `codecs` the codecs the bound runtime or edge serves on it | `{part: agent, port: call, transport: [sip, rtp], codecs: [pcmu]}` |
| `certificates` | the entry-point certificate of each public endpoint: `{<endpoint part>: <certificate>}`, `entry-point` or a certificate name; `entry-point`: the edge issues one for the endpoint; for one deployment, beside the endpoint's own `certificate` in the architecture (§ Endpoints below HTTP), which an architecture names once for every deployment | `{edge: entry-point}` |
| `grants.host_network`, `image_build.images`, `local_images` | the parts they name (§ Hosts, § Image build, § 5 Frontends) | |

A session port of the architecture may name `controls` (the control commands it handles) and
`codecs` (the codecs it accepts). The transports a binding may pick, with the session blocks of
layer 0 each carries and its control commands (§ 0 Media sessions):

| transport | carries | control commands |
|---|---|---|
| `sip+rtp` (`[sip, rtp]`) | `media_session` | `digits`, `hang_up`, `hold`, `transfer` |
| `media_bridge` | `media_session` | `digits`, `hang_up`, `hold`, `transfer` |
| `websocket` | `text_session` | `leave` |
| `http`, `grpc` | `request_session` | none |

| rule | what it refuses | it names |
|---|---|---|
| `session_without_channel` | a required in `session` port of a deployed workload with no `sessions` entry, an entry with no transport or with one not in the table, a transport that does not carry the port's session block (a contract of the table's `carries` column), lacks a control command of `controls`, or serves none of the port's `codecs` (no common entry with the entry's `codecs`). A session port on a service contract (not a session block) names no session block yet, so every transport carries it | the part, the port, the contract, the transport and each thing it lacks |
| `certificate_missing` | a required in `public_channel` port of a deployed workload reached by a public endpoint (a link to the part from a part of `kind: endpoint` with `visibility: public`, with no `to_port` or the port's name) whose own `certificate` and whose `certificates` entry in the binding are both missing or empty. An endpoint of `layer: l4` forwards packets and terminates no TLS, so it needs none | the part, the port and the endpoint |
| `binding_unknown_part` | a part the binding names that the architecture lacks (`sessions[].part`, a key of `certificates`, `image_build.images` or `local_images`, an entry of `grants.host_network`), and a `sessions[].port` the part declares no contract port of | the part as the binding names it; the port on a session entry |

With `--batch` a binding is read beside each architecture, never one for every entry: generated
architectures differ in their parts, so one binding would name parts most of them lack. `cloudspec
check --json [--strict] --batch --binding-beside <path>...` checks `<dir>/<name>.yaml` with
`<dir>/<name>.binding.yaml` when that file exists, the naming rule of § Layout, and without a
binding (and with `not_run`) when it does not. Each entry is the object the single run prints for
that path with that binding or without one. `--binding` with `--batch`, and `--binding-beside`
without it, are usage errors (exit 2).

### Frontends

A consumer's owner decided on 2026-11-28 (relayed) that an app is a frontend plus a service. A
frontend is a workload of kind `frontend`. Its package is a static web bundle that runs in the
caller's browser, not on a node of the architecture.

| field | what | example |
|---|---|---|
| `package.kind` | `web_bundle` | `web_bundle` |
| `package.source` | where the bundle is built from: `repository` and `commit` | `{repository: <url>, commit: <sha>}` |
| `package.build` | `command` and `output` (the directory holding the built files) | `{command: "npm run build", output: dist}` |
| `package.digest` | the digest of the built bundle, an artifact of layer 4 | `sha256:…` |
| `route` | the endpoint and path prefix it is served on (layer 7) | `{endpoint: web, path: /}` |
| `ports` | out ports only: `use` of a service's contract, of `http` (a request session) or `websocket` (a text session), and `use` of a platform contract (for example authentication) | `{name: api, direction: out, kind: use, contract: app-api/1}` |

- A frontend has no in port: the `route` is the only way in. It has no `need`, `secret`, `usage`
  or `metric` port either, because code in a browser holds no secret and reaches no managed
  service directly. The checker refuses any port of a frontend but an out `use` port
  (`port_kind_direction`), and a `package.kind` other than `web_bundle` (`unknown_value`, with the
  path `parts.<part>.package.kind`).
- The package names its built bundle by digest, `sha256:<64 hex>` in lower-case hex. The checker
  refuses a frontend with no package, or a package with no digest or a digest of another form,
  naming the part and the field (`package_digest_missing`, beside `image_digest_missing` of
  § Image by digest; the same name the agenticspec translator gives a static unit without its
  digest). An external part is never deployed and is not checked.
- Serving it is the edge's job (layer 7). The route serves the bundle's files by digest, and the
  binding (layer 10) picks what serves them: an edge server, an object store behind the edge, or a
  CDN.
- A `use` port of a frontend is reached from the browser. Its provider's in port must therefore be
  exposed through a `public_channel` on the border. The checker refuses a frontend `use` whose
  provider port is reached by no public endpoint (`frontend_use_not_public`), beside
  `use_unresolved`: a link from the port (`from_port`) to a part that is not on the border or
  declares no in port of kind `public_channel`. It names the frontend, the port, the provider and
  what the provider lacks, one violation per such link. A `use` port with `exposed_by: forward`
  (below) is exempt.
- The Kubernetes generator lowers a frontend to the edge serving its files (a route to a static
  server holding the bundle by digest). The build step is not run by cloudspec: the bundle is an
  input by digest, and `source` and `build` are provenance.

From an agenticspec deployment bundle, a unit of `kind: service` with `code: {kind: static,
archive, digest}` and a UI role (`operator-ui`, `control-plane-ui`, or `ui` for a UI of the
consumer's own; `translation/accepts.yaml`) is a frontend:

- `package: {kind: web_bundle, digest, archive}`: the unit's digest, its archive name as provenance;
- `route: {port, bind, path: /, name, protocol}`: from its one ingress entry. A UI that serves no
  export of the ingress (another UI serves it) has no ingress entry; its route is the port the
  bundle's binding gives it, `binding.document.ui.<key>.port`, with `bind` from there, else
  loopback (agenticspec's default); `<key>` is the role's `ui.key` in the accepted list
  (`operator`, `control-plane`, or the unit's own name for `ui`). A frontend served on no port or
  on several is refused (`route_form`);
- the unit's `upstream: {unit, port, path}` becomes `forward: [{path, to, port}]`, a route on the
  same endpoint at `path` forwarded to that unit's port, and the use port `{name, direction: out,
  kind: use, to, port, exposed_by: forward}`. The forward exposes its provider through the
  frontend's own route, so `frontend_use_not_public` does not apply to that port. An upstream that
  names no other unit is refused (`upstream_unknown`);
- `upstream.secret` (agenticspec 033f7f9, from the binding's `ui.<ui>.upstream.secret`: the name
  of the credential the UI's server presents to its upstream unit) is refused
  (`upstream_secret_unsupported`): a frontend holds no secret, and a forward presents no
  credential. Another member of `upstream` is listed as not read.

The Kubernetes lowering, where no edge of cloudspec serves files: the bundle is built into an image
through `image_build` with build kind `static` (a stock static-file server plus the files). With the
provider and the built image digest in the binding, the generator writes a Deployment of that image
(the package's kind, digest and archive and the provider in annotations of its pod template), a
Service on the route port, and an Ingress (`networking.k8s.io/v1`, no annotations, no class): one
`Prefix` path per forward to the Service of its unit on its port, then `/` to the frontend's own
Service. A forward to a part that serves no such port on every address is refused
(`forward_unserved`). Without the provider and the digest the frontend is refused,
`image_build_unprovided`. An Ingress needs an ingress controller on the target; which one is the
target's.

#### The files lowering

A target with no image build provider and no registry (a local cluster that imports images)
serves the bundle as files instead. The binding selects it and names a static-file server image
pinned by digest; cloudspec names no image of its own:

```yaml
frontend:
  lowering: files            # or image, the lowering above (the default)
  root: /srv/www             # optional: where the files are mounted, default /srv/www
  args: [--port, "${port}", --root, "${root}"]   # optional: the server's arguments
images:
  static_server: <ref>@sha256:<64 hex>
```

`generate kubernetes` then reads the bundle's archive (`files.<archive>` of the agenticspec
bundle, by the package's digest) as a tar archive and writes:

- its files into ConfigMaps (`binaryData`, one key per file, `immutable: true`), split in path
  order over as many ConfigMaps as needed, each holding at most 1,000,000 encoded bytes (keys
  and base64 values; a Kubernetes object holds at most 1 MiB, the rest is room for metadata).
  A ConfigMap is named `<part>-files-<the first 12 hex digits of the digest>-<n>` and carries
  the digest in `cloudspec/package-digest`, so a new bundle gives new names and rolls the
  Deployment;
- a Deployment of `images.static_server` (resolved like any image, § Image by digest), the
  ConfigMaps mounted read-only as one projected volume at `root`, each file at its path in the
  archive; `args` with `${port}` (the route port) and `${root}` filled in, and the package's
  kind, digest and archive in annotations of its pod template. The server must serve `root` on
  the route port; which server does is the binding's choice.

The Service, the Ingress and the network rules are the same as for the image lowering. The
coverage entry of the part starts with `lowering files` or `lowering image`; the entry of the
package lists the ConfigMaps. The archive is read as ustar, with a GNU long name or a pax `path`
record for a long path; directories are skipped. Refused by name, naming the workload:

| rule | when |
|---|---|
| `static_server_unprovided` | the binding names no `images.static_server`, or one with no sha256 digest |
| `frontend_files_missing` | no bytes for the archive: the input is an architecture (the bytes are in the bundle; generate from the bundle), or the bundle holds no `files.<archive>` |
| `frontend_archive_digest_mismatch` | the archive's bytes do not hash to the package's digest |
| `frontend_archive_form` | no standard base64, no tar archive as above, an entry other than a regular file or a directory (a link), a path that is absolute or holds `.` or `..`, or a path that comes twice |
| `frontend_files_too_large` | the files total more than 4 MiB (4,194,304 bytes), or one file does not fit one ConfigMap; the size and the bound are named |
| `frontend_lowering_unknown` | `frontend.lowering` is neither `files` nor `image` (refused once, no frontend lowered) |

Without `frontend.lowering: files` a frontend with no built image stays refused,
`image_build_unprovided`. `check kubernetes --declared` needs the same objects of a frontend
(Deployment, Service, Ingress) for both lowerings.

### ESS systems

An ESS system run by a runtime is a workload of kind `ess_system` (package kind `EssSystem`,
`cloud.workloads.EssPackage` in `blocks/5-workloads/workloads.yaml`; `epic:runtimes` names the
runtime role `ess-runtime`). Its package names the system, or one domain of it, at a full
revision; the runtime loads it from there.

| field | what | example |
|---|---|---|
| `package.repository` | the repository holding the system, a text without white space | `https://git.example/example/pool.git` |
| `package.ref` | a full revision, 40 lower-case hexadecimal digits | `4b8d47c0e1f2a3b4c5d6e7f8091a2b3c4d5e6f70` |
| `package.path` | the directory of the system in the repository, relative to it, with no `..` segment | `spec` |
| `package.domain` or `package.system` | exactly one: the one domain it runs, or the whole system | `domain: pool` |
| `ports` | workload ports as any workload's (§ 5 Workload ports): `command` in ports for its commands, `use`, `need`, `publish` and the rest out | `{name: jobs, direction: in, kind: command, contract: job_queue/1}` |
| `needs` | contract needs (§ Contract needs) | `[{contract: ess_runtime}]` |
| `provides` | the contracts it serves on its ports (§ Contract documents and packs), a hosted contract whose operations are its own domain | `{contract: job_queue/1, port: jobs}` |
| `replicas` | the instances the runtime runs, as a service's (`cloud.workloads.Service.replicas`) | `2` |
| `scale` | the bounds and signal the runtime scales it by, as a service's (`cloud.workloads.Service.scale_rule`) | `{min: 2, max: 6, signal: cloud.requests_per_second}` |
| `secrets` | the secrets the runtime gives it, by name, as a service's (`cloud.secrets.Secret.name`) | `[pool-db-password]` |
| `configuration` | its settings, `[{name, type, required, value?}]` (`cloud.workloads.EssConfigurationEntry`): `name` unique within the part; `type` one of `string`, `integer`, `number`, `boolean`, `duration` (`<n>ms`, `s`, `m` or `h`; `cloud.workloads.EssConfigurationType`); `required` `true` when a deployment must give it; `value` the product's value, of that type, absent or given whether required or not | `{name: queue_limit, type: integer, required: false, value: 100}` |

- The runtime that runs it is a contract need on `ess_runtime` (pack `core`): a `needs` entry
  or a port of kind `need`. The binding maps it to a runtime that serves ESS systems, as it maps
  every need; the architecture names no runtime and no transport.
- `replicas`, `scale` and `secrets` live on the part, as on a `service`, because they are what
  the runtime does with this system, not what the system is: the package names the code, the
  part how it runs. `configuration` lives on the part for the same reason: the settings a
  product gives its system for one architecture. A secret is never a configuration value: it
  reaches the system by name through `secrets`, which the runtime resolves, so no value of a
  secret is written into an architecture (default deny).
- `cloudspec check` refuses, each by name, naming the part and the field:

  | rule | refused |
  |---|---|
  | `ess_package_form` | no `package`, a package that is no map, `repository`, `ref` or `path` missing, a field outside the five, both or neither of `domain` and `system`, or a field that is empty, not a text or holds white space |
  | `ess_package_ref_form` | a `ref` that is not 40 lower-case hexadecimal digits (a short or a symbolic revision) |
  | `ess_package_path_form` | a `path` that is absolute or holds a `..` segment |
  | `ess_runtime_need_missing` | no contract need on `ess_runtime` |
  | `ess_configuration_form` | a `configuration` that is no list, an entry that is no map, a field outside `name`, `type`, `required`, `value`, a missing or empty `name` or `type`, or a `required` that is missing or not `true` or `false` |
  | `ess_configuration_name_twice` | an entry with the name of an earlier one |
  | `ess_configuration_type` | a `type` outside the list |
  | `ess_configuration_value` | a `value` that is not of its type |
  | `ess_configuration_secret` | a `type: secret`, or a `value` `{secret: <name>}`: a secret goes through `secrets` |

- No target runs it yet: `generate kubernetes` refuses it (`ess_system_no_kubernetes_form`),
  `generate systemd` (`ess_system_no_systemd_form`) and `generate weft`
  (`weft_ess_system_unsupported`), each naming the part.

`architectures/ess-system.yaml` has two: one runs a domain and provides a hosted contract on its
command port, which a service uses; one runs a whole system and names its runtime need in
`needs`.

## Container workloads

The fields below apply to a workload of kind `service` or `agent`, the kinds that run in a
container, and where named to kind `process` as well.

### Image by digest

A workload's `image`, and the runtime image an agent's package names (`package.runtime.image`),
is an artifact digest (`cloud.workloads.Workload.artifact_digest`): `<name>[:<tag>]@sha256:<64
hex>`, lower-case hex. The checker refuses any other reference, naming the part and the field
(`image_digest_missing`). An image a target's own store resolves by tag is not an architecture's:

- `target.images: local` (or `--image-pull never`) writes an image named by digest as
  `<name>:<tag>`, the tag from the reference or from `--image-tag <part>=<tag>`, the digest kept
  in `cloudspec/image-digest`;
- a bundle unit whose code names an image by `name:tag` alone on a local target is translated
  with no `image`, with loss; the image is the binding's `local_images: {<part>: <name>:<tag>}`,
  which `generate kubernetes` reads from the bundle (or from a `--binding` file) and writes with
  `imagePullPolicy: Never`, with loss; with images that are pulled it refuses the part
  (`image_missing`).

A contract need on `container_registry` names its image and its digest apart (§ Container
registry) and is not this rule's. A frontend's package is no image: its digest is
`package_digest_missing`'s (§ Frontends).

### Limits

`limits: {cpu_millis?, memory_mib?, open_files?}` (`cloud.workloads.Workload.limits`,
`cloud.workloads.Limits`) is declared on kinds `service`, `agent` and `process`: the ceilings of
the workload's processes, each a whole number of at least 1; `claims` stays the reservation. The
checker refuses another form (`unknown_value`). The Kubernetes generator writes `claims` as
`resources.requests` and `limits` as `resources.limits` (cpu in millicores `<n>m`, memory
`<n>Mi`); a ceiling that `limits` leaves out is the claim, and a workload without `limits` gets its
claims as both. `open_files` has no form in a pod spec: mapped with loss. The systemd generator
refuses a service or an agent as before (`container_no_systemd_form`, `agent_no_systemd_form`) and
writes the limits of a process (§ systemd units); the weft submission refuses a service or an
agent as before and maps the limits of a process (weft writes `cpu.max` and `memory.max` into its
cgroup), refusing `open_files` by name (`weft_open_files_unsupported`, § 11).

### Spread

`spread: {over: node | zone, required?: <bool>}` (`cloud.workloads.Workload.spread`,
`cloud.workloads.Spread`) is declared on kinds `service`, `agent` and `frontend`: the failure
domain the workload's instances are spread over. `node`: no two instances on one node; `zone`:
the instances spread evenly over the zones of the nodes. `required` (default false) makes the
spread a constraint an instance waits for; false, the scheduler prefers it and breaks it when it
must. The checker refuses another form (`unknown_value`, at `parts.<part>.spread`) and a required
spread on a workload of one instance (`spread_single_instance`; no `replicas` is one instance, and
`{value, vary}` is judged by its `value`); a preferred spread on one instance is accepted. A
process takes no spread (`unknown_field`).

The Kubernetes generator writes, in the pod template, beside a pool's node affinity:

| spread | pod spec |
|---|---|
| `{over: node, required: true}` | `affinity.podAntiAffinity.requiredDuringSchedulingIgnoredDuringExecution`: one term on `kubernetes.io/hostname` selecting the workload's own pods |
| `{over: node}`, `required: false` | `affinity.podAntiAffinity.preferredDuringSchedulingIgnoredDuringExecution`: the same term, weight 100 |
| `{over: zone, required: true}` | `topologySpreadConstraints`: `maxSkew: 1` on `topology.kubernetes.io/zone`, `whenUnsatisfiable: DoNotSchedule` |
| `{over: zone}`, `required: false` | the same with `whenUnsatisfiable: ScheduleAnyway` |

The coverage entry `parts.<part>.spread` names what was written. The systemd generator and the
weft submission refuse a service, an agent and a frontend as before. The architecture check reads
a required spread as instances in distinct failure domains (§ Journeys and single points of
failure).

### Node requirements

`node: {arch?: amd64 | arm64, pool?: <name>}` (`cloud.workloads.Workload.node`,
`cloud.workloads.NodeRequirement`, `cloud.shared.CpuArch`) is declared on kinds `service`, `agent`
and `frontend`: the nodes the workload's instances may run on, narrower than the placement of its
scope (§ Scope placement). `arch` is the instruction set of the node's processor; `pool` names a
node pool of layer 2. The checker refuses another form (`unknown_value`, at
`parts.<part>.node`; at least one of the two) and a pool the scope does not allow
(`node_pool_outside_scope`, at `parts.<part>.node.pool`): any pool in a scope placed on a host,
another pool than the scope's own in a scope placed on a pool, and a pool not among a scope's
`pools`. A scope with no placement allows every pool. A process takes no node requirement
(`unknown_field`).

The Kubernetes generator writes, in the pod template:

| node | pod spec |
|---|---|
| `arch` | `nodeSelector` `kubernetes.io/arch: <arch>`, beside the host of a scope placed on a host |
| `pool` | the required node affinity on `cloudspec/pool` of § Scope placement; one term when the scope allows that pool |

The coverage entries `parts.<part>.node.arch` and `parts.<part>.node.pool` name what was written.
The systemd generator and the weft submission refuse a service, an agent and a frontend as before.

### Node pools

A part of `kind: node_pool` (`cloud.infrastructure.NodePool`, layer 2) is a pool of the target's
nodes, in no scope (it takes `kind` alone of the fields every part has). A scope names its pool
by `placement: {pool: <name>}`, or several by `placement: {pools: [<name>, ...]}` (§ Scope
placement), a workload by `node.pool` (§ Node requirements). A workload's pool is the one it
names; else, with a `node.arch`, the first pool its scope allows whose `arch` is that one; else
its scope's default, the one pool of `pool` or the first of `pools`.

| field | meaning | example |
|---|---|---|
| `autoscaled` | true: the provider adds and removes nodes; false (the default): a fixed pool | `true` |
| `instance_families` | autoscaled: the provider's instance families it picks machines from, one or more | `[standard, compute]` |
| `limits` | autoscaled: `{cpu?: <cores>, memory?: <GiB>}`, the ceiling summed over its nodes (`cloud.infrastructure.PoolLimits`) | `{cpu: 64, memory: 256}` |
| `machine_type` | fixed: the provider's machine type | `standard-8` |
| `min_size`, `max_size`, `desired_size` | whole numbers of nodes; a fixed pool names `desired_size`, an autoscaled one none | `2` |
| `arch` | the processor of every node, `amd64` or `arm64` (`cloud.shared.CpuArch`) | `arm64` |
| `zones` | the zones its nodes sit in, one or more | `[zone-a, zone-b]` |
| `taints` | `[{key, value?, effect: no_schedule \| prefer_no_schedule \| no_execute}]` (`cloud.infrastructure.Taint`, `cloud.shared.TaintEffect`) | `[{key: dedicated, value: batch, effect: no_schedule}]` |
| `label_value` | the value of the provider's node-group label that selects its nodes, when it is not the pool's name (`cloud.infrastructure.NodePool.label_value`); the name when left out | `general` for a pool named `prod-general` |

A workload of kind `service`, `agent` or `frontend` may declare `tolerations: [{key, value?,
effect?}]` (`cloud.workloads.Workload.tolerations`, `cloud.workloads.Toleration`): the taints of
its pool it runs despite. A toleration meets a taint of its key, of its value (any value when it
names none) and of its effect (any effect when it names none).

The checker refuses:

- a pool with no `arch`, with `zones` that are no non-empty list of distinct names, an
  autoscaled pool without `instance_families` or with `machine_type` or `desired_size`, a fixed
  pool without `machine_type` or `desired_size` or with `instance_families` or `limits`, sizes
  that are no whole numbers or break `min_size <= desired_size <= max_size`, `limits` of another
  form, a taint of another form, a `label_value` that is no non-empty name or that selects
  another pool too (its `label_value`, else its name) (`node_pool_form`, at the field); an
  `arch` outside the list is `unknown_value`;
- in a document that declares a node pool, a `placement.pool`, an entry of `placement.pools`
  (at `parts.<scope>.placement.pools[<i>]`) or a `node.pool` that names no `node_pool` part
  (`unknown_node_pool`); a document that declares none names pools freely;
- a workload whose `node.arch` is not its pool's `arch` (`node_arch_unmet`, at
  `parts.<part>.node.arch`): the pool it names, or, with no `node.pool`, when no pool its scope
  allows is of that arch;
- a taint of the workload's pool of effect `no_schedule` or `no_execute` that none of its
  tolerations meets (`node_taint_unmet`, at `parts.<part>.tolerations`); a taint of effect
  `prefer_no_schedule` only steers the scheduler;
- `tolerations` of another form (`unknown_value`).

The pool's zones and the workload's spread are its failure domains (§ Journeys and single points
of failure). The Kubernetes generator writes no object for a pool, with loss: the target makes its
nodes and labels them `cloudspec/pool: <label value>` (its `label_value`, else its name), which
the pool affinity of a scope or a workload selects: the affinity names the label value. It writes a workload's tolerations as the pod's `tolerations`, each with operator
`Equal` (a value) or `Exists` (none) and the effect `NoSchedule`, `PreferNoSchedule` or
`NoExecute`; the coverage entry `parts.<part>.tolerations` names them.
`translate kubernetes --pools <architecture>` (§ Rendered Kubernetes manifests) reads the
`node_pool` parts of a `cloudspec-architecture/2` document, a whole architecture or one that
holds only its pools, after the architecture check passes on it (a violation stops the run,
exit 2): a value of the pool label `cloudspec/pool` or of a `--node-group-label <key>` names the
pool whose `label_value`, else its name, it is; a value no pool declares is a loss naming the
value, and no `node.pool` is written for it.
`render html` draws a pool in the band of layer 2, "infrastructure" (§ Rendering by layer).
`architectures/node-pools.yaml` declares an autoscaled pool, a tainted autoscaled pool of arm64
nodes and a fixed pool of one zone (`fixtures/kubernetes/node-pools`).

In `blocks/`, `cloud.infrastructure.NodePool` holds `zones` (one or more, renamed from `zone`,
`docs/renames/2026-11-28-node-pools.json`), `autoscaled`, `instance_families`, `arch`, `limits`
and `taints`; `machine_type` is optional, for a fixed pool, and so is `label_value`, which
`CreateNodePool` takes and `NodePoolCreated` carries. `ProvisionPoolNode` names the zone of
the node it records, one of the pool's (`ZoneOutsidePool` otherwise).

`cloud.infrastructure.Node` holds `name`, unique among the nodes of its cloud that are not `Gone`.
Both commands that make a node take it: `ProvisionPoolNode` (a node of a pool) and `ProvisionNode`
(a host registered by hand); each refuses a name a live node of the same cloud holds
(`name-taken`, `NodeNameTaken`). ESS has no uniqueness across rows other than such a guard. A
scope's `placement: {host: <name>}` and `${instance}` resolve to this name (§ Scope placement).

### Checks

`checks: {<name>: <check>}` on a workload (`cloud.workloads.Process.checks`,
`cloud.workloads.CheckKind`); the names the Kubernetes generator knows are `ready`, `alive` and
`startup`. A check's `kind` and the fields it takes beside it:

| kind | fields | Kubernetes probe |
|---|---|---|
| `http` (also a check with no kind) | `path?` (default `/`), `port?` | `httpGet` |
| `tcp` | `port?`: the check passes when a TCP connection to it opens | `tcpSocket` |
| `exec` | `command`, `port?` | `exec` |
| `role` | `role`, `step`: the check the runtime bound to the role declares for the step | that check's probe |

A check with no `port` probes the workload's one served port. The checker refuses another kind
(`unknown_value`, at `checks.<name>.kind`) and a field its kind does not take, such as a `path`
on a `tcp` check (`check_form`). The systemd generator runs no probe and lists every check with
loss, a `tcp` check as a TCP connect to its port. The weft submission maps a `ready` check of kind
`exec` of a process, which the node runs, and refuses every other check of a process by name
(`weft_check_unsupported`, § 11). The agenticspec translator accepts the check kinds of
`translation/accepts.yaml`.

### Published ports

A served TCP port (`{port, bind}` or `{tcp, bind?}`, § Socket ports) may declare `published:
<n>` (`cloud.workloads.ServedPort.published`): the number callers name when it differs from the
number the process binds, as a Service on port 80 in front of a process on 8082. Callers name the
published number: a link's numeric `to_port` and a frontend's `forward` port (a link may also
name the port by its `name`). A check's `port` names the served number, which the probe reaches
in the pod. The checker refuses:

- `published` on a unix or FIFO port, on a port bound to loopback, or outside 1-65535
  (`unknown_value`);
- two TCP ports of one workload reached on one number (`published`, else the served number), one
  of them published (`port_published_twice`);
- a link whose numeric `to_port` is the served number of a port published on another
  (`unknown_value`).

The Kubernetes generator writes the containerPort and the Service `targetPort` as the served
number and the Service `port` as the published one; an Ingress forward reaches the Service on
the published number; the network rules match the served number, the port a NetworkPolicy sees
on the pod. The systemd generator refuses a published port by name
(`published_no_systemd_form`): a host has no mapping from one number to the other. The weft
submission refuses the port as before (`weft_network_unsupported`).

### Environment, arguments and secret files

A workload of kind `service` or `agent` declares the environment and the arguments of its
program, and any workload of kind `service`, `agent` or `process` the secrets it reads as files
(`cloud.workloads.Workload.environment`, `.args`, `.secret_files`; `cloud.workloads.EnvironmentValue`,
`cloud.workloads.SecretFile`). A process takes `environment` in the same spelling; its arguments
are its `command`. A secret is named, never given a value.
`architectures/workload-config.yaml` uses each form.

| field | what | example |
|---|---|---|
| `environment` | `{<NAME>: <text> \| {secret: <name>, key?: <key>}}`: a variable name is a letter or `_`, then letters, digits and `_`; a text is a string, a number or a bool; a secret's `key` defaults to the variable name | `{PORT: "8080", API_TOKEN: {secret: api-token}, DATABASE_URL: {secret: database, key: url}}` |
| `args` | `[<text>]`: the arguments of the container's program (the image's entrypoint) | `[--log-format, json]` |
| `secret_files` | `[{secret: <name>, key?: <key>, path: <abs>}]`: mounted read-only; every key of the secret as a file of the directory `path`, or with `key` that one key as the file `path` | `[{secret: tls, path: /etc/api/tls}]` |

The checker refuses another form of each (`unknown_value`), a secret file at a path that is not
absolute (`secret_file_relative`), and two secret files of one workload on one path
(`secret_file_path_twice`); `args` on a process is an unknown field (`unknown_field`). The
agenticspec translator maps a unit's `config.env` onto `environment` (`{secret: <name>}` as it
is) and `config.args` onto `args`, each variable and the arguments listed as mapped; a name or a
value of another form is refused (`unit_config_form`), a frontend's `config` is a loss (code in
the caller's browser has neither), and another member of `config` is listed as not read. A unit's
`config.secret_files` (agenticspec d34ea91: `[{path, secret, key?}]`) maps onto `secret_files`
field by field (`secret`, `key` and `path` keep their names), each entry listed as mapped with the
Secret and key the cluster must hold; a value that is no list, or an entry with another key or
without `secret` or `path`, is refused (`unit_config_form`). `fixtures/agenticspec/unit-files/`
has one unit with both forms. A binding's `{served_names: host_port}` (agenticspec 033f7f9)
reaches the bundle as the text agenticspec filled in, the comma-joined `<unit>:<port>` of each
port the unit serves and each export address; it maps onto `environment` as that text, and its
coverage entry names the binding's value it came from. Each unit's workload keeps the unit's
name, so the names hold where a workload is reached by its name (in Kubernetes, its Service in
the scope's namespace). `fixtures/agenticspec/served-names/` has one.

| target | `environment`: text | `environment`: secret | `args` | `secret_files` |
|---|---|---|---|---|
| Kubernetes | `env[].value`, in document order, after the variables the generator writes itself (an agent's document path and digest) | `env[].valueFrom.secretKeyRef` with the name and the key | `args` of the container | a `secret` volume mounted read-only at `path`; with `key`, `items: [{key, path: <key>}]` and `subPath: <key>`, so that one key is the file `path` |
| systemd (process) | one `Environment=` line per variable | refused, `environment_secret_no_systemd_form` | (no field: a process's arguments are its `command`) | refused, `secret_file_no_systemd_form` |
| weft | `Process.environment`, the text variables (a number or a Boolean as its text) | refused, `weft_secret_unsupported` (on a process, the part too) | `Process.command` after the program | refused, `weft_secret_unsupported` |

- Kubernetes: no Secret object and no value is written. The coverage lists each secret reference
  with what the cluster must hold before the roll: `the cluster must hold Secret <namespace>/<name>
  (key <key>) before the roll`, or `(every key it holds)` for a secret file without `key`. The
  manifest check (`cloudspec check kubernetes`) counts a secret named in `environment` or
  `secret_files` as declared for the part. A declared variable the generator writes itself
  (`CLOUDSPEC_AGENT_DOCUMENT`, `CLOUDSPEC_AGENT_DIGEST` on an agent) is refused
  (`environment_reserved`). A Secret in `secrets` becomes an `envFrom` `secretRef`, unless the
  workload also mounts it as a file through `secret_files`: then it is that file alone, with no
  `envFrom`, so its keys never reach the process as environment variables. The coverage lists
  such an entry of `secrets` as mapped to its secret volume and says why.
- systemd: a service or an agent is refused as a whole (`container_no_systemd_form`,
  `agent_no_systemd_form`), its environment and arguments with it. On a process the secret forms
  are refused rather than mapped through `LoadCredential=`: systemd hands a credential to a
  process as a file under `$CREDENTIALS_DIRECTORY`, never as a variable, and never at a path the
  unit names; an `Environment=` line would hold the value in the unit file; and the architecture
  names no file on the host a credential would be loaded from.
- weft: the text variables and the arguments map (§ 11); a service or an agent is refused by its
  kind as before. A secret form is refused by name with the note "weft does not run this yet":
  weft declares no form for a secret at start. A process with a variable from a secret is refused
  as a part, since weft's apply route would pass the reference as its text.

### Service shapes

A workload of kind `service` takes `shape` (`cloud.workloads.Workload.shape`,
`cloud.workloads.ShapeKind`): `service`, the default, long-lived replicas; `job`, run to its end,
one run per replica; `schedule`, a job started on its `calendar` (a cron rule,
`cloud.workloads.ScheduleSettings.calendar`); `daemon`, one instance on each node, with no
`replicas`. The Kubernetes generator writes a Deployment (a StatefulSet with a volume `per` it;
a volume `in` it is a PersistentVolumeClaim beside the object, § Volumes of a workload), a
Job (`parallelism` and `completions` the replicas), a CronJob or a DaemonSet; it refuses another
shape (`shape_unknown`) and shape `schedule` without a `calendar` (`shape_form`), as for an
agent. The manifest check expects that object for the part.

### Volumes of a workload

A `resources` part of kind `volume` (`cloud.resources.Volume`) names the workload that mounts it
by containment, with `size`, `access` (`read_write_once`, the default, `read_only_many`,
`read_write_many`) and `mount`, the absolute path it is mounted at in each instance:

| containment | what | holder in `blocks/` | Kubernetes |
|---|---|---|---|
| `per: <workload>` | one volume for each instance of the workload | `cloud.claims.InstanceHolder` | a StatefulSet with one `volumeClaimTemplate` per volume |
| `in: <workload>` | one volume of the workload, mounted by every instance | `cloud.claims.ComponentHolder` | one PersistentVolumeClaim `<volume>` in the workload's namespace, a pod volume of it and a container mount at `mount`; the workload object stays what its shape makes it |

`generate kubernetes` refuses a volume `in` a workload of access `read_write_once` when more than
one pod of the workload mounts it (`volume_shared_read_write_once`, naming the volume and the
workload): more than one replica, or shape `daemon`. A `resources` part that is `per` no
workload and `in` no workload (a PersistentVolumeClaim `translate kubernetes` read that several
workloads mount, `in` its scope) has no Kubernetes form in this slice (`resource_unmapped`). The manifest check expects the
PersistentVolumeClaim of each volume `in` a workload (`object_missing`, with the volume as
`part`) and its mount in the workload object (`shared_volume_unmounted`, § Layout).

`translate agenticspec` maps every entry of a unit's `claims.volumes`: `per_instance: true` to a
volume `per` the unit's workload, `per_instance: false` to a volume `in` it. A claim named after a
part the unit packs is that part's volume; any other claim (`<unit>-state`) is a volume of the
claim's name. `writers` are parts the unit packs, all run by the one workload that mounts the
volume: the coverage notes them, and refuses a writer the unit does not pack
(`volume_writer_outside`). A claim without `name` or `per_instance` (`volume_form`), with a name
of a unit or of a part the unit does not pack (`volume_name_taken`), or without an absolute
`mount` in the newer bundle format (`volume_mount_relative`, `volume_mount_missing`) is refused.

### Scratch directories

A workload of kind `service`, `agent`, `frontend` or `process` declares the writable directories
of each instance that no claim backs (`cloud.workloads.Workload.scratch`,
`cloud.workloads.ScratchDirectory`, `cloud.workloads.ScratchMedium`): empty when the instance
starts, gone with it. A program that writes run files beside secret files mounted read-only
needs one. `architectures/workload-scratch.yaml` gives one to a service, an agent and a frontend;
`architectures/workload-scratch-host.yaml` to two processes.

| field | what | example |
|---|---|---|
| `scratch` | `[{path: <abs>, size?: <n>Ki \| Mi \| Gi \| Ti, medium?: disk \| memory}]`: `path` is absolute (on a process under `run_as: deployer` it may start with `${runtime_dir}/` or `${home}/`); `size` is the most it may hold; `medium` defaults to `disk` | `[{path: /var/run/api}, {path: /tmp, size: 64Mi, medium: memory}]` |

The checker refuses, each with its file under `architectures/broken/`:

- `scratch_path_form`: a `scratch` that is no list, an entry of another form (another key, a
  `medium` other than `disk` or `memory`, a `size` that is no whole number with `Ki`, `Mi`, `Gi` or
  `Ti`), and a path that is not absolute, is the root, or has an empty, `.` or `..` segment;
- `scratch_path_twice`: a path an earlier entry of the workload names (a final `/` aside);
- `scratch_path_overlaps`: a path equal to, inside or holding a `secret_files` path, a host
  directory of `volumes` (its `mount`, or its `host_path` for `mount: same`) or the `mount` of a
  volume per instance of the workload or `in` it.

A path relative to the deploying user on a workload that does not run as the deploying user is
`deployer_path_without_deployer`, as for the other paths of § Paths of the deploying user.

The agenticspec translator maps a unit's `scratch` (agenticspec d34ea91: `[{mount, size?}]`, a
writable directory of each instance) onto the workload's `scratch` field by field: `mount` to
`path`, `size` to `size`. agenticspec names no medium, so none is written (`disk`). A value that is
no list, or an entry with another key, without `mount` or with a `size` that is no whole number
with `Ki`, `Mi`, `Gi` or `Ti`, is refused (`unit_scratch_form`).

| target | `scratch` entry |
|---|---|
| Kubernetes | an `emptyDir` volume `scratch-<i>` mounted read-write at `path`; `size` as `sizeLimit`, `medium: memory` as `medium: Memory` (a tmpfs counted against the container's memory limit) |
| systemd (process) | in memory `RuntimeDirectory=<rel>`, for a path `/run/<rel>` in a system unit or `${runtime_dir}/<rel>` in a user unit: created when the unit starts, removed when it stops; on disk `StateDirectory=<rel>`, for a path `/var/lib/<rel>` in a system unit, with loss: systemd keeps it across restarts and never empties it. A `size` is a loss: systemd limits no single directory. Refused (`scratch_no_systemd_form`): any other path, a directory on disk in a user unit (its state directory lies under `$XDG_STATE_HOME`, which the architecture cannot name) and a scratch directory of a process with `per` (one directory would serve every instance of the template unit) |
| weft | refused, `weft_scratch_unsupported` |

`<rel>` is one or more segments of letters, digits, `.`, `_` and `-`. A service, an agent and a
frontend are refused by systemd as a whole, their scratch directories with them.

The manifest check (`cloudspec check kubernetes --declared`) refuses a workload object whose
`emptyDir` mounts differ from the part's `scratch` (`scratch_mount_differs`, with the part and the
object's kind): a mount at a path no entry declares, of another medium or size limit, or
read-only, and a declared entry with no mount.

## Media below HTTP

Signalling and media of a call run below HTTP: UDP ports, one port on TCP and UDP, ranges of UDP
ports, an entry point with a load balancer of its own, and workloads that bind many ports on
their node's network. `architectures/l4-media.yaml` uses each form, with its binding
`architectures/l4-media.binding.yaml` (`fixtures/kubernetes/l4-media`).

### Ports below HTTP

A served port (`cloud.workloads.ServedPort`) may have one of three more addresses:

| address | what | example |
|---|---|---|
| `udp: <n>` | a UDP port | `{name: control, udp: 7000}` |
| `tcp_udp: <n>` | one port served on TCP and on UDP, under one name | `{name: sip, tcp_udp: 5060}` |
| `udp_range: [<first>, <last>]` | the UDP ports from `first` to `last`, both included | `{name: rtp, udp_range: [20000, 20009]}` |

Each is served on every address and reached on its own number. The checker refuses a number
outside 1-65535, a range that is no two such numbers with `first <= last`, a second address on
the port, and `bind` or `published` on one of them (`unknown_value`, at `parts.<part>.ports[<i>]`).
A `tcp_udp` port is a TCP port too: a link's numeric `to_port`, a frontend's `forward` and a `tcp`
check reach it.

The Kubernetes generator writes:

| port | container | Service |
|---|---|---|
| `udp` | `containerPort`, `protocol: UDP` | a port of `protocol: UDP` |
| `tcp_udp` | two `containerPort`s, TCP and UDP | two ports, `<name>-tcp` and `<name>-udp` |
| `udp_range` | one `containerPort` of `protocol: UDP` per number | none, with loss: a Service cannot carry a range; callers reach the pods' addresses (on the host network, the node's) |

The container ports list the TCP ports first, then the UDP ports, then each range. A UDP Service
port without a name is `udp-<n>` when the Service has several ports. A workload with a range alone
gets no Service. The network rules open each UDP port, and a range whole (`port` and `endPort`).
The coverage entry `parts.<part>.ports` names the protocols written and `parts.<part>.ports[<i>]`
each range, mapped with loss. The systemd generator maps each on a process: the process binds
it, no unit is written. The weft submission refuses each as a port (`weft_network_unsupported`),
named with its address.

### Endpoints below HTTP

An endpoint (`kind: endpoint`, block `endpoints`, layer 7) takes:

| field | what | example |
|---|---|---|
| `visibility` | `public`: callers outside the architecture reach it; `internal`: only its parts do; `node_address`: callers reach the workload behind it at the address of its node (§ Endpoints at a node's address) | `public` |
| `layer` | `l4`: a transport listener (`udp`, `tcp`) that forwards packets; `l7` (the default): an application protocol | `l4` |
| `dedicated` | `true`: a load balancer of its own; `false` (the default): the target's shared entry | `true` |
| `certificate` | on a public endpoint, its entry-point certificate: `entry-point` (the edge issues one for it) or a certificate's name (`cloud.edge.EdgeCertificate`); the field `certificate_missing` reads (§ 5 Bindings in the check) | `entry-point` |

The checker refuses another value of either (`unknown_value`). The Kubernetes generator writes a
dedicated endpoint as a Service of type `LoadBalancer` named after the endpoint, in the namespace
of the one workload its links reach (`from: <endpoint>`), selecting that workload's pods. Its ports
are those the links name by `to_port` (by name or number; every served port when a link names
none), each with its protocols: a `tcp_udp` port is a TCP and a UDP port of the load balancer
(mixed protocols, Kubernetes 1.26 or later); a range has no Service port (loss). The coverage of
the endpoint, of its border entry and of a link to it names `Service <namespace>/<endpoint>
(LoadBalancer)`. A dedicated endpoint whose links reach no workload or more than one, or no port a
Service carries, is refused (`dedicated_endpoint_unmapped`). An endpoint that is not dedicated
has no Kubernetes form, as before (`block_unmapped`). The systemd generator refuses every endpoint
(`block_no_systemd_form`); the weft submission refuses it (`weft_network_unsupported`), named
with its layer and whether it is dedicated.

### Endpoints at a node's address

An endpoint of `visibility: node_address` (`layer: l4`, `story:node-address-endpoint`) puts a workload
on the host network on the border: callers reach it at the address of the node it runs on, on
the ports its pods bind there, with no load balancer between. Its links lead to that workload:

```yaml
signalling-node: {kind: endpoint, visibility: node_address, protocol: udp, layer: l4}
```

The check refuses one whose link leads to a part that is no workload with `network: host`, or
that no link leaves (`node_address_without_host_network`), and a `layer` other than `l4` or
`dedicated: true` on it (`unknown_value`). A journey enters through it like through any border
part; the single point of failure rule judges the workload behind it on its nodes: one instance
is a finding that says the failure of its node fails the journey, and instances on the host
network that serve a port count as apart over nodes. `generate kubernetes` writes no object for
it and maps it, its border entry and its links (the host port is the pod's own); it names the
endpoint on the workload's objects in the annotation `cloudspec/node-address`. `translate
kubernetes` reads such an endpoint back from that annotation, and from a pod on the host network
that serves a port no Service fronts (a UDP range above all), as `<workload>-node`.
`architectures/node-address.yaml` holds the journey caller, endpoint, signalling, media.

### Host network

A workload of kind `service`, `agent` or `frontend` may need `network: host`
(`cloud.workloads.Workload.network`, `cloud.workloads.NetworkNeed`, beside `isolated`): it runs
on its node's own network and its ports are the node's. It is a placement need, granted by the
binding per workload:

```yaml
grants:
  host_network: [signalling, media]
```

Admission refuses a workload that needs the host network and that the binding does not grant it
(`host_network_ungranted`, at `parts.<part>.network`): `generate kubernetes` without a binding, or
with a binding that does not name the part, writes nothing. Granted, the pod spec gets
`hostNetwork: true` and `dnsPolicy: ClusterFirstWithHostNet` (it keeps the cluster's names), with
loss: the network rules of most network plugins do not select a pod on the host network. A grant
of a part that does not need it is listed with loss and writes nothing. The checker refuses
another value of `network` (`unknown_value`). The systemd generator refuses a service, an agent
and a frontend as a whole, its need with it; a process takes no `network` (`unknown_field`). The
weft submission refuses it by name (`weft_host_network_unsupported`).

A workload on the host network that serves a port has its instances on distinct nodes: two of
them would bind the same port of one node, and the scheduler places no such pair together. The
architecture check reads that as a required spread over nodes (§ Journeys and single points of
failure).

## Rendered Kubernetes manifests

`cloudspec translate kubernetes --from <directory> --out <architecture.yaml> [--coverage <file>]
[--namespace <name>] [--node-group-label <key>]... [--pools <architecture>]` reads a directory of
rendered manifests, a
Helm chart rendered with its values before (`helm template`, never by cloudspec or a test), and
writes a `cloudspec-architecture/2` document named
after the directory and its coverage report (`cloudspec-coverage/1`, step `translate kubernetes`,
source format `kubernetes-manifests`), beside the architecture as `<stem>.coverage.json` unless
`--coverage` names another path. Every `.yaml` and `.yml` file under the directory is read, each
document and each item of a `List`; the source digest is the sha256 of the lines `<sha256 of the
file>  <path>` of the files, as `sha256sum` prints them. An object with no namespace is in
namespace `default`, or the one `--namespace` names. A mapping key given twice keeps its last
value, as the cluster's API server keeps it, and is listed as a loss (`<object>: <path of the
key>`); an object given again with the same text is read once, with another text the second is
refused (`declared_twice`). A field set to null, a probe above all, is absent. A refused object
is left out: the architecture is written without it when the check passes, the coverage lists
the refusal, and the run exits 1 (`story:translate-kubernetes-round-3`, N17). The same input
gives the same bytes. Source and code: `crates/cloudspec/src/translate/kubernetes.rs`.

| Kubernetes | architecture |
|---|---|
| Namespace, or a namespace objects name | a `scope` part; when each of its workloads names a pool (`node.pool`, below), the scope allows those pools, `placement: {pools: [...]}` in the order its workloads first name them, and each workload keeps its own |
| Deployment, StatefulSet | a `workloads` part of kind `service`, named after the object, with `replicas` |
| DaemonSet | the same of shape `daemon`, no `replicas` |
| Pod (a bare pod, no controller) | the same of one instance, with loss: nothing replaces it when it fails |
| Job | the same of shape `job`, `replicas` its `parallelism` |
| CronJob | the same of shape `schedule`, its `schedule` as `calendar` |
| the first container | `image` by digest, else a need `{contract: container_registry, image, tag}`, with loss; a second container is a loss |
| container ports, and a Service selecting the pods | `ports`: the number served (the Service's `targetPort`, a name resolved), `published` when the Service port differs, the Service port's `name` and `appProtocol` as `protocol`; the headless Service that governs a StatefulSet adds nothing |
| a UDP container or Service port | `{name, udp: <n>}`; one number on TCP and on UDP is `{name, tcp_udp: <n>}`, named `<n>` from the Service pair `<n>-tcp`, `<n>-udp` |
| a run of UDP container ports that an ingress rule opens whole (`port` to `endPort`) | `{udp_range: [<first>, <last>]}`; a range has no Service port, so no name |
| `readinessProbe`, `livenessProbe`, `startupProbe` | `checks.ready`, `.alive`, `.startup`: `httpGet` kind `http` with `path` and `port`, `tcpSocket` `tcp`, `exec` `exec`; timings are a loss |
| `resources` | the requests as `claims` (cpu in millicores, memory in MiB, rounded up with loss), each limit above its request as `limits`; a request left out is the limit |
| `env`, `envFrom` | `environment`: a text; a Secret key `{secret, key?}` by name (no `key` when it is the variable's name); a ConfigMap key as the text the ConfigMap holds; an `envFrom` Secret in `secrets`, an `envFrom` ConfigMap as one variable per key |
| `args` | `args` |
| a Secret volume | `secret_files`: the whole Secret at the mount, or one key (`items` and `subPath`) as the file |
| a `hostPath` volume | `volumes` (host directories) |
| an `emptyDir` volume | `scratch`: `{path, size?, medium?}`, `sizeLimit` as `size`, `medium: Memory` as `memory`; read-only or a `subPath` is a loss |
| `nodeSelector`, the one term of a required node affinity | `node.arch` from `kubernetes.io/arch`, `node.pool` from `cloudspec/pool` (the label `generate kubernetes` writes) or from a label named with `--node-group-label <key>` (a provider's node group); with `--pools <architecture>` the value names the `node_pool` part of that architecture whose `label_value` (else its name) it is, and a value no pool there declares is a loss naming the value; another node label (a provider's node group), a preferred affinity or a term of several choices is a loss |
| `tolerations` | `tolerations`: `{key, value?, effect?}`, `Exists` without a value; no key, or `tolerationSeconds`, is a loss |
| `hostNetwork: true` | `network: host`; the grant the binding needs (`grants.host_network`) is listed once in the coverage as `binding: grants.host_network`, with loss: no binding is written |
| a StatefulSet's claim templates | `resources` volumes `per` the workload, with `access`, `size`, `sharing` and `mount` |
| PersistentVolumeClaim | mounted by exactly one workload: a `resources` volume `in` that workload, its `mount` where the workload mounts it (no mount, with loss, when it mounts it at several paths); mounted by several workloads or by none: a volume in its scope, its `mount` when all mount it at one path, which workloads mount it a loss; named `<workload>-<claim>` when the workload that mounts it has its name |
| `automountServiceAccountToken: true` (the pod's, else its ServiceAccount's) | a need `{contract: cluster_api}`; not declared, a loss |
| pod anti-affinity on `kubernetes.io/hostname` against the workload's own pods | `spread: {over: node}`, `required: true` for the required form |
| a topology spread constraint on `topology.kubernetes.io/zone` against its own pods | `spread: {over: zone}`, `required: true` for `DoNotSchedule` |
| a topology spread constraint on `kubernetes.io/hostname` against its own pods | `spread: {over: node}`, `required: true` for `DoNotSchedule`, preferred for `ScheduleAnyway` |
| Ingress, a `NodePort` Service | the workloads behind it on the `border`; the hosts and paths are a loss |
| a `LoadBalancer` Service | an endpoint `{kind: endpoint, visibility: public, protocol, layer: l4, dedicated: true}` named after the Service (`<name>-endpoint` when a workload has the name) on the `border`, linked to each workload it selects; `protocol` `tcp` or `udp` when every port has it, none for both |
| a pod on the host network serving a port no Service fronts, or naming endpoints in `cloudspec/node-address` | an endpoint `{kind: endpoint, visibility: node_address, protocol, layer: l4}` named `<workload>-node` (or as the annotation names it) on the `border`, linked to the workload |
| NetworkPolicy | one link `{from, to}` per pair of workloads its rules allow, whatever the number of rules; an `ipBlock` egress as an `egress` entry `<cidr>[:<port>]`; the cluster's resolver is no link |
| ConfigMap, Secret, ServiceAccount | listed with the workloads that read them; a Secret's values are never read, a ConfigMap mounted as files is a loss |

Every field of a workload object, a pod and its container the translator does not read is listed
as a loss by its path. A kind it does not map is `foreign` and refused by name, a custom resource
above all. `generate kubernetes` then `translate kubernetes` gives back the parts, links, `spread`,
`limits`, `environment`, `args`, `secret_files`, `node`, `tolerations`, `scratch`, the port
addresses, `network` and an endpoint's `protocol`, `layer` and `dedicated` of each hand-written
architecture the generator accepts, but what the manifests do not carry; the test that holds it
(`crates/cloudspec/tests/kubernetes_in/`) names each such loss with its reason: an actor or an
external part, a group, a node pool, a link from an actor or to an external part, a second link
between the same two workloads, every field of a link but its ends, the pool of a scope's
placement or the pool its `pools` choose for a workload (it comes back as each workload's
`node.pool`), the name of a UDP range, the protocol
of a load balancer of TCP and UDP ports, a frontend (a service of its static image, its route a
served port), and an agent, which comes back as a service of its runtime image with the
variables the generator wrote for it. It also names each part a translation adds, with the
reason: on `l4-media.yaml`, the endpoint `media-node`, since media serves a UDP range on the host
network that no Service fronts and the architecture puts media on the border with no endpoint.

### The kinds table

Which `apiVersion` and `kind` becomes which construct is not in the code:
`translation/kubernetes-kinds.yaml` (`cloudspec-kubernetes-kinds/1`,
`story:kubernetes-kinds-table`) lists each row with one of
`construct` (a path of `crates/cloudspec/format/table.yaml`, and the `shape` of a workload),
`binding` (a field of the binding; the object is a loss, as `translate kubernetes` writes no
binding) or `ignored` with its reason, and `cluster: true` for a kind with no namespace. A kind not
listed is foreign. The table is compiled into the CLI and read once per run; a row whose construct
the format table does not know, or which the translator has no reading for, stops the run with
exit 2. The coverage report lists the table with its sha256 and every ignored row with its reason
and the number of its objects in the input; a test fails when a construct of the table is unknown
to the format table (`crates/cloudspec/tests/kubernetes_in/kinds.rs`).

## Hosts

An architecture may run on hosts rather than in a cluster: a workstation, a build host, a leased
machine. These constructs declare what such an architecture needs at design time; where it runs
and the check of each constraint at run time are the runtime's (D7 A).
`architectures/host-daemon.yaml` uses each of them; `architectures/host-services.yaml`
holds those a cluster can carry, with its Kubernetes golden.

### Process workloads

A workload of kind `process` is a program run on its scope's host, not in a container
(`PackageKind::Process`, `blocks/5-workloads/workloads.yaml`).

| field | what | example |
|---|---|---|
| `shape` | `ShapeKind`; a host daemon is `daemon` | `daemon` |
| `command` | the program and all its arguments, options included | `[poold, serve, --web, 127.0.0.1:9090]` |
| `environment` | a map from a variable name to a scalar or a secret by name, `{secret, key?}` (`cloud.workloads.Workload.environment`, § Environment, arguments and secret files) | `{POOLD_LOG: info}` |
| `isolation` | `IsolationLevel`; `none` is no sandbox, the process runs as a host user | `none` |
| `run_as` | `{user: <name> \| deployer}`; `deployer` is the user who deploys, resolved by the runtime at placement | `{user: deployer}` |
| `upgrade` | `restart` (the default), or `{reload: {signal, new_pid?}}`: the runtime sends the signal (its name without `SIG`) and does not restart the process, which may hand open sockets and running work to the new binary; `new_pid: true` when the process continues under another process ID, else (the default) it re-executes in place | `{reload: {signal: HUP}}` |
| `limits` | ceilings the host enforces: `{cpu_millis?, memory_mib?, open_files?}` (`cloud.workloads.Limits`); unlike `claims`, a reservation | `{open_files: 65536}` |
| `priority` | `{cpu: background \| normal \| interactive}`, the CPU share while the host is busy (`cloud.workloads.ProcessPriority`) | `{cpu: background}` |
| `stop` | `{grace?, kill?: main \| group \| mixed}`: the time between the stop signal and the kill, and what the stop reaches; `kill` defaults to `group` (`cloud.workloads.Stop`) | `{grace: 2h, kill: mixed}` |
| `prestart` | `[{command, privileged?}]`: commands run in order before the process; `privileged` runs one with the host's full rights (`cloud.workloads.PrestartStep`) | `[{command: [setup], privileged: true}]` |
| `restart` | `{policy: always \| on_failure \| never, delay?, keep_down_on_exit?: [<code>...]}` (`cloud.workloads.ProcessRestart`) | `{policy: always, delay: 10s}` |
| `environment_files` | `[{path, optional?}]`: files of variable assignments read at start; an optional file may be missing (`cloud.workloads.EnvironmentFile`) | `[{path: /etc/poold/env, optional: true}]` |
| `per` | a scope part: one process per instance of that scope, run in the scope of `in`; `${instance}` in `command`, an `environment` value or an `environment_files` path is the name of the instance, the node name (`cloud.infrastructure.Node.name`, § Scope placement) | `per: build-node` |

A duration (`grace`, `delay`) is a whole number and a unit: `<n>s`, `<n>m` or `<n>h`. The new
fields of `blocks/` live in `cloud.workloads.Workload` (`limits`, `process_priority`, `stop`,
`prestart`, `restart`, `environment_files`) and `cloud.workloads.Upgrade.new_pid`.

The checker refuses isolation `none` on a process without `run_as: {user}` (`run_as_missing`); an
`upgrade`, an `environment`, `limits`, `priority`, `stop`, `prestart`, `restart` or
`environment_files` of another form, and a `per` on a process that names no scope part
(`unknown_value`); and `${instance}` on a workload with no `per` (`instance_without_per`). The
Kubernetes generator refuses a process workload by name (`process_no_kubernetes_form`): a pod runs
containers, not a host's programs; beside it, each host setting by name: `limits_no_kubernetes_form`,
`priority_no_kubernetes_form`, `stop_no_kubernetes_form`, `prestart_no_kubernetes_form`,
`restart_no_kubernetes_form`, `environment_files_no_kubernetes_form`,
`new_pid_no_kubernetes_form`, `per_process_no_kubernetes_form` and, for each word naming
`${instance}`, `instance_no_kubernetes_form`. The systemd generator writes a unit for it
(§ systemd units).

### Scope placement

A scope part may carry `placement` (`cloud.scope.Placement`, `blocks/3-scope/scope.yaml`), the
constraint on where it runs: `{host: <name>}`, a named host, `{pool: <name>, lease:
{max_hours}}`, a machine leased from a node pool, held at most `max_hours` (the lease is optional),
or `{pools: [<name>, ...], lease?}`, several node pools (`cloud.scope.Placement.pools`), distinct,
the first the default. The runtime decides the placement within it. The checker refuses a
placement naming more than one of a host, a pool and pools (`pool` and `pools` together
included) or none of them, `pools` that is no non-empty list of distinct names, a lease without
a pool, and a lease of less than one whole hour (`placement_form`).

In a scope of several `pools` a workload's `node.pool` is one of them
(`node_pool_outside_scope` otherwise, § Node requirements); a workload without one runs on the
default, and one with a `node.arch` on the first of the pools whose `arch` is that one
(`node_arch_unmet` only when none is, § Node pools). Its failure domains are that pool's zones
(§ Journeys and single points of failure). `architectures/scope-pools.yaml` declares an amd64
default and an arm64 pool (`fixtures/kubernetes/scope-pools`).

The Kubernetes generator writes on every pod of the scope's namespace a `nodeSelector` on
`kubernetes.io/hostname` for a host, mapped with loss (a host that is no node is never reached,
and the namespace shares the cluster), and a required node affinity on the node label
`cloudspec/pool` for a pool, in a scope of several `pools` on the pool each workload runs on;
the lease has no Kubernetes form (loss). `translate kubernetes` reads the pools of a
namespace whose workloads each name one back to the scope's `pools` (§ Rendered Kubernetes
manifests). The systemd generator notes the default pool: a process takes no node requirement,
so every unit of the scope runs there. The weft submission refuses a placement of several
`pools` by name (`weft_scope_pools_unsupported`, § 11): weft reads one pool of a scope.

A runtime resolves `host: <name>` to the node of that name (`cloud.infrastructure.Node.name`, one
that is not `Gone`), `pool: <name>` to the node pool of that name (`cloud.infrastructure.NodePool.name`,
one that is not `Deleted`), and `${instance}` of a `per` part to the name of the node the instance
runs on. `cloud.deployments.PlanFromSource` refuses a source whose placements name no such node or
pool, or whose `per` part names a scope without a placement, before a plan exists (§ 11).

### Host directories

A workload of kind `service`, `agent` or `process` may mount host directories:
`volumes: [{host_path: <abs>, mount: same | <abs>, mode: ro | rw}]` (`cloud.workloads.HostPathMount`).
`mount: same` mounts the directory at its own path, for a daemon that reads the operating user's
checkouts at the same path on every node. The checker refuses a relative `host_path` or `mount`
(`host_path_relative`) and an entry of another form (`unknown_value`). The Kubernetes generator
writes a `hostPath` volume of type `Directory`, mapped with loss: node-local data, whatever the
node the pod lands on holds.

### Paths of the deploying user

A socket path (`unix`, `fifo`), a `host_path` and a `mount` other than `same` may start with
`${runtime_dir}/` or `${home}/`: the runtime directory or the home of the user who deploys,
resolved where the workload is installed. Any word of `command` (the program included) and any
`environment` value may name `${runtime_dir}` or `${home}` anywhere in it. The checker counts such
a path as absolute, and refuses a path, a word or a value naming one on a workload whose
`run_as.user` is not `deployer` (`deployer_path_without_deployer`); any other `${…}` start of a
path is a relative path (`host_path_relative`, `unknown_value`). The systemd generator writes them
as the specifiers `%t` and `%h` of the user manager, wherever they stand. The Kubernetes generator
refuses each by name (`deployer_path_no_kubernetes_form`), beside the refusal of its process
workload: a node has no deploying user. In a YAML flow sequence (`[…]`) a word starting with `${`
is quoted (`['${home}/bin/d', serve]`); unquoted, the document is no YAML, and the error says to
quote it.

### Socket ports

A served port (`cloud.workloads.ServedPort`) has one address: `{tcp: <n>}` (or `{port: <n>}`, the
form the translators write; a bare number is the same on every address), `{unix: <path>}` or
`{fifo: <path>}` (or one of § Ports below HTTP), with an optional `name`; `bind` and `protocol`
apply to TCP only. A unix socket or a FIFO is reached on its host's file system: a link to one names it in `to_port` and takes no
`protocol` word, since the protocol is the kind of the port. The checker refuses a link to a unix
or FIFO port from a part outside the target's scope (`socket_cross_scope`), and a port with no
single address, a relative socket path or a `bind` on a socket (`unknown_value`). The Kubernetes
generator refuses unix and FIFO ports by name (`socket_no_kubernetes_form`).

In `blocks/`, `cloud.architecture.Link` holds a `to_port` that names a port in `to_port` and a
numeric one in `port`; both and `protocol` are optional. A link names exactly one of `port` and
`to_port` (an invariant of the entity; `AddLink` refuses another form as `port-form`,
`LinkPortForm`), so a link to a unix or FIFO port carries no port number.

A unix or FIFO port may declare `activation` (`cloud.workloads.SocketActivation`): `none`, the
default, when the process creates the path itself, or `socket`, when the service manager creates
it and hands the open socket to the process (systemd socket activation, `sd_listen_fds`). The
checker refuses `activation` on a TCP port (`activation_form`) and any other value
(`unknown_value`).

### Data links

`LinkProtocol` is a closed list: `http`, `grpc`, `tcp`, `udp`, `ssh` (and `a2a`, `schedule`, which
the agenticspec translator writes; the format table lists them as `extra`). A link that moves a data
set declares `data: push | pull | both` (`cloud.architecture.DataDirection`), seen from the caller,
and names the data set in `carries`: a tree synced to a build node is `{from: daemon, to: node,
carries: tree, protocol: ssh, data: push}`, its products copied back `{..., carries: products,
data: pull}`. The checker refuses a protocol outside the list (`unknown_protocol`) and `data` on a
protocol that moves no data set (`udp`, `a2a`, `schedule`) or on none (`data_protocol`); `data` is
part of a link's identity, so two links that differ only in it are both declared. The Kubernetes
generator lists each data link in coverage, mapped with loss: the reach between the ends is kept,
the data set is moved by the runtime.

### Scope parity

An architecture may declare `parity: {scopes: [a, b], facts: [<name>...]}`, or a list of them
(`cloud.architecture.Parity` on `Formation`): work moves between the named scopes only when each
fact (a compiler commit, its targets, the version of another toolchain) has the same value in all
of them. The constraint is design-time; checking it at run time is the runtime's. The checker
refuses a parity naming a name that is no scope part (`unknown_parity_scope`) and one with fewer
than two distinct scopes, no fact or another form (`parity_form`). The Kubernetes generator maps
it with loss: checked by the runtime. The weft submission maps it: weft places a process of a named
scope, not `per` another scope, only on nodes whose named facts equal those of the other scopes'
nodes (§ 11).

### systemd units

`cloudspec generate systemd --from <bundle | architecture> --out <dir> [--scope <scope>]
[--binding <file>] [--coverage <file>]` writes the units of one scope, one file per unit, and the
coverage report (`cloudspec-coverage/1`, step `generate systemd`) at `--coverage`, else beside
the directory as `<dir>.coverage.json`, as `generate kubernetes` does (§ Layout). The architecture check runs first: on a
violation no unit is written. The scope is the one `--scope` names, else the one scope that holds
a workload; with several such scopes and no `--scope` the run stops (exit 2), as their units go to
different hosts. A part of another scope is listed as not selected. The scope's `placement` is
only noted (loss): systemd does not choose the host its units are installed on. Of a scope of
several `pools` it notes the default, where every process runs (a process takes no `node`).
`fixtures/systemd/host-daemon/<scope>` holds the units of `architectures/host-daemon.yaml`
for each of its scopes. `fixtures/systemd/host-pool/<scope>` holds those of
`architectures/host-pool.yaml` with its binding: the units a build-pool daemon runs with,
written by hand once and reproduced from the architecture (each host setting of § Process
workloads, a template unit and settings passed through).

| construct | unit |
|---|---|
| process, `run_as: {user: deployer}` | `user/<part>.service`, a user unit for the deploying user's `systemd --user` |
| process, `run_as: {user: <name>}` | `system/<part>.service` with `User=<name>` |
| `command` | `ExecStart=`, each word quoted for systemd (a placeholder of the deploying user as its specifier, every other `%` and `$` doubled; a word with a blank, a quote or a backslash in double quotes); a bare program name is looked up on systemd's fixed search path |
| `environment` | one `Environment=` line per text variable, in document order; a variable from a secret is refused (`environment_secret_no_systemd_form`) |
| shape `daemon` or `service` (or none) | `Type=exec`, `WantedBy=default.target` (user) or `multi-user.target` (system) |
| shape `job` | `Type=oneshot`, no `[Install]`: started on demand |
| workload of kind `snippet` (shape `job` or none) | `user/<part>.service`, `Type=oneshot`, `ExecStart=` and `Environment=` as for a process, no `[Install]`: run as the deploying user (a snippet names no user) |
| `upgrade: restart` (the default) | no line: a new version starts with `systemctl restart` |
| `upgrade: {reload: {signal}}` | `ExecReload=/bin/kill -<signal> $MAINPID`: a reload restarts nothing; the process re-executes in place and systemd keeps tracking it |
| `upgrade: {reload: {signal, new_pid: true}}` | also `KillMode=process`: a clean exit of the old process after a hand-over does not kill its successor (loss: the successor is not tracked, and a stop reaches the main process only) |
| `restart` | `Restart=always`, `on-failure` or `no` by `policy`, `RestartSec=<delay>`, `RestartPreventExitStatus=<codes>`; not declared, `Restart=on-failure` on a daemon or service and no line on a job; policy `always` on a job is refused (`restart_no_systemd_form`) |
| `stop` | `TimeoutStopSec=<grace>`; `KillMode=process`, `control-group` or `mixed` for `kill` `main`, `group` or `mixed` (not declared: no line, systemd's default is `control-group`) |
| `limits` | `CPUQuota=` (1000 millicores = 100 %), `MemoryMax=<n>M`, `LimitNOFILE=` |
| `priority` | `CPUWeight=` 20, 100 or 1000 for `background`, `normal` or `interactive` |
| `prestart` | one `ExecStartPre=` per command, in order, `+` before a privileged one (in a user unit, loss: `+` lifts the sandbox only, the user manager has no more rights than its user) |
| `environment_files` | one `EnvironmentFile=` per entry, `-` before an optional one |
| `per: <scope>` | a template unit `<part>@.service`; loss: which instances run is not written, whoever installs starts one per instance of the scope; socket activation on it is refused (`socket_per_instance_no_systemd_form`) |
| unix or FIFO port, `activation: socket` | `<part>-<port>.socket` with `ListenStream=` or `ListenFIFO=`, `Accept=no`, `FileDescriptorName=<port>`, and the service's `Sockets=` |
| unix or FIFO port, `activation: none` | no unit: bound by the process |
| TCP port | no unit: the process binds it; below 1024 for a user other than root, loss (no `CAP_NET_BIND_SERVICE` is granted) |
| UDP port, `tcp_udp` port, range of UDP ports (§ Ports below HTTP) | no unit: the process binds it, mapped and named with its protocol; below 1024 for a user other than root, loss |
| host directory | `ReadOnlyPaths=` at its own path for `mode: ro`, `BindPaths=` or `BindReadOnlyPaths=` at another; read-write at its own path, `ReadWritePaths=` only when a protection setting (`ProtectSystem=`, `ProtectHome=`) is on, else no line |
| `scratch` | `RuntimeDirectory=<rel>` in memory at `/run/<rel>` (system unit) or `${runtime_dir}/<rel>` (user unit); `StateDirectory=<rel>` on disk at `/var/lib/<rel>` (system unit), with loss: kept, never emptied; a `size` is a loss; another path is refused (`scratch_no_systemd_form`), § Scratch directories |
| `${runtime_dir}`, `${home}`, `${instance}` in a path, a word of `command` or `prestart`, an `environment` value or an `environment_files` path | `%t`, `%h`, `%i`, wherever they stand |
| `claims` | no line, with loss: claims are a reservation, and a ceiling would cap all the work a daemon runs as its children (a ceiling is `limits`) |
| a check | no form (loss): systemd has no readiness probe |

Refused by name: a workload of kind `service` (`container_no_systemd_form`: a container image, and
the format gives a service no command), `agent` (`agent_no_systemd_form`), `frontend`
(`frontend_no_systemd_form`) and `ess_system` (`ess_system_no_systemd_form`, § ESS systems); a secret (`secret_no_systemd_form`), a variable from a secret
(`environment_secret_no_systemd_form`) and a secret file (`secret_file_no_systemd_form`), § Environment,
arguments and secret files; a scratch directory with no such path (`scratch_no_systemd_form`), §
Scratch directories; a `resources` part (`resource_no_systemd_form`) and any other block (`block_no_systemd_form`); a process with an
isolation other than `none` (`isolation_no_systemd_form`), without `run_as` (`run_as_unset`: a
system unit without `User=` runs as root), without `command` (`command_missing`), of another shape
(`shape_no_systemd_form`), or whose part or port name is no unit name (`unit_name_invalid`); a
snippet of a shape other than `job` (`shape_no_systemd_form`), without a command
(`command_missing`) or with an environment that is no map of variable names to scalars
(`environment_no_systemd_form`); a
workload in no scope (`scope_missing`). Mapped with loss: a data link (the runtime moves the data
set), a link between scopes and egress (no network rule is written), a contract need, the border,
and `parity` (checked by the runtime).

A setting the architecture has no construct for is passed through by the binding, never written
into the architecture (the lower layers stay vendor-free): `systemd: {<unit>: {<section>: {<key>:
<value> | [<value>...]}}}`, where `<unit>` is the name of a unit the run writes
(`pool-daemon.service`, `refresh@.service`). Each key is appended to its section (a section the
unit lacks is added before `[Install]`), one line per value, and listed in coverage as mapped with
the note "unmodelled: passed through by the binding". A key the generator writes from the
architecture (`ExecStart=`, `KillMode=`, `CPUQuota=` and the others of the table above, or one the
unit already has) is refused (`systemd_setting_modelled`), and so is a section, key or value that
is no single line of a unit file (`systemd_setting_invalid`) and a unit the run does not write
(`systemd_unit_unknown`); a unit of a part in another scope is listed as not selected.
`ProtectSystem=` or `ProtectHome=` passed to a service (other than `no` or `false`) is the
protection setting that brings `ReadWritePaths=` for its read-write host directories. `generate kubernetes` maps each passed unit with loss: it writes no unit.

Unlike `generate kubernetes`, which writes nothing when a part is refused, `generate systemd`
writes every unit it can and exits 1 when anything was refused: a host target typically refuses
the constructs of a cluster beside the processes it does run, and each refusal is named in the
coverage report and on stderr.

## 11. Weft submission

weft runs a cloudspec specification itself and writes no translator. `cloudspec generate weft
--from <bundle|architecture> [--binding <file>] --out <submission.json>` writes one JSON document,
format `cloudspec-weft-submission/1`:

| member | what |
|---|---|
| `format` | `cloudspec-weft-submission/1` |
| `architecture` | the `cloudspec-architecture/2` document, unchanged, as JSON (a bundle is translated first) |
| `binding` | the binding document as JSON (`--binding`, with a bundle's `runtimes.<role>`), else `null` |
| `coverage` | the `cloudspec-coverage/1` report: the translation step of a bundle, then `generate weft` |
| `digests` | `{architecture, binding}`: `sha256:<hex>` of the canonical JSON of each member, `null` included |

- Canonical JSON: object keys sorted by their UTF-8 bytes, no white space, strings and numbers as
  `serde_json` writes them. The file itself is the same document pretty-printed with sorted keys
  and a final newline; the command prints the sha256 of the file's bytes.
- weft takes it by digest: the bytes are uploaded by weft's own route, then
  `cloud.deployments.SubmitDeploymentSource` names `kind: Cloudspec`, `format_version:
  cloudspec-weft-submission/1`, the digest, and the submission's `digests` as
  `architecture_digest` and `binding_digest`. The DeploymentSource records both. Its
  `translator_id` is Optional: a Cloudspec source names no translator and is never translated.
  It also names `scopes`, the scope parts of the architecture as `{name, placement?,
  per_instance}` (`cloud.deployments.SourceScope`: the part's `placement`, § Scope placement, and
  whether a part of the architecture runs `per` instance of it), which the DeploymentSource
  records for PlanFromSource. Five outcomes check this, each before any row is read:

  | outcome | refuses |
  |---|---|
  | `translator-required` | a source of any other kind without a translator (`TranslatorRequired`) |
  | `translator-not-allowed` | a Cloudspec source with a translator (`TranslatorNotAllowed`) |
  | `digests-required` | a Cloudspec source without both digests (`DigestsRequired`) |
  | `digests-not-cloudspec` | a source of any other kind with either digest (`DigestsOnlyForCloudspec`) |
  | `scopes-not-cloudspec` | a source of any other kind with scope parts (`ScopesOnlyForCloudspec`) |

- `cloud.deployments.PlanFromSource {source_id, scope_id, environment_id}` plans a Cloudspec
  source for an environment with no translation. The implementation copies the submitted
  architecture into a new revision of the source's formation and mints the revision's id. The plan
  names the revision and the source, with no translation. Its outcomes:

  | outcome | answer |
  |---|---|
  | `not-callers-scope` | `NotFound`: `scope_id` is not the caller's scope |
  | `no-such-source` | `NotFound`: no such source |
  | `no-such-environment` | `NotFound`: no such environment |
  | `source-of-other-scope` | `NotFound`: the source belongs to another scope |
  | `source-not-cloudspec` | `SourceNotCloudspec`: the source is of another kind (it is translated first) |
  | `source-withdrawn` | `SourceIsWithdrawn`: the source was withdrawn |
  | `environment-foreign` | `NotFound`: the environment belongs to another formation |
  | `unplaced-per-scope` | `UnplacedPerScope`: a part runs `per` instance of a scope of the source that has no placement |
  | `unknown-placement-pool` | `UnknownPlacementPool`: a scope is placed on a pool, or allows `pools`, one of which no node pool that is not `Deleted` is named |
  | `unknown-placement-host` | `UnknownPlacementHost`: a scope is placed on a host no node that is not `Gone` is named |
  | `planned` | the Plan, with `source_id` set and `translation_id` absent |

  `unplaced-per-scope` is a guard on the source's `scopes`. The pool and the host are `external:`
  in `blocks/`: ESS 0.99.2 refuses a walk over node pools or nodes inside the walk over `scopes`
  (ESS-COMMAND-005), so the implementation looks the names up (§ Scope placement). Neither the
  plan nor its environment names a cloud, so a pool or a node of any cloud answers.

- `Plan.source_id` is the trace from a plan to its source and to the source's two digests.
  `FormationRevision` (layer 9) cannot name a source of layer 11, so the plan holds this link.
- The coverage maps a workload of kind `snippet` (`{kind: snippet, command: [<argv>...],
  environment?, shape?}`, package kind `Snippet` of layer 5, in the format table of the
  architecture check): one bounded command on the local placement, in a scope with no
  placement. A scope and an external part map with nothing to run.
- The coverage maps a workload of kind `process` (§ Hosts): weft's apply route defines it as
  package kind `Process`, shape `Daemon`, isolation `None`. Its `command`, `run_as: deployer`, each
  `prestart` step that is not privileged, `stop` and `restart` map; so does the `environment` of
  a process, a service or an agent, named by its text variables (a number or a Boolean is taken
  as its text), and the `args` of a service or an agent (weft's `Process.command` after the
  program). weft (1c001f7) keeps the stop itself: any `grace` (hours for a process that drains
  its children) and `kill: group` or `kill: mixed` (the stop signal to the main process, the
  kill to the whole group once the grace passed). `kill: main` is refused as a member,
  `weft_stop_unsupported`, and the grace beside it maps.
- A process's single rules map as weft (53f0b29) runs them on the node: `limits` (weft writes
  `cpu_millis` and `memory_mib` into the process's cgroup as `cpu.max` and `memory.max` right
  after the start), `priority` (`cpu.weight`: 20, 100 or 200), each `environment_files` entry
  (the node reads the files before each start, in order, a later file winning; a missing
  required file fails the start; `${home}` and `${runtime_dir}` of a path are written per node),
  `upgrade` (`restart`, or a reload: a second release sends the signal and the process keeps its
  process ID) and a `ready` check of kind `exec` (the node runs its command; the instance is
  Ready when it passes). `limits.open_files` is refused as a member
  (`weft_open_files_unsupported`; weft refuses it at start today, `NotServed`
  `limits.open_files`), and so is every other check (`weft_check_unsupported`: the node runs no
  `alive` or `startup` check and no check of another kind). A `parity` maps: weft places a
  process of a named scope, not `per` another scope, only on nodes whose named facts equal those
  of the other scopes' nodes; a node that reports no such fact does not match (`ParityMismatch`
  at placement).
- A scope's `placement` maps: weft writes the placement of a process's scope into the
  `node_selector` of its Daemon (`weft.placement/host` with the node of that name, or
  `weft.placement/pool` with the pool of that name; one instance per node), a `lease` with loss
  (weft runs on the pool's nodes and holds no lease). A process's `per` maps when its scope is
  placed (`weft.placement/per-host`, `weft.placement/per-pool`), and so does each `${instance}`
  of its `command` or `environment`: weft writes the name of the instance's scope node, which is
  the node's identity until a node has a name. A host or a pool weft does not know is weft's
  `422` at apply (`UnknownPlacementHost`, `UnknownPlacementPool`). A placement of several
  `pools` is refused by name (`weft_scope_pools_unsupported`): weft reads one pool of a scope.
- A process's host directories map when each is seen at its own path (`mount: same`, isolation
  `None` sees the host without a mount), and so does each `${home}` or `${runtime_dir}` of its
  `command`, its `environment` values, a `host_path` or a `mount`: weft writes the home and the
  runtime directory of the deploying user its node reports when it creates the instance, and the
  user itself for `run_as: deployer`.
- A process's network maps as weft serves it: each TCP port named by `port` or `tcp`, bound to
  `loopback` or `all`, with its `protocol`, and each unix socket or FIFO the process creates
  itself (`activation: none`, its `${home}` or `${runtime_dir}` written per node), as a
  `ServedPort` weft observes on the node. A bare port number, a UDP port or range, `tcp_udp`, a
  `published` number and every port of a service or an agent stay refused
  (`weft_network_unsupported`, `weft_socket_unsupported`); `activation: socket` is refused, and
  so is the process (`weft_socket_activation_unsupported`; weft answers `422`
  `SocketActivationUnsupported`). A link maps when a served port carries it: the port its
  `to_port` names on the target, else the serving end's (the target, or the caller of a `data:
  pull` link) TCP port of the link's `protocol`, else its only TCP port when that one names no
  protocol; a port of a refused part serves nothing. weft records it on that port (`AddLink`); a
  link with `data` maps with loss, since weft moves no data. A link no served port carries is
  refused (`weft_link_port_not_served`, `weft_data_link_port` for a link with `data`; weft
  answers `422` `LinkPortNotServed` and has no port per protocol), the note saying why. An egress of a
  process maps: `<host>:<port>` as an `egress` claim of its part (nothing enforces it under
  isolation `None`), one whose `link` names a link of the architecture as that link; one naming
  another link, or a part (`to`) without a link, is refused (`weft_egress_link_missing`;
  `EgressLinkMissing`), and so is any other name (`weft_egress_unreadable`;
  `EgressUnreadable`). Each part of the `border` maps: weft puts it on the formation's border
  (`AddToBorder`) and adds no route.
- weft's apply route skips a part whose own entry `parts.<name>` is refused and no object inside
  it, so a process weft would run otherwise than written is refused as a part: without `run_as`
  (`weft_run_as_missing`; weft's `DefineWorkload` would answer `422` `run-as-missing`), under an
  isolation other than `none`, of a shape other than `daemon`, without a command, with a
  variable from a secret (weft would pass the reference as its text), `per` a scope with no
  placement (`weft_per_unplaced`; weft would answer `422` `UnplacedPerScope` to the whole
  apply), with a host directory elsewhere than at its own path (`weft_mount_not_same`; `422`
  `MountNotSame` to the whole apply), with a placeholder where weft does not resolve it (a
  `prestart` word naming `${home}`, `${runtime_dir}` or `${instance}`, or a host directory
  naming `${instance}`: `weft_process_placeholder_unsupported`), needing the deploying user on
  no one known node (in a scope with no placement, or `per` a scope while its own scope is on no
  host: `weft_deployer_unresolved`; weft's `CreateInstance` would answer `no-deployer`), run as
  a named host user other than `deployer` (`weft_run_as_not_deployer`) or with a privileged
  `prestart` step (`weft_privileged_prestart`): weft refuses either at start today (`NotServed`
  `run_as`, `NotServed` `prestart.privileged`), with a socket-activated port
  (`weft_socket_activation_unsupported`), reloading to a new process ID (`new_pid: true`; weft
  would answer `422` `ReloadNewPidUnsupported` to the whole apply) or reading a required
  environment file whose path names `${instance}` (`weft_process_field_unsupported`, the note
  names it). The objects themselves are listed
  under their own rules as well.
- weft applies nothing the coverage refuses, members inside a mapped part included. A member
  whose loss leaves the part running as written but for that member is refused by name, its
  note saying what is lost, and the part maps with loss, its note naming each member weft runs
  it without. A member whose loss changes what the part does refuses the part. The decision per
  member, one constant with the table of refusals (`MEMBERS`):

  | member | refused as | what is lost |
  |---|---|---|
  | `limits.open_files` | member | weft starts it without the open-file ceiling: it runs with the node's default |
  | `upgrade.reload.new_pid (true)` | part | the hand-over to a successor process: the node keeps following the first process ID |
  | `stop.kill (main)` | member | the kill of the main process alone: weft kills the whole group |
  | `checks (not ready, or of a kind other than exec)` | member | the check: the node never runs it |
  | `environment_files (optional, path naming ${instance})` | member | the variables of the file: it starts as when the file is missing |
  | `environment_files (required, path naming ${instance})` | part | variables the command reads from the file |
  | `ports (not served)` | member | weft does not observe the port; the process still binds it |
  | `egress (unreadable, or naming no link)` | member | the egress claim; nothing enforces egress under isolation none |
  | `ports (activation: socket)` | part | the socket handed over at start |
  | `volumes (mount not same)` | part | the directory at the path the process reads |
  | `environment (from a secret)` | part | a variable the command reads |
  | `prestart (privileged)` | part | the privileged setup before the start |
  | `prestart (a placeholder weft does not resolve)` | part | a setup step on the path it names |
  | `run_as (a named user)` | part | the host user the process runs as |
- Every other construct is refused by name with the note "weft does not run this yet":

  | refusal | what |
  |---|---|
  | `weft_service_unsupported` | a workload of kind `service` |
  | `weft_kind_unsupported` | a workload of kind `agent` or `frontend` |
  | `weft_run_as_missing` | a process without `run_as` |
  | `weft_run_as_not_deployer` | a process run as a named host user other than `deployer`, and its `run_as` (weft: `NotServed` `run_as`) |
  | `weft_privileged_prestart` | a process with a `prestart` step `privileged: true`, and that step (weft: `NotServed` `prestart.privileged`) |
  | `weft_process_isolation_unsupported` | a process under an `isolation` other than `none` |
  | `weft_process_shape_unsupported` | a process of a `shape` other than `daemon` |
  | `weft_process_command` | a process without a command (a non-empty list of strings) |
  | `weft_per_unplaced` | a process `per` a scope with no placement |
  | `weft_process_placeholder_unsupported` | a process with a `prestart` word naming `${home}`, `${runtime_dir}` or `${instance}`, or a host directory naming `${instance}` |
  | `weft_mount_not_same` | a process with a host directory whose `mount` is not `same` |
  | `weft_deployer_unresolved` | a process that needs the deploying user (`run_as: deployer`, `${home}`, `${runtime_dir}`) in a scope with no placement, or `per` a scope while its own scope is on no host |
  | `weft_link_port_not_served` | a link without `data` no served port carries: no port its `to_port` names on the target, no TCP port of its `protocol` and no only TCP port on its serving end; the note says why |
  | `weft_data_link_port` | a link with `data` no served port carries, as above: weft has no port per protocol; the note says why (the part or the port that would carry it is refused, or none is written) |
  | `weft_egress_link_missing` | an egress of a process naming a part without a link, or a link the architecture does not have |
  | `weft_egress_unreadable` | an egress of a process whose name is no `<host>:<port>` and that names no link |
  | `weft_process_field_unsupported` | a process reloading to a new process ID (`upgrade.reload.new_pid: true`) or reading a required environment file whose path names `${instance}` |
  | `weft_network_unsupported` | a port weft does not serve (a bare number, a UDP port, a `tcp_udp` port or a range of UDP ports, named with its address; a `published` TCP port; a port of a service or an agent), a contract port, an egress of a service or an agent, an `endpoints` part (named with its `layer` and whether it is `dedicated`) |
  | `weft_socket_unsupported` | a unix socket or FIFO port of a service or an agent |
  | `weft_ess_system_unsupported` | a workload of kind `ess_system` (§ ESS systems) |
  | `weft_scope_pools_unsupported` | a scope that allows several node pools (`placement.pools`): weft reads one pool of a scope (`placement.pool`), so the scope would reach it unplaced |
  | `weft_secret_unsupported` | a secret, a variable of an `environment` from a secret (and the process that names one, as a part), a secret file |
  | `weft_volume_unsupported` | a volume |
  | `weft_host_path_unsupported` | a host directory in the `volumes` of a service or an agent |
  | `weft_scratch_unsupported` | a scratch directory (§ Scratch directories) |
  | `weft_shape_unsupported` | a snippet of a shape other than `job` |
  | `weft_snippet_command` | a snippet without a command (a non-empty list of strings) |
  | `weft_snippet_environment` | a snippet environment that is not a map of scalars |
  | `weft_snippet_placement_unsupported` | a snippet in a placed scope: weft runs a snippet's Job on any node |
  | `weft_block_unsupported` | a part of any other block (a contract, a non-external actor) |
  | `weft_socket_activation_unsupported` | `activation: socket` of a unix socket or FIFO port, and the process that has one; any `activation` of a service or an agent |
  | `weft_deployer_path_unsupported` | a path starting with `${runtime_dir}/` or `${home}/` where weft does not write the deploying user: a word of a `prestart` command, a path of a service or an agent |
  | `weft_open_files_unsupported` | `limits.open_files` of a process (weft: `NotServed` `limits.open_files`) |
  | `weft_check_unsupported` | a check of a process the node does not run: one not named `ready`, or of a kind other than `exec` |
  | `weft_instance_unsupported` | each `prestart` word or `environment_files` path naming `${instance}`, and that environment file |
  | `weft_new_pid_unsupported` | `upgrade.reload.new_pid: true` (weft: `422` `ReloadNewPidUnsupported`) |
  | `weft_stop_unsupported` | a `stop` `kill: main` of a process, as the member `stop.kill` (weft: `NotServed` `stop.kill`); any `grace` and `kill: group` or `mixed` map |
  | `weft_host_network_unsupported` | the need `network: host` of a workload (§ Host network) |

  The table is one constant, `crates/cloudspec/src/generate/weft/runs.rs`; it shrinks as weft
  grows.
- The architecture check runs first: an architecture it refuses, or a bundle whose translation
  refuses, writes nothing. Otherwise, as with the Kubernetes generator, a refusal makes the exit
  code 1; the file is still written and each refusal is listed.

## Groups

A large architecture reads as a few subsystems, each opened on demand. A **group** is a part of
the document with `kind: group`, layer 9 (`cloud.architecture.Group` in
`blocks/9-composition/architecture.yaml`, created by `CreateGroup` and removed by `RemoveGroup`):
a name, a `summary` and the part it sits in. It has no runtime meaning.

```yaml
parts:
  shop: {kind: scope}
  storefront: {kind: group, summary: What a customer browses, in: shop}
  catalog: {kind: group, summary: The products, in: storefront}
  web: {kind: service, in: storefront, ...}
```

- A group takes `summary` and `in` only (the format table's `part: [kind, in]` for the block):
  any other field, `per`, `external`, `reach` and `source` included, is `unknown_field`.
- Parts and groups name a group with `in`. A group sits in a scope, in another group or at the
  top; a scope may sit in a group. A group whose `in` names any other part is `unknown_value`.
- `container_cycle`: a part whose chain of `in` comes back to it, one violation on each part of
  the cycle, at its `in`: `parts.shop.in: shop sits in itself: shop in catalog in storefront in
  shop`.
- The generators ignore groups. `generate kubernetes`, `generate systemd`, `generate weft` and
  `check kubernetes --declared` read the architecture with its groups stripped: each group removed,
  and a part whose `in` names a group moved to the first container above it that is no group
  (`crates/cloudspec/src/arch/groups.rs`, `ungrouped`). A part's scope is still its innermost
  scope, and the output is the same as for the architecture written without groups: the weft
  submission byte for byte, the manifests, units and coverage of the other two but for the
  source digest, the sha256 of the file read.
- `render html` draws each group as a region nested where it sits: in its scope's region, in its
  group's region, or at the top of the band that holds the scope regions (§ Rendering by layer).
  A workload whose `in` names a group is drawn in that region; a part of another layer stays in
  its band and names its scope and its nearest group in the badges `scope` and `group`. A group
  with no group above it is top-level, and its region is `collapsed: true` in the page model
  (`region` and `open_empty` in `crates/cloudspec/src/render/map.rs`): the page as served draws
  it as one card with its label and the number of nodes inside it, nested regions included;
  edges between two collapsed groups, or between one and a node outside it, are merged into one
  edge per pair of visible ends, which reads `×<n>` when it stands for more than one. Selecting
  the card (click, Enter or Space) opens the group in place: its nodes and its inner groups, each
  edge on its own; a `close` control on its frame closes it. Every collapsed region of the page
  is a top-level group, so one group is open at a time, and opening another closes it. An inner
  group is not collapsed: it is drawn open inside its top-level group.
- A top-level group that holds no node is not collapsed: it holds no workload at any depth, and
  a part of another layer sits in the band of its layer, not in the group's region. The renderer
  refuses a collapsed region with no node (`region_collapsed_empty`, `Page::check`, which
  `render html` runs before it writes).
- Two panels name what the collapsed cards sum. "Groups" (below the graph): each group with the
  part it sits in, whether it is top-level, the number of the other parts inside it at any depth,
  and its summary. "Links between groups" (beside the graph): the links counted as the collapsed
  page draws them, `from`, `to` and `links`; an end is the top-level group its part sits in, or
  the part when it sits in no group. A link inside one top-level group, between two parts in no
  group, or with an end that is a scope or no part is not counted.
- `architectures/groups.yaml` is a neutral example of 40 parts in 6 groups, with a group in a
  scope, a scope in a group and a group in a group; `architectures/groups-host.yaml` is one of
  process workloads for `generate systemd`; `architectures/broken/container_cycle.yaml` is the
  broken architecture of the rule.

## Journeys and single points of failure

A **journey** is a path a user takes through an architecture: from an actor outside the border,
over links, to the parts it reaches (`cloud.architecture.Journey`, `Formation.journeys`, layer 9).
A link says what its caller loses when the target fails, `criticality: required | degraded |
optional` (default `required`, `cloud.architecture.Link.criticality`), and what the caller does
then, `on_failure: fail | retry | fallback | queue` (`Link.on_failure`); with `fallback` the link
names the part it calls instead, `fallback: <part>` (`Link.fallback_component_id`). The check
judges the document alone, with no simulation.

```yaml
links:
- {from: customer, to: gateway, carries: http, protocol: http}
- {from: gateway, to: cart, carries: http, protocol: http, on_failure: retry}
- {from: orders, to: payments, carries: http, protocol: http, on_failure: fallback, fallback: ledger}
- {from: search, to: reviews, carries: http, protocol: http, criticality: optional}
journeys:
- {name: checkout, from: customer, path: [customer->gateway, gateway->cart:http, cart->orders, orders->payments]}
```

- A link of a path is written `from->to`, or `from->to:carries` when more than one link joins
  the two parts. `journey_broken`, at `journeys[<i>]...`, subject the journey's name: a journey
  that is no `{name, from, path}`, a name used before, a `from` that is no part or no actor
  (`kind: human` or `kind: remote_agent`, block `actors`), an empty path, a link reference naming no link or more than one, a path
  that does not start at `from` or whose links do not chain (each starts where the one before
  it ends), and a first link whose target is not on the border.
- `on_failure: fallback` without `fallback`, and `fallback` with another `on_failure`, are
  `unknown_value`; a `fallback` naming no part is `unknown_link_parts`.
- A link with `on_failure: retry` or `queue` may say how often and after what wait its caller
  calls again, `retry: {attempts, backoff_ms?}` (`attempts` a whole number of at least 2,
  `backoff_ms` a number of at least 0; read by `cloudspec simulate`, § Simulate). Another form,
  and `retry` on another link, are `unknown_value`.
- **Blast radius** of a journey: walking its path from the actor, each part a `required` link
  reaches, up to the first link that is `degraded` or `optional` or falls back. The caller of
  such a link survives the failure of its target, and so of every part past it.
- `single_point_of_failure`: a workload in the blast radius of a journey (not external) that
  - has one instance (`one_instance`; no `replicas` is one, `{value, vary}` judged by its value);
  - has more, but no required `spread` (§ Spread) keeps them apart (`one_failure_domain`; a
    workload on the host network that serves a port counts as spread over nodes, required,
    § Host network); in a document that declares node pools (§ Node pools), on a pool of one
    zone whatever its spread, and on a pool of several zones unless the spread required is over
    `zone`;
  - holds an exclusive volume (`exclusive_volume`): a `resources` volume `per` it of access
    `read_write_once` (the default) or sharing `exclusive`, which one instance alone reaches, a
    volume `in` it of the same access or sharing, which one node alone mounts, or a host
    directory (`volumes`), which ties an instance to its host. The warning names the workload
    and the volume; a volume of access `read_write_many` and another sharing is none.

  One finding per journey, part and reason. A part of another block is not judged. A finding is
  a warning: the file stays valid and `cloudspec check` exits 0. With `--strict` every warning is
  a violation (`gate: true`) and the file is refused.
- Failure domains judged: the instance count, a required spread over `node` or `zone`, and
  exclusive volumes; in a document that declares node pools also the pool of each workload (its
  `node.pool`, else the pool its scope is placed on) and the zones of that pool. A document that
  declares none judges no pool and no zone; nor is a workload of no declared pool judged by
  them. The blast radius follows links, not containment: a scope, a volume or a node pool is in
  no journey's blast radius by itself.

`cloudspec check --json` adds to the object of each file:

- `warnings`: the findings that do not gate, each `{rule, gate: false, message, subject, journey,
  part, reason}`, `subject` the part; with `--strict` the same objects are in `violations` with
  `gate: true` and `warnings` is empty. `kpis` counts a rule's warnings and violations alike.
  Present (empty) on every architecture and contract document.
- `resilience`, on a document that declares `journeys`: `journeys` (the names of the journeys
  that passed the check, in document order), `judged` (`instances`, `spread`,
  `exclusive_volume`, and `node_pool` and `zone` when the document declares a node pool),
  `not_judged` (`node_pool` and `zone` when it declares none, else empty), `note` (what each word
  means), and
  `blast_radius`: every part of the document, by name, with the sorted names of the journeys that
  fail when it fails (empty when none).

```json
"warnings": [{"rule": "single_point_of_failure", "gate": false, "subject": "cart",
  "journey": "checkout", "part": "cart", "reason": "one_instance", "message": "journeys[1] checkout: cart has one instance; ..."}],
"resilience": {"journeys": ["browse", "checkout"], "judged": ["instances", "spread", "exclusive_volume"],
  "not_judged": ["node_pool", "zone"], "note": "...",
  "blast_radius": {"cart": ["checkout"], "gateway": ["browse", "checkout"], "payments": [], "...": []}}
```

The text report prints `<file>: valid, <n> warnings` and one line per warning,
`<file>: <part> [single_point_of_failure] warning: <message>`. `render html` with that check
result (`--check`) marks each finding's part at level `info` and lists the findings in the panel
"Warnings" and the blast radius in the panel "Blast radius". `architectures/journeys.yaml` shows
each reason once on two journeys, none on a part of two instances spread over nodes, and each
spread in its manifests (`fixtures/kubernetes/journeys`). `architectures/node-pools.yaml` shows
a workload of two instances spread over nodes on a pool of one zone, found `one_failure_domain`.
A journey enters over any link: `architectures/l4-media.yaml` holds a call journey from a caller
across an L4 endpoint over UDP to a signalling workload and on to a media workload, both on the
host network, and a media journey straight to the media workload over its range of UDP ports;
the check finds the signalling workload of one instance and nothing on the two media instances.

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
  - `payload` (optional): `request_bytes` and `response_bytes`, whole numbers of at least 1.
  A journey of the architecture the profile does not name gets no requests.
- `parts` (optional): the service figures of a part, overriding the part's own and its block's.
- `load` names the profile, `summary` says what it is.

The rules, each with its broken profile `architectures/broken/<rule>.load.yaml`, checked with
`architectures/journeys.yaml`. The subject is the journey or the part, else the profile's
`load`; the message starts with the path in the profile behind `load.`, so it is never read as a
path of the architecture:

- `load_unknown_field`: a field the profile, `run`, a journey, a step, a payload or a part's
  override does not declare, named with its path (`load.journeys.browse.burst`);
- `load_unknown_journey`: a journey the architecture does not declare;
- `load_unknown_part`: an override of a part the architecture does not declare;
- `load_rate_not_positive`: the rate of a journey or of a step is 0 or below;
- `load_form`: every other fault of form: a `format` other than `cloudspec-load/1`, a missing or
  malformed `run`, `journeys`, rate, shape, step or payload, a warm-up not shorter than the run,
  steps out of order or past the run, an override on a part of a block that takes no service
  figures;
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
journey and per part.

The counts of `cloudspec check --json` (`kpis`, the findings per rule, violations and warnings)
are rows too, one per rule with the rule's name as `id`, `status: checked`, `block: architecture`,
direction `lower` and `gate: false`: `valid` decides whether a document passes, not a count. A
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
  walk the journey's links in order; each link is a call of its target.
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

## Rendering by layer

`cloudspec render html` draws the stack: the top-level regions of the page model are bands, one
per layer present, in layer order (1 contracts, 2 infrastructure for a node pool, 3 scope,
4 resources, 5 workloads, 6 platform, 7 edge, 8 service instances, 10 binding with `--binding`,
13 actors), and a last band "outside the layers" for an external part that keeps a kind of its
source that is no kind of the format. The page model sets `layout: bands`, so agenticspec's renderer (`agenticspec-render` at
d34ea91) draws each band across the page and stacks the bands top to bottom in that order; what
a band holds is laid out inside it, and an edge between two bands runs through the gaps between
them, on lanes the edges between bands share. A node sits in the
band of its block's layer: layer 1 for a contract of a pack (`contracts/<pack>/`), else from one
table of block and `blocks/` directory (`crates/cloudspec/src/render/layers.rs`); the badge
`layer` names it in the model. Scope and group regions nest inside the workload band (inside a
scope band when no workload is drawn; § Groups); a part of another layer in a scope names that
scope in a badge. Links cross bands. The panel "Coverage by layer" totals the coverage entries per
layer of the part they produced. A link with an end that is no node (a scope, a group, or a name
of no part) is no edge: the renderer refuses such an end (`edge_end_unknown`), so the link is listed in the panel "Links not
drawn" and no page is refused. Every edge end the page hands to the renderer is a node or a
declared port of one (`node.port`); `cloudspec render html` runs the renderer's check
(`Page::check`) on the page before it writes the model or the page. That check also refuses a
port whose node is no node (`port_node_unknown`), a node whose region is no region and no node
(`node_region_unknown`) and a mark whose target is no node, no port declared on its node and no
region (`mark_target_unknown`).

A mark of a check result (`--check`, a violation or a warning) goes on what its `subject` names,
by one rule (`crates/cloudspec/src/render/map.rs`, `mark_target`):

1. The subject names a part, or a link `from->to:carries` names two, `from` first.
2. A violation that names a `port` goes on that port of the first named node that declares it.
3. Otherwise it goes on the first named part that the page draws: a node's card, or the region
   of a scope or a group (its frame label, or its card while collapsed). A port the node does not
   declare is dropped from the target and stays in the panel "Refusals".
4. A subject that names nothing the page draws (the architecture, a journey, a contract, a border
   name or a link end of no part) goes on the page's first node: the first part in document order
   that is a node, or the binding's node when no part is one. A page with no node puts it on its
   first band; a page with no node and no region draws no mark, only the row of the panel.

The panels "Refusals" and "Warnings" name the subject as written (a link by its `from`), so the
row says what the check refused when its mark sits elsewhere. A test renders every architecture
under `fixtures/render/` and every one under `architectures/` that the check accepts, each without
and with its check result and coverage, and holds every reference of each page to these rules
(`render::references`).

A band's frame reads its layer's name and `in layer <n>` (the last band `other blocks`, `in no
layer`); a top-level scope reads `in` its band's name. Each region names what holds it, because
the renderer heads a region that names neither `in` nor `per` with its own label a second time.
A region's `in` is the text of that heading only: the renderer finds the band of a node by the
region tree (the node's `region` and the regions nested in each band), not by `in`.

A row of cards is at most 2400 px wide (the renderer's `page::WRAP_WIDTH`). The cards of a band's
row, and the cards a region's frame holds (a scope, an open group), that side by side would be
wider go into as many rows as keep each within it, shared out evenly, in the order the one row
had them; a row that fits is drawn in one. So a band of many nodes opens at a readable zoom: a
band of 24 workloads is three rows of eight, the page 1696 × 482 px, which opens at 0.71 in the
renderer's reference view of 1200 × 638 px; at 277e0e5 the 24 cards were one row (test
`render::a_band_of_many_workloads_wraps_into_rows_and_opens_readable`, which asserts at least
two rows, each within the wrap width, and a zoom of at least 0.45). The model carries no row:
wrapping is the renderer's layout of the page.

A card shows what tells the parts of a group apart: `kind`, `replicas`, served ports, `provides`,
the contracts of a workload's `needs`, the contract of a need, `external`, `border`. A card badge
whose value is the same on every card of a group of two or more nodes is not drawn on those cards;
the panel "Same on every card of a group" names it once with the number of cards. Every other
property is a row of the renderer's table "Details", under the graph, with its value on each node.
The renderer's legend lists group names only, and a group's name is also each card's subtitle, so
a value named in the legend would be drawn on every card again; a legend line per group is for
agenticspec to add.

The panel "Links" lists every link as written: from, to, protocol, carries, and whether its edge
is drawn. The panels that list one row per item ("Links", "Links not drawn", "Ports", "Refusals",
"Coverage") are `place: below`: across the page under the graph. The summaries ("Same on every
card of a group", "Coverage by layer") stay in the column beside the graph. The renderer wraps a
cell value longer than 32 characters and gives it its full value as its title.

## Derived runtime ports

A runtime is whatever serves the runtime ports an architecture needs: the capabilities it takes
from the place it runs, each with its operations and its refusals. The ports are not written by
hand for an architecture; they are derived from it, construct by construct.

- **The vocabulary.** `crates/cloudspec/format/ports.yaml` (`cloudspec-ports/1`) lists the ports,
  the node ports N1-N7 and the cloud ports C1-C9 (`exec`, `node-facts`, `workloads`, `endpoints`,
  `volumes`, `images`, `devices`, `machines`, `edge`, `dns`, `certificates`, `objects`,
  `secret-store`, `zone-volumes`, `managed-services`, `network`), each with its operations and its
  own refusals, the refusals every port shares (`Unavailable`, `NotServed`, `Invalid`), and the
  ports each generate target serves. The design of each port is in
  [Platform ports](platform-ports.md).
- **The needs of a construct.** Every construct of the format table
  (`crates/cloudspec/format/table.yaml`: a block, a kind, a field, a value of a field, each
  top-level field of the document in `document_needs` and each field of `part` in `part_needs`)
  names the ports it needs in `needs`, or says in `ports_note` why it names none or only some
  (`none: ...` when the construct needs nothing of a runtime, `unclear: ...` when the design does
  not say which port serves it). `value_needs` gives the ports of one value of a field (a text
  equal to the key, a mapping with the key, or a `kind` or `contract` equal to it, in the value
  or one level below it), and `default` the value read when a part does not carry the field. A
  need may hold under a condition, `when`: `cross_node` (a link whose two ends may run on
  different nodes: not both in scopes placed on one host, and not from a caller outside the
  architecture), `unprovided` (a contract need no other part provides, on a contract the field
  gives no ports of its own) or `public` (an endpoint of `visibility: public`).
  `task format` compiles both files into `format.json` and refuses a construct that names no port
  and says no note why, and a port `ports.yaml` does not have.
- **Examples.** A process daemon (`shape: daemon`, a service when absent) needs `workloads`, a job
  `exec`; an image by digest `images`; a volume `per` a workload `volumes`, one `in` a workload
  `zone-volumes`; a public endpoint `edge`, and on layer l7 (the default) `dns` and
  `certificates`; a part on the border `edge`; a secret, a value from a secret or a secret file
  `secret-store`; a node pool, or a scope placed on a pool, `machines`; a contract part, or a
  contract need no part of the architecture provides, `managed-services` (a need on
  `container_registry` is the image of the workload, `images`); a served port or a check over
  HTTP or TCP `endpoints`; egress, an isolated network and a link between parts on different
  nodes `network`. An external part needs nothing; a group has no runtime meaning.
- **The answer.** `cloudspec ports [--json] [--binding <file>] <architecture>` runs the check, then
  answers `{architecture, ports}`, one entry per needed port in the order of `ports.yaml`:
  `{port, id, operations, needed_by: [{part, field}]}`. A link is needed by its caller, its field
  `links[<i>].to`; a part on the border by the field `border`; with a binding, an endpoint whose
  certificate it names by `binding.certificates`. `check --json` carries the same list as
  `ports` on each architecture. Golden answers: `fixtures/ports/<case>.ports.json`.
- **The targets.** Each generate target declares the ports it serves (`targets` of
  `ports.yaml`): a target serves a port when its generator gives the constructs that need it a
  form, mapped or mapped with loss, the work left to the place the target runs or to the binding
  where its coverage says so (a cluster makes the nodes of a pool; the binding names the engine
  of a contract need). Its coverage refuses each needed port it does not serve as
  `port_not_served`, an entry with the port in `port` and the object `parts.<part>.<field>` (a
  link at `links[<i>].to`) that needs it; a target that writes one scope refuses for that scope's
  parts and links only.

## Layout

The layout is the one orgspec and agenticspec share, so metaspec reads cloudspec as a pack with no
work on either side (`vision.md` § 15).

- `blocks/system.yaml`, `blocks/ess-inputs.yaml`, `blocks/<N>-<layer>/<block>.yaml`: the system
  `cloud`, one domain per block, the layer in the directory name, dependencies downward only.
  `blocks/components.yaml`: components and bindings. `blocks/scenarios/<block>/`: hand-written
  scenarios.
- `kpis/catalogue.yaml`, format `cloudspec-kpis/1`: one row per KPI with `id` (qualified,
  `cloud.<name>`; a count of the check has the name of its rule), `block`, `measures` (the
  measure kind), `over`, `unit`, `summary`, `how`, `direction`, `gate` (bool), `reads` (events of
  the blocks), `status` (`planned`, `simulated`, `checked`, `observed`, `both`). Rows in a list
  `kpis`, as metaspec reads them through its manifest's `kpis.path`; `direction` is `higher` or
  `lower`. It holds the KPIs of the load model (§ Load profiles and service figures) and the
  counts of the check (§ KPIs), and a test checks the form of each row and fails when a KPI
  `check --json` or `simulate` reports has no row with a direction.
- `architectures/<name>.yaml`, format `cloudspec-architecture/2`: composed documents.
  - `parts`: a map from a name to `{kind, ...fields}`. A part names what it is with `kind` alone
    (`kind: service`); its block is worked out from the kind through the one kind vocabulary of
    the format table (`kinds` of `format/format.json`): each kind of a block with kinds
    (`workloads`: `service`, `process`, `agent`, `frontend`, `snippet`, `ess_system`;
    `resources`: `volume`; `actors`: `human`, `remote_agent`; `endpoints`: `endpoint`, whose
    `visibility` is `public`, `internal` or `node_address`), and the name of a block without kinds
    (`scope`, `group`, `node_pool`, a contract such as `queue`). No two blocks give one kind name.
    A part writes no `block` (`part_block_removed`, the message naming the `kind` to write), and a
    document of the retired version `cloudspec-architecture/1`, whose parts wrote `block` beside
    `kind`, is refused as `format_retired`. An external part may keep a kind of its source that is
    no kind of the format (`kind: model`), with the source's own kind as `variant`;
  - `links`: a list of `{from, to, carries, ...fields}`; `carries` names a protocol (a link a
    client opens to an endpoint) or a contract operation (`store.put`, `queue.enqueue`,
    `pubsub.publish`); a link between workload ports adds `from_port` and `to_port` and carries
    the ports' contract with its major version (§ 5 Workload ports);
  - a part whose kind is a contract is a contract need, with the fields `engines`
    (`{required, refused}`) and `floor` (§ Contract needs);
  - `contracts`: the contracts outside the packs it names, `[{name, version?, from}]`, and on a
    workload `provides: [{contract, port?, guarantees?}]` (§ Contract documents and packs);
  - `border`: the names of the parts that face outside (the ingresses and the external
    dependencies);
  - `journeys`: the paths users take, `[{name, from: <actor>, path: [<link>...]}]`, and on a link
    `criticality`, `on_failure`, `fallback` and `retry` (§ Journeys and single points of
    failure);
  - `service` on a part: its service figures for the load model (§ Load profiles and service
    figures);
  - containment: `in: <part>` places a part inside another (a component in a zone, a scope, a
    group or a node pool, a volume in the workload that mounts it; no chain of `in` comes back to
    its part, `container_cycle`); `per: <part>` makes one copy per instance of another part (a
    store per agent, a volume per instance of a workload; § Volumes of a workload);
  - a value a search may change is written `{value, vary}`, in place of a plain value at any
    depth of a part or a link: a mapping of exactly `value` and `vary`, where `vary` is a
    non-empty list of values (`replicas: {value: 2, vary: [2, 3, 4]}`) or a range
    `{min, max, step}`, each a number or each a text of a number with one unit suffix
    (`size: {value: 1Gi, vary: {min: 1Gi, max: 4Gi, step: 1Gi}}`), `step` above 0, `min` not
    above `max`, at most 100000 values. These are the forms metaspec's search reads. The check
    judges such a value by its `value` and holds each entry of a list to the values of an enum
    field (`unknown_value`); `simulate` and the generators read `value`. A mapping of `value` and
    `vary` in another form is no such value: it is judged as the field it is.

  Every file `architectures/<name>.yaml` is written by hand and passes the check;
  `architectures/minimal.yaml` is the valid example the broken ones are made from. Beside an
  architecture lie the files it is used with, each with its own suffix, so a reader of the
  architectures takes `architectures/*.yaml` without them:
  - `<name>.binding.yaml`: the `--binding` file `generate`, `render` and `check` read with
    `<name>.yaml` (a runtime, a registry, an `image_build` provider, systemd settings, session
    transports, certificates); `check --batch --binding-beside` finds it by this name
    (§ 5 Bindings in the check);
  - `<contract>.contract.yaml`, format `cloudspec-contract/1`: a contract document an
    architecture there names by a relative `from`;
  - `<name>.load.yaml`, format `cloudspec-load/1`: a load profile `cloudspec check --load` and
    `cloudspec simulate` read with `<name>.yaml` (§ Load profiles and service figures).

  An architecture `translate` writes is no hand-written one: it stays under `fixtures/cloudspec/`
  with its coverage, and the bindings of the bundles stay beside them; the rendered manifests
  `translate kubernetes` reads lie under `fixtures/kubernetes-in/<case>/`, written by hand,
  synthetic, and its architecture under `fixtures/cloudspec/kubernetes-<case>/`. The architectures under
  `fixtures/weft/` and `fixtures/render/` are inputs of the tests and golden files of that one
  generator and stay there. The pairs under `fixtures/simulate/` (an architecture and its
  `<name>.load.yaml`) are the inputs of the known answers and the speed measurement of
  `cloudspec simulate` (§ Simulate).
- `architectures/broken/<rule_id>.yaml`: one architecture per rule, valid except for that rule and
  refused for it alone; a contract document it names lies beside it as
  `<rule_id>.contract.yaml`. The file of a rule whose findings are warnings
  (`single_point_of_failure`) is valid with warnings of that rule alone and refused for it alone
  with `--strict`. A rule of the load profile has a broken profile here instead,
  `<rule_id>.load.yaml`, checked with `architectures/journeys.yaml` and refused for that rule
  alone beside what that architecture counts by itself. A rule that reads a binding has its
  binding beside its file, `<rule_id>.binding.yaml`: the architecture is valid without
  `--binding` and refused for that rule alone with it (§ 5 Bindings in the check). A rule that reads a
  clone (`contract_clone_missing`, `contract_revision_missing`) is checked with `--repositories`
  and the clones a test builds from `fixtures/repositories/` (§ Hosted contracts against their
  domain). A test fails
  when a rule of the check has
  no file here, unless the test lists the rule as covered elsewhere with the reason.
- `translation/block-service.yaml`, format `cloudspec-block-service/1`: the default service
  figures per block kind (§ Service figures).
- `contracts/<pack>/<contract>.yaml`, format `cloudspec-contract/1`: the contract packs
  (§ Contract documents and packs), compiled into the CLI.
- The checker: `cloudspec check --json [--strict] [--load <profile>] [--binding <file>]
  [--known <file>] [--repositories <dir>] <architecture>...` prints a
  JSON array, one object per file: `file`, `architecture`, `parts`, `links`, `valid`, `violations` (each `{rule,
  gate, message, subject}`; `subject` is a part name, or a link written `from->to:carries`; a
  rule on a workload port adds `port`, the port's name, § 5 Workload ports),
  `warnings` (the findings that do not gate, `gate: false`; violations with `--strict`),
  `resilience` (on a document with journeys: the blast radius of each part, § Journeys and single
  points of failure), `load` (with `--load`: the profile it was checked against, § Load profiles
  and service figures), `binding` (with `--binding`: the binding it was checked against) or
  `not_run` (without it, on an architecture: the rules that read a binding, § 5 Bindings in the
  check), `known` and `stale` (with `--known`, below), and `kpis`, the count per rule. On an
  architecture, `ports`: the runtime ports it needs, as `cloudspec ports` answers them (§ Derived
  runtime ports). An
  unreadable file gives `{file, valid: false, error}`. Exit 0 when valid, 1
  when a gate counts a violation. Reference: `orgspec check --json`. `parts` and `links` are
  counts. The rules are in `crates/cloudspec/src/arch/mod.rs`; one broken architecture per rule
  is under `architectures/broken/`, and `architectures/minimal.yaml` is the valid example they
  are made from.
- The batch form of the checker: `cloudspec check --json [--strict] [--known <file>]
  [--repositories <dir>] --batch [--binding-beside] <path-1> ... <path-n>` checks n documents in one run (stdin unread, no network). It prints one JSON object,
  `{"results": [...]}`, with exactly one entry per path, in argument order; each entry is, byte
  for byte, the object `cloudspec check --json [--strict] <path>` prints for that path alone (the
  single answer's element `/0`; with `--binding-beside`, the run with `--binding
  <name>.binding.yaml` when that file lies beside the path), whatever the entry's position or the batch size. A file that
  cannot be read or parsed is its entry `{file, valid: false, error}` with the error text of the
  single run, and the other entries are still answered. Exit 0 when every entry is valid, 1 when
  one is not (a violation or an error entry), both with the answer. No path, no `--json` or an
  unknown flag exits 2 with nothing on stdout and the reason on stderr. A search scores its
  candidates with it: metaspec's pack manifest declares `batch: {args: [check, --json, --batch],
  limit, at: /results}`; on a 20-core host under shared load one run took about 0.7 ms per copy
  of `architectures/groups.yaml` (0.18 s for 256, 0.74 s for 1024).
- Known violations: `cloudspec check [--json] [--strict] --known <file> ...`, also with
  `--batch`, holds each report to a list of the violations a consumer accepts for now
  (`crates/cloudspec/src/arch/known.rs`). The file is a YAML or JSON list of `{rule, subject,
  reason, file?}`: `rule` a rule of the check, `subject` the violation's subject, `reason` a
  non-empty text saying why it is accepted, `file` the path of the document as the run is given
  it. With `--batch` every entry names its `file`; without it an entry with no `file` holds for
  every document of the run. An entry whose `file` is no document of the run is not read, so each
  batch entry stays the single run of its path with the same list. A finding an entry names
  (same rule and subject; with `--strict` a warning is a violation first) moves from
  `violations` or `warnings` to `known`, each with the entry's `reason`, and does not fail the
  run. A violation no entry names stays in `violations`; an entry for the document with no such
  finding is listed in `stale` (`{rule, subject, reason}`). Both fail the run: `valid` is false
  and the exit is 1. `kpis` still counts every finding. A list that cannot be read, is not a
  list, has an entry without `rule`, `subject` or a non-empty `reason`, a rule that is not one
  of the check, a field outside these four, the same entry twice, or (with `--batch`) an entry
  without `file`, exits 2 with nothing on stdout and the entry named on stderr.
- The coverage report, format `cloudspec-coverage/1` (`crates/cloudspec/src/cover.rs`):
  `{format, steps}`, one step per translation or generation, `{step, status, source: {format,
  digest}, counts: {mapped, mapped_with_loss, refused}, entries}`. Each entry is `{object,
  status, to?, rule?, note, port?, placement?, unit?}`: `status` is `mapped`, `mapped_with_loss` or
  `refused` (with its `rule`); `to` names what the object became. A refused entry of rule
  `port_not_served` names the runtime port in `port` (§ Derived runtime ports). An entry whose `object` is a
  source part of a bundle (`architecture.document.parts.<id>`) and that is not refused carries
  `placement`:
  - `packed_in`, with `unit: <target part id>`: the part runs inside the workload of that unit,
    a part of another id (`to` is `parts.<unit>`);
  - `kept`: the part is written under its own id (`to` is `parts.<id>`): the part a unit is
    named after, now its workload, an external part, a volume.

  No other entry carries `placement` or `unit`. The fields `placement`, `unit` and `port` are additive within
  `cloudspec-coverage/1`: no reader of the format in this repository refuses a field it does not
  know (`check kubernetes` and `render` read the report as untyped JSON and check `format`
  alone), so a reader of the earlier entries reads the same report.
- The output of `cloudspec generate kubernetes --from <bundle-or-architecture> --out <dir>
  [--coverage <file>]`: one manifest per object in `<dir>`, and the coverage report
  (`cloudspec-coverage/1`) at `--coverage`, else beside the directory as `<dir>.coverage.json`
  (`--out manifests` gives `manifests.coverage.json`), never inside it: `kubectl apply -f <dir>`
  reads every `.yaml`, `.yml` and `.json` file of the directory, and every file there is a
  Kubernetes object with `apiVersion` and `kind`. Each run writes the report over an older one at
  that path; a run refused before any step (an architecture file the architecture check refuses)
  removes it, so no report of an earlier run lies beside a new directory. `generate systemd` takes the same `--coverage` with the same default
  (§ systemd units). The golden sets follow it: `fixtures/kubernetes/<case>/` and
  `fixtures/kubernetes/<case>.coverage.json`, `fixtures/systemd/<set>/<scope>/` and
  `fixtures/systemd/<set>/<scope>.coverage.json`.

  A StatefulSet's `volumeClaimTemplates` cannot be changed in place: `kubectl apply` refuses a
  StatefulSet whose claim templates changed. A claim template is written from the volume alone
  (its name, the labels, `cloudspec/part`, the access mode and the size), with no source digest
  or path, so a change of the architecture outside the volume (an egress destination, any other
  part) leaves it byte-equal and the StatefulSet applies in place: only its metadata and its pod
  template change. A change of the volume itself (its `size` or `access`, a volume added to or
  removed from the workload; the architecture names no storage class) needs the StatefulSet
  deleted and applied again, and its claims replaced when their size or access mode changed. The
  generator writes from the architecture alone and does not see the previous output; `check
  kubernetes --dir <previous output> --declared <new architecture>` names each such StatefulSet
  with `claim_template_changed` before it is applied.
- The manifest check: `cloudspec check kubernetes --dir <dir> --declared
  <bundle-or-architecture> [--coverage <file>]` prints a `cloudspec-check/1` report, `valid` and
  `violations` (each `{manifest, document, path, rule, message}`), exit 0 when valid, 1
  otherwise. Beside the rules on the manifests (secrets and egress,
  `crates/cloudspec/src/check.rs`) it holds the directory to the generate that wrote it and to the
  declared architecture; the coverage report is read from `--coverage`, else from
  `<dir>.coverage.json`, the default of `generate kubernetes`:
  - `coverage_missing`: there is no coverage report at that path; `manifest` names the path;
  - `generated_with_refusal`: one violation per refused entry of the coverage report, with the
    entry's `object` and its rule as `refusal` and the report's path as `manifest`; a refused
    `generate kubernetes` writes the report and no manifest, so its directory never checks valid;
  - `object_missing`: an object the declared architecture needs is not in the directory, with
    its `part` and `kind`: each workload part's workload object (`Deployment`, `StatefulSet` when
    a volume is `per` it, `Job` or `CronJob` for an agent of shape `job` or `schedule`, `workload`
    for a part with no Kubernetes form), its `Service` when it serves a port on every address,
    the `Ingress` of a frontend's route that is not bound to loopback, and the
    `PersistentVolumeClaim` of each volume `in` a workload part (with the volume as `part`). An
    object is matched by kind, name and namespace;
  - `claim_template_changed`: a StatefulSet of a workload part whose claim templates differ from
    the volumes `per` that part in the declared architecture: a template with another access
    mode or size than its volume, a template whose volume is no longer declared, a declared
    volume with no template. With its `part`; the StatefulSet must be replaced, as `kubectl
    apply` cannot change its claim templates;
  - `scratch_mount_differs`: a workload object of a workload part whose `emptyDir` mounts differ
    from the part's `scratch` (§ Scratch directories): a mount at a path no entry declares, of
    another medium or size limit, or read-only, and a declared entry with no mount. With its
    `part` and `kind`;
  - `shared_volume_unmounted`: a workload object of a workload part that does not mount a volume
    `in` that part (§ Volumes of a workload): no pod volume whose `persistentVolumeClaim` names
    the volume, or no container mount of it at the volume's `mount`. With its `part` and `kind`.

  Every complete set under `fixtures/kubernetes/` checks valid against the source it was
  generated from; `fixtures/kubernetes/broken/<case>/` holds the files that, laid over
  `fixtures/kubernetes/refs`, make one refusal of a manifest rule.
- What the checker knows about the format: `crates/cloudspec/format/table.yaml` lists the fields
  of the document, of a link, of a part by block and kind, and of a part's service figures
  (`service`). Each field cites where `blocks/`
  declares it (`from`) or says that `blocks/` does not declare it yet (`note`); an enum field names
  its type in `blocks/`, and `extra` lists values the CLI accepts that the type lacks. A block's
  `part` lists the fields every part has that a part of that block takes (a group: `kind` and
  `in`); without it, all of them. The compiled `kinds` maps every kind name to its block, and
  `task format` refuses a kind name two blocks give. `task format` compiles the table against `ess specify compile
  --path blocks --format json` into `format/format.json`, compiled into the CLI: it refuses a
  citation that resolves to nothing, a `part` entry that is no field every part has, and an
  `extra` value that the type has gained. `format/SHA256SUMS` holds the digests of the table
  and of every file under `blocks/`; `task check:format` compares them without a build, so a
  change of `blocks/` fails the gate until `task format` has run and its diff was reviewed.
- Unknown: whether metaspec's manifest declares two containment fields (`in` and `per`) for one
  document class; orgspec uses `in` and agenticspec `per`.
