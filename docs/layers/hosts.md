# Hosts

An architecture may run on hosts rather than in a cluster: a workstation, a build host, a leased
machine. These constructs declare what such an architecture needs at design time; where it runs
and the check of each constraint at run time are the runtime's (D7 A).
`architectures/host-daemon.yaml` uses each of them; `architectures/host-services.yaml`
holds those a cluster can carry, with its Kubernetes golden.

## Process workloads

A workload of kind `process` is a program run on its scope's host, not in a container
(`PackageKind::Process`, `blocks/5-workloads/workloads.yaml`).

| field | what | example |
|---|---|---|
| `shape` | `ShapeKind`; a host daemon is `daemon` | `daemon` |
| `command` | the program and all its arguments, options included | `[poold, serve, --web, 127.0.0.1:9090]` |
| `environment` | a map from a variable name to a scalar or a secret by name, `{secret, key?}` (`cloud.workloads.Workload.environment`, § Environment, arguments and secret files) | `{POOLD_LOG: info}` |
| `isolation` | `IsolationLevel`; `none` is no sandbox, the process runs as a host user | `none` |
| `run_as` | `{user: <name> \| deployer}`; `deployer` is the user who deploys, resolved by the runtime at placement | `{user: deployer}` |
| `upgrade` | `restart` (the default), or `{reload: {signal, new_pid?}}`: the runtime sends the signal (its name without `SIG`) and does not restart the process, which may hand open sockets and running work to the new binary; `new_pid: true` when the process continues under another process ID, else (the default) it re-executes in place | `{reload: {signal: HUP}}` |
| `limits` | ceilings the host enforces: `{cpu_millis?, memory_mib?, open_files?}` (`cloud.workloads.Limits`); unlike `claims`, a reservation | `{open_files: 65536}` |
| `priority` | `{cpu: background \| normal \| interactive}`, the CPU share while the host is busy (`cloud.workloads.ProcessPriority`) | `{cpu: background}` |
| `devices` | `[{kind: gpu \| accelerator, count, memory?, optional?}]`: devices of the host the process holds while it runs (`cloud.inventory.Device`, [Devices](workloads.md#devices)) | `[{kind: gpu, count: 1, optional: true}]` |
| `stop` | `{grace?, kill?: main \| group \| mixed}`: the time between the stop signal and the kill, and what the stop reaches; `kill` defaults to `group` (`cloud.workloads.Stop`) | `{grace: 2h, kill: mixed}` |
| `prestart` | `[{command, privileged?}]`: commands run in order before the process; `privileged` runs one with the host's full rights (`cloud.workloads.PrestartStep`) | `[{command: [setup], privileged: true}]` |
| `restart` | `{policy: always \| on_failure \| never, delay?, keep_down_on_exit?: [<code>...]}` (`cloud.workloads.ProcessRestart`) | `{policy: always, delay: 10s}` |
| `environment_files` | `[{path, optional?}]`: files of variable assignments read at start, in order, a later file winning; an optional file may be missing; a secret delivered as a variable is read after every entry, from a file of its own (§ Programs) (`cloud.workloads.EnvironmentFile`) | `[{path: /etc/poold/env, optional: true}]` |
| `per` | a scope part: one process per instance of that scope, run in the scope of `in`; `${instance}` in `command`, an `environment` value or an `environment_files` path is the name of the instance, the node name (`cloud.infrastructure.Node.name`, § Scope placement) | `per: build-node` |

A duration (`grace`, `delay`) is a whole number and a unit: `<n>s`, `<n>m` or `<n>h`. The new
fields of `blocks/` live in `cloud.workloads.Workload` (`limits`, `process_priority`, `stop`,
`prestart`, `restart`, `environment_files`) and `cloud.workloads.Upgrade.new_pid`.

The checker refuses isolation `none` on a process without `run_as: {user}` (`run_as_missing`); an
`upgrade`, an `environment`, `limits`, `priority`, `stop`, `prestart`, `restart` or
`environment_files` of another form, and a `per` on a process that names no scope part
(`unknown_value`); and `${instance}` on a workload with no `per` (`instance_without_per`). The
Kubernetes generator refuses a process workload by name (`process_no_kubernetes_form`): a pod runs
containers, not a host's programs; beside it, each host setting by name: `limits_no_kubernetes_form`,
`priority_no_kubernetes_form`, `stop_no_kubernetes_form`, `prestart_no_kubernetes_form`,
`restart_no_kubernetes_form`, `environment_files_no_kubernetes_form`,
`new_pid_no_kubernetes_form`, `per_process_no_kubernetes_form` and, for each word naming
`${instance}`, `instance_no_kubernetes_form`. The systemd generator writes a unit for it
(§ systemd units).

## Programs

An architecture may name no program: which binary a process runs, and the file its secrets are
read from on one host, belong to one deployment. A deployment binding (layer 10, `--binding`)
gives them in its target-neutral section `programs`, a map from a part name to the part's
program:

| field | what | example |
|---|---|---|
| `command` | the program and all its arguments, as the part's `command` | `[/usr/bin/true, --listen, '127.0.0.1:8400']` |
| `environment` | optional: plain variables, a map from a name of the POSIX form `[A-Z_][A-Z0-9_]*` to a literal string, set beside the part's own `environment` | `{MODELS_DIR: /srv/example/models}` |
| `environment_files` | optional: absolute paths of files of variable assignments read at start, each as the part's `{path}` (required); `${home}/` or `${runtime_dir}/` on a process run as `deployer` (§ Paths of the deploying user) | `[/etc/example/pool.env]` |

```yaml
binding: model-gateway-host-a
architecture: model-gateway-host
programs:
  gateway:
    command: [/usr/bin/true, --listen, '127.0.0.1:8400']
  pool:
    command: [/usr/bin/true, --listen, '127.0.0.1:8401']
    environment_files: [/etc/example/pool.env]
  local-models:
    command: [/usr/bin/true, --listen, '127.0.0.1:8402']
    environment: {MODELS_DIR: /srv/example/models}
```

A workload of kind `service` or `agent` takes `environment` alone from `programs`: the values
that differ per install (an address, a region, a flag) without a second architecture, as
`{api: {environment: {REGION: example-region}}}`. A `command` or `environment_files` for one is
refused (`program_part_kind`, naming the field). Which generator reads which field:
[Programs per target](runtimes.md#programs-per-target).

A secret never goes in `environment`: the binding is a plain file, and its values reach the
submission, the unit file and the manifest as written. A secret reaches a process through the
secret-store port (a variable `{secret, key?}` of the part,
[Environment, arguments and secret files](workloads.md#environment-arguments-and-secret-files))
or an environment file.

A secret delivered as an environment variable to a host program (a grant of mode `EnvVar`,
`cloud.secrets.DeliveryMode`) goes into a file of its own. The runtime writes that file before
the start with mode 0600, reads it after every entry of `environment_files`, so a delivered value
wins over a variable of the same name in those files, and removes it when the process ends. The
binding names no path for it, and neither does the architecture: where the file lies is the
runtime's.

`check --binding` refuses by name: a program for a part the architecture lacks
(`binding_unknown_part`); for a part that is no process or snippet, an external part, or
environment files for a snippet (`program_part_kind`); no command, or one that is no non-empty
list of words (`program_command_empty`); an `environment` that is no map, a variable name
outside the POSIX form or a value that is no literal string, a number or a bool unquoted
included (`program_environment_name`); an environment file by a relative path
(`program_file_relative`); and a `command` or `environment_files` that the part names and the
binding gives too, or a variable the part's `environment` sets and the binding's sets too
(`program_given_twice`): a field or a variable comes from the architecture or from the binding,
never from both.

`generate weft --binding` and `generate systemd --binding` run that check first, then give each
named part the binding's fields: weft receives the part with its `command`, its
`environment_files` and the binding's variables in its `environment`, after the part's own (it
reads the parts, never the binding); systemd writes them as `ExecStart=`, `EnvironmentFile=` and
one `Environment=` line per variable. The coverage lists each such field, and each variable as
`parts.<part>.environment.<NAME>`, with `source: binding`. A process with a command from neither
is still refused (`weft_process_command`, `command_missing`). `generate kubernetes` does not read `programs`: it has no form for a
process. `fixtures/weft/model-gateway-host.binding.yaml` gives `architectures/model-gateway-host.yaml`
placeholder programs; with it `generate weft` maps every part and `generate systemd` writes every
unit.

## A local model runtime

A model runtime may run on the host beside the gateway, so a model name reaches a model on the
host's own device instead of a hosted provider. `architectures/model-gateway-host.yaml` has one:

- `local-models`, a process of shape `daemon` in the group `llm`, run as the deploying user, that
  serves a TCP port on loopback and provides `model_endpoint` on it. No program is named; the
  binding gives it one (§ Programs).
- It asks for one GPU, optional: `devices: [{kind: gpu, count: 1, optional: true}]`
  ([Devices](workloads.md#devices)). On a host without one it runs on the processor, slower.
- The gateway reaches it by a plain link to that port, `{from: gateway, to: local-models,
  carries: model_endpoint/1, to_port: models}`, a port weft carries a link on. The gateway names
  no need port and no route on this variant: which model names go to the local runtime and which
  to the hosted provider (reached through the gateway's egress) is the gateway program's
  configuration, which the binding gives with its program.
- `architectures/model-gateway.yaml`, the target model, types that choice: the gateway has two
  upstream needs on `model_endpoint`, `hosted` (linked to the external provider) and `local`
  (linked to `local-models`, a service there), and routes `chat` and `embed` to `hosted`,
  `local-chat` to `local` ([Model routes](workload-ports.md#model-routes)).

```yaml
local-models:
  kind: process
  shape: daemon
  in: llm
  package: {kind: process}
  isolation: none
  run_as: {user: deployer}
  devices:
  - {kind: gpu, count: 1, optional: true}
  ports:
  - {name: models, tcp: 8402, bind: loopback, protocol: http}
  provides:
  - {contract: model_endpoint/1, port: models}
```

`cloudspec ports` lists `devices` (N7) for `local-models` on both architectures. On weft the
host variant maps whole: the device is passed through, and the node reports the host's GPUs as
`cloud.inventory.Device`. systemd serves no devices and maps the optional one with loss; a required
device would be refused (`port_not_served`).

## Host directories

A workload of kind `service`, `agent` or `process` may mount host directories:
`volumes: [{host_path: <abs>, mount: same | <abs>, mode: ro | rw}]` (`cloud.workloads.HostPathMount`).
`mount: same` mounts the directory at its own path, for a daemon that reads the operating user's
checkouts at the same path on every node. The checker refuses a relative `host_path` or `mount`
(`host_path_relative`) and an entry of another form (`unknown_value`). The Kubernetes generator
writes a `hostPath` volume of type `Directory`, mapped with loss: node-local data, whatever the
node the pod lands on holds.

## Paths of the deploying user

A socket path (`unix`, `fifo`), a `host_path` and a `mount` other than `same` may start with
`${runtime_dir}/` or `${home}/`: the runtime directory or the home of the user who deploys,
resolved where the workload is installed. Any word of `command` (the program included) and any
`environment` value may name `${runtime_dir}` or `${home}` anywhere in it. The checker counts such
a path as absolute, and refuses a path, a word or a value naming one on a workload whose
`run_as.user` is not `deployer` (`deployer_path_without_deployer`); any other `${…}` start of a
path is a relative path (`host_path_relative`, `unknown_value`). The systemd generator writes them
as the specifiers `%t` and `%h` of the user manager, wherever they stand. The Kubernetes generator
refuses each by name (`deployer_path_no_kubernetes_form`), beside the refusal of its process
workload: a node has no deploying user. In a YAML flow sequence (`[…]`) a word starting with `${`
is quoted (`['${home}/bin/d', serve]`); unquoted, the document is no YAML, and the error says to
quote it.

## Socket ports

A served port (`cloud.workloads.ServedPort`) has one address: `{tcp: <n>}` (or `{port: <n>}`, the
form the translators write; a bare number is the same on every address), `{unix: <path>}` or
`{fifo: <path>}` (or one of § Ports below HTTP), with an optional `name`; `bind` and `protocol`
apply to TCP only. A unix socket or a FIFO is reached on its host's file system: a link to one names it in `to_port` and takes no
`protocol` word, since the protocol is the kind of the port. The checker refuses a link to a unix
or FIFO port from a part outside the target's scope (`socket_cross_scope`), and a port with no
single address, a relative socket path or a `bind` on a socket (`unknown_value`). The Kubernetes
generator refuses unix and FIFO ports by name (`socket_no_kubernetes_form`).

In `blocks/`, `cloud.architecture.Link` holds a `to_port` that names a port in `to_port` and a
numeric one in `port`; both and `protocol` are optional. A link names exactly one of `port` and
`to_port` (an invariant of the entity; `AddLink` refuses another form as `port-form`,
`LinkPortForm`), so a link to a unix or FIFO port carries no port number.

A unix or FIFO port may declare `activation` (`cloud.workloads.SocketActivation`): `none`, the
default, when the process creates the path itself, or `socket`, when the service manager creates
it and hands the open socket to the process (systemd socket activation, `sd_listen_fds`). The
checker refuses `activation` on a TCP port (`activation_form`) and any other value
(`unknown_value`).

## Data links

`LinkProtocol` is a closed list: `http`, `grpc`, `tcp`, `udp`, `ssh` (and `a2a`, `schedule`, which
the agenticspec translator writes; the format table lists them as `extra`). A link that moves a data
set declares `data: push | pull | both` (`cloud.architecture.DataDirection`), seen from the caller,
and names the data set in `carries`: a tree synced to a build node is `{from: daemon, to: node,
carries: tree, protocol: ssh, data: push}`, its products copied back `{..., carries: products,
data: pull}`. The checker refuses a protocol outside the list (`unknown_protocol`) and `data` on a
protocol that moves no data set (`udp`, `a2a`, `schedule`) or on none (`data_protocol`); `data` is
part of a link's identity, so two links that differ only in it are both declared. The Kubernetes
generator lists each data link in coverage, mapped with loss: the reach between the ends is kept,
the data set is moved by the runtime.

## Scope parity

An architecture may declare `parity: {scopes: [a, b], facts: [<name>...]}`, or a list of them
(`cloud.architecture.Parity` on `Formation`): work moves between the named scopes only when each
fact (a compiler commit, its targets, the version of another toolchain) has the same value in all
of them. The constraint is design-time; checking it at run time is the runtime's. The checker
refuses a parity naming a name that is no scope part (`unknown_parity_scope`) and one with fewer
than two distinct scopes, no fact or another form (`parity_form`). The Kubernetes generator maps
it with loss: checked by the runtime. The weft submission maps it: weft places a process of a named
scope, not `per` another scope, only on nodes whose named facts equal those of the other scopes'
nodes (§ 11).

## systemd units

`cloudspec generate systemd --from <bundle | architecture> --out <dir> [--scope <scope>]
[--binding <file>] [--coverage <file>]` writes the units of one scope, one file per unit, and the
coverage report (`cloudspec-coverage/1`, step `generate systemd`) at `--coverage`, else beside
the directory as `<dir>.coverage.json`, as `generate kubernetes` does (§ Layout). The architecture check runs first: on a
violation no unit is written. The scope is the one `--scope` names, else the one scope that holds
a workload; with several such scopes and no `--scope` the run stops (exit 2), as their units go to
different hosts. A part of another scope is listed as not selected. The scope's `placement` is
only noted (loss): systemd does not choose the host its units are installed on. Of a scope of
several `pools` it notes the default, where every process runs (a process takes no `node`).
The classes of a workload's `node.apart` are a loss: the units of a scope are installed on one
host.
`fixtures/systemd/host-daemon/<scope>` holds the units of `architectures/host-daemon.yaml`
for each of its scopes. `fixtures/systemd/host-pool/<scope>` holds those of
`architectures/host-pool.yaml` with its binding: the units a build-pool daemon runs with,
written by hand once and reproduced from the architecture (each host setting of § Process
workloads, a template unit and settings passed through).

| construct | unit |
|---|---|
| process, `run_as: {user: deployer}` | `user/<part>.service`, a user unit for the deploying user's `systemd --user` |
| process, `run_as: {user: <name>}` | `system/<part>.service` with `User=<name>` |
| `command` | `ExecStart=`, each word quoted for systemd (a placeholder of the deploying user as its specifier, every other `%` and `$` doubled; a word with a blank, a quote or a backslash in double quotes); a bare program name is looked up on systemd's fixed search path |
| `environment` | one `Environment=` line per text variable, in document order; a variable from a secret is refused (`environment_secret_no_systemd_form`) |
| `secrets`, `secret_files` with `key` | `LoadCredential=` from the host's credential store, `%t/credstore/<secret>[/<key>]`; a secret file also `BindReadOnlyPaths=%d/<secret>_<key>:<path>`; no value in the unit ([Secrets](../secrets.md#delivery-per-target)) |
| shape `daemon` or `service` (or none) | `Type=exec`, `WantedBy=default.target` (user) or `multi-user.target` (system) |
| shape `job` | `Type=oneshot`, no `[Install]`: started on demand |
| workload of kind `snippet` (shape `job` or none) | `user/<part>.service`, `Type=oneshot`, `ExecStart=` and `Environment=` as for a process, no `[Install]`: run as the deploying user (a snippet names no user) |
| `upgrade: restart` (the default) | no line: a new version starts with `systemctl restart` |
| `upgrade: {reload: {signal}}` | `ExecReload=/bin/kill -<signal> $MAINPID`: a reload restarts nothing; the process re-executes in place and systemd keeps tracking it |
| `upgrade: {reload: {signal, new_pid: true}}` | also `KillMode=process`: a clean exit of the old process after a hand-over does not kill its successor (loss: the successor is not tracked, and a stop reaches the main process only) |
| `restart` | `Restart=always`, `on-failure` or `no` by `policy`, `RestartSec=<delay>`, `RestartPreventExitStatus=<codes>`; not declared, `Restart=on-failure` on a daemon or service and no line on a job; policy `always` on a job is refused (`restart_no_systemd_form`) |
| `stop` | `TimeoutStopSec=<grace>`; `KillMode=process`, `control-group` or `mixed` for `kill` `main`, `group` or `mixed` (not declared: no line, systemd's default is `control-group`) |
| `limits` | `CPUQuota=` (1000 millicores = 100 %), `MemoryMax=<n>M`, `LimitNOFILE=` |
| `priority` | `CPUWeight=` 20, 100 or 1000 for `background`, `normal` or `interactive` |
| `prestart` | one `ExecStartPre=` per command, in order, `+` before a privileged one (in a user unit, loss: `+` lifts the sandbox only, the user manager has no more rights than its user) |
| `environment_files` | one `EnvironmentFile=` per entry, `-` before an optional one |
| `per: <scope>` | a template unit `<part>@.service`; loss: which instances run is not written, whoever installs starts one per instance of the scope; socket activation on it is refused (`socket_per_instance_no_systemd_form`) |
| unix or FIFO port, `activation: socket` | `<part>-<port>.socket` with `ListenStream=` or `ListenFIFO=`, `Accept=no`, `FileDescriptorName=<port>`, and the service's `Sockets=` |
| unix or FIFO port, `activation: none` | no unit: bound by the process |
| TCP port | no unit: the process binds it; below 1024 for a user other than root, loss (no `CAP_NET_BIND_SERVICE` is granted) |
| UDP port, `tcp_udp` port, range of UDP ports (§ Ports below HTTP) | no unit: the process binds it, mapped and named with its protocol; below 1024 for a user other than root, loss |
| host directory | `ReadOnlyPaths=` at its own path for `mode: ro`, `BindPaths=` or `BindReadOnlyPaths=` at another; read-write at its own path, `ReadWritePaths=` only when a protection setting (`ProtectSystem=`, `ProtectHome=`) is on, else no line |
| `scratch` | `RuntimeDirectory=<rel>` in memory at `/run/<rel>` (system unit) or `${runtime_dir}/<rel>` (user unit); `StateDirectory=<rel>` on disk at `/var/lib/<rel>` (system unit), with loss: kept, never emptied; a `size` is a loss; another path is refused (`scratch_no_systemd_form`), § Scratch directories |
| `${runtime_dir}`, `${home}`, `${instance}` in a path, a word of `command` or `prestart`, an `environment` value or an `environment_files` path | `%t`, `%h`, `%i`, wherever they stand |
| `claims` | no line, with loss: claims are a reservation, and a ceiling would cap all the work a daemon runs as its children (a ceiling is `limits`) |
| a check | no form (loss): systemd has no readiness probe |

Refused by name: a workload of kind `service` (`container_no_systemd_form`: a container image, and
the format gives a service no command), `agent` (`agent_no_systemd_form`), `frontend`
(`frontend_no_systemd_form`) and `ess_system` (`ess_system_no_systemd_form`, § ESS systems); a variable from a secret
(`environment_secret_no_systemd_form`) and a secret file without `key` (`secret_file_no_systemd_form`), § Environment,
arguments and secret files; a scratch directory with no such path (`scratch_no_systemd_form`), §
Scratch directories; a `resources` part (`resource_no_systemd_form`) and any other block (`block_no_systemd_form`); a process with an
isolation other than `none` (`isolation_no_systemd_form`), without `run_as` (`run_as_unset`: a
system unit without `User=` runs as root), without `command` (`command_missing`), of another shape
(`shape_no_systemd_form`), or whose part or port name is no unit name (`unit_name_invalid`); a
snippet of a shape other than `job` (`shape_no_systemd_form`), without a command
(`command_missing`) or with an environment that is no map of variable names to scalars
(`environment_no_systemd_form`); a
workload in no scope (`scope_missing`). Mapped with loss: a data link (the runtime moves the data
set), a link between scopes and egress (no network rule is written), a contract need, the border,
and `parity` (checked by the runtime).

A setting the architecture has no construct for is passed through by the binding, never written
into the architecture (the lower layers stay vendor-free): `systemd: {<unit>: {<section>: {<key>:
<value> | [<value>...]}}}`, where `<unit>` is the name of a unit the run writes
(`pool-daemon.service`, `refresh@.service`). Each key is appended to its section (a section the
unit lacks is added before `[Install]`), one line per value, and listed in coverage as mapped with
the note "unmodelled: passed through by the binding". A key the generator writes from the
architecture (`ExecStart=`, `KillMode=`, `CPUQuota=` and the others of the table above, or one the
unit already has) is refused (`systemd_setting_modelled`), and so is a section, key or value that
is no single line of a unit file (`systemd_setting_invalid`) and a unit the run does not write
(`systemd_unit_unknown`); a unit of a part in another scope is listed as not selected.
`ProtectSystem=` or `ProtectHome=` passed to a service (other than `no` or `false`) is the
protection setting that brings `ReadWritePaths=` for its read-write host directories. `generate kubernetes` maps each passed unit with loss: it writes no unit.

Unlike `generate kubernetes`, which writes nothing when a part is refused, `generate systemd`
writes every unit it can and exits 1 when anything was refused: a host target typically refuses
the constructs of a cluster beside the processes it does run, and each refusal is named in the
coverage report and on stderr.
