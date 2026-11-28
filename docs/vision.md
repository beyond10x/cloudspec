# Vision: capabilities, what exists, what is missing

Status: draft, 2026-11-28. Citations as in [`boundary.md`](boundary.md) (`weft:`, `ess:`,
`substrate:`, `agenticspec:`, `platform-ports:`). "Exists" names a file or a command that does it
today, in any repository; "Missing" is what cloudspec has to add.

cloudspec is the specification level for infrastructure and cloud architectures, as agenticspec
is for agent sessions. weft is the first product built on it: one cloud architecture, deployed to a
target such as AWS, that runs a multi-tenant service where operators run the cloud and tenants
deploy their workloads.

## 1. Layered building blocks

A block is a contract: the commands it accepts, the events it emits, the views it serves.
Blocks sit in layers and name only lower layers.

- Exists: weft's 23 domains in 10 layers (`weft:ess/ess-inputs.yaml:6-28`,
  `weft:docs/layers.md:51-60`), held by `weft:tools/check-layers.sh` (`task layers`). agenticspec's
  blocks in 11 layers with the same check (`agenticspec:blocks/ess-inputs.yaml`,
  `agenticspec:AGENTS.md` § Building blocks).
- Missing: the ESS system `cloud` in `blocks/`; the tenancy cut (`boundary.md` § Coupling, D1);
  a way for weft to load the blocks (`boundary.md` § ESS, E1-E3, D2).

## 2. KPIs everywhere

Each block and each component has KPIs with a unit and a direction: the throughput of a queue, the
failure rate of an endpoint, the p99 latency of a route, the cost of a node pool, the time a
release takes. The same definition scores a simulated run and an observed one.

- Exists: weft-sim's KPIs (`weft:tools/sim/src/simulate.rs:272-300`): double placements, quota
  breaches, cross-tenant reach, duplicate effects, convergence, messages, link crossings,
  unrouted messages. weft's `ratchet/1` plan holds simulator, repository and docs KPIs
  (`weft:quality/ratchet.yaml`, 331 lines). agenticspec's per-block catalogue, format
  `agenticspec-kpis/1` (`agenticspec:kpis/README.md`).
- Missing: `kpis/catalogue.yaml` per block; KPIs of rate, latency, failure and cost (weft-sim
  counts messages, `simulate.rs:1395-1444`, and has no time per request); the same KPI computed
  from observed telemetry (`observability` block) and from a simulation.

## 3. Actors

Who uses an architecture and who runs it: the operator, the clients that generate load, the
system actors that run blocks (scheduler, node agent, controllers, gateway).

- Exists: weft's 16 actors with their commands (`weft:ess/9-actors/actors.yaml:41-966`).
- Missing: cloudspec's own actor set (`boundary.md` row 23); load-generating clients as actors a
  profile drives.

## 4. Create an architecture

"Create this architecture": an architecture document names its blocks, their sizes and their
links, and is checked against the blocks before anything is built.

- Exists: weft's formations, topology as rows frozen into revisions
  (`weft:ess/4-applications/formations.yaml:5-11`). agenticspec's architecture documents and
  `agenticspec sim check <architecture.yaml>` (`agenticspec:README.md` § Use).
- Missing: an architecture format of cloudspec, its check, and weft's own architecture written in
  it as the first example.

## 5. The best architecture for a use case

"What is the best architecture for this use case": a use case (load, data, SLOs, budget) and a
search over the choices an architecture leaves open (managed or self-hosted, sizes, replicas,
zones), scored by KPIs, with hill climbing.

- Exists: `weft-sim simulate` with a search over an experiment's mutation points, modes
  `exhaustive` and `fit` (`weft:tools/sim/src/experiment.rs:233-234`), and `weft-sim replay` of
  one search point (`weft:tools/sim/src/main.rs`, usage). Mutations are variables, variable sets
  and faults; "spec variants come later" (`weft:tools/sim/src/simulate.rs:2068`). agenticspec's
  experiments with weights and gates (`agenticspec:experiments/reviewer-tuning.yaml`).
- Missing: a use-case input; mutation points over block choices; an objective over the KPI
  catalogue.

## 6. Ingest a live Kubernetes cluster

Read a running cluster and derive its architecture: entry points (ingresses, gateways, load
balancers), every service, workload and job, databases, hosted and managed services, and what lies
outside the cluster.

- Exists: `ess import kubernetes --context <ctx> --observation-out <file> --out <ir>`, a sanitized
  scan of 17 kinds into `infra-ir/3`; `ess infra infra diagnose | graph | diff`
  (`boundary.md` § ESS). weft's per-kind map of Kubernetes objects for Helm translation,
  `weft.deployments.KubernetesKind` (`weft:ess/6-delivery/deployments.yaml:6-8`, `:117`).
- Missing: lifting `infra-ir` into an architecture of blocks (namespaces to scopes, workloads,
  services and ingresses to endpoints and routes, claims to volumes, jobs and cronjobs to jobs and
  schedules, autoscalers to scale settings); classifying a workload as a hosted database or queue;
  managed services and outside dependencies, which `infra-ir` does not observe (E4).

## 7. Simulate load tests

Drive an architecture with a load profile (requests per second over a day, bursts, a login wave at
08:00) and faults (a node lost, a zone down, a slow disk), and read the KPIs.

- Exists: weft-sim traffic between running instances and faults, on the interpreted ESS model
  (`weft:sim/experiments/*.yaml`, 6 experiments; `weft:tools/sim/src/simulate.rs:1395-1444`).
  agenticspec's behaviour profiles with distributions (`agenticspec:profiles/coding.yaml`). ESS's
  infrastructure simulation evaluates expectations against a snapshot and is not a load model (E6).
- Missing: a request-level model per block (service time, queueing, saturation, error rates,
  retries) and profiles that carry it; the link from a simulated KPI to the same KPI observed.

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

Given an architecture and a configuration, extract the ports a target must serve, and deploy to a
runtime (plain Kubernetes, substrate) or to a vendor's managed services.

- Exists: weft's platform-ports design: 7 node-layer and 9 cloud-layer ports, rules every port
  follows, adapters per placement (`platform-ports:51-73`, `:86-116`, `:448-472`); weft's lowering
  per placement (`weft:docs/domain-sketch.md:711-718`). substrate's host driver and Kubernetes
  namespace driver (`substrate:README.md:3-8`). ESS's realization, runtime, Helm projection and
  binding verification (`boundary.md` § ESS).
- Missing: ports declared in the specification (E7-E10); a command that reads an architecture and
  a configuration and lists the ports and operations it needs; adapters per target.

## 11. weft as the first product

- Exists: weft (`weft:README.md`, `weft:docs/implementation.md`).
- Missing: weft built from cloudspec's blocks plus its product domains (`boundary.md`
  § weft after the cut).
