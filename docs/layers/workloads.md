# 5. Workloads

- **5 workloads**: a workload on three axes (package, shape, claims), its instances, services,
  jobs, schedules, sessions; the kind `agent` (`boundary.md` § Agents); what an instance holds
  (`claims`). A workload's image is a contract need on `container_registry` plus a digest. A
  workload declares its ports (§ 5 Workload ports).

## One workload per identity

A workload identity (`cloud.workloads.Workload.identity`, the component-level path of
`cloud.shared.WorkloadIdentity`) is held by at most one workload in state `Defined` in a scope.
`cloud.workloads.DefineWorkload` refuses an identity a `Defined` workload of the same scope holds
(`IdentityHeld`), and defines nothing. A `Retired` workload holds no identity, and the same
identity in another scope is free.

A new revision of a component therefore first retires the workload that holds the identity
(`cloud.workloads.RetireWorkload`), then defines its own. The scenarios
`blocks/scenarios/workloads-define-identity-*.yaml` run the refusal, and the identity free in
another scope or beside a workload of another identity; `workloads-retire-then-define.yaml` runs
that order.

The rule is held by that refusal, not by an invariant of the entity: an ESS entity invariant reads
its own row only and cannot compare it with the other rows (refused as `ESS-ENTITY-009`). The OPEN
above `cloud.workloads.Workload` in `blocks/5-workloads/workloads.yaml` names this.

## Container workloads

The fields below apply to a workload of kind `service` or `agent`, the kinds that run in a
container, and where named to kind `process` as well.

### Image by digest

A workload's `image`, and the runtime image an agent's package names (`package.runtime.image`),
is an artifact digest (`cloud.workloads.Workload.artifact_digest`): `<name>[:<tag>]@sha256:<64
hex>`, lower-case hex. The checker refuses any other reference, naming the part and the field
(`image_digest_missing`). An image a target's own store resolves by tag is not an architecture's:

- `target.images: local` (or `--image-pull never`) writes an image named by digest as
  `<name>:<tag>`, the tag from the reference or from `--image-tag <part>=<tag>`, the digest kept
  in `cloudspec/image-digest`;
- a bundle unit whose code names an image by `name:tag` on a local target, and whose bundle
  states a `sha256:` digest for that image, is translated with the image `<name>:<tag>@<digest>`:
  a runtime of the bundle's `runtimes` or of the binding's `runtimes` whose image is that name and
  tag (the tag in its image reference or its `tag`; a `runtimes` entry keyed by `<name>:<tag>`
  too) states it as its key, its `digest` or its image reference. Translation maps it, and
  `generate kubernetes` writes it as `<name>:<tag>` with `imagePullPolicy: Never` and the digest in
  `cloudspec/image-digest` (`cloudspec/image-digest.<part>` for a part [beside the
  runtime](runtimes.md#parts-beside-the-runtime));
- a bundle unit whose code names an image by `name:tag` alone on a local target, with no digest
  in its bundle, is translated with no `image`, with loss; the image is the binding's
  `local_images: {<part>: <name>:<tag>}`, which `generate kubernetes` reads from the bundle (or
  from a `--binding` file) and writes with `imagePullPolicy: Never` on that part's container alone,
  with loss and no `cloudspec/image-digest`, whatever the pod-wide policy gives the other
  containers (coverage `binding.local_images.<part>`); with `--image-pull always` or
  `if-not-present` it refuses the part (`image_missing`).

A contract need on `container_registry` names its image and its digest apart (§ Container
registry) and is not this rule's. A frontend's package is no image: its digest is
`package_digest_missing`'s (§ Frontends).

### Agent package

An agent workload names its agent document by digest, `package.agent.digest` (`sha256:<64
hex>`), with its bytes (`content_base64`) or the document itself (`document`) beside it for a
generator, and its runtime, `package.runtime`: an `image` by digest (§ Image by digest) or a
`role` whose runtime the binding names by digest (`roles.<role>.image`, refused as
`runtime_digest_missing` without one, by `check --binding` and at generation). The checker refuses an agent workload without either, one
finding per missing setting, naming it in its path (`agent_digest_missing`); a runtime image by
tag is `image_digest_missing`. The shapes are `service` (persistent, the default), `job` and
`schedule` (a `calendar` rule); `architectures/agents.yaml` has one agent of each, written by
hand.

### Checks

`checks: {<name>: <check>}` on a workload (`cloud.workloads.Process.checks`,
`cloud.workloads.CheckKind`); the names the Kubernetes generator knows are `ready`, `alive` and
`startup`. A check's `kind` and the fields it takes beside it:

| kind | fields | Kubernetes probe |
|---|---|---|
| `http` (also a check with no kind) | `path?` (default `/`), `port?` | `httpGet` |
| `tcp` | `port?`: the check passes when a TCP connection to it opens | `tcpSocket` |
| `exec` | `command`, `port?` | `exec` |
| `role` | `role`, `step`: the check the runtime bound to the role declares for the step | that check's probe |

A check with no `port` probes the workload's one served port. The checker refuses another kind
(`unknown_value`, at `checks.<name>.kind`) and a field its kind does not take, such as a `path`
on a `tcp` check (`check_form`). The systemd generator runs no probe and lists every check with
loss, a `tcp` check as a TCP connect to its port. The weft submission maps a `ready` check of kind
`exec` of a process, which the node runs, and refuses every other check of a process by name
(`weft_check_unsupported`, § 11). The agenticspec translator accepts the check kinds of
`translation/accepts.yaml`.

### Published ports

A served TCP port (`{port, bind}` or `{tcp, bind?}`, § Socket ports) may declare `published:
<n>` (`cloud.workloads.ServedPort.published`): the number callers name when it differs from the
number the process binds, as a Service on port 80 in front of a process on 8082. Callers name the
published number: a link's numeric `to_port` and a frontend's `forward` port (a link may also
name the port by its `name`). A check's `port` names the served number, which the probe reaches
in the pod. The checker refuses:

- `published` on a unix or FIFO port, on a port bound to loopback, or outside 1-65535
  (`unknown_value`);
- two TCP ports of one workload reached on one number (`published`, else the served number), one
  of them published (`port_published_twice`);
- a link whose numeric `to_port` is the served number of a port published on another
  (`unknown_value`).

The Kubernetes generator writes the containerPort and the Service `targetPort` as the served
number and the Service `port` as the published one; an Ingress forward reaches the Service on
the published number; the network rules match the served number, the port a NetworkPolicy sees
on the pod. The systemd generator refuses a published port by name
(`published_no_systemd_form`): a host has no mapping from one number to the other. The weft
submission refuses the port as before (`weft_network_unsupported`).

### Environment, arguments and secret files

A workload of kind `service` or `agent` declares the environment and the arguments of its
program, and any workload of kind `service`, `agent` or `process` the secrets it reads as files
(`cloud.workloads.Workload.environment`, `.args`, `.secret_files`; `cloud.workloads.EnvironmentValue`,
`cloud.workloads.SecretFile`). A process takes `environment` in the same spelling; its arguments
are its `command`. A secret is named, never given a value; its life and its delivery are in [Secrets](../secrets.md).
`architectures/workload-config.yaml` uses each form.

A value that differs per install (an address, a region, a flag) comes from the deployment
binding instead: `programs.<part>.environment` gives a service or an agent text variables beside
its own, read by `generate kubernetes` and `generate weft`; `generate systemd` refuses the service
or agent with them ([Programs](hosts.md#programs),
[Programs per target](runtimes.md#programs-per-target)). A variable the architecture sets as well
is refused (`program_given_twice`). `architectures/workload-config.binding.yaml` gives the service
`REGION`.

| field | what | example |
|---|---|---|
| `environment` | `{<NAME>: <text> \| {secret: <name>, key?: <key>}}`: a variable name is a letter or `_`, then letters, digits and `_`; a text is a string, a number or a bool; a secret's `key` defaults to the variable name | `{PORT: "8080", API_TOKEN: {secret: api-token}, DATABASE_URL: {secret: database, key: url}}` |
| `args` | `[<text>]`: the arguments of the container's program (the image's entrypoint) | `[--log-format, json]` |
| `secret_files` | `[{secret: <name>, key?: <key>, path: <abs>}]`: mounted read-only; every key of the secret as a file of the directory `path`, or with `key` that one key as the file `path` | `[{secret: tls, path: /etc/api/tls}]` |

The checker refuses another form of each (`unknown_value`), a secret file at a path that is not
absolute (`secret_file_relative`), and two secret files of one workload on one path
(`secret_file_path_twice`); `args` on a process is an unknown field (`unknown_field`). The
agenticspec translator maps a unit's `config.env` onto `environment` (`{secret: <name>}` as it
is) and `config.args` onto `args`, each variable and the arguments listed as mapped; a name or a
value of another form is refused (`unit_config_form`), a frontend's `config` is a loss (code in
the caller's browser has neither), and another member of `config` is listed as not read. A unit's
`config.secret_files` (agenticspec d34ea91: `[{path, secret, key?}]`) maps onto `secret_files`
field by field (`secret`, `key` and `path` keep their names), each entry listed as mapped with the
Secret and key the cluster must hold; a value that is no list, or an entry with another key or
without `secret` or `path`, is refused (`unit_config_form`). `fixtures/agenticspec/unit-files/`
has one unit with both forms. A binding's `{served_names: host_port}` (agenticspec 033f7f9)
reaches the bundle as the text agenticspec filled in, the comma-joined `<unit>:<port>` of each
port the unit serves and each export address; it maps onto `environment` as that text, and its
coverage entry names the binding's value it came from. Each unit's workload keeps the unit's
name, so the names hold where a workload is reached by its name (in Kubernetes, its Service in
the scope's namespace). `fixtures/agenticspec/served-names/` has one.

| target | `environment`: text | `environment`: secret | `args` | `secret_files` |
|---|---|---|---|---|
| Kubernetes | `env[].value`, in document order, after the variables the generator writes itself (an agent's document path and digest, then the address of each linked out port, `<PORT>_ADDRESS`, [Addresses of contract ports](composition.md#addresses-of-contract-ports)); then each variable of the binding's `programs.<part>.environment`, in name order | `env[].valueFrom.secretKeyRef` with the name and the key | `args` of the container | a `secret` volume mounted read-only at `path`; with `key`, `items: [{key, path: <key>}]` and `subPath: <key>`, so that one key is the file `path` |
| systemd (process) | one `Environment=` line per variable | refused, `environment_secret_no_systemd_form` | (no field: a process's arguments are its `command`) | with `key`, `LoadCredential=` from the host's credential store and `BindReadOnlyPaths=` at `path`; without `key`, refused, `secret_file_no_systemd_form` ([Secrets](../secrets.md#delivery-per-target)) |
| weft | `Process.environment`, the text variables (a number or a Boolean as its text) | on a process, a grant of the secret to the part, the variable its target, delivered at each start ([Secrets](../secrets.md#delivery-per-target)); on a service or an agent refused, `weft_secret_variable_unsupported` | `Process.command` after the program | refused, `weft_secret_file_unsupported` (on a process, the part too) |

- Kubernetes: no Secret object and no value is written. The coverage lists each secret reference
  with what the cluster must hold before the roll: `the cluster must hold Secret <namespace>/<name>
  (key <key>) before the roll`, or `(every key it holds)` for a secret file without `key`. The
  manifest check (`cloudspec check kubernetes`) counts a secret named in `environment` or
  `secret_files` as declared for the part. A declared variable the generator writes itself
  (`CLOUDSPEC_AGENT_DOCUMENT`, `CLOUDSPEC_AGENT_DIGEST` on an agent, `<PORT>_ADDRESS`) is refused
  (`environment_reserved`). A Secret in `secrets` becomes an `envFrom` `secretRef`, unless the
  workload also mounts it as a file through `secret_files`: then it is that file alone, with no
  `envFrom`, so its keys never reach the process as environment variables. The coverage lists
  such an entry of `secrets` as mapped to its secret volume and says why.
- systemd: a service or an agent is refused as a whole (`container_no_systemd_form`,
  `agent_no_systemd_form`), its environment and arguments with it. On a process a variable from a
  secret and a secret file without `key` are refused: systemd hands a
  credential to a process as a file under `$CREDENTIALS_DIRECTORY`, never as a variable, and an
  `Environment=` line would hold the value in the unit file. A secret file with `key` and a secret
  of `secrets` are delivered as credentials; [Secrets](../secrets.md) has the forms.
- weft: the text variables and the arguments map (§ 11); a service or an agent is refused by its
  kind as before. A secret form is refused by name with the note "weft does not run this yet":
  weft declares no form for a secret at start. A process with a variable from a secret is refused
  as a part, since weft's apply route would pass the reference as its text.

### Service shapes

A workload of kind `service` takes `shape` (`cloud.workloads.Workload.shape`,
`cloud.workloads.ShapeKind`): `service`, the default, long-lived replicas; `job`, run to its end,
one run per replica; `schedule`, a job started on its `calendar` (a cron rule,
`cloud.workloads.ScheduleSettings.calendar`); `daemon`, one instance on each node, with no
`replicas`. The Kubernetes generator writes a Deployment (a StatefulSet with a volume `per` it;
a volume `in` it is a PersistentVolumeClaim beside the object, § Volumes of a workload), a
Job (`parallelism` and `completions` the replicas), a CronJob or a DaemonSet; it refuses another
shape (`shape_unknown`) and shape `schedule` without a `calendar` (`shape_form`), as for an
agent. The manifest check expects that object for the part.

### Scratch directories

A workload of kind `service`, `agent`, `frontend` or `process` declares the writable directories
of each instance that no claim backs (`cloud.workloads.Workload.scratch`,
`cloud.workloads.ScratchDirectory`, `cloud.workloads.ScratchMedium`): empty when the instance
starts, gone with it. A program that writes run files beside secret files mounted read-only
needs one. `architectures/workload-scratch.yaml` gives one to a service, an agent and a frontend;
`architectures/workload-scratch-host.yaml` to two processes.

| field | what | example |
|---|---|---|
| `scratch` | `[{path: <abs>, size?: <n>Ki \| Mi \| Gi \| Ti, medium?: disk \| memory}]`: `path` is absolute (on a process under `run_as: deployer` it may start with `${runtime_dir}/` or `${home}/`); `size` is the most it may hold; `medium` defaults to `disk` | `[{path: /var/run/api}, {path: /tmp, size: 64Mi, medium: memory}]` |

The checker refuses, each with its file under `architectures/broken/`:

- `scratch_path_form`: a `scratch` that is no list, an entry of another form (another key, a
  `medium` other than `disk` or `memory`, a `size` that is no whole number with `Ki`, `Mi`, `Gi` or
  `Ti`), and a path that is not absolute, is the root, or has an empty, `.` or `..` segment;
- `scratch_path_twice`: a path an earlier entry of the workload names (a final `/` aside);
- `scratch_path_overlaps`: a path equal to, inside or holding a `secret_files` path, a host
  directory of `volumes` (its `mount`, or its `host_path` for `mount: same`) or the `mount` of a
  volume per instance of the workload or `in` it.

A path relative to the deploying user on a workload that does not run as the deploying user is
`deployer_path_without_deployer`, as for the other paths of § Paths of the deploying user.

The agenticspec translator maps a unit's `scratch` (agenticspec d34ea91: `[{mount, size?}]`, a
writable directory of each instance) onto the workload's `scratch` field by field: `mount` to
`path`, `size` to `size`. agenticspec names no medium, so none is written (`disk`). A value that is
no list, or an entry with another key, without `mount` or with a `size` that is no whole number
with `Ki`, `Mi`, `Gi` or `Ti`, is refused (`unit_scratch_form`).

| target | `scratch` entry |
|---|---|
| Kubernetes | an `emptyDir` volume `scratch-<i>` mounted read-write at `path`; `size` as `sizeLimit`, `medium: memory` as `medium: Memory` (a tmpfs counted against the container's memory limit) |
| systemd (process) | in memory `RuntimeDirectory=<rel>`, for a path `/run/<rel>` in a system unit or `${runtime_dir}/<rel>` in a user unit: created when the unit starts, removed when it stops; on disk `StateDirectory=<rel>`, for a path `/var/lib/<rel>` in a system unit, with loss: systemd keeps it across restarts and never empties it. A `size` is a loss: systemd limits no single directory. Refused (`scratch_no_systemd_form`): any other path, a directory on disk in a user unit (its state directory lies under `$XDG_STATE_HOME`, which the architecture cannot name) and a scratch directory of a process with `per` (one directory would serve every instance of the template unit) |
| weft | refused, `weft_scratch_unsupported` |

`<rel>` is one or more segments of letters, digits, `.`, `_` and `-`. A service, an agent and a
frontend are refused by systemd as a whole, their scratch directories with them.

The manifest check (`cloudspec check kubernetes --declared`) refuses a workload object whose
`emptyDir` mounts differ from the part's `scratch` (`scratch_mount_differs`, with the part and the
object's kind): a mount at a path no entry declares, of another medium or size limit, or
read-only, and a declared entry with no mount.

### Devices

A workload of kind `service` or `process` may ask for devices of its node: a GPU or another
accelerator it holds whole while it runs. Each entry names a class of `cloud.inventory.Device`
(`class_name`, the unit a node reports and the runtime wipes between holders) and how many the
workload needs; the runtime places it on a node that has them and binds them to the instance.
A slice of a GPU and an interconnect domain are the runtime's to cut and arrange, not a
workload's to ask for.

| field | what | example |
|---|---|---|
| `devices` | `[{kind: gpu \| accelerator, count: <n>, memory?: <n>Ki \| Mi \| Gi \| Ti, optional?: false}]`: `count` is a whole number of at least 1; `memory` is the least memory of one device (`cloud.inventory.Device.memory_bytes`); an `optional` device is one the workload runs without when its node has none, on its processor instead | `[{kind: gpu, count: 1, optional: true}]` |

The format table names the need `devices` (the runtime port N7, [Derived runtime
ports](runtime-ports.md)), so `cloudspec ports` lists it for each part that asks for a device.
The checker refuses, each with its file under `architectures/broken/`:

- `device_kind_unknown`: an entry with no `kind`, or one other than `gpu` or `accelerator`;
- `device_count_invalid`: an entry with no `count`, or one that is no whole number of at
  least 1;
- `unknown_value`: `devices` that is no list, an entry with another key, a `memory` that is no
  size and an `optional` that is no bool.

The architecture names a device by its kind alone. The name a cluster schedules it by belongs to
the target and is the binding's: `devices: {<kind>: {resource: <name>}}`, as
`devices: {gpu: {resource: example.com/gpu}}`.

`translate agenticspec` writes a unit's `claims.accelerators` above 0 as
`devices: [{kind: accelerator, count: <n>}]` on the service it becomes, as a `model` unit does;
on an agent or a frontend the claim is not expressed ([Layout](layout.md)).

| target | a `devices` entry |
|---|---|
| Kubernetes | a resource limit of the container, `resources.limits.<resource>: <count>`, the resource the binding names for its kind; refused without one (`device_resource_unbound`). `memory` and `optional` are a loss: a pod spec counts devices of a resource, and a pod with the limit waits for a node that has the device. A process is refused as a whole (`process_no_kubernetes_form`) |
| systemd (process) | systemd serves no devices: a required device is refused by the port it needs (`port_not_served`, port `devices`); an optional one is mapped with loss, the process reaching the host's devices itself and running without one |
| weft (process) | passed through (`cloud.inventory.Device`): the node reports its devices as inventory and serves them on the port `devices` |
