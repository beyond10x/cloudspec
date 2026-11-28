# Layers: the building blocks, bottom up

Status: draft, 2026-11-28. No block file exists yet; `story:blocks-skeleton` writes the first ones.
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

## The stack

| # | layer | blocks | may depend on | epic |
|---|---|---|---|---|
| 0 | protocols | `shared`, `tcp`, `udp`, `http`, `grpc`, `websocket`, `sip`, `rtp`, `media_bridge`, `media_session` | layer 0 only | `epic:protocols` |
| 1 | contracts | `record_store`, `key_value_store`, `artifact_store`, `container_registry`, `semantic_store`, `graph_store`, `queue`, `pubsub`, `sip_registrar`, `sip_outbound_proxy`, `contract_need` | 0-1 | `epic:service-contracts` |
| 2 | infrastructure | `infrastructure` (placement, zones, node pools, nodes, priority classes), `inventory`, `topology` | 0-2 | `epic:building-blocks`; placements: `epic:realization` |
| 3 | scope | `scope` (D1 A) | 0-3 | `epic:building-blocks` |
| 4 | resources | `resources` (volumes, snapshots, filesystems, buckets), `artifacts` | 0-4 | `epic:building-blocks` |
| 5 | workloads | `workloads` (with the kind `agent`), `claims` | 0-5 | `epic:building-blocks`, `story:agent-workload-kind` |
| 6 | platform | `scheduling`, `identity`, `secrets`, `observability`, `limits` | 0-6 | `epic:building-blocks` |
| 7 | edge | `edge` (endpoints, routes, entry-point certificates) | 0-7 | `epic:building-blocks`; certificate port C4: `epic:realization` |
| 8 | services | `services` (engines, offerings, service instances, service bindings, backups, restores) | 0-8 | `epic:building-blocks`, `epic:service-contracts` |
| 9 | composition | `architecture` (architecture, revision, environment, component, link, config, scale setting) | 0-9 | `epic:simulation-and-search` (format and check), `epic:translation` (constructs) |
| 10 | runtimes | `runtime`, `binding` (role or contract to runtime or service, admission) | 0-10 | `epic:runtimes` |
| 11 | translation | `deployments` (translator, source, translation, coverage entry, plan, release, drift) | 0-11 | `epic:translation`, `epic:ingestion` |
| 12 | evaluation | `kpi`, `experiment` | 0-12 | `epic:kpis`, `epic:simulation-and-search` |
| 13 | actors | `actors` | 0-13 | `epic:building-blocks` |

Outside the blocks: the in-memory runtime (`epic:memory-runtime`), the port model and adapters
(`epic:realization`), the studio (`epic:studio`). They read the blocks; no block names them.

Where the blocks of layers 2-13 come from in weft: `boundary.md` § Domains. Against weft's layers
(`weft:docs/layers.md:51-60`): protocols and contracts are new at the bottom; `shared` sits in
layer 0 beside the protocols; tenancy is replaced by `scope`; endpoints and routes leave
`formations` for `edge`; the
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

### Decision D6: who owns the store contracts (default A)

- **A. cloudspec owns them (default).** cloudspec knows agenticspec only as a deployment artifact
  (`boundary.md` § Roles), so the contracts are cloudspec's, and `story:translate-in-agenticspec`
  maps each store kind and the event channel onto them by the tables above. agenticspec keeps its
  block; a change of a store kind there is a change of the translator's table here.
- B. agenticspec owns them and cloudspec reads its `store` block. cloudspec would then know
  agenticspec as more than a deployment artifact.
- C. Each keeps its own, and both keep a mapping table. Two copies with no way to say which one is
  in force.

A is reversible: the contracts are blocks in `blocks/1-contracts/`, and the mapping lives in one
translator.

### Contract needs

The owner's rule, 2026-11-28 about 03:33 CET (relayed by the host operator): a part that needs a
key-value store, a queue, pub/sub or another managed service becomes in cloudspec a need for that
contract. The need starts unmapped and stays at the specification level ("I need a key-value
store; this engine no, that one yes"). Translation never turns it into an engine. Which engine
serves it is configuration of the runtime: a binding. A runtime may hold several engines per
contract. In tests the in-memory runtime binds it to memory.

A **contract need** is declared by a part and names one contract of this layer. It carries:

| field | what | example |
|---|---|---|
| contract | the contract needed, by block name | `key_value_store` |
| engines required | engine names of which the binding must pick one; empty means any | `[valkey]` |
| engines refused | engine names the binding must not pick | `[memcached]` |
| floor | the lowest value the part accepts for each guarantee the contract declares (durability, consistency, ordering, delivery, retention); a guarantee left out has no floor | `{durability: zone, consistency: strong}` |

- The value type is the block `contract_need` (layer 1); it names the contracts of its own layer
  and comes after them in the layer's order. Engines are named by value, never by reference: an
  engine is an entity of layer 8, and layer 1 names nothing above it.
- Each contract declares its guarantee values in order, weakest first (durability `none`,
  `instance`, `zone`, `region`; consistency `eventual`, `strong`; delivery `at_most_once`,
  `at_least_once`; order `none`, `per_key`, `total`; a retention by its duration), so a floor is
  met when the bound value is the same or later in that order. A floor that names a guarantee its
  contract does not declare, or a value outside the contract's list, is refused by name.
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

## 2-13

- **2 infrastructure**: where things run. Placements, zones, node pools, nodes, priority classes,
  resource classes and devices, the topology of nodes. A placement names no product.
- **3 scope**: the ownership and isolation boundary (D1 A). Every owned entity above carries
  `scope_id`.
- **4 resources**: volumes, snapshots, filesystems, buckets, artifacts by digest.
- **5 workloads**: a workload on three axes (package, shape, claims), its instances, services,
  jobs, schedules, sessions; the kind `agent` (`boundary.md` § Agents); what an instance holds
  (`claims`). A workload's image is a contract need on `container_registry` plus a digest.
- **6 platform**: placing instances on nodes and scaling (`scheduling`), workload identity,
  secrets, logs, metrics and alerts, and the limits a workload or an endpoint consumes.
- **7 edge**: endpoints and routes, each on a listener of a protocol block, and the certificates of
  public entry points. An ingress of an architecture is an endpoint on its border.
- **8 services**: managed services by name. An offering or a service instance names the
  contracts it fulfils, the guarantees it meets per contract and its engine; a service binding
  gives a workload access to it.
- **9 composition**: the architecture as data; the block behind the composed documents of
  `architectures/` (§ Layout). A part whose block is a contract is a contract need.
- **10 runtimes**: the runtimes, the roles and workload ports each serves, and the engines it can
  bind per contract (`epic:runtimes`); per deployment, the binding of each role, workload port and
  contract need to a runtime, service or engine; admission (§ Contract needs).
- **11 translation**: translators, sources, translations and their coverage, plans, releases,
  drift (`epic:translation`, `epic:ingestion`). A translator keeps every contract need, its
  constraints and its floor unchanged.
- **12 evaluation**: KPI measurements and experiments.
- **13 actors**: cloudspec's actor set.

## Layout

The layout is the one orgspec and agenticspec share, so metaspec reads cloudspec as a pack with no
work on either side (`vision.md` § 15).

- `blocks/system.yaml`, `blocks/ess-inputs.yaml`, `blocks/<N>-<layer>/<block>.yaml`: the system
  `cloud`, one domain per block, the layer in the directory name, dependencies downward only.
  `blocks/components.yaml`: components and bindings. `blocks/scenarios/<block>/`: hand-written
  scenarios.
- `kpis/catalogue.yaml`, format `cloudspec-kpis/1`: one row per KPI with `id` (qualified,
  `cloud.<name>`), `block`, `measures` (the measure kind), `over`, `unit`, `summary`, `how`,
  `direction`, `gate` (bool), `reads` (events of the blocks), `status` (`planned`, `simulated`,
  `observed`, `both`).
- `architectures/<name>.yaml`, format `cloudspec-architecture/1`: composed documents.
  - `parts`: a map from a name to `{block, ...fields}`;
  - `links`: a list of `{from, to, carries, ...fields}`; `carries` names a protocol (a link a
    client opens to an endpoint) or a contract operation (`store.put`, `queue.enqueue`,
    `pubsub.publish`);
  - a part whose `block` is a contract is a contract need, with the fields `engines`
    (`{required, refused}`) and `floor` (§ Contract needs);
  - `border`: the names of the parts that face outside (the ingresses and the external
    dependencies);
  - containment: `in: <part>` places a part inside another (a component in a zone, a scope or a
    node pool); `per: <part>` makes one copy per instance of another part (a store per agent);
  - a value a search may change is written `{value, vary}`.
- `architectures/broken/<rule_id>.yaml`: one architecture per rule, valid except for that rule and
  refused for it alone.
- The checker: `cloudspec check --json <architecture>...` prints a JSON array, one object per
  file: `file`, `architecture`, `parts`, `links`, `valid`, `violations` (each `{rule, gate,
  message, subject}`; `subject` is a part name, or a link written `from->to:carries`), and `kpis`,
  the count per rule. An unreadable file gives `{file, valid: false, error}`. Exit 0 when valid, 1
  when a gate counts a violation. Reference: `orgspec check --json`.
- Unknown: whether metaspec's manifest declares two containment fields (`in` and `per`) for one
  document class; orgspec uses `in` and agenticspec `per`.
