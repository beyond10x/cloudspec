# 2-3. Infrastructure and scope

- **2 infrastructure**: where things run. Placements, zones, node pools, nodes, priority classes,
  resource classes and devices, the topology of nodes. A placement names no product.
- **3 scope**: the ownership and isolation boundary (D1 A). Every owned entity above carries
  `scope_id`.

## Node requirements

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

### Workloads kept apart

`node: {apart: [<class>, ...]}` names classes of workloads: no two instances of workloads that
share a class run on one node, two instances of one such workload included. It suits workloads of
one instance each that would slow one another down on a shared node, which `spread` (the instances
of one workload) cannot say. A class is a plain name, 1 to 57 lower-case letters, digits and `-`,
a letter or a digit at either end, and no label of a target; a requirement may name `apart` alone.
The checker refuses `apart` that is no list of one or more distinct classes (`unknown_value`, at
`parts.<part>.node.apart`). It warns (`node_apart_unmet`, a violation with `--strict`) when a
class has more instances on one host or one node pool than that holds nodes, where the
architecture states the count: a scope placed on a host is one node, a pool holds at most its
`max_size`, else the `desired_size` of a fixed pool; a scope with no placement and an autoscaled
pool without `max_size` state none.

The Kubernetes generator writes, per class, the pod label `cloudspec/apart-<class>: <class>` on
the pod template and a required pod anti-affinity term against it:

```yaml
podAntiAffinity:
  requiredDuringSchedulingIgnoredDuringExecution:
  - labelSelector: {matchLabels: {cloudspec/apart-cpu-heavy: cpu-heavy}}
    namespaceSelector: {}
    topologyKey: kubernetes.io/hostname
```

The empty `namespaceSelector` reaches the pods of every namespace, so a class holds across scopes.
The terms follow a required spread's own; the coverage entry `parts.<part>.node.apart[<i>]` names
each. `translate kubernetes` reads such a term back
([Rendered Kubernetes manifests](kubernetes-manifests.md)). The systemd generator installs the
units of a scope on one host, and the weft submission records a class in a scope placed on a
host: both record `parts.<part>.node.apart` as a loss and write nothing for it.

## Node pools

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
names none) and of its effect (any effect when it names none). A scope may declare `tolerations`
of the same form (`cloud.scope.Scope.tolerations`, `cloud.scope.Toleration`): each counts as a
toleration of every workload in the scope, so a pool tainted for one environment takes the
environment's workloads without a toleration on each.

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
  tolerations or its scope's meets (`node_taint_unmet`, at `parts.<part>.tolerations`); a taint
  of effect `prefer_no_schedule` only steers the scheduler;
- `tolerations` of another form, of a workload or of a scope (`unknown_value`).

The pool's zones and the workload's spread are its failure domains (§ Journeys and single points
of failure). The Kubernetes generator writes no object for a pool, with loss: the target makes its
nodes and labels them `cloudspec/pool: <label value>` (its `label_value`, else its name), which
the pool affinity of a scope or a workload selects: the affinity names the label value. It writes a workload's tolerations as the pod's `tolerations`, each with operator
`Equal` (a value) or `Exists` (none) and the effect `NoSchedule`, `PreferNoSchedule` or
`NoExecute`; the coverage entry `parts.<part>.tolerations` names them. It writes a scope's
tolerations into the pod template of each workload of the scope, after the workload's own and
each once; the entry `parts.<scope>.tolerations` names them. When the cluster adds them at
admission, the binding says so with `scope_tolerations: admission` (`pods`, the default, says
the other): no pod template carries them, and the entry is mapped with `source: binding`. Any
other value stops the run.
`translate kubernetes --pools <architecture>` (§ Rendered Kubernetes manifests) reads the
`node_pool` parts of a `cloudspec-architecture/2` document, a whole architecture or one that
holds only its pools, after the architecture check passes on it (a violation stops the run,
exit 2): a value of the pool label `cloudspec/pool` or of a `--node-group-label <key>` names the
pool whose `label_value`, else its name, it is; a value no pool declares is a loss naming the
value, and no `node.pool` is written for it, or refused (`pool_undeclared`) with
`--strict-pools` ([Node pools](kubernetes-manifests.md#node-pools)).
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

## Scope placement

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
