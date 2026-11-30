# Vision: capabilities, what exists, what is missing

Status: draft, 2026-11-28. Citations as in [`boundary.md`](boundary.md) (`weft:`, `ess:`,
`agenticspec:`); `platform-ports.md:<line>` is this repository's
[`platform-ports.md`](platform-ports.md). "Exists" names a file or a command that does it today, in
any repository; "Missing" is what cloudspec has to add.

cloudspec is the specification level for infrastructure and cloud architectures, and their
intermediate representation: cloudspec is to infrastructure what codespec is to code. Every
source translates into a cloudspec specification, every target is generated out of one (§ 12),
and an in-memory runtime runs any of them in one process (§ 13). A source is a deployment
artifact (a Docker Compose file, a Helm chart, Kubernetes manifests, an ESS system, an agenticspec
deployment bundle), and cloudspec knows it only as such.

weft is the runtime that realizes a cloudspec specification on a placement through ports and
adapters. The enterprise multi-tenant cloud, where operators run the cloud and tenants deploy their
workloads, is one example specification weft runs; its product layers (tenancy, access, catalog,
metering, consoles) are that example's, not weft's core (`boundary.md` § Roles).

## 1. Layered building blocks

A block is a contract: the commands it accepts, the events it emits, the views it serves.
Blocks sit in layers and name only lower layers.

- Exists: weft's 23 domains in 10 layers (`weft:ess/ess-inputs.yaml:6-28`,
  `weft:docs/layers.md:51-60`), held by `weft:tools/check-layers.sh` (`task layers`). agenticspec's
  blocks in 11 layers with the same check (`agenticspec:blocks/ess-inputs.yaml`,
  `agenticspec:AGENTS.md` § Building blocks).
- Exists in cloudspec: the ESS system `cloud` in `blocks/`, layers 0, 2-9, 11 and 13; the
  contracts of managed services in the packs of `contracts/`, each with operations, guarantees
  and KPIs; the tenancy cut (`blocks/3-scope/scope.yaml`, D1 A); the renamed copy weft loads
  (`scripts/vendor.sh`, D2 A).
- Missing: the protocol blocks of layer 0 (http, grpc, tcp, udp, websocket, sip;
  `blocks/0-protocols/` holds `shared` alone) and the blocks of layers 10 (runtimes) and 12
  (evaluation) of [`layers.md`](layers.md); weft loading the blocks without a renamed copy, which
  waits on ESS (`boundary.md` § ESS, E1-E3).

## 2. KPIs everywhere

Each block and each component has KPIs with a unit and a direction: the throughput of a queue, the
failure rate of an endpoint, the p99 latency of a route, the cost of a node pool, the time a
release takes. The same definition scores a simulated run and an observed one.

- Exists: weft-sim's KPIs (`weft:tools/sim/src/simulate.rs:272-300`): double placements, quota
  breaches, cross-tenant reach, duplicate effects, convergence, messages, link crossings,
  unrouted messages. weft's `ratchet/1` plan holds simulator, repository and docs KPIs
  (`weft:quality/ratchet.yaml`, 331 lines). agenticspec's per-block catalogue, format
  `agenticspec-kpis/1` (`agenticspec:kpis/README.md`).
- Exists in cloudspec: `kpis/catalogue.yaml` with KPIs of rate, latency, failure and saturation,
  planned for the load model (§ 7).
- Exists in cloudspec: the `cloud.*` KPIs computed by `cloudspec simulate` (`status: simulated`
  in `kpis/catalogue.yaml`); a measured snapshot of the same KPIs compared with a simulated run,
  `cloudspec compare` ([`layers/measured.md`](layers/measured.md)).
- Missing: KPIs of cost (no row of `kpis/catalogue.yaml` measures one).

## 3. Actors

Who uses an architecture and who runs it: the operator, the clients that generate load, the
system actors that run blocks (scheduler, node agent, controllers, gateway).

- Exists: weft's 16 actors with their commands (`weft:ess/9-actors/actors.yaml:41-966`).
- Exists in cloudspec: its own actor set (`blocks/13-actors/actors.yaml`, `boundary.md` row 23);
  a journey from an actor part, driven by a load profile (`architectures/journeys.yaml`,
  `layers/composition.md` § Journeys and single points of failure).

## 4. Create an architecture

"Create this architecture": an architecture document names its blocks, their sizes and their
links, and is checked against the blocks before anything is built.

- Exists: weft's formations, topology as rows frozen into revisions
  (`weft:ess/4-applications/formations.yaml:5-11`). agenticspec's architecture documents and
  `agenticspec sim check <architecture.yaml>` (`agenticspec:README.md` § Use).
- Exists in cloudspec: the format `cloudspec-architecture/2`, `cloudspec check`, and the
  hand-written examples of `architectures/`.
- Missing: the multi-tenant cloud weft runs written in the format.

## 5. The best architecture for a use case

"What is the best architecture for this use case": a use case (load, data, SLOs, budget) and a
search over the choices an architecture leaves open (managed or self-hosted, sizes, replicas,
zones), scored by KPIs, with hill climbing.

- Exists: `weft-sim simulate` with a search over an experiment's mutation points, modes
  `exhaustive` and `fit` (`weft:tools/sim/src/experiment.rs:233-234`), and `weft-sim replay` of
  one search point (`weft:tools/sim/src/main.rs`, usage). Mutations are variables, variable sets
  and faults; "spec variants come later" (`weft:tools/sim/src/simulate.rs:2068`). agenticspec's
  experiments with weights and gates (`agenticspec:experiments/reviewer-tuning.yaml`).
- Exists in cloudspec: a value a search may change, `{value, vary}`, at any depth of a part or a
  link, a part's `kind` too, which the check judges by its `value`
  ([`layers/layout.md`](layers/layout.md), `crates/cloudspec/src/marked.rs:1-12`); many
  architectures under one profile in one call, `cloudspec simulate --batch`.
- Missing: a use-case input; an objective over the KPI catalogue.

## 6. Ingest a live Kubernetes cluster

Read a running cluster and derive its architecture: entry points (ingresses, gateways, load
balancers), every service, workload and job, databases, hosted and managed services, and what lies
outside the cluster.

- Exists: `ess import kubernetes --context <ctx> --observation-out <file> --out <ir>`, a sanitized
  scan of 17 kinds into `infra-ir/3`; `ess infra infra diagnose | graph | diff`
  (`boundary.md` § ESS). weft's per-kind map of Kubernetes objects for Helm translation,
  `weft.deployments.KubernetesKind` (`weft:ess/6-delivery/deployments.yaml:6-8`, `:117`).
- Exists in cloudspec: `cloudspec translate kubernetes`, rendered manifests to an architecture
  (namespaces to scopes, workloads, services, ingresses to the border, claims to volumes, jobs and
  cronjobs to job and schedule shapes; `translation/kubernetes-kinds.yaml`).
- Missing: reading a live cluster or `infra-ir` rather than rendered manifests; autoscalers to
  scale settings (`HorizontalPodAutoscaler` is no row of the kinds table, so foreign); classifying
  a workload as a hosted database or queue; managed services and outside dependencies, which
  `infra-ir` does not observe (E4).

## 7. Simulate load tests

Drive an architecture with a load profile (requests per second over a day, bursts, a login wave at
08:00) and faults (a node lost, a zone down, a slow disk), and read the KPIs.

- Exists: weft-sim traffic between running instances and faults, on the interpreted ESS model
  (`weft:sim/experiments/*.yaml`, 6 experiments; `weft:tools/sim/src/simulate.rs:1395-1444`).
  agenticspec's behaviour profiles with distributions (`agenticspec:profiles/coding.yaml`). ESS's
  infrastructure simulation evaluates expectations against a snapshot and is not a load model (E6).
  The inputs of a request-level model, checked by `cloudspec check --load`: the load profile
  `cloudspec-load/1` (arrivals per journey, run length, payloads), service figures per part and
  their defaults per block kind in `translation/block-service.yaml` (`layers.md` § Load profiles
  and service figures). The request-level model that runs a profile, `cloudspec simulate`: a
  seeded discrete-event run, each part a queue, a failed call following its link's `on_failure`
  (`layers.md` § Simulate).
  Many architectures under one profile in one call, `cloudspec simulate --batch`; a simulated KPI
  compared with the same KPI measured, `cloudspec compare`.
- Missing: faults in a load run (a node lost, a zone down, a slow disk).

## 8. Remodel an existing environment

Ingest, change the architecture, see the difference, and get the changes a target applies.

- Exists: `infra-spec/1` expectations and `ess generate project kubernetes` (patches, objects,
  obligations; never applied), `ess infra infra diff` with 16 change kinds (`boundary.md` § ESS).
  weft's `Drift` and `Plan` (`weft:ess/6-delivery/deployments.yaml:502`, `:730`). agenticspec's
  patch and patch application of an architecture (`agenticspec:AGENTS.md` § agenticstudio nouns).
- Missing: a diff and a patch over architecture documents; projection from a changed architecture
  back to the target's objects.

## 9. Studio

Explore architectures, run evaluations and searches, and watch a simulation.

- Exists: `weft-sim explore|simulate --serve` serves a live page (`weft:tools/sim/src/serve.rs`,
  `page.html`). agenticspec's studio as its own ESS system (drafts, sessions, evaluations;
  `agenticspec:studio/system.yaml`) and its UI (`agenticspec:ui/`).
- Missing: cloudspec's studio system and app.

## 10. Realization: ports and targets

Given an architecture and a configuration, extract the ports a runtime must serve. weft serves
them with an adapter per port and placement (local, hosts, aws, kubernetes, memory); a runtime
serves the node layer on a host. Files for other orchestrators come from the generators of § 12.

- Exists: the platform-ports design, moved from weft: 7 node-layer and 9 cloud-layer ports, rules
  every port follows, adapters per placement (`platform-ports.md:61-82`, `:91-120`, `:450-477`);
  weft's lowering per placement (`weft:docs/domain-sketch.md:711-718`). ESS's realization,
  runtime, Helm projection and binding verification (`boundary.md` § ESS).
- Exists in cloudspec: the runtime ports each construct of the format needs
  (`crates/cloudspec/format/ports.yaml`), and `cloudspec ports [--binding <file>]`, which lists
  the ports an architecture needs ([`layers/runtime-ports.md`](layers/runtime-ports.md)).
- Missing: ports declared in the ESS specification itself (E7-E10); adapters per target.

## 11. weft: the runtime, and its first example

- Exists: weft (`weft:README.md`, `weft:docs/implementation.md`), its specification still holding
  the runtime and the multi-tenant example in one system.
- Missing: weft as the runtime of cloudspec specifications, and the multi-tenant cloud as an
  example specification it runs, built from cloudspec's blocks plus the example's product domains
  (`boundary.md` § weft after the cut).

## 12. Translation in and out

cloudspec is the intermediate representation: inbound translators read a source into a cloudspec
specification, outbound generators write a target from one.

- Inbound: Helm chart, Kubernetes manifests, a live cluster, Docker Compose, an ESS system,
  `agenticspec-deployment/1`. Each lands in the same format, cloudspec's own, with its
  provenance (source format, digest, object path) on every object.
- Outbound: Kubernetes manifests, Helm, Nomad job, Amazon ECS task definitions, Docker Compose,
  systemd units, Terraform, `memory`, weft.
- Every translation is deterministic, keyed by source digest and translator version, writes a
  coverage report (mapped, mapped with loss, refused), keeps what it cannot express verbatim as a
  `foreign` element listed as a refusal, and grants nothing the source does not declare.
- A translation counts when the source and the generated target pass the same check: the same
  seeded simulation on the in-memory runtime gives the same KPIs within stated tolerances, and the
  same structural facts hold (entry points, links, grants, claims). codespec does the same for
  code: the original and every output print the same bytes on the same seeded inputs
  (`codespec:README.md`).
- Exists: weft's translator model with coverage reports (`weft:docs/domain-sketch.md:354-366`,
  `weft:ess/6-delivery/deployments.yaml`), specified, not built. ESS's path for Kubernetes only:
  `infra-observation/1` to `infra-ir/1`, projected back with `ess generate project kubernetes`
  (ESS's local cluster example, its README lines 3, 13 and 137).
- Exists in cloudspec: the architecture format (§ 4); `translate agenticspec` and `translate
  kubernetes` (a Helm chart rendered first); `generate kubernetes`, `generate systemd` and
  `generate weft`, each with its coverage report ([`cli.md`](cli.md)).
- Missing: the translators of Docker Compose, an ESS system and a live cluster; the generators of
  Helm, Nomad, Amazon ECS, Docker Compose, Terraform and `memory`; the equivalence check.

## 13. In-memory runtime

One process runs any cloudspec architecture, deterministic under a seed: each component a
behavioural model (a queue with capacity and throughput, an endpoint with latency and failure rate,
a store, a job, an agent workload), each port served in memory (machines, exec, edge, objects,
secrets). It is the engine of § 5 and § 7, the reference runtime of the equivalence check (§ 12),
the live backend of the studio (§ 9) and the `memory` target.

- Exists: `weft-sim simulate` on the interpreted model with invariants after every step
  (`weft:tools/sim/src/simulate.rs:1-3`); weft-testkit's in-process control host
  (`weft:product/cloud/crates/weft-testkit/src/in_process.rs:1-4`).
- Exists in cloudspec: a seeded discrete-event run, `cloudspec simulate`, each part a queue with
  the service figures of its block kind (`translation/block-service.yaml`); the explorer and
  simulator of `crates/cloudspec-sim/`.
- Missing: behavioural models per block beyond a queue with service figures; in-memory ports.

## 14. Agents as workloads

An agent (a job, a scheduled job, a persistent service) is a workload kind of cloudspec's own.
Any source that declares agents is translated into it; which runtime serves it is a binding
(`boundary.md` § Agents). How an agent is drawn is not cloudspec's concern.

- Exists: weft's `Agent` package kind (`weft:ess/4-applications/workloads.yaml:35`) and its
  `agent` source kind (`weft:ess/6-delivery/deployments.yaml:26-35`).
- Exists in cloudspec: the workload kind `Agent` (`blocks/5-workloads/workloads.yaml`) and
  `translate agenticspec`, which maps an agent to it (`translation/accepts.yaml`).

## 15. Read by metaspec

metaspec, the app over orgspec, agenticspec and cloudspec, draws and measures a pack by its
layout: the ESS system in `blocks/`, `kpis/catalogue.yaml`, the composed documents with `parts`,
`links` and `border`, the broken documents (one per rule), and the checker's JSON. cloudspec keeps
the layout orgspec and agenticspec share ([`layers/layout.md`](layers/layout.md)), so metaspec reads it
with no work on either side.

- Exists: the layout in orgspec (`blocks/`, `kpis/catalogue.yaml`, `organizations/`,
  `organizations/broken/`, `orgspec check --json`) and in agenticspec (`blocks/`, `kpis/`,
  `architectures/`).
- Exists in cloudspec: `blocks/`, `architectures/<name>.yaml` and
  `architectures/broken/<rule_id>.yaml` (one per rule of the check), `cloudspec check --json`.
- Exists in cloudspec: `kpis/catalogue.yaml` with the six KPIs of the load model, `status:
  planned` (`story:load-profile-format`).
- Missing: the KPIs of the contracts in `kpis/catalogue.yaml` beyond those of `model_endpoint` and
  `package_registry`, the two contracts with rows (`story:kpis-catalogue`).
