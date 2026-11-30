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


## The stack

| # | layer | blocks | may depend on | epic |
|---|---|---|---|---|
| 0 | protocols | `shared`, `tcp`, `udp`, `http`, `grpc`, `websocket`, `sip`, `rtp`, `media_bridge`, `media_session` | layer 0 only | `epic:protocols` |
| 1 | contracts | the packs of `contracts/`: `core` (`record_store`, `key_value_store`, `artifact_store`, `container_registry`, `package_registry`, `semantic_store`, `graph_store`, `queue`, `pubsub`, `stream`, `model_endpoint`, `sip_registrar`, `sip_outbound_proxy`, `cluster_api`, `ess_runtime`, `log_store`, `metric_store`, `trace_store`); `ci` (`job_runner`, `compile_cache`, `artifact_cache`, `build_pool`, `source_repository`, `change_review`, `mirror`) | 0-1 | `epic:service-contracts` |
| 2 | infrastructure | `infrastructure` (placement, zones, node pools, nodes, priority classes), `inventory`, `topology` | 0-2 | `epic:building-blocks`; placements: `epic:realization` |
| 3 | scope | `scope` (D1 A) | 0-3 | `epic:building-blocks` |
| 4 | resources | `resources` (volumes, snapshots, filesystems, buckets), `artifacts` | 0-4 | `epic:building-blocks` |
| 5 | workloads | `workloads` (with the kinds `agent` and `ess_system` and the workload ports), `claims` | 0-5 | `epic:building-blocks`, `story:agent-workload-kind`, `story:workload-ports`, `story:ess-system-workload` |
| 6 | platform | `scheduling`, `identity`, `secrets`, `providers` (activated at run time with a secret; what they contribute lies above), `observability`, `limits` | 0-6 | `epic:building-blocks` |
| 7 | edge | `edge` (endpoints, entry-point certificates) | 0-7 | `epic:building-blocks`; certificate port C4: `epic:realization` |
| 8 | services | `services` (engines, offerings, offerings a provider hosts, service instances, service bindings, backups, restores), `credentials` (the credential pool: members by secret name, sessions bound by an ordered pick), `builds` (the build pool: tokens as a counter, jobs admitted first in, first out, killed at their deadline) | 0-8 | `epic:building-blocks`, `epic:service-contracts` |
| 9 | composition | `architecture` (architecture, revision, environment, component, link, config, scale setting, route, component workload, group, tier) | 0-9 | `epic:simulation-and-search` (format and check), `epic:translation` (constructs) |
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

## Pages

The format is one page per layer or group of layers and one page per topic beside them. A
citation `docs/layers.md § <section>` names a section of one of these pages; each is listed here.
The site's section "Building blocks" adds one generated page per layer with every block of
`blocks/` and the contracts of `contracts/`: entities, lifecycles, commands, events and kinds.

The bottom of the stack:

- [0. Protocols](layers/protocols.md): what a protocol block declares, its listener;
  [Media sessions](layers/protocols.md#media-sessions).
- [1. Contracts of managed services](layers/contracts.md):
  [Stores, one contract per store kind](layers/contracts.md#stores-one-contract-per-store-kind),
  [Container registry](layers/contracts.md#container-registry),
  [Image build](layers/contracts.md#image-build),
  [Queue and pub/sub](layers/contracts.md#queue-and-pubsub),
  [SIP services](layers/contracts.md#sip-services),
  [Stream and model endpoint](layers/contracts.md#stream-and-model-endpoint),
  [Log, metric and trace stores](layers/contracts.md#log-metric-and-trace-stores),
  [Build pool](layers/contracts.md#build-pool),
  [Source, review and mirror](layers/contracts.md#source-review-and-mirror),
  [Cluster API](layers/contracts.md#cluster-api),
  [Decision D6](layers/contracts.md#decision-d6-who-owns-the-store-contracts-default-a),
  [Contract needs](layers/contracts.md#contract-needs),
  [Contract documents and packs](layers/contracts.md#contract-documents-and-packs),
  [Hosted contracts against their domain](layers/contracts.md#hosted-contracts-against-their-domain).

Where things run:

- [2-3. Infrastructure and scope](layers/infrastructure.md):
  [Node requirements](layers/infrastructure.md#node-requirements),
  [Node pools](layers/infrastructure.md#node-pools),
  [Scope placement](layers/infrastructure.md#scope-placement).
- [4. Resources](layers/resources.md):
  [Volumes of a workload](layers/resources.md#volumes-of-a-workload).

Workloads:

- [5. Workloads](layers/workloads.md):
  [One workload per identity](layers/workloads.md#one-workload-per-identity),
  [Container workloads](layers/workloads.md#container-workloads),
  [Image by digest](layers/workloads.md#image-by-digest),
  [Agent package](layers/workloads.md#agent-package), [Checks](layers/workloads.md#checks),
  [Published ports](layers/workloads.md#published-ports),
  [Environment, arguments and secret files](layers/workloads.md#environment-arguments-and-secret-files),
  [Service shapes](layers/workloads.md#service-shapes),
  [Scratch directories](layers/workloads.md#scratch-directories), [Devices](layers/workloads.md#devices).
- [5. Workload ports](layers/workload-ports.md): [In-kinds](layers/workload-ports.md#in-kinds),
  [Out-kinds](layers/workload-ports.md#out-kinds), [Metric ports](layers/workload-ports.md#metric-ports),
  [Links and bindings](layers/workload-ports.md#links-and-bindings),
  [Ports of an agenticspec unit](layers/workload-ports.md#ports-of-an-agenticspec-unit),
  [Rules, each refused by name](layers/workload-ports.md#rules-each-refused-by-name),
  [Frontends](layers/workload-ports.md#frontends) with
  [The files lowering](layers/workload-ports.md#the-files-lowering),
  [ESS systems](layers/workload-ports.md#ess-systems),
  [Model routes](layers/workload-ports.md#model-routes).
- [6. Platform](layers/platform.md): [Limits](layers/platform.md#limits),
  [Spread](layers/platform.md#spread), [Scale refusal](layers/platform.md#scale-refusal),
  [Providers](layers/platform.md#providers).

Reaching the parts:

- [7. Edge and ingress](layers/edge.md): [Media below HTTP](layers/edge.md#media-below-http),
  [Ports below HTTP](layers/edge.md#ports-below-http),
  [Endpoints below HTTP](layers/edge.md#endpoints-below-http),
  [Endpoints at a node's address](layers/edge.md#endpoints-at-a-nodes-address),
  [An endpoint's host](layers/edge.md#an-endpoints-host),
  [Host network](layers/edge.md#host-network).
- [8. Services](layers/services.md): managed services by name;
  [Credential pool](layers/services.md#credential-pool),
  [Reading the pool](layers/services.md#reading-the-pool), [Build pool](layers/services.md#build-pool),
  [Models](layers/services.md#models).

The composition and above:

- [9. Composition, groups and journeys](layers/composition.md): [Groups](layers/composition.md#groups),
  [Groups that provide a contract](layers/composition.md#groups-that-provide-a-contract),
  [Addresses of contract ports](layers/composition.md#addresses-of-contract-ports),
  [Tiers](layers/composition.md#tiers),
  [Journeys and single points of failure](layers/composition.md#journeys-and-single-points-of-failure),
  [Telemetry](layers/composition.md#telemetry).
- [Layout](layers/layout.md): the files of a pack, the fields of an architecture, the check's
  answer, the coverage report, the manifest check.
- [10. Runtimes and bindings](layers/runtimes.md):
  [Bindings in the check](layers/runtimes.md#bindings-in-the-check),
  [Programs per target](layers/runtimes.md#programs-per-target),
  [ESS systems on Kubernetes](layers/runtimes.md#ess-systems-on-kubernetes),
  [Durable state](layers/runtimes.md#durable-state) of an ESS runtime.
- [11. Translation](layers/translation.md):
  [11. Weft submission](layers/translation.md#11-weft-submission), the document `generate weft`
  writes.
- [12. Evaluation](layers/evaluation.md):
  [Load profiles and service figures](layers/evaluation.md#load-profiles-and-service-figures),
  [Service figures](layers/evaluation.md#service-figures),
  [Load profiles](layers/evaluation.md#load-profiles), [KPIs](layers/evaluation.md#kpis),
  [Simulate](layers/evaluation.md#simulate).
- [Measured KPIs](layers/measured.md): the KPI binding, the measured snapshot, the tolerance file
  and the answer of `compare`; [Where the files lie](layers/measured.md#where-the-files-lie),
  [The window](layers/measured.md#the-window), [Figures](layers/measured.md#figures).
- [13. Actors](layers/actors.md): cloudspec's actor set.

Sources, targets and outputs:

- [Hosts](layers/hosts.md): [Process workloads](layers/hosts.md#process-workloads),
  [Programs](layers/hosts.md#programs), [A local model runtime](layers/hosts.md#a-local-model-runtime),
  [Host directories](layers/hosts.md#host-directories),
  [Paths of the deploying user](layers/hosts.md#paths-of-the-deploying-user),
  [Socket ports](layers/hosts.md#socket-ports), [Data links](layers/hosts.md#data-links),
  [Scope parity](layers/hosts.md#scope-parity), [systemd units](layers/hosts.md#systemd-units).
- [Rendered Kubernetes manifests](layers/kubernetes-manifests.md): what `translate kubernetes`
  reads; [The kinds table](layers/kubernetes-manifests.md#the-kinds-table),
  [The order of the written files](layers/kubernetes-manifests.md#the-order-of-the-written-files).
- [Rendering by layer](layers/rendering.md): the page `render html` draws.
- [Derived runtime ports](layers/runtime-ports.md): the ports a runtime must serve for an
  architecture, derived from the format table, and the ports each generate target serves;
  [Level steps](layers/runtime-ports.md#level-steps), the rules a runtime runs on every matching
  row, and the 64-round stop of the ESS interpreter.
