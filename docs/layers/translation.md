# 11. Translation

- **11 translation**: translators, sources, translations and their coverage, plans, releases,
  drift (`epic:translation`, `epic:ingestion`). A translator keeps every contract need, its
  constraints and its floor unchanged.
- A name of a source the format does not admit is written under a name derived from it, the
  same every time, and the one coverage entry of that object maps with loss and carries `renamed:
  {kind, original, label}` ([Layout](layout.md)). Two names that would give one derived name are refused by name. A
  refused object is left out and the rest is written; only a result the check refuses as a whole
  writes nothing. Such mappings today, of rendered Kubernetes manifests: a Secret name
  ([Secret names](kubernetes-manifests.md#secret-names)) and a workload name, written as its
  part's name ([Part names](kubernetes-manifests.md#part-names)).

## 11. Weft submission

weft runs a cloudspec specification itself and writes no translator. `cloudspec generate weft
--from <bundle|architecture> [--binding <file>] --out <submission.json>` writes one JSON document,
format `cloudspec-weft-submission/1`:

| member | what |
|---|---|
| `format` | `cloudspec-weft-submission/1` |
| `architecture` | the `cloudspec-architecture/2` document as JSON (a bundle is translated first), with the `command`, the `environment` variables and the `environment_files` the binding's `programs` gives a part (`docs/layers/hosts.md` § Programs), and `engine: <player>` on each contract need and contract part whose player the binding names (the bullet on contract needs below), and on a process the `grants` of each variable from a secret, which leaves its `environment` (the bullet on secrets below); otherwise unchanged |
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
  required file fails the start; `${home}` and `${runtime_dir}` of a path are written per node;
  a secret delivered as a variable is read after every entry, from a file of its own that the
  runtime writes with mode 0600 and removes when the process ends, so a delivered value wins over
  one of the same name in the files, and the binding names no path for it, `docs/layers/hosts.md`
  § Programs; weft takes such a variable as a grant, the bullet on secrets below),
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
  The classes of a workload's `node.apart` in a scope placed on a host are a loss
  (`parts.<part>.node.apart`): every workload of the scope runs on that host
  ([Workloads kept apart](infrastructure.md#workloads-kept-apart)).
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
- weft serves the runtime port `managed-services` with its built-in services and the engines it
  holds, each playing one contract; the binding names which one plays a need
  (`needs.<contract>.<name>.engine`, the key `generate kubernetes` and `generate systemd` read).
  A contract need of a workload that needs the port (no other part provides its contract, no
  contract part of it is declared, and the contract takes no other port, as `container_registry`
  takes `images`; § Derived runtime ports) and a contract part (a part whose kind is a contract,
  its name the need's name) map when the binding names the player: the entry has `source:
  binding`, and the submission writes the player on the need or the part in `architecture` as
  `engine: <player>`, the one form weft reads, since it reads the parts alone (a need or a part
  that names an `engine` already keeps it). The need's name is its first text field other than
  `contract` (`name`, `route`, ...). With no binding naming the player the need or the part is
  refused by name, `contract_unbound`, the note naming the contract, the name and the binding
  key; `fixtures/weft/broken/contract_unbound.yaml` is refused for that rule alone. Which players
  weft holds is not checked here. A link to a contract part stays refused as written above (no
  served port carries it).
- weft serves the runtime port `secret-store` with its own secret store: a client enters a
  value under the secret's name in the scope, and the runtime delivers it to a part it is
  granted to. A variable of a process from a secret, `<NAME>: {secret: <name>, key?: <key>}`,
  maps to a grant of the secret to its part (`cloud.secrets.SecretGrant`, layer 6): the
  submission writes it on the part in `architecture` as one entry of `grants`, `{secret:
  <name>, key: <key>, mode: EnvVar, target: <NAME>, pin: Latest}`, the key the variable names
  or else its name (`cloud.secrets.SecretGrant.key`), and takes the variable out of the
  part's `environment` (dropped when nothing is left), since weft passes each value of
  `environment` on as its text. The secret is named by its name, a DNS label
  (`cloud.secrets.SecretName`): one that is not is refused by the architecture check that runs
  first (`secret_name_form`; `fixtures/weft/broken/secret_name_form.yaml`), so no submission is
  written. The runtime delivers one grant per variable when an instance of the part starts:
  it writes the value into a file of its own, mode 0600, read after every environment file,
  and removes it when the process ends (`docs/layers/hosts.md` § Programs). The coverage entry
  `parts.<part>.environment.<NAME>` maps to `cloud.secrets.SecretGrant mode EnvVar` and names
  the secret and the grant's place, `grants[<i>]`. A variable that names a `key` maps with
  loss: the grant names the key, but weft's secret holds one value, which it delivers whole,
  where the block grants one key of a secret to one variable or file. A variable of a service
  or an agent from a secret stays refused (`weft_secret_variable_unsupported`), and
  so do an entry of `secrets` (`weft_secret_keys_unsupported`) and a secret file
  (`weft_secret_file_unsupported`); a process with either is refused as a part, below.
  `fixtures/weft/model-gateway-host-secrets.yaml`, the host gateway with the credential of each
  member of its pool as a variable from a secret, maps every part
  (`fixtures/weft/model-gateway-host-secrets.submission.json`).
- weft's apply route skips a part whose own entry `parts.<name>` is refused and no object inside
  it, so a process weft would run otherwise than written is refused as a part: without `run_as`
  (`weft_run_as_missing`; weft's `DefineWorkload` would answer `422` `run-as-missing`), under an
  isolation other than `none`, of a shape other than `daemon`, without a command, with a
  secret weft does not deliver to it (an entry of `secrets` or a secret file:
  `weft_process_secret_unsupported`; weft would run it without the secret), `per` a scope with no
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
  | `secrets (every key of a secret)` | part | every key of the secret the program reads |
  | `secret_files` | part | the file the program reads the secret from |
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
  | `weft_network_unsupported` | a port weft does not serve (a bare number, a UDP port, a `tcp_udp` port or a range of UDP ports, named with its address; a `published` TCP port; a port of a service or an agent), a contract port (an in port named with its address on the formation's network, `<part>:<n>`, or `no number`; an out port a link names as its `from_port` with the variable its caller would get, `<PORT>_ADDRESS=<part>:<n>`, or with the egress to the reach of an external part, [Addresses of contract ports](composition.md#addresses-of-contract-ports); any other out port with its direction), an egress of a service or an agent, an `endpoints` part (named with its `layer` and whether it is `dedicated`) |
  | `weft_socket_unsupported` | a unix socket or FIFO port of a service or an agent |
  | `weft_ess_system_unsupported` | a workload of kind `ess_system` (§ ESS systems) |
  | `weft_scope_pools_unsupported` | a scope that allows several node pools (`placement.pools`): weft reads one pool of a scope (`placement.pool`), so the scope would reach it unplaced |
  | `weft_secret_keys_unsupported` | an entry of `secrets`, a secret with every key: weft grants one value to one variable; the runtime must serve each key as one grant of that key to one variable or file (`cloud.secrets.SecretGrant.key`) |
  | `weft_secret_file_unsupported` | a secret file (`secret_files`) |
  | `weft_secret_variable_unsupported` | a variable of an `environment` from a secret on a service, an agent or a frontend: weft delivers a secret to a host process alone |
  | `weft_process_secret_unsupported` | a process with an entry of `secrets` or a secret file, which weft would run without the secret |
  | `weft_volume_unsupported` | a volume |
  | `weft_host_path_unsupported` | a host directory in the `volumes` of a service or an agent |
  | `weft_scratch_unsupported` | a scratch directory (§ Scratch directories) |
  | `weft_shape_unsupported` | a snippet of a shape other than `job` |
  | `weft_snippet_command` | a snippet without a command (a non-empty list of strings) |
  | `weft_snippet_environment` | a snippet environment that is not a map of scalars |
  | `weft_snippet_placement_unsupported` | a snippet in a placed scope: weft runs a snippet's Job on any node |
  | `weft_block_unsupported` | a part of any other block (a non-external actor, a node pool) |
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
