# Rendered Kubernetes manifests

`cloudspec translate kubernetes --from <directory> --out <architecture.yaml> [--coverage <file>]
[--namespace <name>] [--node-group-label <key>]... [--pools <architecture>] [--strict-pools] [--fail-on <rule>]...` reads a directory of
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
the refusal, and the run exits 1 (`story:translate-kubernetes-round-3`, N17), or 3 when a rule
`--fail-on` names refused it (`story:translate-fail-on`; the table of exit codes:
[translate kubernetes](../cli.md#translate-kubernetes)). Only a result the
check refuses as a whole writes no architecture; the run then prints `no architecture written:
the check refuses the translated architecture as a whole (<path>)` after the refusals, and
removes an architecture an earlier run left at that path (`removed the architecture an earlier
run left at <path>`), so no reader takes it for the answer. The same
input gives the same bytes. Source and code: `crates/cloudspec/src/translate/kubernetes.rs`.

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
| `nodeSelector`, the one term of a required node affinity | `node.arch` from `kubernetes.io/arch`; `node.pool` from a pool label, a label named with `--node-group-label <key>` (a provider's node group) or `cloudspec/pool` (the label `generate kubernetes` writes), as [Node pools](#node-pools) says; another node label, a preferred affinity or a term of several choices is a loss |
| `tolerations` | `tolerations`: `{key, value?, effect?}`, `Exists` without a value; no key, or `tolerationSeconds`, is a loss. A toleration every workload of the namespace carries is the scope's `tolerations` instead, and the coverage entry of each such pod toleration names it there. With `--scope-tolerations admission` (and `--pools`), the scope's tolerations are those of the scope of that name in `--pools`, since the cluster adds them at admission and no pod carries them; each workload keeps its pods' own |
| `hostNetwork: true` | `network: host`; the grant the binding needs (`grants.host_network`) is listed once in the coverage as `binding: grants.host_network`, with loss: no binding is written |
| a StatefulSet's claim templates | `resources` volumes `per` the workload, with `access`, `size`, `sharing` and `mount` |
| PersistentVolumeClaim | mounted by exactly one workload: a `resources` volume `in` that workload, its `mount` where the workload mounts it (no mount, with loss, when it mounts it at several paths); mounted by several workloads or by none: a volume in its scope, its `mount` when all mount it at one path, which workloads mount it a loss; named `<workload>-<claim>` when the workload that mounts it has its name |
| `automountServiceAccountToken: true` (the pod's, else its ServiceAccount's) | a need `{contract: cluster_api}`; not declared, a loss |
| pod anti-affinity on `kubernetes.io/hostname` against the workload's own pods | `spread: {over: node}`, `required: true` for the required form |
| a required pod anti-affinity on `kubernetes.io/hostname` whose selector requires one label (one `matchLabels` pair, or one `In` of one value) that the pods of another workload carry in the namespaces it reaches, or the label `cloudspec/apart-<class>: <class>` `generate kubernetes` writes | `node.apart`, the label value as the class ([Workloads kept apart](infrastructure.md#workloads-kept-apart)); a value that is no class is a loss |
| a topology spread constraint on `topology.kubernetes.io/zone` against its own pods | `spread: {over: zone}`, `required: true` for `DoNotSchedule` |
| a topology spread constraint on `kubernetes.io/hostname` against its own pods | `spread: {over: node}`, `required: true` for `DoNotSchedule`, preferred for `ScheduleAnyway` |
| Ingress, a `NodePort` Service | the workloads behind it on the `border`; the hosts and paths are a loss |
| a `LoadBalancer` Service | an endpoint `{kind: endpoint, visibility: public, protocol, layer: l4, dedicated: true}` named after the Service (`<name>-endpoint` when a workload has the name) on the `border`, linked to each workload it selects; `protocol` `tcp` or `udp` when every port has it, none for both |
| a pod on the host network serving a port no Service fronts, or naming endpoints in `cloudspec/node-address` | an endpoint `{kind: endpoint, visibility: node_address, protocol, layer: l4}` named `<workload>-node` (or as the annotation names it) on the `border`, linked to the workload |
| NetworkPolicy | one link `{from, to}` per pair of workloads its rules allow, whatever the number of rules; an `ipBlock` egress as an `egress` entry `<cidr>[:<port>]`; the cluster's resolver is no link |
| ConfigMap, Secret, ServiceAccount | listed with the workloads that read them; a Secret's values are never read, a Secret name that is no DNS label is written under its label ([Secret names](#secret-names)), a ConfigMap mounted as files is a loss |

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

## Node pools

A pool label is each label named with `--node-group-label <key>`, which may be given more than
once, in the order given, and then `cloudspec/pool` unless it was named. A workload's
`nodeSelector` and the one term of its required node affinity may name several of them. Without
`--pools` a value of a pool label is the pool's name. With `--pools <architecture>` it names the
`node_pool` part of that architecture whose `label_value` (else its name) it is:

| the value of a pool label | written as |
|---|---|
| declared by a pool, of the first pool label (in the order above) whose value a pool declares | `node.pool`: that pool |
| declared by a pool, of a later pool label | a loss naming both pools: the first is kept |
| declared by no pool | a loss naming the value; no pool is written for it |
| declared by no pool, with `--strict-pools` | refused (`pool_undeclared`), the note naming the workload, the label and the value; the workload is written without that pool |

`--strict-pools` needs `--pools` (else a usage error, exit 2). A refusal leaves the rest of the
translation written and exits 3 (`--strict-pools` implies `--fail-on pool_undeclared`), so a typo
in a selector no longer passes as a loss, nor as one of the refusals every run has. Fixture:
`fixtures/kubernetes-in/pools` with the pools `fixtures/kubernetes-in/pools.pools.yaml`, golden
`fixtures/cloudspec/kubernetes-pools` and, with `--strict-pools`,
`fixtures/cloudspec/kubernetes-pools-strict`.

## Secret names

A cluster names a Secret by a DNS subdomain: up to 253 characters, with dots. An architecture
names a secret by a DNS label (`cloud.secrets.SecretName`: 1 to 63 lower-case letters, digits and
`-`, the check's `secret_name_form`). Each Secret name a workload names (`envFrom`, a
`secretKeyRef`, a Secret volume) is written per namespace as:

| the name in the manifests | written as |
|---|---|
| a DNS label | the name itself |
| a name with a dot | its label: each `.` becomes `-` |
| a name still over 63 characters | its label cut to 54 characters, then `-` and the first 8 hex digits of the SHA-256 of the original name |
| two names of one namespace that give one label (`worker.settings`, `worker-settings`) | refused, each by name (`secret_name_collision`), the note listing both; no reference to either is written |
| a name whose label is still no DNS label | refused by name (`secret_name_form`); no reference to it is written |

Every reference to the Secret (`secrets`, `environment.<NAME>.secret`, `secret_files[].secret`)
uses the label; the same name gives the same label every time. The Secret's coverage entry
(`Secret <namespace>/<name>`, one entry also when the manifests name a Secret they do not hold)
maps with loss and carries `renamed: {kind: Secret, original, label}`. A reference to a refused
Secret maps with loss and names the refusal. A Secret no workload reads is written nowhere and
keeps its name in the coverage. Fixture: `fixtures/kubernetes-in/secrets`, golden
`fixtures/cloudspec/kubernetes-secrets`.

## Part names

A cluster names a workload object by a DNS subdomain: up to 253 characters, with dots. A part is
named by an RFC 1123 label (1 to 63 lower-case letters, digits and `-`, the check's
`part_name_form`), since a target gives its container and its label values that name. Each
workload object (a Deployment, StatefulSet, DaemonSet, Job, CronJob or bare Pod) is written as a
part named:

| the name in the manifests | the part's name |
|---|---|
| an RFC 1123 label | the name itself |
| a name with a dot, an `_` or an upper-case letter | its label: lower case, each `.` and `_` becomes `-` |
| a name still over 63 characters | its label cut to 54 characters, then `-` and the first 8 hex digits of the SHA-256 of the original name |
| two workloads that give one part name, one of them renamed (`api.v1`, `api-v1`) | refused, each by name (`part_name_collision`), the note listing both; neither part is written |
| a name whose label is still no RFC 1123 label | refused by name (`part_name_form`); no part is written |

The label is the one a Secret name gets ([Secret names](#secret-names)). Every link, the border,
each volume `per` the workload and each coverage entry of the workload use the part's name. The
workload's coverage entry maps with loss and carries `renamed: {kind, original, label}`, the kind
that of the object. Two workloads of one name that is a label already (in two namespaces) stay
`part_name_taken`, the second refused. Fixture: `fixtures/kubernetes-in/part-names`, golden
`fixtures/cloudspec/kubernetes-part-names`.

`translate agenticspec` lowers each unit and part name of a bundle by the same rule (one function,
`crates/cloudspec/src/config.rs` `label_of`): every reference follows the label, the source's
one coverage entry maps with loss with `renamed` (kind `unit`, `part` or `binding`), its note
what the source became and then the rename, and two names of
one label, one of them renamed, are refused by name (`part_name_collision`). Fixture:
`fixtures/agenticspec/part-names` (a part `agent_callers`, written as `agent-callers`), goldens
`fixtures/cloudspec/part-names` and `fixtures/kubernetes/part-names`.

## The order of the written files

`kubectl apply -f <dir>` applies the files of a directory in byte order of their names, and
refuses an object whose namespace does not exist yet. `generate kubernetes` therefore names each
Namespace's file `00-namespace-<namespace>.yaml`, which sorts before every other file it writes
(`<kind>-…`, all lower case), so one apply on an empty cluster creates each namespace before the
objects in it. No other file name carries a prefix. A test holds every golden directory and every
directory a test generates to that order (`crates/cloudspec/tests/main.rs`,
`assert_apply_order`).

## The kinds table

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
