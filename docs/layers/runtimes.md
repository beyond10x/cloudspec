# 10. Runtimes and bindings

- **10 runtimes**: the runtimes, the roles and workload ports each serves, and the engines it can
  bind per contract (`epic:runtimes`); per deployment, the binding of each role, workload port and
  contract need to a runtime, service or engine, and of each session port to a transport;
  admission (§ Contract needs, § 5 Workload ports).

## Bindings in the check

`cloudspec check [--json] [--strict] [--load <profile>] --binding <file> <architecture>...`
checks each architecture against one binding (layer 10) as well, and runs ten rules that read
it (`crates/cloudspec/src/arch/binding.rs`). Without `--binding` they do not run: the report of an
architecture lists them in `not_run` (`["binding_address_form", "binding_unknown_part", "certificate_missing",
"program_command_empty", "program_environment_name", "program_file_relative",
"program_given_twice", "program_part_kind", "runtime_digest_missing", "session_without_channel"]`)
and their counts in `kpis` stay 0; with it the report names the binding in `binding` and has no `not_run`. A binding
that cannot be read, is not YAML or is not a mapping gives each file the error object, with
`binding`. Admission has no code of its own for these rules in this repository; the checker's are
the one implementation.

The binding fields these rules read:

| field | what | example |
|---|---|---|
| `sessions` | the transport of each session port: `[{part, port, transport, codecs?}]`; `transport` a name or a list joined by `+`; `codecs` the codecs the bound runtime or edge serves on it | `{part: agent, port: call, transport: [sip, rtp], codecs: [pcmu]}` |
| `certificates` | the entry-point certificate of each public endpoint: `{<endpoint part>: <certificate>}`, `entry-point` or a certificate name; `entry-point`: the edge issues one for the endpoint; for one deployment, beside the endpoint's own `certificate` in the architecture (§ Endpoints below HTTP), which an architecture names once for every deployment | `{edge: entry-point}` |
| `grants.host_network`, `image_build.images`, `local_images` | the parts they name (§ Hosts, § Image build, § 5 Frontends) | |
| `programs` | the program of each process or snippet the architecture names none for, and the variables of a service or an agent that differ per install: `{<part>: {command, environment?, environment_files?}}`; a service or an agent takes `environment` alone (`docs/layers/hosts.md` § Programs, § Programs per target below) | `{pool: {command: [/usr/bin/true]}, api: {environment: {REGION: example-region}}}` |
| `roles` | the runtime image of each role an agent names by role (`package.runtime.role`): `{<role>: {image, checks?}}`, the image with its digest | `{agent-runtime: {image: registry.example/agent-runtime@sha256:<64 hex>}}` |
| `network.addresses` | the address each host name an egress entry names stands for in this deployment: `{<host name>: <IP, CIDR, cluster-host or {namespace, labels}>}`, the key a DNS name (no IP), the value one IP, a CIDR that is not every address (prefix length above 0), or the token `cluster-host`: the address of the host the cluster runs on, which the apply step puts in place of the placeholder `<cluster-host:<host name>>` (`docs/cli.md` § [An address resolved at apply time](../cli.md#an-address-resolved-at-apply-time)). A NetworkPolicy holds no host name, so `generate kubernetes` writes an egress entry to a host name as an `ipBlock` rule to this address, with the entry's port, mapped with loss naming the host and the address. The value may instead name pods, `{namespace, labels}` as a reach by pods names them ([`reach_pods_form`](../cli.md#rule-reach_pods_form)): an egress entry or an external part reached at the host name then gets a rule to those pods, mapped; a host name with no entry gets no rule, its loss naming this field. `check kubernetes --binding` holds such a rule to the same field. It names no part | `{peer.example: 192.0.2.10}` |

A session port of the architecture may name `controls` (the control commands it handles),
`codecs` (the codecs it accepts) and, on a service contract, `over` (the session block it runs
over, [5. Workload ports](workload-ports.md)). Each entry of `controls` is a control command its
session block declares, on a service contract without `over` one of any block
([`session_control_unknown`](../cli.md#rule-session_control_unknown), without `--binding`). The
transports a binding may pick, with the session block of layer 0 each carries and the control
commands that block declares, which the transport carries (§ 0 Media sessions):

| transport | carries | control commands |
|---|---|---|
| `sip+rtp` (`[sip, rtp]`) | `media_session` | `add_party`, `bridge`, `digits`, `hang_up`, `hold`, `record_start`, `record_stop`, `remove_party`, `resume` (off hold), `set_variable`, `transfer` |
| `media_bridge` | `media_session` | `add_party`, `bridge`, `digits`, `hang_up`, `hold`, `record_start`, `record_stop`, `remove_party`, `resume`, `set_variable`, `transfer` |
| `websocket` | `text_session` | `leave`, `typing` |
| `http`, `grpc` | `request_session` | none |

| rule | what it refuses | it names |
|---|---|---|
| `session_without_channel` | a required in `session` port of a deployed workload with no `sessions` entry, an entry with no transport or with one not in the table, a transport that does not carry the port's session block (a contract of the table's `carries` column), lacks a control command of `controls`, or serves none of the port's `codecs` (no common entry with the entry's `codecs`). A session port on a service contract is held to the block its `over` names; one that names none is carried by every transport | the part, the port, the contract, the transport and each thing it lacks |
| `certificate_missing` | a required in `public_channel` port of a deployed workload reached by a public endpoint (a link to the part from a part of `kind: endpoint` with `visibility: public`, with no `to_port` or the port's name) whose own `certificate` and whose `certificates` entry in the binding are both missing or empty. An endpoint of `layer: l4` forwards packets and terminates no TLS, so it needs none | the part, the port and the endpoint |
| `binding_address_form` | `network.addresses` that is no map, a key that is no DNS name (or is an IP), or a value that is no IP, no CIDR, not `cluster-host` and no pods of the form of a reach by pods ([`reach_pods_form`](../cli.md#rule-reach_pods_form)), or a CIDR of every address (`0.0.0.0/0`, `::/0`) | the host name as the binding writes it, and in the message the value and the accepted forms; `network.addresses` when the field is no map |
| `binding_unknown_part` | a part the binding names that the architecture lacks (`sessions[].part`, a key of `certificates`, `image_build.images`, `local_images`, `programs` or `ess_runtime`, an entry of `grants.host_network`), and a `sessions[].port` the part declares no contract port of | the part as the binding names it; the port on a session entry |
| `program_part_kind` | a program for a part that is no process, snippet, service or agent, or for an external part; environment files for a snippet; a `command` or `environment_files` for a service or an agent, which takes `environment` alone | the part and its kind; the field on a snippet, a service or an agent |
| `program_command_empty` | a program of a process or a snippet with no command, or one that is no non-empty list of words with a non-empty first word | the part |
| `program_file_relative` | an environment file of a program that is no absolute path, nor one under `${home}/` or `${runtime_dir}/` of a process run as `deployer` | the part and the path |
| `program_environment_name` | an `environment` of a program that is no map, a variable name outside the POSIX form `[A-Z_][A-Z0-9_]*`, or a value that is no literal string | the part and the name |
| `program_given_twice` | a `command` or `environment_files` the part names and the binding's program gives too, or a variable of `environment` the part sets as well | the part and the field or the variable |
| `runtime_digest_missing` | an agent workload whose runtime is given by role (`package.runtime.role`) that the binding maps to an image (`roles.<role>.image`) without its sha256 digest (`<name>@sha256:<64 hex>`); a role the binding does not map is left to generation (`agent_runtime_unbound`) | the part, the role and the image |

With `--batch` a binding is read beside each architecture, never one for every entry: generated
architectures differ in their parts, so one binding would name parts most of them lack. `cloudspec
check --json [--strict] --batch --binding-beside <path>...` checks `<dir>/<name>.yaml` with
`<dir>/<name>.binding.yaml` when that file exists, the naming rule of § Layout, and without a
binding (and with `not_run`) when it does not. Each entry is the object the single run prints for
that path with that binding or without one. `--binding` with `--batch`, and `--binding-beside`
without it, are usage errors (exit 2).

### Programs per target

Each generator that takes `--binding` checks against it first and then applies its `programs`
to the parts. Which target reads which field:

| target | `command` | `environment` | `environment_files` |
|---|---|---|---|
| `generate kubernetes` | none: a process is refused (`process_no_kubernetes_form`), a snippet too (`workload_kind`) | a service or an agent: `env[].value`, after the variables the architecture sets, in name order; the coverage names each with `source: binding` | none: a process is refused (`environment_files_no_kubernetes_form`) |
| `generate systemd` | a process or a snippet: `ExecStart=` | a process or a snippet: one `Environment=` line per variable after the part's own, in name order; a service or an agent is refused with its variables (`container_no_systemd_form`, `agent_no_systemd_form`) | a process: one `EnvironmentFile=` each |
| `generate weft` | a process or a snippet: `Process.command` | every part named: on the part's `environment` after its own, in name order, each with `source: binding`; a service or an agent is refused as without the binding (`weft_service_unsupported`, `weft_kind_unsupported`) | a process: on the part's `environment_files` |

`architectures/workload-config.binding.yaml` gives the service of
`architectures/workload-config.yaml` one variable; the golden `fixtures/kubernetes/workload-config/`
shows it after the service's own.

## ESS systems on Kubernetes

A workload of kind `ess_system` ([ESS systems](workload-ports.md#ess-systems)) runs on Kubernetes
in the runtime the binding gives its need on `ess_runtime`. cloudspec names no runtime of its own:
`generate kubernetes --binding <file>` reads `ess_runtime.<part>` for each such part
(`crates/cloudspec/src/generate/ess.rs`):

```yaml
ess_runtime:
  pool:
    image: registry.example/ess-runtime@sha256:<64 hex>   # the runtime, by digest
    port: 8080                       # serves the system's in ports and the probes
    files: {directory: pool}         # or {image: <ref>@sha256:<64 hex>}
    configuration: {region: eu-west} # values of the part's configuration entries
    trusted_caller:
      caller_header: X-Example-Caller  # the caller, one JSON object
      secret_header: X-Example-Secret  # the shared secret
      secret: pool-trusted-caller      # the Secret holding it, one of the part's secrets
      key: token
```

It writes one Deployment of the runtime image, resolved as any container image (§ Image by
digest), with the part's `replicas`, and a Service on `port` when the part has an in port (and on
the ports of a part beside it, § Parts beside the runtime); a link to the part reaches that
Service. Its pod holds:

- the system files, read-only at `/etc/cloudspec/ess-system`, in one of two forms the coverage
  entry of `parts.<part>.package` names:
  - `{directory: <path>}`: a local directory, relative to the binding file (or absolute), read by
    `generate` and packed into ConfigMaps (`data` for a UTF-8 file, else `binaryData`), in path
    order, each holding at most 1,000,000 bytes of keys and values, in one projected volume that
    maps each key to the file's path. The volume is not mounted whole, which would make each file
    a link into `..data/`: each file has a `volumeMount` of its own, `mountPath:
    /etc/cloudspec/ess-system/<path>`, `subPath: <path>`, `readOnly: true`, in path order, so the
    runtime reads plain files. A ConfigMap is named `<part>-system-<the first 12
    hex digits of the digest>-<n>` and is immutable; the digest (the sha256 of the lines
    `<sha256 hex>  <path>` of the files, in path order) is in `cloudspec/system-files-digest` on
    each ConfigMap and on the pod template, so new files give new names and roll the Deployment.
    A `subPath` mount does not follow an update of its ConfigMap; the digest in each ConfigMap's
    name rolls the pods instead, and the coverage entry says so.
    A ConfigMap over 262,144 bytes is over the annotation a client-side apply writes: the
    coverage names it, and it is applied with `kubectl apply --server-side`.
  - `{image: <ref>@sha256:<64 hex>}`: an artifact holding the files at its root, mounted as an
    image volume by digest. An image volume needs Kubernetes 1.33 or later with the feature gate
    `ImageVolume` on, and a container runtime that mounts images.
- the environment: `CLOUDSPEC_ESS_SYSTEM_DIR` (the mount), `CLOUDSPEC_ESS_DOMAIN` or
  `CLOUDSPEC_ESS_SYSTEM` (what the package names), `CLOUDSPEC_ESS_PORT`,
  `CLOUDSPEC_ESS_CALLER_HEADER` and `CLOUDSPEC_ESS_SECRET_HEADER` (the two header names),
  `CLOUDSPEC_ESS_TRUSTED_CALLER_TOKEN` (a `secretKeyRef` to the trusted-caller Secret's key,
  default `token`), with `state` `CLOUDSPEC_ESS_STATE_DIR` (§ Durable state), with `events` the
  event variables (§ Parts beside the runtime), then each entry of the part's `configuration`
  under its name, in document order: the binding's value, else the part's; an entry not required
  and given neither is not written.
- the part's other `secrets` as `envFrom` by name. The trusted-caller Secret is one of the part's
  `secrets` (the architecture declares every Secret its manifests name) and reaches the runtime
  as its one key only. No value of a Secret is written.
- a liveness and a readiness probe, `httpGet` on `port` at the paths the `ess_runtime` contract
  states (`probes` of `contracts/core/ess_runtime.yaml`), which a runtime answers without a
  caller; every other call it accepts only from a trusted caller (below).

The trusted caller is the protocol the `ess_runtime` contract states in `trusted_caller`, with
the header names the binding gives. Every call but a probe carries two headers:

- the caller header (`caller_header`): one JSON object, UTF-8 text, with `actor`, a qualified
  actor the system declares, and optionally `caller`, an object keyed by attribute names that
  actor declares, each value of the attribute's declared type. The object has no other member;
  a member written twice at any depth, a text that is not UTF-8 JSON, or a value that is not an
  object is refused. With the binding above:

  ```text
  X-Example-Caller: {"actor": "pool.Operator", "caller": {"site": "s-17", "level": 2}}
  ```

- the secret header (`secret_header`): the shared secret, the value of the trusted-caller
  Secret's key.

A call without a valid caller header and the right shared secret is refused with status 403 and
writes nothing. The manifests contain no proxy: whatever fronts the runtime (an ingress, a
gateway, a sidecar) must strip client-sent copies of both headers from every request and set
them itself, and the coverage entry of `binding.ess_runtime.<part>.trusted_caller` says so.

The package (repository, revision, path, domain or system) is provenance in annotations of the
pod template (`cloudspec/ess-*`): cloudspec fetches no repository and does not check that the
files are the package's (a loss). `scale` is a loss: no HorizontalPodAutoscaler is written. A
volume of the part is refused (`resource_unmapped`): the runtime keeps its state on the claim the
binding names in `state` (§ Durable state). An entry of `ess_runtime` for no `ess_system`
part is a loss; `cloudspec check --binding` also refuses one for a part the architecture lacks
(`binding_unknown_part`).

Refused by name, naming the part:

| rule | when |
|---|---|
| `ess_runtime_unbound` | no `ess_runtime.<part>`, no `image` or one with no sha256 digest, or no `port` (at the need) |
| `ess_system_files_unbound` | no `files`, neither form, or an artifact with no sha256 digest |
| `ess_system_files_unreadable` | the directory cannot be read, holds no file, or holds an entry that is neither a regular file nor a directory (a link) or a name that is not UTF-8 |
| `ess_system_files_too_large` | the files total more than 8 MiB (8,388,608 bytes), or one file does not fit one ConfigMap; the size and the bound are named |
| `ess_configuration_unbound` | a required configuration entry with no value from the part or the binding |
| `ess_configuration_binding_value` | a binding value not of the entry's type |
| `ess_configuration_env_name` | an entry name that is no variable name or starts with `CLOUDSPEC_` |
| `ess_trusted_caller_unbound` | no `trusted_caller`; the earlier field `header` (the message names `caller_header` and `secret_header`); `caller_header` or `secret_header` missing or no HTTP field name, or both one field name (compared without case); a secret or key of another form; or a Secret the part does not declare |
| `ess_trusted_caller_value` | a field of `trusted_caller` other than `caller_header`, `secret_header`, `secret`, `key` and `header`: a binding names the Secret, never its value (the field is named, not its value) |

The goldens `fixtures/kubernetes/ess-directory` and `fixtures/kubernetes/ess-artifact` are
`architectures/ess-system.yaml` with `fixtures/ess/directory.binding.yaml` and
`fixtures/ess/artifact.binding.yaml`.

### Parts beside the runtime

A workload of kind `service` may name an `ess_system` part in `beside`: it runs as a further
container of that part's runtime pod, not in instances of its own. It shares the pod's network,
so the runtime reaches it on loopback, and it has the replicas and the node of that pod.

```yaml
parts:
  relay:
    kind: service
    in: ci
    beside: pool                      # the ess_system part whose pod it runs in
    image: registry.example/relay@sha256:<64 hex>
    ports:
      - {port: 8081, bind: all, name: feed}         # a port of the pool's Service
      - {port: 8091, bind: loopback, name: inbox}   # inside the pod alone
```

Why a field of its own: `in` places a part in a scope or a host, and `per` gives a resource one
copy per instance of a part; neither says that two parts share one pod.

`cloudspec check` refuses `beside_target`, naming the part, when the part is external, or when
`beside` names no part, an external part, a part that is no deployed `ess_system`, a part that
is itself beside another, or a part of another scope.

`generate kubernetes` writes the part into the runtime's Deployment as a further container after
the runtime's own (`containers[1]` for the first), named after the part, with its image (§ Image by digest, the
digest also in `cloudspec/image-digest.<part>` on the pod template), `args`, `environment`, the
`envFrom` of its other `secrets`, its `secret_files` and `scratch` (pod volumes named
`<part>-<volume>`, mounted in its container alone), its resources and its probes. It writes no
Deployment and no Service of the part's own; the coverage maps `parts.<part>` to
`Deployment <scope>/<runtime part> containers[<n>]`.

- A port the part serves on every address (`bind: all`, or no bind) is a further port of the
  runtime part's Service, named `<part>-<port name>` (or `<part>-<port>` without a name); the
  runtime's own port is then named after the runtime part. It is declared ingress of the runtime's
  pod, and a link to the part reaches that Service, its rules those of the runtime's pod: the
  pod has one NetworkPolicy, `allow-<runtime part>`, and the part none of its own.
- A port bound to loopback gets no container port, no Service port and no rule.
- A range of UDP ports (`udp_range`) gets no container port and no Service port (neither holds
  a range; the coverage entry `parts.<part>.ports[<i>]` names the range, mapped with loss). It
  is one ingress rule of `allow-<runtime part>` on UDP, `port` to `endPort`, open only to the
  peers of the links that reach it (a link to the part with no `to_port`, or one naming the
  range or a number inside it): the pods of a unit (`podSelector`, and `namespaceSelector` for
  another scope), and for an external part its `reach.address` as an `ipBlock` when that is an
  IP or a CIDR, or a host name the binding's `network.addresses` gives an address (with loss).
  An external part reached as pods of the cluster outside the architecture, `reach: {pods:
  {namespace: media, labels: {role: media-sender}}}` (at least one label; or a host name the
  binding's `network.addresses` gives such pods), is a peer by `namespaceSelector` (the
  namespace's name label) and `podSelector` (`matchLabels`), never an `ipBlock`, mapped; the
  check refuses another form and pods beside an address (`reach_pods_form`). An
  external part with no such address is no peer, a loss that names it; with no peer left, no
  rule is written. With no link that reaches it, `generate kubernetes` refuses the range
  (`udp_range_unlinked`, at `parts.<part>.ports[<i>].udp_range`), unless the port says `from:
  any`: then the rule is open to any source, mapped with loss ("open to any source by the
  author's from: any"). A link from a unit keeps its own rule for the part's other ports, and
  its egress rule carries the range. A link from pods outside the architecture to any unit is
  an ingress rule of the unit's pod from those pods on its served ports, as a link from a unit.
- The part's `egress` entries are egress rules of `allow-<runtime part>`, after the runtime
  part's own and before the DNS rule, and its destinations join the runtime part's in the
  pod template's `egress.cloudspec/destinations`. The `ess_system` part takes `egress` entries
  as a workload does ([generate kubernetes](../cli.md#generate-kubernetes)).
- The part's egress, its secrets and its scratch are checked against the runtime's pod by
  `cloudspec check kubernetes --declared`.
- What belongs to a pod, not to a container, is the runtime part's: `replicas`, `scale`,
  `spread`, `node`, `tolerations`, host directories (`volumes`), `network: host` and a
  `cluster_api` need of the part are each a loss, named.
- Refused by name: a `shape` other than `service` (`shape_unknown`), an isolation above a
  container's (`isolation_unmet`), no image (`image_missing`), a unix socket or FIFO port
  (`socket_no_kubernetes_form`), a UDP range no link reaches without `from: any`
  (`udp_range_unlinked`), and a volume `per` or `in` the part (`resource_unmapped`).
- Each container pulls as its own image requires: a part whose image is the binding's local
  image (`local_images.<part>`) gets `imagePullPolicy: Never` on its container alone, the
  coverage entry `binding.local_images.<part>` naming `containers[<n>].imagePullPolicy`; the
  runtime's container and every other keep the pod-wide policy (`--image-pull`, else the
  binding's `target.images`, else none written).

The `ess_runtime` contract states event delivery in `events`
(`contracts/core/ess_runtime.yaml`): the runtime POSTs each published event it is told to deliver,
one event per request, to the loopback URL of each consumer; the body is one JSON object with
`format`, `event`, `component`, `log`, `position` and `fields`; any 2xx is success and the
answer's body is not read; failures are retried without end, in commit order per component;
writes are not held back; delivery is at least once, and a consumer de-duplicates on component,
log and position. Delivery needs the component's state durable. Each consumer is delivered to on
its own: its own commit order per component, its own retry and its own position, so a consumer
that fails holds back only its own delivery; at least once per consumer.

A consumer with no saved position, such as one added to a running system, receives from the start
of its component's event log: every event committed there, then each new one. The state directory
counts only where the runtime keeps its own store durable: it keeps the logs and positions of the
components the runtime stores there, and nothing of a store the runtime does not keep itself.

A binding names the consumer in `ess_runtime.<part>.events`:

```yaml
ess_runtime:
  pool:
    events:
      to: {part: relay, port: inbox, path: /events}  # port by name or number; path default /
      events: [example.pool.JobQueued]               # or "*" for every published event
      timeout_ms: 2000                               # optional, 1 to 30000
```

It gives the runtime `CLOUDSPEC_ESS_EVENTS_URL` (`http://127.0.0.1:<port><path>`),
`CLOUDSPEC_ESS_EVENTS` (the names, comma-separated, or `*`) and, with a timeout,
`CLOUDSPEC_ESS_EVENTS_TIMEOUT_MS`, and the coverage maps the entry to them.

Several consumers are a list of such entries, one per part:

```yaml
    events:
    - {to: {part: archive, port: 8095}, events: [ledger.entries.EntryPosted], timeout_ms: 2000}
    - {to: {part: audit-log, port: inbox, path: /audit}, events: "*"}
```

It gives the runtime `CLOUDSPEC_ESS_EVENTS_CONSUMERS`, the part names of the consumers as written,
in the list's order, joined by commas (`archive,audit-log`), and per consumer
`CLOUDSPEC_ESS_EVENTS_<NAME>_URL`, `_EVENTS` and, with a timeout, `_TIMEOUT_MS`, where `NAME` is
the part name in upper case with `-` as `_` (`AUDIT_LOG`). A list of one is the list form. The
runtime is never given the single form and the list form together; it refuses both set at once.
The coverage maps `events` to `CLOUDSPEC_ESS_EVENTS_CONSUMERS` and each `events[<i>]` to the
variables of its consumer.

Either form is accepted only with `state` beside it (§ Durable state). Refused by name, at
`binding.ess_runtime.<part>.events`, or at `events[<i>]` for a consumer of a list:

| rule | when |
|---|---|
| `ess_events_form` | the contract states no `events`; the list names no consumer; the entry is no map or holds another field; `to` is missing, names no part or port, or holds another field; `path` is not absolute; `events` is missing, an empty list, holds a name that is not qualified or a name twice; `timeout_ms` is not a whole number from 1 to 30000 |
| `ess_events_consumer` | `to.part` is not beside this part; the part serves no TCP port by that name or number; the port is served on every address, not bound to loopback; a consumer of a list whose `NAME` an earlier one gives (two consumers on one part) |
| `ess_events_unpublished` | a name the system files (the directory form) declare as no event of the domain or system the part runs; with the artifact form the names are not read, and the note says so |
| `ess_events_state_not_durable` | every entry that passes the rest while the binding gives no `state`: without it these manifests keep no state of the runtime durable (no volume, no claim; a volume of the part is refused), so a restarted runtime would deliver new events under positions the consumer has seen. The note names the variables the runtime would be given and the field `binding.ess_runtime.<part>.state` that would allow them. |

The goldens hold the second container and its Service port; the ledger's archive beside it takes
the ledger's events (§ Durable state), the single form in `ess-directory`, and with the audit log
beside it the list form in `ess-artifact`.

### Durable state

The `ess_runtime` contract states durable state in `state` (`contracts/core/ess_runtime.yaml`):
given a state directory, the runtime keeps there the state of every component bound to durable
storage and reads it back when it starts; one runtime holds one directory, and a second runtime
started on it is refused by the runtime. Which components are durable is the configuration of
the system and of the runtime, not the deployment's.

A binding gives the directory in `ess_runtime.<part>.state`:

```yaml
ess_runtime:
  ledger:
    state:
      size: 1Gi                   # a Kubernetes quantity above zero
      storage_class: fast-local   # optional, a DNS subdomain; default: the cluster's default class
```

`generate kubernetes` then writes:

- a PersistentVolumeClaim `<part>-state` in the part's namespace, `ReadWriteOnce`, requesting
  `size`, with `storageClassName` when `storage_class` is given;
- a pod volume `state` of that claim, mounted read-write at `/var/lib/cloudspec/state` in the
  runtime's container alone (a part beside the runtime does not mount it), and
  `CLOUDSPEC_ESS_STATE_DIR=/var/lib/cloudspec/state` in the runtime's environment;
- the Deployment with one replica and `strategy: {type: Recreate}`: the old pod is gone before a
  new one starts, so two pods never hold the directory.

The path is fixed: the runtime reads it from `CLOUDSPEC_ESS_STATE_DIR`. The coverage maps
`binding.ess_runtime.<part>.state` to the claim, the volume and its mount, the variable and the
strategy. With `state`, an `events` entry is accepted (§ Parts beside the runtime).

Refused by name, at `binding.ess_runtime.<part>.state` but the last:

| rule | when |
|---|---|
| `ess_state_form` | the contract states no `state`; the entry is no map, holds a field other than `size` and `storage_class`, or names no `size` |
| `ess_state_size` | a `size` that is no Kubernetes quantity above zero: a number with no sign (digits and at most one `.`), then no suffix, `Ki` to `Ei`, `n`, `u`, `m`, `k`, `M` to `E`, or an exponent (`e3`, `E-2`) |
| `ess_state_storage_class` | a `storage_class` that is no DNS subdomain (RFC 1123 labels joined by dots, at most 253 characters) |
| `ess_state_replicas` | at `parts.<part>.replicas` or `parts.<part>.scale`: the part runs more than one replica, a scale rule runs it above one, or a search may change its replicas (`{value, vary}`) |

In the goldens the ledger has `state` and `events`: `fixtures/ess/directory.binding.yaml` a claim
of the default class and every event to the archive's port by name, `fixtures/ess/artifact.binding.yaml`
a claim of a named class and one event by name with a timeout.
