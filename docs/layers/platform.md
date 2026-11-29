# 6. Platform

`scheduling` places instances on nodes and scales them; logs, metrics and alerts belong here too,
and an endpoint consumes limits as well. A scale request a pool cannot answer is refused by a level
step (§ Scale refusal). The providers an operator activates at run time sit here, beside the
secrets they authenticate with (§ Providers).

## Limits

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

## Spread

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

## Scale refusal

A scale request (`cloud.scheduling.ScaleRequest`) asks a node pool for a node or gives an idle one
back (`direction`: `Up` from `RequestScaleUp`, `Down` from `RequestScaleDown`). When the
provider cannot make a machine of a pool, the scale-ups open for that pool are refused with the
provider's reason, by the runtime and with no caller. A scale-down makes no machine, so a machine
failure does not refuse it:

- `cloud.infrastructure.RecordNodeMachineFailed {node_id, reason}` (layer 2) moves the node to
  `Gone` and keeps `reason` on its pool as `NodePool.machine_failure`; `JoinNode` of a node of
  the pool clears it, since a machine of the pool was made. Layer 2 names no scale request.
- `cloud.scheduling.ScaleRequestsOfFailedPools` (layer 6) lists every `Requested` scale request
  of `direction == Up` whose pool has a `machine_failure`, with `scale_id` and the pool's reason
  as `reason`.
- The level step of component `control` runs `cloud.scheduling.RecordScaleRefused {scale_id,
  reason}` as `cloud.actors.ControlPlane` once per row ([Level steps](runtime-ports.md#level-steps)):
  the request goes `Refused` with `detail` set to the reason and emits `ScaleRefused {scale_id,
  detail}`, so it leaves the view.
- `reason` is `Optional<String>`, because a view field read through a reference is Optional in
  ESS 0.99.18 even where the view's filter holds it defined; `RecordScaleRefused` without a
  reason is refused (`ReasonRequired`).

The scenario `infrastructure-machine-failed-refuses-scale` proves it against the interpreted
model: one `RecordNodeMachineFailed`, and the pool's open scale-up is `Refused` with the reason.
The scenario `infrastructure-machine-failed-keeps-scale-down` proves the other side: after the
same failure an open scale-down of an idle node of that pool stays `Requested` and is not in the
view.

## Providers

A provider is a source of machines, hosted offerings or credentials that an operator activates at
run time, never one written into the specification: the domain `cloud.providers`
(`blocks/6-platform/providers.yaml`). No provider or product is named in `blocks/`; the operator
gives each one a name of its own.

| item | what |
|---|---|
| `Provider` | `provider_id`; `name`; `contributes`, a non-empty list of `machines`, `offerings`, `credentials`; `secret`, the secret it authenticates with, by name (`cloud.secrets.SecretName`), never a value; `reason`, why it is `Failing` or `Retired` |
| `RegisterProvider` | the operator (`cloud.actors.ClusterOperator`) registers it `Registered`; `NoContribution` when `contributes` is empty |
| `VerifyProvider` | the runtime (`cloud.actors.ControlPlane`) reports that the credential works: `Registered` or `Failing` to `Ready`, the reason cleared; `NotVerifiable` from `Ready` or `Retired` |
| `RecordProviderFailing` | the runtime reports that the credential stopped working: `Ready` to `Failing` with `reason`; `NotReady` from another state |
| `RetireProvider` | the operator retires it with `reason`; `AlreadyRetired` when it is |
| `Providers` | the view of every provider with its state |

Each of the three move commands refuses a provider never registered (`NoSuchProvider`).

An operator activates a provider in three steps:

1. Store the provider's key as a secret (`cloud.secrets`), so only its name travels.
2. `RegisterProvider {provider_id, name, contributes, secret}`, naming what the provider
   contributes and that secret.
3. The runtime tries the key against the provider and sends `VerifyProvider`; the provider is
   `Ready`. A key that stops working later makes it `Failing` until it is verified again.

Only a `Ready` provider contributes, and only what it names: a pool member or an offering that
names a provider is refused unless the provider is `Ready` (`ProviderNotReady`) and contributes
that kind (`NotContributed`), or when it was never registered (`NoSuchProvider`). What it
contributes lies above this layer and names the provider by `cloud.shared.ProviderId`:
credentials as members of the credential pool, hosted model endpoints as offerings of
`model_endpoint` ([Models](services.md#models)). `machines` is declared and contributes nothing
yet; the node pools and placements of a provider of machines are planned, not specified.

Retiring a provider moves nothing above this layer: its pool members and its offerings stay until
a command of their own layer reads the retired provider (open; the layer rule keeps
`RetireProvider` from naming them). The pool's `RetireMember` retires one member; nothing runs it
for the members of a retired provider yet.

The scenarios `blocks/scenarios/providers-*.yaml` prove each outcome against the interpreted
model (`task check:spec`).
