# Boundary: cloudspec, weft, ESS and substrate

Status: the spec-level domains of weft at `6798e7d` (`weft@6798e7d:ess/`) moved to `blocks/` as
the ESS system `cloud` on 2026-11-28 (§ Moved), without the run-time records (D7 A). What stays
in weft and the runtime code have not moved. The analysis below cites weft at `89cca7b`.

## Roles

- **cloudspec** is the specification level and the intermediate representation of cloud
  architectures. Every source translates into a cloudspec specification (a Helm chart, Kubernetes
  manifests, a live cluster, a Compose file, an agenticspec deployment, an ESS system), and every
  target is generated out of one (Kubernetes manifests, Helm, a Nomad job, ECS task definitions,
  Compose, systemd units, Terraform, weft). cloudspec is to infrastructure what codespec is to code
  (§ Translation). It also holds the in-memory runtime that runs any cloudspec architecture in one
  process (§ In-memory runtime).
- **weft** is the runtime that realizes a cloudspec specification on a placement (local, hosts,
  aws, kubernetes, later memory) through ports and adapters. It runs only cloudspec
  specifications; it has no translator of its own.
- **The enterprise multi-tenant cloud** is one example specification weft runs, kept in weft's
  repository: a cloud where operators run the cloud and tenants deploy their workloads. Its product
  layers (tenancy, access, catalog of products, metering and prices, CI/CD pipelines, consoles) are
  the example's, not weft's core. In the table below, "stays" means weft's runtime and "example"
  means this example.
- **Sources** are deployment artifacts: a Docker Compose file, a Helm chart, Kubernetes manifests,
  an ESS system, an agenticspec deployment bundle. cloudspec reads each through an inbound
  translator and knows it only as such (§ Translation). An agent is a workload kind of
  cloudspec's own (§ Agents).

Sources, and how they are cited:

- weft: `main` at `89cca7b`, written `weft:<path>:<line>`.
- the port model: [`platform-ports.md`](platform-ports.md) in this repository, written
  `platform-ports.md:<line>`.
- ESS: the `ess 0.99.2` binary (command outputs), and the ESS repository at `6b5808195`
  (`0.97.1-9`), written `ess:<path>:<line>`.
- substrate: the repository at `224e1e5ffd`, written `substrate:<path>:<line>`.
- agenticspec: `main` on 2026-11-28, written `agenticspec:<path>` (prior art only).
- codespec: `README.md` on `main` on 2026-11-28, written `codespec:<path>`.

## Summary

| | count |
|---|---|
| weft domains (`weft:ess/ess-inputs.yaml:6-28`, `weft:ess/system.yaml:11-33`) | 23 |
| go to cloudspec whole | 5 |
| stay in weft's runtime whole | 2 |
| go to the multi-tenant example whole | 3 |
| split | 13 |

- cloudspec takes the blocks a cloud architecture is made of: compute inventory, storage,
  artifacts, workloads, claims, scheduling, identity, secrets, observability, deployment and
  translation, managed services, node topology, entry-point certificates, consumable limits.
- weft's runtime keeps its own control-plane and node-agent records, the state of its edge
  gateway, its components, and the run-time records of the moved domains (D7 A: instances,
  placement decisions, secret deliveries, releases and their steps, drift, alerts, engines and
  offering plans; § Moved).
- The multi-tenant example keeps what makes it a product: tenants and accounts, management API
  access, CI/CD pipelines, tenant clusters, the product marketplace, prices and statements, and the
  tenant actors.
- A clean cut is blocked by tenancy: layer 2 (`accounts`) sits under layers 3 to 8, and 44
  entities that would move carry a relation to `weft.accounts` (§ Coupling).
- ESS cannot load domains from another repository, and a system cannot contain domains of another
  name (§ ESS). Until it can, weft takes the blocks as a vendored, renamed copy with a digest
  check (§ Interim).

## Moved

`blocks/` holds the items § Domains sends to cloudspec, taken from `weft@6798e7d:ess/`. Each
item names its source as `weft@6798e7d:ess/<path>:<line>`; entity names are weft's. The counts
below are after D7 A (§ D7 A: run-time records stay in weft).

| layer | block | entities | from weft | rows of § Domains |
|---|---|---|---|---|
| 0 | `shared` | identifiers and shared value types | `0-foundation/shared.yaml` | 1 |
| 2 | `infrastructure` | 5: `Cloud`, `Zone`, `NodePool`, `Node`, `PriorityClass` | `1-infrastructure/infrastructure.yaml` | 2 |
| 2 | `inventory` | 2 | `1-infrastructure/inventory.yaml` | 3 |
| 2 | `topology` | 3 | `3-resources/cluster.yaml` (moving part) | 8 |
| 3 | `scope` | 1: `Scope` (new) | none | D1 A |
| 4 | `resources` | 4 | `3-resources/resources.yaml` | 6 |
| 4 | `artifacts` | 2 | `3-resources/artifacts.yaml` | 7 |
| 5 | `workloads` | 12 | `4-applications/workloads.yaml` | 10 |
| 5 | `claims` | 2 | `5-runtime/claims.yaml` | 11 |
| 6 | `scheduling` | 3 | `5-runtime/scheduling.yaml` | 12 |
| 6 | `identity` | 4 | `5-runtime/identity.yaml` | 14 |
| 6 | `secrets` | 4 | `5-runtime/secrets.yaml` | 15 |
| 6 | `observability` | 6 | `5-runtime/observability.yaml` | 16 |
| 6 | `limits` | 3 | `8-economy/metering.yaml` (moving part) | 22 |
| 7 | `edge` | 3: `EdgeCertificate`, `Endpoint`, `Route` | `5-runtime/edge.yaml`, `4-applications/formations.yaml` | 18, 9 |
| 8 | `services` | 5 | `7-services/catalog.yaml` (moving part) | 21 |
| 9 | `architecture` | 9 | `4-applications/formations.yaml` (moving part) | 9 |
| 11 | `deployments` | 5 | `6-delivery/deployments.yaml` | 19 |
| 13 | `actors` | 6 actors: `ClusterOperator`, `Translator`, `Instance`, `EdgeGateway`, `ReleaseController`, `Client` | `9-actors/actors.yaml` | 23 |

The entity lists match § Domains. `Cloud` moves without `control_plane` and `access_mode` (row 2,
C3). `blocks/components.yaml` holds the two `StampedAt` conversions of
`weft@6798e7d:ess/components.yaml:64-79` and no component.

Decisions:

- D1 A. `cloud.scope.Scope` replaces `weft.accounts.Account`: `account_id` reads `scope_id`,
  `caller.account_id` reads `caller.scope_id`, and names with `Account` or `Tenant` read `Scope`
  (`ScopeNotClosed`, `ScopeSeparation`). The scheduler's rule reads "instances of different
  isolation scopes never share a kernel"; `PlaceInstance`, which enforced it, stays in weft under
  D7 A. Observability reads per scope. Weft's comments keep the words account and tenant; each
  block's header says they read scope.
- Principal: `PrincipalId` stays as a caller identifier held by value. No block holds a principal
  entity; the relations to `weft.accounts.Principal` (`Box`, `Session`, `DeploymentSource`,
  `Plan`, `Release`) are dropped, and the guards that compare `caller.principal_id` stay.
- Actors: the tenant actors (`TenantOwner`, `AccountAdmin`, `Deployer`, `Viewer`, `Billing`,
  `Automation`) become one `Client` with the attributes `scope_id` and `principal_id`; it may run
  the union of their moved grants. The system actors drop `tenant_id`. `ClusterOperator` runs
  scopes and topologies.
- C2: `Formation.cluster_id` and `SchedulingRequest.cluster_id` are dropped, not turned into a
  pool set; a tenant cluster is the example's.
- Topology: in weft a topology belongs to a tenant cluster and an account. In `blocks/` it belongs
  to a `Cloud`, its groups list the cloud's `NodePool`s, and it has no scope, since layer 2 sits
  below layer 3. `CreateClusterTopology` and `RemoveClusterTopology` read `CreateTopology` and
  `RemoveTopology`.
- Layers: the blocks inherited 78 violations from weft's layering (after D7 A): 70 upward, mostly
  to `architecture` (weft's `formations` sat in layer 4, the composition sits in layer 9), and 8
  that closed a cycle between `infrastructure` and `inventory` in layer 2. All are turned around
  (2026-11-28): node capacity moved to `inventory`, which alone references `infrastructure`;
  routes and the component-to-workload record moved up into `architecture`; below layer 9 a block
  names a formation, environment or component by its workload-identity path. The old and new
  qualified names are in `docs/renames/2026-11-28-layers.json`. `scripts/check-layers.sh` fails on
  any violation; there is no list of accepted ones.
- D2 A: `scripts/vendor.sh <system> <out-dir>` writes the renamed copy (`cloud.<domain>` and
  `wire: cloud` read `<system>`) and `cloud.lock`; `--exclude <path>` leaves a file out (a
  consumer with its own actors or components) and is recorded in the lock.
  `scripts/vendor.sh --check <out-dir>` is the digest check.
- `LoomAgent` reads `Agent`.

Cuts that change behaviour (each names an entity that stays in weft):

| block | cut | weft's item it named |
|---|---|---|
| `scheduling` | `PlaceInstance`: the cluster, cluster pool and tenant inputs and their refusals (no such cluster, other cluster, below or outside the cluster, node in another cluster's pool, node outside dedicated pools, pool differs); error `NodeOutsideCluster` | `weft.cluster.Cluster`, `weft.cluster.ClusterNodePool`, `weft.accounts.Tenant` |
| `scheduling` | `PlaceInstance` node-not-connected; error `NodeNotConnected` | `weft.nodes.NodeSession` |
| `scheduling` | `tenant_id` of `SchedulingRequest`, `PlacementDecision`; `RegisterGang`'s tenant refusal | `weft.accounts.Tenant` |
| `identity` | `IdentityDocument.tenant_id` and its tenant refusal | `weft.accounts.Tenant` |
| `architecture` | `CreateFormation`: no such cluster, cluster deleted, cluster of another scope; error `NoSuchCluster` | `weft.cluster.Cluster` |
| `deployments` | `StartRelease` gate-not-passed; error `GateNotPassed` | `weft.pipelines.DeployGate`, `GateCheck` |
| `edge` | `RemoveEndpoint` refusal while exported; error `ExportsRemain` | `weft.formations.Export` |
| `limits` | `AdmitWork` budget-spent; error `BudgetExhausted` | `weft.metering.Budget` |
| `infrastructure` | `CreateCloud`'s access-mode and replica refusals (`SingleUserOutsideLocal`, `LocalNeedsSingleUser`, `InvalidReplicaCount`, `LocalHasOneReplica`) | `Cloud.access_mode`, `Cloud.control_plane` (C3) |
| `infrastructure` | `NodePool.requested_for`, `CreateNodePool`'s already-requested refusal (`PoolAlreadyRequested`), view `TenantNodePools` | `weft.cluster.ClusterNodePool` |
| `topology` | the caller's account checks and the cluster checks of every command | `weft.accounts.Account`, `weft.cluster.Cluster` |

Not moved: `Export`, `Cluster`, `ClusterNodePool`, the metering and pricing entities, and the other
items § Domains keeps in weft.

### D7 A: run-time records stay in weft

The owner's pick of 2026-11-28, shortly before 05:00 CET (decision D7, option A): cloudspec keeps
what is designed before anything runs (blocks, contracts, needs, the binding format, static
admission, the reference in-memory runtime); weft keeps what exists while it runs (run-time
records, engines, actual bindings, run-time admission).

Trimmed from `blocks/`, with every command, view, event, error, type and grant that existed only
for them:

| block | entities | commands | views |
|---|---|---|---|
| `workloads` | `Instance` | 19: `CreateInstance`, `ScheduleInstance`, the instance lifecycle and its records, `OpenExec`, `RestoreSnapshot`, `StopScopeInstances` | 7 |
| `scheduling` | `PlacementDecision` | 5: `PlaceInstance`, `BindPlacement`, `PreemptPlacement`, `ReleasePlacement`, `RecordPlacementAssigned` | 6 |
| `secrets` | `SecretDelivery` | 1: `DeliverSecret` | 1 |
| `deployments` | `Release`, `ReleaseStep`, `Drift` | 14: `ApplyPlan`, `PlanRollback`, the release, step and drift commands | 5 |
| `observability` | `Alert` | 4: `FireAlert`, `RecordAlertNotification`, `ResolveAlert`, `ResolveDeletedRuleAlerts` | 2 |
| `services` | `Engine`, `OfferingPlan` | 4: `RegisterEngine`, `RetireEngine`, `AddOfferingPlan`, `RetireOfferingPlan` | 2 |
| `actors` | `NodeAgent`, `Scheduler`, `ControlPlane` (actors) | | |

The identifiers `SecretDeliveryId`, `ReleaseStepId`, `DriftId`, `AlertId` and
`PlacementDecisionId` go with them. `InstanceId`, `ReleaseId`, `EngineId` and `OfferingPlanId`
stay in `shared` as values.

What the kept entities and commands lose or change:

- Relation dropped, identifier kept by value: `IdentityDocument`, `LogStream`, `MetricSeries`,
  `SchedulingRequest`, `Box`, `Invocation`, `Snapshot` -> `Instance`; `Plan.live_release` ->
  `Release`; `Offering.engine`, `ServiceInstance.engine` -> `Engine`; `ServiceInstance.plan` ->
  `OfferingPlan`.
- Field dropped: `Plan.rollback_of` (only `PlanRollback` set it; a rollback restores a release).
- Guards cut, because they read a trimmed row: the instance's existence, node, workload, scope
  and liveness in `IssueIdentityDocument`, `OpenLogStream`, `CloseInstanceLogStreams`,
  `RegisterInstanceSeries`, `RetireInstanceMetricSeries`, `SubmitSchedulingRequest`,
  `RecordBoxStarted`, `RecordInvocationStarted`, `RecordReplicaEnded` and `TakeSnapshot`; the
  reservation checks in `DeclareUnschedulable`, `WithdrawSchedulingRequest` and
  `RequestScaleDown`; the engine and plan checks in `PublishOffering`, `SwapOfferingEngine`,
  `MoveServiceInstanceEngine`, `ProvisionServiceInstance` and `ChangeServicePlan`; the
  live-release check in `RecordPlanResult`. The scope checks among them (an instance of another
  scope) leave with the instance; weft's run-time admission keeps them.
- Inputs added where a value came from a trimmed row: `TakeSnapshot` takes `workload_id`, checked
  to exist and to be of the request's scope; `RegisterInstanceSeries` takes `scope_id`;
  `ProvisionServiceInstance` and `ChangeServicePlan` take `durability`.
- `BindGang` and `AbandonGang` no longer move the gang's reservations, and a gang member waits
  when it is unschedulable. No command here moves a single request to placed; weft does when it
  binds a placement. `RecordReplicaEnded` no longer marks the instance counted out.
- 80 commands lost their only actor with `NodeAgent`, `Scheduler` and `ControlPlane` (24 in
  `workloads`, 13 in `observability`, 10 in `scheduling`, 7 in `services`, 5 each in `claims` and
  `inventory`, 4 each in `identity` and `resources`, 3 each in `infrastructure` and `limits`, 1
  each in `architecture` and `artifacts`). They still validate; which actor of a deployment runs
  them is open with the candidates below.

Open under D7: run-time or design-time. Not trimmed; each is decided on its own:

- `workloads.Invocation`: one call of a function; exists only while a request runs.
- `workloads.Wake`: one wake-up of a sleeping service, made by traffic.
- `workloads.Session`: an interactive session a caller opens on a running box.
- `workloads.Snapshot`: taken from a running instance; its artifact may outlive it as design input.
- `scheduling.SchedulingRequest`: made per instance when it is created; the request of a run.
- `scheduling.ScaleRequest`: asked of a node pool when an instance is unschedulable or a node idle.
- `scheduling.Gang`: the members are instances; the gang's shape may be design-time.
- `identity.TokenExchange`: one exchange of a running workload's identity document for a token.
- `identity.IdentityDocument`: issued to one running instance and renewed while it runs.
- `secrets.SecretVersion`: a value written while the cloud runs; the secret's name is design-time.
- `observability.MetricSeries`: registered by a running instance or node.
- `observability.LogStream`: opened per running instance.
- `deployments.Translation`: one run of a translator over a source; its output is design-time.
- `deployments.Plan`: the diff against what runs; its simulation is static admission.
- `services.ServiceInstance`: a provisioned service; its declaration in an architecture is
  design-time.
- `services.Backup`, `services.Restore`: taken and run while the service runs.
- Actors `EdgeGateway`, `ReleaseController`, `Translator`, `Instance`: each acts on records of a
  run; `Translator` also writes design-time formation rows.

## Domains

One row per domain file. "Reason" cites the file's own summary or header. Entities are cited by
the line of their `- name:`.

| # | layer | domain | decision | to cloudspec | stays in weft: runtime, or example | reason |
|---|---|---|---|---|---|---|
| 1 | 0 | `shared` | split | identifiers of the entities that move; value types the moved blocks use | example: `TenantId`, `AccountId`, `PrincipalId` (`weft:ess/0-foundation/shared.yaml:12-20`) and the identifiers of the example's entities; runtime: the identifiers of the runtime's records (rows 13, 17, 18) | the file holds "Identifiers of every entity in weft and the value types more than one domain uses" (`weft:ess/0-foundation/shared.yaml:4-5`), so it follows the entities |
| 2 | 1 | `infrastructure` | split | `Zone` (:96), `NodePool` (:129), `Node` (:202), `PriorityClass` (:283), the target kind `Placement` (:23-25) | runtime: `Cloud.control_plane` (:86), weft's own control plane; example: `Cloud.access_mode` (:82), how the example's users reach it | header: "the cloud's own placement, control plane, nodes, node pools, zones and priority classes" (`weft:ess/1-infrastructure/infrastructure.yaml:1`) |
| 3 | 1 | `inventory` | to cloudspec | `ResourceClass` (:52), `Device` (:95) | none | "No tenant owns anything here" (`weft:ess/1-infrastructure/inventory.yaml:16-18`) |
| 4 | 2 | `accounts` | example | none | example: `Tenant` (:44), `Account` (:95), `Principal` (:129), `RoleBinding` (:165), `Quota` (:219) | tenants, nested accounts, principals, roles, quotas (`weft:ess/2-tenancy/accounts.yaml:1-3`): the example's multi-tenancy |
| 5 | 2 | `access` | example | none | example: `CloudAccess`, `CliLogin`, `ApiToken`, `AuthorizationDecision`, `TrustedIssuer`, `FederationRule`, `FederatedExchange` (:75-453) | "how a user's CLI and a CI script reach the management API" (`weft:ess/2-tenancy/access.yaml:1-2`) |
| 6 | 3 | `resources` | to cloudspec | `Volume` (:48), `VolumeSnapshot` (:107), `Filesystem` (:156), `Bucket` (:204) | the account relation of each (§ Coupling) | "The tenant-owned storage units" (`weft:ess/3-resources/resources.yaml:24-25`): storage blocks; only the owner is weft's |
| 7 | 3 | `artifacts` | to cloudspec | `Artifact` (:43), `Attestation` (:106) | the account relation (§ Coupling) | "Content-addressed, signed blobs ... code bundles, images, formation documents, model weights" (`weft:ess/3-resources/artifacts.yaml:3-5`) |
| 8 | 3 | `cluster` | split | `Topology` (:211), `TopologyGroup` (:247), `TopologyLink` (:313): the structure of nodes (a rack, a zone, a GPU island; `weft:ess/3-resources/cluster.yaml:244-245`) | example: `Cluster` (:86), `ClusterNodePool` (:144): tenant clusters an account creates | "tenant clusters, a first-class resource an account creates, deploys into and deletes" (`weft:ess/3-resources/cluster.yaml:1`) |
| 9 | 4 | `formations` | split | `Formation` (:79), `FormationRevision` (:146), `Environment` (:181), `Component` (:234), `Link` (:261), `Endpoint` (:290), `Route` (:361), `Config` (:392), `ConfigMount` (:413), `ConfigOverride` (:441), `ScaleSetting` (:467): the architecture as data | example: `Export` (:327): an endpoint shared to another account | topology as rows, "frozen into an immutable FormationRevision" (`weft:ess/4-applications/formations.yaml:5-8`); Export moved here from accounts (`weft:docs/layers.md:28-29`) |
| 10 | 4 | `workloads` | split | `Runtime` (:363), `Workload` (:394), `Service` (:725), `Wake` (:820), `Invocation` (:855), `Job` (:931), `Box` (:1009), `Session` (:1100), `Schedule` (:1146), `Trigger` (:1187), `Snapshot` (:1233), `WarmPool` (:1288) | runtime (D7 A): `Instance` (:517); the account and principal relations (§ Coupling) | "The workload of one component on three independent axes (package, shape, claims) ... and every running copy of it" (`weft:ess/4-applications/workloads.yaml:9-11`) |
| 11 | 5 | `claims` | to cloudspec | `Claim` (:73), `Binding` (:166) | the account relation (§ Coupling) | "What a running instance or a component holds" (`weft:ess/5-runtime/claims.yaml:30-31`) |
| 12 | 5 | `scheduling` | split | `SchedulingRequest` (:56), `Gang` (:315), `ScaleRequest` (:362) | runtime (D7 A): `PlacementDecision` (:183) and the placement commands; the tenant and account relations and the tenant rule (§ Coupling) | "Placing instances on nodes ... Priority classes decide preemption ... Scale requests ask a node pool" (`weft:ess/5-runtime/scheduling.yaml:11-14`) |
| 13 | 5 | `nodes` | stays | none | `NodeSession` (:55), `Assignment` (:105), `InstanceObservation` (:192), `NodeObservation` (:251), `UsageReport` (:290), `NodeDrain` (:354), `Attachment` (:396), `ExecSession` (:436) | "the control plane's durable record of the worker plane", carried by `protocols/node-channel.yaml` (`weft:ess/5-runtime/nodes.yaml:1-7`): weft's own control-plane design |
| 14 | 5 | `identity` | to cloudspec | `TrustDomain` (:70), `IdentityDocument` (:139), `ExchangePolicy` (:237), `TokenExchange` (:294) | the tenant and account relations (§ Coupling) | workload identity documents, a trust domain, token exchange (`weft:ess/5-runtime/identity.yaml:19-22`) |
| 15 | 5 | `secrets` | split | `SecretBackend` (:74), `Secret` (:97), `SecretVersion` (:159), `SecretGrant` (:186) | runtime (D7 A): `SecretDelivery` (:226); the account relation (§ Coupling) | "Secret custody ... versions ... grants ... backends ... delivery" (`weft:ess/5-runtime/secrets.yaml:12-14`) |
| 16 | 5 | `observability` | split | `LogStream` (:92), `TelemetrySink` (:152), `NotificationTarget` (:204), `MetricSeries` (:252), `AlertRule` (:313), `TelemetryPolicy` (:408) | runtime (D7 A): `Alert` (:355); the account relations and the per-account read rule (§ Coupling) | "Logs, metrics, alerts and traces of instances, nodes and weft itself" (`weft:ess/5-runtime/observability.yaml:25-27`); KPIs read these |
| 17 | 5 | `node` | stays | none | `LocalProcess` (:43), `LocalEndpointSession` (:124) | "the records weft-node keeps on its own node" (`weft:ess/5-runtime/node.yaml:1`): weft's node agent |
| 18 | 5 | `edge` | split | `EdgeCertificate` (:155): the certificate of a public entry point | `RouteBackend` (:34), `HeldRequest` (:97): weft-edge's state, including requests held while a service wakes | "the records weft-edge keeps in front of the public endpoints" (`weft:ess/5-runtime/edge.yaml:1-3`); certificates are a cloud-layer port, C4 (`platform-ports.md:370-380`) |
| 19 | 6 | `deployments` | split | `Translator` (:297), `DeploymentSource` (:331), `Translation` (:388), `CoverageEntry` (:467), `Plan` (:502) | runtime (D7 A): `Release` (:580), `ReleaseStep` (:656), `Drift` (:730); example: the account and principal relations (§ Coupling). No translator stays in weft: weft runs only cloudspec specifications, and its ESS-system and agent sources become inbound translators of cloudspec (§ Translation) | sources (Compose, Helm, Kubernetes) translated with a coverage report, plans with simulation, rollouts, drift (`weft:ess/6-delivery/deployments.yaml:12-15`): the translation path of § Translation |
| 20 | 6 | `pipelines` | example | none | example: `ForgeConnection` (:46), `RunnerPool` (:101), `RunnerJob` (:175), `BuildCache` (:267), `DeployGate` (:338), `GateCheck` (:398) | "CI/CD on weft" (`weft:ess/6-delivery/pipelines.yaml:4-5`): a product feature of the example |
| 21 | 7 | `catalog` | split | `Offering` (:122), `ServiceInstance` (:198), `ServiceBinding` (:300), `Backup` (:341), `Restore` (:380): managed services as blocks (queue, stream, cache, kv, sql, object store, search, vector, scheduler, model endpoint; `weft:docs/domain-sketch.md:54-56`) | example: `Publisher` (:420), `Product` (:445), `ProductVersion` (:480), `Installation` (:537): ready-made applications offered to tenants (`weft:docs/domain-sketch.md:554`); runtime (D7 A): `Engine` (:95), `OfferingPlan` (:158) | "Managed services weft provides by name" (`weft:ess/7-services/catalog.yaml:16-18`); price is already outside the catalog (`:11-12`) |
| 22 | 8 | `metering` | split | `Deadline` (:376), `Concurrency` (:472), `Rate` (:513): limits a workload or an endpoint consumes, parameters of an architecture | example: `UsageRecord` (:182, rolled up the account tree), `PriceList` (:293), `Price` (:336), `Budget` (:415), `PricingModel` (:553), `PricingAssignment` (:591), `Statement` (:650) | "Usage per meter and period, append-only, rolled up the account tree; the cluster's price ...; statements of charges ...; and the limits that are consumed" (`weft:ess/8-economy/metering.yaml:9-13`); limits classes `weft:docs/domain-sketch.md:412` |
| 23 | 9 | `actors` | split | an actor set of its own, from `ClusterOperator` (:41), `Translator` (:849), `Instance` (:875), `EdgeGateway` (:900), `ReleaseController` (:926), plus clients that generate load | example: `TenantOwner` (:128), `AccountAdmin` (:226), `Deployer` (:339), `Viewer` (:487), `Billing` (:509), `Automation` (:527), `Anonymous` (:665), `ManagementApi` (:915); runtime: weft's grants of the system actors, and (D7 A) `NodeAgent` (:678), `Scheduler` (:764), `ControlPlane` (:966) | "Every actor of weft and the commands it may run" (`weft:ess/9-actors/actors.yaml:3-4`); an actor grants commands of every layer, so each system keeps its own list |

Every "account relation" and "tenant relation" a row leaves in weft is the example's: under D1 A
the runtime sees a `scope`, and the example maps one account to one scope. Rows 13, 17 and 18 are
weft's runtime and did not change.

Not a domain: `weft:ess/components.yaml` (4 components at :80, :245, :1001, :1039; 57 bindings
from :1102) stays in weft's runtime: the components are weft's processes. Which of the 57 bindings are
behaviour of a moved block (for example a placement loop of `scheduling`) and move with it is
unknown; it is decided per binding in `epic:building-blocks`.

Also outside the table: `weft:ess/scenarios/` is empty (`scenarios: []`,
`weft:ess/ess-inputs.yaml:29`); `weft:protocols/node-channel.yaml` and
`weft:protocols/exec-channel.yaml` stay with `nodes` and `node`.

## Coupling that blocks a clean cut

Measured with `weft:tools/check-layers.sh --graph` on the exported tree (84 edges between
domains), and with a scan of every `target: weft.accounts.*` relation inside `entities:`.

### C1. Tenancy (layer 2) under layers 3 to 8

16 domains reference `weft.accounts` (`check-layers.sh --graph`: access 20, artifacts 1,
catalog 6, claims 2, cluster 10, deployments 14, formations 10, identity 3, metering 20, nodes 4,
observability 14, pipelines 16, resources 8, scheduling 10, secrets 1, workloads 26). The
entities that would move to cloudspec and carry such a relation, 44 in 13 domains:

| domain | entity -> target (line of the relation) |
|---|---|
| `artifacts` | `Artifact` -> Account (:71) |
| `cluster` (moving part) | `Topology` -> Account (:232), `TopologyGroup` -> Account (:285), `TopologyLink` -> Account (:345) |
| `resources` | `Volume` (:71), `VolumeSnapshot` (:125), `Filesystem` (:174), `Bucket` (:218), each -> Account |
| `formations` (moving part) | `Formation` -> Account (:128), `Environment` -> Account (:213) |
| `workloads` | `Workload` (:459), `Instance` (:643), `Service` (:779), `Invocation` (:892), `Job` (:967), `Box` (:1053, and -> Principal :1070), `Session` (:1127, and -> Principal :1132), `Schedule` (:1168), `Trigger` (:1212), `Snapshot` (:1263), `WarmPool` (:1310), each -> Account |
| `claims` | `Claim` -> Account (:117) |
| `scheduling` | `SchedulingRequest` -> Tenant (:129), -> Account (:134); `PlacementDecision` -> Tenant (:269), -> Account (:274); `Gang` -> Tenant (:335) |
| `identity` | `IdentityDocument` -> Tenant (:205), -> Account (:206); `ExchangePolicy` -> Account (:274) |
| `secrets` | `Secret` -> Account (:123) |
| `observability` | `LogStream` (:130), `TelemetrySink` (:184), `NotificationTarget` (:228), `MetricSeries` (:291), `AlertRule` (:339), `Alert` (:386), `TelemetryPolicy` (:452), each -> Account |
| `deployments` | `DeploymentSource` -> Account (:361), -> Principal (:363); `Translation` -> Account (:434); `Plan` -> Account (:551), -> Principal (:555); `Release` -> Account (:621), -> Principal (:625) |
| `catalog` (moving part) | `ServiceInstance` -> Account (:256), `Backup` -> Account (:364) |
| `metering` (moving part) | `Deadline` (:394), `Concurrency` (:492), `Rate` (:533), each -> Account |

Beside the relations, the guards: `caller.account_id` appears in the moving domains 2
(artifacts), 15 (cluster, whole file), 9 (resources), 24 (formations), 40 (workloads), 2 (claims),
2 (identity), 5 (secrets), 7 (observability), 8 (deployments), 12 (catalog), 12 (metering, whole
file) times (`grep -c 'caller\.account_id'`). Every tenant command compares the account it acts in
with `caller.account_id` and answers NotFound for another account's row
(`weft:ess/3-resources/cluster.yaml:16-19`); the actors that act for an account declare
`principal_id`, `tenant_id` and `account_id` (`weft:ess/9-actors/actors.yaml:27-33`).

Rules that are tenancy by name:

- Scheduling: "instances of different tenants never share a kernel"
  (`weft:ess/5-runtime/scheduling.yaml:7`, refusal named at :35-36; `tenant_id` fields at :65,
  :194, :322).
- Observability: "every row of a tenant names its owner account; an account reads only its own
  rows" (`weft:ess/5-runtime/observability.yaml:17-21`).
- weft-sim's default invariants include `quota-conservation` and `tenant-isolation`
  (`weft:tools/sim/src/main.rs:26`); `quota-conservation` reads `weft.accounts.QuotaIndex`
  (`weft:tools/sim/src/simulate.rs:428`).

### C2. Tenant clusters (layer 3) under formations and scheduling

- `Formation.cluster_id` -> `weft.cluster.Cluster` (`weft:ess/4-applications/formations.yaml:129`).
- `SchedulingRequest.cluster_id` -> `weft.cluster.Cluster` (`weft:ess/5-runtime/scheduling.yaml:144`).
- `check-layers.sh --graph`: formations -> cluster 2, scheduling -> cluster 4. These are the only
  edges from a moving domain to a staying one other than `accounts`.

### C3. The cloud's access mode

`Cloud.access_mode` is `weft.shared.AccessMode` (`weft:ess/1-infrastructure/infrastructure.yaml:82-83`),
read by `weft.access` for login (`:27-28`).

### C4. weft-sim names weft's views

`weft:tools/sim/src/simulate.rs` names 17 `weft.*` views and entities (`grep -c '"weft\.'`),
among them `weft.nodes.Assignments` (:380), `weft.accounts.QuotaIndex` (:428) and
`weft.cluster.ClusterNodePools` (:1202). `explore`, `replay` and `relate` name none
(`main.rs`, `explore.rs`, `relate.rs`: 0). The invariants and the traffic routing are weft's; the
engine is not.

### Proposed cut (decision D1, default A)

- **A. A `scope` block in cloudspec (default).** Layer 3 of `cloud` (`layers.md`) holds one
  `Scope`: an ownership and isolation boundary (a Kubernetes namespace, a vendor account or
  project, a weft account). Every owned entity carries `scope_id`; guards compare
  `caller.scope_id`; the scheduler's rule becomes "instances of different isolation scopes never share a kernel". The multi-tenant
  example maps one `Account` to one `Scope` and keeps nesting, roles, quotas and the management
  API. Ingestion needs it anyway: a namespace is the first thing `infra-ir` holds
  (`ess:examples/k3d-dev-cluster/cluster.ir.json`, key `namespaces`).
- B. No ownership in cloudspec. weft adds ownership rows keyed by cloudspec identifiers and moves
  every guard into its own API. The isolation invariants leave the blocks, so a simulation in
  cloudspec cannot check them.
- C. Tenancy moves to cloudspec whole (`accounts`, `access`). cloudspec then models one product's
  multi-tenancy, which the README excludes.

C2 under A: a tenant cluster is a weft concept over a cloudspec `NodePool` and `Topology`;
`Formation.cluster_id` and `SchedulingRequest.cluster_id` become a reference to a cloudspec pool
set or topology, or move to weft. Open. C3 under A: `access_mode` stays on weft's side of `Cloud`.

## Layers

The stack, with the blocks of each layer and what each may depend on, is
[`layers.md`](layers.md). In short, bottom up: 0 protocols (with `shared`), 1 contracts of managed
services, 2 infrastructure, 3 scope (D1 A), 4 resources, 5 workloads, 6 platform, 7 edge,
8 services, 9 composition, 10 runtimes, 11 translation, 12 evaluation, 13 actors. Layers 2-13
take the blocks of § Domains, from `weft:docs/layers.md:51-60` with tenancy replaced by `scope`,
and agenticspec's evaluation layer (`agenticspec:blocks/ess-inputs.yaml`, `10-evaluation`).

## ESS

### What cloudspec builds on

- `ess import kubernetes --context <ctx> --observation-out <file> --out <ir>` scans one live
  cluster "at the credential edge" and writes a sanitized observation and the compiled IR
  (`ess import kubernetes --help`). `--path` imports an existing `infra-observation/1`, `/2` or `/3`
  bundle. On the ESS example it writes `infra-ir/3`:
  `imported Kubernetes observation as infra-ir/3 digest cc80082a…, 4 unresolved reference(s)`
  (`ess import kubernetes --path examples/k3d-dev-cluster/observation.json --out …`, ess 0.99.2).
- The observation covers 17 kinds: configmaps, cronjobs, daemonsets, deployments,
  horizontalpodautoscalers, ingresses, jobs, namespaces, nodes, persistentvolumeclaims,
  poddisruptionbudgets, pods, replicasets, secrets, serviceaccounts, services, statefulsets
  (`jq '.kinds|keys' ess:examples/k3d-dev-cluster/observation.json`). Gateway API gateways and HTTP
  routes are modelled too (`ess:crates/infra/infra-domain/src/network.rs:1`). Secret values never
  enter (`ess:examples/k3d-dev-cluster/README.md:92-96`).
- `ess infra infra diagnose | graph | diff`: coded findings, the typed dependency graph, drift
  between two snapshots with 16 change kinds (`ess infra infra --help`;
  `ess:examples/k3d-dev-cluster/README.md:162-192`).
- `infra-spec/1`: expectations of a desired state, 12 kinds, evaluated against an IR to hold, gap
  or undecidable (`ess:examples/k3d-dev-cluster/README.md:103-127`).
- `ess generate project kubernetes --spec <infra-spec> --ir <ir> --out <dir>`: patches, new
  objects and obligations, never applied (`ess:examples/k3d-dev-cluster/README.md:135-160`).
- For realization: `ess specify realization` (`ess-realization/1`, `/2`), `ess specify runtime
  compile` (`ess-runtime/1`), `ess generate project helm`, `ess verify bindings` (declared
  implementation bindings against scoped Kubernetes observations) (`--help` of each).
- weft-sim's engine links ESS's crates at a pinned revision (`weft:tools/sim/Cargo.toml:21-25`).

### Gaps

- **E1. ess-inputs reads only inside its root.** "`..` segments refuse" and "There are no globs,
  includes, remote expansion or inherited configuration" (`ess:website/docs/reference/formats.md:104-107`);
  selected files "must not be symlinks" and their "canonical targets stay inside the root"
  (`:110-111`). `ess-inputs/2` adds only `requires` (`:134`). A weft checkout cannot list a
  cloudspec domain file.
- **E2. A system holds only domains named after it.** With ess 0.99.2, a domain `cloud.thing` in
  system `weft` is refused: "error[ESS-DOMAIN-004]: `cloud.thing` is not inside the system `weft`
  ... help: a domain of `weft` is named `weft.something`" (probe in a scratch directory). A copy
  of cloudspec's files inside weft's root is still refused unless it is renamed.
- **E3. No relation across two systems.** Listing another system's domain is `ESS-SPEC-004`, a
  binding to its command is `ESS-BINDING-001`, and composition "compares types only"
  (`ess:docs/design/composition-contract-roles.md:13-17`). agenticspec holds another system's
  identifiers by value with no `references` entry
  (`agenticspec:studio/domains/shared.yaml`, comment "UNMAPPED: ESS declares no relation from one
  system to an entity of another").
- **E4. `infra-ir` is the Kubernetes subset.** "The observation model for infrastructure: the
  Kubernetes subset, v1" (`ess:crates/infra/infra-domain/src/lib.rs:1`). Not observed: a vendor's
  managed services (a managed database, an object store, a queue), services outside the cluster
  that workloads call, which service calls which, and runtime metrics, which the model excludes by
  design (`:33-58`). Whether an `ExternalName` service or an egress rule is kept is unknown.
- **E5. No published schema for `infra-observation`, `infra-ir` or `infra-spec`.** None is in
  `ess:schemas/generated/` (`ls`). A consumer in another repository reads the JSON without a
  contract, or links ESS's crates at a revision as weft-sim does.
- **E6. The infrastructure simulation is not a load simulation and has no command of its own.**
  `infra_spec::simulate` "Evaluates every expectation of `spec` against `ir`"
  (`ess:crates/infra/infra-spec/src/simulate.rs:355-360`); it runs inside the projection
  (`ess:crates/infra/infra-project/src/project.rs:565`); no `ess` subcommand runs it alone
  (`ess --help` tree read for `infra`, `generate project`, `verify`).
- **E7-E10. Ports.** From the platform-ports design (`platform-ports.md:582-606`): a component
  cannot declare a port (gap 26), an `external:` branch cannot name what answers it (27), a
  requested effect is not linked to its observation (28), and a realization cannot pick an adapter
  per placement (29). cloudspec's realization needs the same four.

What cloudspec would need from ESS, in order: E1 to E3 as one feature (a manifest entry that
imports a pinned set of another system's domains, keeping their names, with relations into them
allowed); E5; E4; E7 to E10.

### Interim (decision D2, default A)

- **A. Vendored, renamed copy with a digest check (default).** weft keeps `ess/cloud/` generated
  from a pinned cloudspec commit by a POSIX sh script that renames `cloud.` to `weft.`; a lock
  file names the commit and the SHA-256 of every source and output file; weft's gate fails when an
  output differs from the lock or the script's fresh output. One ESS system; relations from weft's
  domains into the blocks stay checked. Cost: block names read `weft.*` inside weft.
- B. Git submodule of cloudspec inside weft's root. Satisfies E1 (regular files inside the root)
  but not E2: the files still need the rename, so B is A with another fetch.
- C. Two systems, weft holding cloudspec identifiers by value (agenticspec's studio form). No
  relation and no guard of weft can reach a block row, which removes C1's guards from the model.

## substrate

- A node-level runtime: "one Linux host into a governed service for confined workspaces, bounded
  processes and sessions" (`substrate:README.md:3-4`); "Workloads, images, volumes and endpoints
  remain future resource families" (`:5`); a Kubernetes namespace driver as a development profile
  (`:5-8`).
- It leaves the cloud layer to its consumers: "Fleets, placement, and federation belong to
  consumers. substrate is not a scheduler" (`substrate:docs/VISION.md:65-66`).
- Drivers: host (shipped), Kubernetes deployment and namespace driver (active), Docker and
  Firecracker (proposed) (`substrate:ROADMAP.md:29-31`).
- For cloudspec it is one realization target for the node-layer ports (N1 to N7,
  `platform-ports.md:68-74`); the cloud-layer ports (C1 to C9) are served by adapters of the
  product or the vendor (`platform-ports.md:466-492`). cloudspec specifies the ports; it does not
  depend on substrate.

## weft after the cut: a runtime and an example

- weft is the runtime of cloudspec specifications: its control-plane and node-agent records
  (`nodes`, `node`), its edge gateway's state, its components and channels, and an adapter per port
  and placement.
- The multi-tenant cloud becomes an example specification weft runs, kept in weft's repository:
  one cloudspec architecture document plus the example's product domains (`accounts`, `access`,
  `pipelines`, tenant clusters, products, prices, statements, the tenant actors) and its consoles.
- weft's platform-ports design (`platform-ports.md:64-85`, 16 ports in two layers; adapters per
  placement `:466-492`) is cloudspec's port model; weft serves its adapters.
- weft's lowering per placement (`weft:docs/domain-sketch.md:711-718`: local, hosts, aws,
  kubernetes) is the first set of placements weft realizes a specification on; a `memory`
  placement serves every port in one process.
- weft runs only cloudspec specifications. Its translators and the source kinds that need one
  (`weft:ess/6-delivery/deployments.yaml:26-35`: Compose, Helm, Kubernetes, ESS system, agent)
  become inbound translators of cloudspec (§ Translation).
- weft-sim's engine (`weft:tools/sim/src/`, 8,116 lines in 15 files by `wc -l`) moves into the
  in-memory runtime; weft keeps its experiments and its invariants as inputs (C4).

## Translation: cloudspec as the intermediate representation

```
source --inbound translator--> cloudspec --outbound generator--> target
```

- Inbound translators (source to cloudspec): Helm chart, Kubernetes manifests, a live cluster
  (through ESS's `ess import kubernetes`, § ESS), Docker Compose, an ESS system, an agenticspec
  deployment bundle (`agenticspec-deployment/1`). Each is a deployment artifact; the format it
  lands in is cloudspec's own and the same for every source, and provenance (source format,
  digest, object path) is kept on every object.
- Outbound generators (cloudspec to target): Kubernetes manifests, Helm, Nomad job, Amazon ECS task
  definitions, Docker Compose, systemd units, Terraform, `memory` (the in-memory runtime), and weft,
  which runs the specification itself.
- Rules of every translation, taken from weft's translator (`weft:docs/domain-sketch.md:354-366`):
  registered per source kind and format version; deterministic (the same source digest and
  translator version give the same bytes); a coverage report with every object of the source
  mapped, mapped with loss (what was dropped) or refused (by name); a refused object stops a deploy;
  no grant beyond what the source declares.
- What a reader cannot express is kept verbatim as a `foreign` element and listed as a refusal in
  the coverage report, as codespec keeps a `foreign` statement (`codespec:README.md`).
- Equivalence: a translation counts only when the source and the generated target pass the same
  check: the same simulation on the in-memory runtime (same seeded load, the same KPI results
  within stated tolerances) and the same structural facts (entry points, links, grants, claims).
  codespec counts a translation when the original and every output print the same bytes on the
  same seeded inputs (`codespec:README.md`).
- Prior art, Kubernetes only: ESS reads an `infra-observation/1` bundle into `infra-ir/1` and
  projects a desired state back with `ess generate project kubernetes`
  (`ess:examples/k3d-dev-cluster/README.md:3`, `:13`, `:137`).

## In-memory runtime

One process runs any cloudspec architecture, deterministic under a seed: every component as a
behavioural model (a queue with capacity and throughput, an endpoint with latency and failure
rate, a store, a job, an agent workload), every port served in memory (machines, exec, edge,
objects, secrets). It is the engine of simulation, load tests and search; the reference runtime
of the equivalence check; the studio's live backend; and the `memory` target among the generators.

Prior art in weft: `weft-sim simulate` runs an experiment's setup, traffic, faults and controllers
on the interpreted model with the invariants checked after every step
(`weft:tools/sim/src/simulate.rs:1-3`); `weft-testkit` runs a control host in the test's own
process, and the test decides when controllers and bindings act
(`weft:product/cloud/crates/weft-testkit/src/in_process.rs:1-4`).

## Agents

- `agent` is a workload kind of cloudspec's own: its package is an agent document with a runtime,
  both by digest, with a task, model routes and bounds, in one of three shapes: a job (runs a task
  to its end), a schedule of such a job, or a persistent service.
- Any source that declares an agent is translated into this kind by its inbound translator, as a
  Compose service becomes a service; an agenticspec deployment bundle is one such source, weft's
  `agent` source kind (`weft:ess/6-delivery/deployments.yaml:26-35`) another. An architecture
  written by hand uses the kind directly.
- Which runtime serves an agent workload is a binding of the role `agent-runtime`, like any other
  runtime role.
- cloudspec keeps no agentic semantics and says nothing about how an agent is drawn. A product
  that shows one may embed another tool's rendering; that is the product's concern.

## Layout

The layout orgspec and agenticspec share, so that metaspec reads cloudspec as a pack by its layout
alone. The fields of each format are in [`layers.md`](layers.md) § Layout.

| directory | holds | note |
|---|---|---|
| `blocks/` | the ESS system `cloud`: `system.yaml`, `ess-inputs.yaml`, `<N>-<layer>/<block>.yaml` for layers 0-13, `components.yaml`, `scenarios/<block>/` | dependencies downward only |
| `contracts/<pack>/` | contract documents, one per contract: operations, refusals, guarantees, KPIs | format `cloudspec-contract/1`; packs `core` and `ci` |
| `kpis/catalogue.yaml` | every KPI: `id`, `block`, `measures`, `over`, `unit`, `summary`, `how`, `direction`, `gate`, `reads`, `status` | format `cloudspec-kpis/1` |
| `architectures/` | composed documents: `parts`, `links`, `border`, containment by `in` or `per` | format `cloudspec-architecture/1`; weft's architecture is the first one |
| `architectures/broken/` | one architecture per rule, refused for that rule alone | `<rule_id>.yaml` |
| `profiles/` | load and behaviour profiles per block | |
| `experiments/` | an architecture, a profile, faults, a horizon and the search | |
| `studio/` | the studio's own ESS system | |
| `ui/`, `website/` | later | with the studio |
| `crates/cloudspec/` | the CLI; `cloudspec check --json` prints `valid`, `violations` (`rule`, `gate`, `message`, `subject`) and the count per rule, as `orgspec check --json` | added with `story:checker-json` |
| `docs/` | design notes and end-user pages until a site exists | notes move to `design/` with the first site page |
