# Commands

`cloudspec` is one command with a verb and, for most verbs, a target. Run without arguments it
prints this usage and exits 2:

```text
cloudspec translate agenticspec --from <bundle> --out <architecture.yaml> [--coverage <file>]
cloudspec translate kubernetes --from <directory> --out <architecture.yaml> [--coverage <file>]
    [--namespace <name>] [--node-group-label <key>]... [--pools <architecture>] [--strict-pools]
    [--scope-tolerations <pods|admission>]
    [--fail-on <rule>]...
cloudspec generate kubernetes --from <bundle-or-architecture> --out <dir>
    [--image-pull <always|if-not-present|never>] [--image-tag <unit>=<tag>]... [--binding <file>]
    [--coverage <file>]
cloudspec generate weft --from <bundle-or-architecture> [--binding <file>] --out <submission.json>
cloudspec generate systemd --from <bundle-or-architecture> --out <dir> [--scope <scope>]
    [--binding <file>] [--coverage <file>]
cloudspec check kubernetes --dir <dir> --declared <bundle-or-architecture> [--binding <file>]
    [--coverage <file>] [--cluster-host <cidr>]
cloudspec render html --from <bundle-or-architecture> [--coverage <coverage.json>]
    [--check <check.json>] [--binding <file>] --out <page.html> [--model <model.json>]
    [--embeddable]
cloudspec check [--json] [--strict] [--load <profile>] [--binding <file>] [--known <file>]
    [--repositories <dir>] <architecture-or-contract>...
cloudspec check --json [--strict] [--known <file>] [--repositories <dir>] --batch
    [--binding-beside] <architecture-or-contract>...
cloudspec simulate --load <profile> --seed <n> [--json] [--detail] <architecture>
cloudspec simulate --load <profile> --seed <n> [--json] [--detail] --batch <architecture>...
cloudspec compare --measured <snapshot> --simulated <simulate.json> [--tolerance <file>]
    [--seed <n>] [--json]
cloudspec ports [--json] [--binding <file>] <bundle-or-architecture>
cloudspec format --ir <blocks-ir.json> --table <table.yaml> --ports <ports.yaml> --out <format.json>
cloudspec reference --ir <blocks-ir.json> --blocks <dir> --contracts <dir> --format <format.json>
    --out <dir> [--source-base <url>] [--page-bound <elements>]
```

Build it as [Getting started](getting-started.md) shows; the examples below run it with
`cargo run -p cloudspec --`.

## Common to every command

- **Inputs.** An architecture is a `cloudspec-architecture/2` document
  ([The architecture format](layers/layout.md)). Where a command takes
  `<bundle-or-architecture>`, it also reads an agenticspec deployment bundle and translates it in
  memory first.
- **The check runs first.** `translate`, `generate` and `render` run the architecture check on
  the architecture they write or read. On a violation they print the check's report and exit 1;
  a translation lists each violation as refused, by rule name.
- **Coverage.** Every translation and generation writes a coverage report (`cloudspec-coverage/1`):
  each object of the input, mapped, mapped with loss, refused by rule, or not expressed. A refused
  object stops the run with exit 1, and the report is still written and names the rule. A not
  expressed object (status `not_expressed`, with its `reason`) is one cloudspec does not express
  yet: it is left out, counted apart, and the run goes on
  ([The architecture format](layers/layout.md)).
- **Runtime ports.** A generation also refuses, as `port_not_served`, each runtime port the
  architecture needs that its target does not serve, naming the port (`port`) and the part and
  field that need it (`object`, `parts.<part>.<field>`); see [ports](#ports).
- **Deterministic.** The same input gives the same bytes.
- **Exit codes.** 0: done, or valid. 1: a refusal or a violation, with the report. 2: a usage
  error (a missing or unknown flag), with the reason on stderr. `translate kubernetes` also exits
  3 on a refusal its `--fail-on` names ([its table](#translate-kubernetes)).

## check

```text
cloudspec check [--json] [--strict] [--load <profile>] [--binding <file>] [--known <file>]
    [--repositories <dir>] <architecture-or-contract>...
cloudspec check --json [--strict] [--known <file>] [--repositories <dir>] --batch
    [--binding-beside] <architecture-or-contract>...
```

The architecture check reads `cloudspec-architecture/2` documents, contract documents
(`cloudspec-contract/1`), KPI bindings (`cloudspec-kpi-binding/1`) and measured snapshots
(`cloudspec-measured/1`, [Measured KPIs](layers/measured.md)), and refuses each violation by
the name of its rule. Without `--json` it
prints one line per file, then one line per violation and per warning:

```console
cargo run -p cloudspec -- check architectures/journeys.yaml
```

```text
architectures/journeys.yaml: valid, 3 warnings
architectures/journeys.yaml: cart [single_point_of_failure] warning: journeys[1] checkout: cart has one instance; required links lead to it from customer, so its failure fails checkout
...
```

- `--json` prints a JSON array, one object per file: `file`, `format` (the document's own
  `format` as read, such as `cloudspec-architecture/2`, `cloudspec-contract/1`,
  `cloudspec-kpi-binding/1` or `cloudspec-measured/1`; null when the file has no `format` string
  or could not be read), `architecture`, `parts` and `links` (counts), `valid`, `violations` (each `{rule, gate, message, subject}`), `warnings`,
  `resilience` (on a document with journeys), `load` (with `--load`), `binding` (with
  `--binding`) or `not_run` (without it), `known` and `stale` (with `--known`) and `kpis`, the
  count per rule. Each count is a row of `kpis/catalogue.yaml` with direction `lower`
  ([KPIs](layers/evaluation.md#kpis)). On an architecture `kpis` also holds the measured KPIs
  of [KPIs of the check](#kpis-of-the-check), and `kpi_notes` names the workloads a KPI counted 0
  for want of a claim. On an architecture, `ports` lists the runtime ports it needs, as
  [ports](#ports) answers them. A file that cannot be read gives `{file, format, valid: false, error}`.
  A part name given twice under `parts` is such an error, and it names each declaration by its
  line and its kind: part names are one namespace, whatever the block.
- A value a search may change, written `{value, vary}` (`vary` a list or `{min, max, step}`), is
  checked as its `value`, and each entry of a list against the values of an enum field;
  `simulate` and `generate` read `value` ([The architecture format](layers/layout.md)).
- `--strict` makes warnings violations. The rules whose findings are warnings are
  `node_apart_unmet`, `single_point_of_failure` and `tier_missing`.
- `--load <profile>` also checks a load profile (`cloudspec-load/1`) against each architecture.
- `--binding <file>` checks each architecture against one binding as well, the file that says
  for one deployment which transport carries a session port, which certificate an endpoint
  has, which program a process runs, which address a host name stands for and which image runs
  a role. Ten rules read it: `session_without_channel`, `certificate_missing`,
  `binding_unknown_part`, `binding_address_form` (on `network.addresses`), on its `programs`
  `program_part_kind`, `program_command_empty`, `program_environment_name`,
  `program_file_relative` and `program_given_twice`, and on its `roles`
  [`runtime_digest_missing`](#rule-runtime_digest_missing): an agent whose runtime is given by
  role (`package.runtime.role`) that the binding maps to an image (`roles.<role>.image`) without
  its digest, the rule `generate kubernetes` refuses it by too. Without `--binding` they do not
  run: each report lists them in `not_run`, and the text form prints a line `not run without
  --binding`.
- A binding's `programs` gives a process or a snippet the program the architecture leaves out:
  `programs: {<part>: {command: [<argv>...], environment?: {<NAME>: <string>},
  environment_files?: [<absolute path>...]}}`, and a service or an agent its `environment`
  alone. `generate weft`, `generate systemd` and `generate kubernetes` apply it; the fields are
  in [Programs](layers/hosts.md#programs), which target reads each in
  [Programs per target](layers/runtimes.md#programs-per-target).
- `--known <file>` holds each report to a list of violations a consumer accepts for now, a YAML
  or JSON list of `{rule, subject, reason, file?}`. A finding an entry names moves from
  `violations` or `warnings` to `known`, with the entry's reason, and does not fail the run. An
  entry with no such finding is listed in `stale` and fails the run, as does any violation no
  entry names. A list that cannot be read or has a malformed entry exits 2.
- `--repositories <dir>` resolves a contract named in the form `<repository>@<revision>:<path>`
  against the local clone `<dir>/<repository>`, read with git at that revision; git never
  fetches. A contract whose operations name an ESS domain is then held to that domain. Without
  the flag that form is refused as `contract_remote_unsupported`.
- `--batch` checks many documents in one run and prints one object, `{"results": [...]}`, one
  entry per path in argument order. Each entry is, byte for byte, the object a run on that path
  alone prints. It needs `--json`. With `--batch`, `--known` entries each name their `file`.
- `--binding-beside` (with `--batch` only) checks each `<dir>/<name>.yaml` with
  `<dir>/<name>.binding.yaml` when that file exists, and without a binding when it does not.
  `--binding` with `--batch` is a usage error.

```console
cargo run -p cloudspec -- check --binding architectures/broken/certificate_missing.binding.yaml \
  architectures/broken/certificate_missing.yaml
```

Exit 0 when every file is valid, 1 when one is not. The binding rules are in
[Bindings in the check](layers/runtimes.md#bindings-in-the-check), and hosted contracts in
[Hosted contracts against their domain](layers/contracts.md#hosted-contracts-against-their-domain). The
fields of the JSON answer are in [The architecture format](layers/layout.md); the rules are
listed under [Rules of the check](#rules-of-the-check).

### KPIs of the check

Beside the count per rule, `kpis` of an architecture holds three measured KPIs, each a whole
number with its row in `kpis/catalogue.yaml`. They move with the replicas of a workload, so a
search over replica counts ranks its variants by them; each value a search may change counts at
its `value`. A workload is a part of a workload kind that is not external.

| KPI | what | direction |
|---|---|---|
| `requested_cpu` | over every workload, its replicas times its `claims.cpu_millis`, in millicores; a workload without that claim counts 0 and `kpi_notes.requested_cpu` names it | `lower` |
| `requested_memory` | over every workload, its replicas times its `claims.memory_mib`, in MiB; a workload without that claim counts 0 and `kpi_notes.requested_memory` names it | `lower` |
| `spread_headroom` | over every workload, summed: its replicas less the most of them one node, zone or pool may hold, by the failure domains `single_point_of_failure` judges; required apart over the zones of a pool, the fullest zone holds the replicas divided by the zones, rounded up | `higher` |

On `architectures/journeys.yaml`, the replicas of search at 3 give `requested_cpu` 1900,
`requested_memory` 1600 and `spread_headroom` 3; at 6, 2500, 2368 and 6.

## check kubernetes

```text
cloudspec check kubernetes --dir <dir> --declared <bundle-or-architecture> [--binding <file>]
    [--coverage <file>] [--cluster-host <cidr>]
```

The manifest check holds a directory of manifests to the architecture it was generated from. It
prints a `cloudspec-check/1` report, `valid` and `violations` (each `{manifest, document, path,
rule, message}`), and exits 0 when valid, 1 otherwise. It refuses a secret or an egress reference
the architecture does not declare and a secret value, an object the architecture needs that is
missing, a refused entry in the coverage report, and a StatefulSet whose claim templates changed
and must be replaced. The coverage report is read from `--coverage`, else from
`<dir>.coverage.json`; a `not_expressed` entry in it is left out, never refused. An `ipBlock` egress rule to a host name's address is declared only by the
binding that gave the address (`--binding <file>`, its `network.addresses`,
[Bindings in the check](layers/runtimes.md#bindings-in-the-check)); without it the rule is refused
(`egress_undeclared`). A binding that says the cluster serves no Ingress (`target.ingress: none`)
needs none, refuses an Ingress (`ingress_not_served`) and a frontend's forward nothing carries
(`forward_unrouted`, [A cluster without an ingress controller](#a-cluster-without-an-ingress-controller)).

A binding that gives a host name the token `cluster-host` gets a placeholder as the peer of its
rule ([An address resolved at apply time](#an-address-resolved-at-apply-time)). The check accepts
the placeholder when that binding gives the host the token and the list beside the directory,
`<dir>.placeholders.json`, holds it with its host. It refuses a placeholder the list does not hold
(`placeholder_unlisted`) and a directory with a placeholder and no list
(`placeholder_list_missing`). `--cluster-host <cidr>` checks the directory after the apply step:
each host name the binding gives the token stands for that CIDR, and a placeholder left anywhere is
refused (`placeholder_unresolved`). A value that is no CIDR, or a CIDR of every address (prefix
length 0), stops the check with exit 2.

```console
cargo run -p cloudspec -- check kubernetes --dir manifests --declared architectures/minimal.yaml
```

## generate kubernetes

```text
cloudspec generate kubernetes --from <bundle-or-architecture> --out <dir>
    [--image-pull <always|if-not-present|never>] [--image-tag <unit>=<tag>]... [--binding <file>]
    [--coverage <file>]
```

Writes plain Kubernetes manifests, one file per object, into `<dir>`, and the coverage report at
`--coverage`, else beside the directory as `<dir>.coverage.json`. Then it runs the manifest check
on its own output and prints its report. Network rules are NetworkPolicies, default deny. A
Namespace's file is `00-namespace-<namespace>.yaml`, so `kubectl apply -f <dir>` creates it
before the objects in it ([The order of the written files](layers/kubernetes-manifests.md#the-order-of-the-written-files)).

- `--binding <file>` names, for one deployment, the runtime of a role, the engine of a contract
  need, the images an image build provider built, the target's registry and the resource a
  device kind is scheduled by (`devices: {gpu: {resource: <name>}}`,
  [Devices](layers/workloads.md#devices)), and the runtime of an ESS system with its system files
  (`ess_runtime`, [ESS systems on Kubernetes](layers/runtimes.md#ess-systems-on-kubernetes); a
  directory it names is relative to the binding file) and its durable state (`state`, a claim of
  a size, [Durable state](layers/runtimes.md#durable-state)). Its `programs` gives a service or an
  agent the variables that differ per install: each variable of `programs.<part>.environment` is
  an `env[].value` after the variables the architecture sets, in name order, listed in the
  coverage with `source: binding` ([Programs](layers/hosts.md#programs)). The check runs against
  the binding first; a `command` or `environment_files` for a service or an agent is refused
  (`program_part_kind`). Its `network.addresses` (`{<host name>: <IP, CIDR, cluster-host or
  {namespace, labels}>}`) gives the address a host name of an egress entry stands for: the entry
  becomes an `ipBlock` rule with its port, mapped with loss; a value `{namespace, labels}` gives
  pods instead, and the rule names them, mapped; a host name it gives none gets no rule, and its
  loss names the field. The token `cluster-host` stands for the address of the host the cluster
  runs on, put in place when the manifests are applied ([An address resolved at apply time](#an-address-resolved-at-apply-time)).
  A link that names an out port of a unit (`from_port`) to an external part is carried the same
  way, as the egress entry `{to: <part>}` to the part's reach, written once when the unit has that
  entry ([Addresses of contract ports](layers/composition.md#addresses-of-contract-ports)).
  A unit with any egress entry may reach the cluster's resolver (UDP and TCP 53).
- `--image-pull` sets `imagePullPolicy` on every container. Without it, a bundle whose binding
  says `target.images: local` gets `Never`. A container whose image is the binding's local
  image (`local_images.<part>`) gets `Never` on its own, and the other containers of its pod
  keep the policy; `--image-pull always` or `if-not-present` refuses such a part
  (`image_missing`).
- `--image-tag <unit>=<tag>` (repeatable) names the tag of a locally built image, which a local
  cluster finds by `name:tag` only. A registry image is always written as `name@sha256:<digest>`.

```console
cargo run -p cloudspec -- generate kubernetes \
  --from fixtures/agenticspec/workload/workload.bundle.yaml --out manifests-worker \
  --image-pull if-not-present
```

What each construct becomes: [Container workloads](layers/workloads.md#container-workloads).

### An address resolved at apply time

The host a local cluster runs on has an address that differs per machine. A binding that names it
by the token `cluster-host` (`network.addresses: {peer.example: cluster-host}`) works on every
machine unchanged. `generate kubernetes` writes the peer of the host's rule as the placeholder
`<cluster-host:<host name>>`, here `<cluster-host:peer.example>`. The placeholder is no CIDR, so a
cluster refuses a NetworkPolicy that still holds it; it never opens a rule. Beside the directory,
`<dir>.placeholders.json` (`cloudspec-placeholders/1`) lists each placeholder written,
`{placeholder, host, token}`. The coverage records the rule mapped with loss, "address resolved at
apply time".

The apply step: set `dir` to the output directory and `CLUSTER_HOST_CIDR` to the host's address as
a CIDR (one address is `/32`, or `/128` for IPv6), replace each placeholder, check the result with
that address and apply it only when the check passes:

```sh
dir=manifests
CLUSTER_HOST_CIDR=192.0.2.10/32
for f in "$dir"/*.yaml; do sed "s|<cluster-host:[^>]*>|$CLUSTER_HOST_CIDR|g" "$f" > "$f.next" && mv "$f.next" "$f" || exit 1; done
cloudspec check kubernetes --dir "$dir" --declared app.yaml --binding app.binding.yaml \
  --cluster-host "$CLUSTER_HOST_CIDR" && kubectl apply -f "$dir"
```

The check refuses a placeholder the step left in place (`placeholder_unresolved`), an address
other than the one it names (`egress_undeclared`), and stops on a value that is no CIDR or is every
address (`0.0.0.0/0`, `::/0`).

`check kubernetes` reads two files beside the manifest directory, not inside it: the coverage
report `<dir>.coverage.json` and the placeholder list `<dir>.placeholders.json`. A step that works
on a copy of the manifests copies both beside the copy, under the copy's name; `--coverage <file>`
names the report instead, and the placeholder list has no flag, so it is always copied. Without
the report the check refuses `coverage_missing`; a placeholder with no list beside it is refused
`placeholder_list_missing`.

```sh
cp -R manifests applied
cp manifests.coverage.json applied.coverage.json
cp manifests.placeholders.json applied.placeholders.json
```

### A cluster without an ingress controller

A frontend's route and its forwards (a UI unit's `upstream`) are written as an Ingress, which
only an ingress controller on the cluster serves. The binding's `target.ingress` says how the
cluster serves Ingress objects; a binding without it gets the Ingress with no class.

```yaml
target:
  ingress: {class: <name>}   # every Ingress carries ingressClassName: <name>
```

A local cluster that runs no ingress controller says `none`. Then no Ingress is written, and a
frontend is served by its own Service on its route port, which a port forward or whatever the
target puts before the Service reaches from outside the cluster. Its forwards have no Ingress to route
them, so the frontend's static-file server carries them: under the files lowering
([The files lowering](layers/workload-ports.md#the-files-lowering)), `frontend.forward_args`
marks the server as able to forward. These arguments follow `args` once per forward, with
`${path}` (the forward's path), `${service}` (the Service of the unit it reaches),
`${service_port}` (its port), `${port}` and `${root}` filled in. Which arguments a server takes is
the binding's choice:

```yaml
target:
  ingress: none
frontend:
  lowering: files
  args: [--port, "${port}", --root, "${root}"]
  forward_args: [--forward, "${path}=http://${service}:${service_port}"]
images:
  static_server: <ref>@sha256:<64 hex>
```

For the forward `/api/` to `api` on port 9000 the server gets `--forward /api/=http://api:9000`,
and a network rule lets the frontend's pods reach `api` on 9000 (and the cluster's resolver).
Without `forward_args`, or under the image lowering, each forward is refused by name,
`forward_needs_ingress`, naming its path and unit; a public endpoint before a frontend, the host
of an Ingress rule, is refused (`endpoint_needs_ingress`). `fixtures/kubernetes/web-bundle-no-ingress/`
is the output for `fixtures/cloudspec/web-bundle.no-ingress.binding.yaml`.

`check kubernetes --binding <file>` with `target.ingress: none` needs no Ingress, refuses one in
the directory (`ingress_not_served`), and refuses a forward no container of its frontend carries
by the arguments of `forward_args` (`forward_unrouted`). A directory written for a cluster with an
ingress controller fails that check before it is applied to one without.

### A cluster that adds a scope's tolerations

A scope's `tolerations` are written into the pod template of each workload of the scope. A
cluster whose admission adds them to every pod of the namespace says so in the binding, and then
no pod template carries them; the coverage lists `parts.<scope>.tolerations` with
`source: binding`:

```yaml
scope_tolerations: admission   # pods, the default, writes them into each pod template
```

## generate systemd

```text
cloudspec generate systemd --from <bundle-or-architecture> --out <dir> [--scope <scope>]
    [--binding <file>] [--coverage <file>]
```

Writes the systemd units of one scope, one file per unit (`user/` for units of the deploying
user, `system/` for units of a named user), and the coverage report as `generate kubernetes`
does. The scope is the one `--scope` names, else the one scope that holds a workload; with
several and no `--scope` the run stops with exit 2. A binding's `systemd` entry passes settings
the architecture has no construct for. A binding's `programs` gives a process its
`ExecStart=` and `EnvironmentFile=` lines where the architecture names no command or environment
file, and an `Environment=` line for each variable of its `environment`
([Programs](layers/hosts.md#programs)); the check runs against the binding first, and the
coverage lists each field so given with `source: binding`.

```console
cargo run -p cloudspec -- generate systemd --from architectures/host-daemon.yaml \
  --scope workstation --out units
```

What each construct becomes: [systemd units](layers/hosts.md#systemd-units).

## generate weft

```text
cloudspec generate weft --from <bundle-or-architecture> [--binding <file>] --out <submission.json>
```

Writes one `cloudspec-weft-submission/1` document for weft, which runs an architecture itself:
the architecture, the binding, the coverage report and the digests of the first two. It prints
the sha256 of the file it wrote.

weft reads the parts of the architecture alone. With `--binding`, the check runs against the
binding first, and each part the binding's `programs` names goes into the submission with the
binding's `command`, the variables of its `environment` in the part's `environment` and its
`environment_files` ([Programs](layers/hosts.md#programs)); the coverage lists each of those
fields and variables with `source: binding`. A process with no command from
either is refused (`weft_process_command`).

A contract part, and a contract need no part provides, is played by the built-in service of the
runtime or the engine the binding names (`needs: {<contract>: {<name>: {engine: <player>}}}`, a
contract part by its own name): the submission writes the player on the need or the part as
`engine`, and the coverage lists it with `source: binding`. With no player named it is refused
(`contract_unbound`).

```console
cargo run -p cloudspec -- generate weft --from architectures/model-gateway-host.yaml \
  --binding fixtures/weft/model-gateway-host.binding.yaml --out submission.json
```

weft runs snippets and host processes. Of a process, its command, `run_as: deployer`,
`prestart`, `stop`, `restart`, environment and environment files, `limits`, `priority`, the
devices it asks of its node (passed through),
`upgrade` (restart, or a reload that keeps the process ID), a `ready` check of kind `exec`, a
`parity`, its scope's placement and `per` map. What weft does not run is refused by name in the
coverage report, for example:

| refusal | what |
|---|---|
| `weft_open_files_unsupported` | `limits.open_files` of a process |
| `weft_check_unsupported` | a check of a process the node does not run: one not named `ready`, or of a kind other than `exec` |
| `weft_process_field_unsupported` | a process reloading to a new process ID (`upgrade.reload.new_pid: true`) or reading a required environment file whose path names `${instance}` |
| `weft_new_pid_unsupported` | `upgrade.reload.new_pid: true` |
| `weft_instance_unsupported` | each `prestart` word or `environment_files` path naming `${instance}`, and that environment file |
| `weft_service_unsupported` | a workload of kind `service` |

A refused member leaves its part mapped with loss; a process weft would run otherwise than
written is refused as a part. Every refusal is listed in
[Weft submission](layers/translation.md#11-weft-submission).

```console
cargo run -p cloudspec -- generate weft --from fixtures/weft/snippet.yaml \
  --out snippet.submission.json
```

The members and what weft does with them: [Weft submission](layers/translation.md#11-weft-submission).

## translate agenticspec

```text
cloudspec translate agenticspec --from <bundle> --out <architecture.yaml> [--coverage <file>]
```

Reads an `agenticspec-deployment/1` bundle and writes the architecture and its coverage report,
`<stem>.coverage.json` beside it unless `--coverage` names another path. A bundle object the
translation refuses stops the run with exit 1, and no architecture is written.

```console
cargo run -p cloudspec -- translate agenticspec \
  --from fixtures/agenticspec/neutral/neutral.bundle.yaml --out control-plane-server.yaml
```

What a bundle's parts become: [Frontends](layers/workload-ports.md#frontends) and
[Workload ports](layers/workload-ports.md).

A unit or part name that is no RFC 1123 label (`agent_callers`, `Desk`) is written under its
label (`agent-callers`, `desk`), by the rule `translate kubernetes` lowers a workload name by
([Part names](layers/kubernetes-manifests.md#part-names)); every link, the border, `in`, `per`,
egress `to` and forward `to` follow it, and so does the bundle's `local_images` key. The coverage
lists each such unit or part once, mapped with loss, the rename in its `renamed` field
([Layout](layers/layout.md)); two names of one label are refused, each
by name (`part_name_collision`).

From agenticspec 033f7f9 a bundle carries three more forms:

- a unit's Interface ports (`ports` entries with `settings: {ingress, protocol}`): each is read as
  the served port of the export it names; a unit whose Interface ports disagree with its ingress
  entries is refused (`unit_ports_mismatch`). See
  [Ports of an agenticspec unit](layers/workload-ports.md#ports-of-an-agenticspec-unit).
- an environment value `{served_names: host_port}`: the bundle carries the text agenticspec filled
  in, and the workload's `environment` gets that text. See
  [Environment, arguments and secret files](layers/workloads.md#environment-arguments-and-secret-files).
- a UI unit's `upstream.secret`: refused (`upstream_secret_unsupported`), because a frontend holds
  no secret. See [Frontends](layers/workload-ports.md#frontends).

A unit of kind `core`, `service` or `model` becomes a workload of kind `service`, one of kind
`agent` an agent workload (`translation/accepts.yaml`). A `model` unit serves a model and holds no
state: a service of shape `service` with no volume, its readiness its `ready` check, and its role
`model-server` mapped to the image it runs (`parts.<unit>.image`). As agenticspec writes it, its
code names the role (`code: {role: model-server}`, no `code.runtime`): its image is the one the
bundle binds to the role (`runtimes.model-server`, else the binding's), by digest, and a unit
with none is refused (`role_runtime_unbound`); a unit with its own `code.runtime` runs that
image. Its `ready` check of kind `role` stays one in the architecture, and `generate kubernetes`
writes it as the readiness probe the `--binding` file gives the role
(`roles: {model-server: {checks: {ready: <check>}}}`); without one, no probe (a loss).

A unit's `claims.accelerators` above 0 becomes the devices its service asks of its node,
`devices: [{kind: accelerator, count: <n>}]` (see [Devices](layers/workloads.md#devices)), and
the coverage lists it as `mapped`. `generate kubernetes` then needs the binding to name the
resource of the kind, `devices: {accelerator: {resource: <name>}}`. An agent or a frontend holds
no devices: there the coverage lists the claim as `not_expressed`, its reason naming the
workload's kind, the workload is written with its cpu and memory claims, and the run goes on.

### Nested architectures

An architecture may nest another one as one part, `{block: architecture, ref, digest}`; the
bundle carries the nested document under `nested.<digest>`. The translation reads the document
the part pins:

- The digest is `sha256:` and the SHA-256 of the canonical JSON of the nested document's
  `border`, `links` and `parts` (keys sorted at every level, no white space), so a reformatted
  file keeps its pin. A document whose digest is not its pin is refused
  (`nested_document_mismatch`), and so is a pin the bundle carries no document of
  (`nested_document_missing`); each refusal names the nesting part (the module) and the digests.
- Each part of the nested document becomes a part of the result named `<module>.<part>`, and each
  of its links a link between those parts. A nested document that nests another one is read the
  same way, `<module>.<inner module>.<part>`.
- A link's `from` and `to`, an external entry, a unit's parts and an ingress entry name a nested
  part by that dotted name. A dotted name under a nested module that names no part of it is
  refused, naming the module and the part: `unknown_link_parts` on a link, `external_unknown` on
  an external entry.
- The nested document's `border` is its interface: a link or a border entry of the document that
  nests it reaches only a part on that border. One that names another part of it is refused,
  naming the module, the part and the border (`nested_not_in_border`). An external entry, a unit
  and an ingress entry place a part of the flattened architecture and may name any part.
- What names a part of a refused nested document (a link, an external entry, a unit, a border
  entry), and an egress entry along a refused link, is not refused again: it is mapped with loss,
  its note naming the refusal it follows from, and not translated.
- A dotted name is no RFC 1123 label, so each nested part is written under its label
  `<module>-<part>` by the rule above, and a label another part has is refused by name
  (`part_name_collision`). A link across the boundary then gives the network rules a link between
  two parts of a flat architecture gives.

The coverage places the nesting part `nested`, with its `digest`
([Layout](layers/layout.md)), and names a nested part `nested.<digest>.document.parts.<part>`,
a nested link `nested.<digest>.document.links[<i>]` and a nested border entry
`nested.<digest>.document.border[<i>]`, the paths the bundle holds them at; a nested part's
`source.path` is that path too. A document under `nested` that no part pins is a loss. Fixture: `fixtures/agenticspec/nested/nested.bundle.yaml`, and `flat.bundle.yaml`
beside it, the same architecture written flat; goldens `fixtures/cloudspec/nested` and
`fixtures/kubernetes/nested`.

## translate kubernetes

```text
cloudspec translate kubernetes --from <directory> --out <architecture.yaml> [--coverage <file>]
    [--namespace <name>] [--node-group-label <key>]... [--pools <architecture>] [--strict-pools]
    [--scope-tolerations <pods|admission>]
    [--fail-on <rule>]...
```

Reads a directory of rendered manifests and writes an architecture named after the directory,
with its coverage report. A Helm chart is rendered first (`helm template`); cloudspec never
renders one. A Secret is read by name, never its values; a Secret name that is no DNS label (a
dot, over 63 characters) is written under a label derived from it, listed in the coverage as
`renamed` ([Secret names](layers/kubernetes-manifests.md#secret-names)). A workload name that
is no RFC 1123 label is written as a part named by the same derived label, and two workloads of
one such name are refused ([Part names](layers/kubernetes-manifests.md#part-names)). A kind the kinds table
does not list, such as a custom resource, is refused by name and left out: the architecture is
written without it when the check passes, and the run exits 1 (exit codes below). A result the
check refuses as a whole writes no architecture, removes the one an earlier run left at `--out`,
and the run says both.

- `--namespace <name>` sets the scope of objects that name none.
- `--node-group-label <key>` (repeatable) names a provider's node label whose value is a node
  pool. When a workload's selector names several of them, the first in the order given whose
  value a pool declares decides its pool.
- `--pools <architecture>` reads the node pools of that architecture and selects each by its
  label value. A value no pool declares is a loss.
- `--strict-pools` (with `--pools`) refuses a value no pool declares (`pool_undeclared`), naming
  the workload, the label and the value, so a typo in a selector exits 3
  ([Node pools](layers/kubernetes-manifests.md#node-pools)). It implies
  `--fail-on pool_undeclared`.
- `--scope-tolerations <pods|admission>` says where a scope's tolerations are read. `pods`, the
  default, makes a toleration every workload of a namespace carries the scope's. `admission`
  (with `--pools`) takes them from the scope of that name in `--pools`, for a cluster that adds
  them to each pod at admission, so the rendered pods carry none.
- `--fail-on <rule>` (repeatable) makes a refusal by that rule exit 3, so a gate fails on the
  refusals it is strict about without reading the coverage, while the refusals every run has
  (`foreign`, say) still exit 1. The rule is one translate kubernetes refuses with: one of its
  own (`declared_twice`, `foreign`, `object_form`, `part_name_collision`, `part_name_form`,
  `part_name_taken`, `pool_undeclared`, `secret_name_collision`, `secret_name_form`) or a rule of
  the check ([Rules of the check](#rules-of-the-check)). Any other is a usage error before
  the run, and the message lists the rules it can emit.

| exit | when |
|---|---|
| 0 | every object mapped, or mapped with loss; the architecture and the coverage are written |
| 1 | a refusal by a rule `--fail-on` does not name; the coverage is written, and the architecture too unless the check refuses it as a whole |
| 2 | a usage error, such as a missing flag or a `--fail-on` rule translate never refuses with; nothing is written |
| 3 | a refusal by a rule `--fail-on` names (or `pool_undeclared` under `--strict-pools`); it wins over 1, after the same writes |

```console
cargo run -p cloudspec -- translate kubernetes --from fixtures/kubernetes-in/shop --out shop.yaml
```

What each kind becomes: [Rendered Kubernetes manifests](layers/kubernetes-manifests.md).

## simulate

```text
cloudspec simulate --load <profile> --seed <n> [--json] [--detail] <architecture>
cloudspec simulate --load <profile> --seed <n> [--json] [--detail] --batch <architecture>...
```

Runs a seeded discrete-event load model of the architecture under a load profile
(`<name>.load.yaml`: the rate and shape of each journey's requests, and service figures per
part). Each part is a queue with replicas times concurrency servers; each request walks its
journey's links, and a failed call follows the link's `on_failure`. It prints one line of JSON,
`{"kpis", "per_part", "per_journey"}`, with throughput, latency percentiles (50, 95, 99), failure
rate and saturation, each with its direction in `kpis/catalogue.yaml`. The same seed gives the
same bytes. A value written `{value, vary}` is run at its `value`. When a journey of the profile
lists the separate `requests` its actor sends (a page load and its API calls), the answer adds
`per_route`: per part, the latency of the part and everything behind it, as an edge in front of
it measures, and the requests per second through it. When a journey declares a `session` (a call
that holds a media part for its length), each of its answered requests holds one session on each
part it names for its hold time, up to the part's capacity in sessions held at once (none with
`sessions: unlimited`); the answer adds `per_session`: per held part, the sessions held at once
(mean, 95th percentile and most) and the share of sessions refused at capacity.

- `--json` is the only form and may be left out.
- `--detail` adds the mean wait and service time per part.
- `--batch` runs many architectures under the one profile and seed and prints one line,
  `{"results": [...]}`, each entry byte for byte the line a single run of that path prints.

An architecture or a profile the check refuses answers `{"error": ...}` with exit 1; a usage
error prints nothing on stdout and exits 2.

```console
cargo run -p cloudspec -- simulate --load architectures/journeys.load.yaml --seed 1 \
  architectures/journeys.yaml
```

The model and its figures: [Load profiles and service figures](layers/evaluation.md#load-profiles-and-service-figures).

## compare

```text
cloudspec compare --measured <snapshot> --simulated <simulate.json> [--tolerance <file>]
    [--seed <n>] [--json]
```

Compares a measured snapshot (`cloudspec-measured/1`) with the answer of `simulate`, KPI by KPI.
It runs no query. The snapshot is checked first. Each figure is compared with what the answer
reports for the same KPI: `overall` with `kpis`, a journey with `per_journey`, a part with
`per_part` (its held-session figures with `per_session`), a route with `per_route`. One line per
figure gives the measured and simulated value, their difference (simulated less measured) and
`within` or `outside` its tolerance. A figure not measured, or one the answer does not report, is
listed as `not comparable`, with its reason. It never counts as within. A figure measured without
a KPI of the catalogue (`no_field` with a value) is listed after them as `no KPI yet`, with its
value and unit, and is never compared. The last line counts each verdict:

```console
cargo run -p cloudspec -- compare \
  --measured fixtures/measured/journeys.measured/2026-11-20T1700Z.yaml \
  --simulated fixtures/measured/journeys.simulated.json
```

```text
overall cloud.throughput_rps: measured 47.9, simulated 44.964815, difference -2.935185, within (relative 0.25)
journeys.checkout cloud.latency_p99_ms: measured 900, simulated 454.020187, difference -445.979813, outside (relative 0.25)
journeys.browse cloud.saturation: not comparable, not measured: no series counts the busy servers of one journey
...
compare: 6 within, 1 outside, 3 not comparable
```

- `--tolerance <file>` (`cloudspec-tolerance/1`) gives a tolerance per KPI and a default. Without
  it every KPI has the default `{relative: 0.25}`.
- `--seed <n>` records the seed the answer was simulated with. The answer does not carry it.
- `--json` prints the `cloudspec-compare/1` document instead of the lines.

Exit 0 when no comparable figure is outside its tolerance, 1 when one is. Exit 2, with nothing on
stdout, on a usage error: a snapshot the check refuses, an answer that is an `{"error"}` or lacks
`kpis`, `per_part` or `per_journey`, or a tolerance for a KPI the catalogue lacks. The formats:
[Measured KPIs](layers/measured.md).

## render html

```text
cloudspec render html --from <bundle-or-architecture> [--coverage <coverage.json>]
    [--check <check.json>] [--binding <file>] --out <page.html> [--model <model.json>]
    [--embeddable]
```

Draws an architecture as one self-contained HTML page that loads nothing from the network: one
band per layer, scopes as regions inside the workload band, parts with their ports, and links
labelled with what they carry. Given, it adds the refusals of a check result (`--check`), the
transports a binding picks for session ports (`--binding`) and the coverage report
(`--coverage`), totalled per layer; a `not_expressed` entry shows its `reason` and, when it has
one, its `gap` in its row of the panel "Coverage". Without `--check` the page marks each
required `use` port that no link leaves from as `use_unresolved` itself. `--model` also writes
the page model as JSON. `--embeddable` makes a page for a frame of another page: shown in a
frame, it drops its inner scroll panes (the graph fits the width, every table shows all its
rows), hides the heading and summary its host already shows, follows the theme, canvas, surfaces, text and fonts of a host
of the same origin (its --b10x-color-* and --b10x-font-* tokens), and posts its
height to the host (a message `{type: "cloudspec-drawing-height", height}`), so the host sizes
the frame to the drawing and only the host page scrolls. Opened alone, the page is unchanged.

```console
cargo run -p cloudspec -- render html --from fixtures/render/shop.yaml \
  --coverage fixtures/render/shop.coverage.json --check fixtures/render/shop.check.json \
  --binding fixtures/render/shop.binding.yaml --out shop.html
```

The layout of the page: [Rendering by layer](layers/rendering.md).

## ports

```text
cloudspec ports [--json] [--binding <file>] <bundle-or-architecture>
```

Answers the runtime ports an architecture needs: the capabilities a runtime must serve to
realize it, derived from the architecture ([Derived runtime ports](layers/runtime-ports.md)).
The check runs first; on a violation it prints the check's report and exits 1. Without `--json`
it prints one line per port with the parts and fields that need it:

```console
cargo run -p cloudspec -- ports architectures/host-daemon.yaml
```

```text
exec (N1): build-job.shape
workloads (N3): pool-daemon.shape, node-daemon.shape
endpoints (N4): pool-daemon.checks, pool-daemon.ports, node-daemon.ports
machines (C1): build-node.placement
network (C9): pool-daemon.links[3].to, pool-daemon.links[4].to, pool-daemon.links[5].to
```

- `--json` prints one object, `{architecture, ports}`, each port `{port, id, operations,
  needed_by: [{part, field}]}`, in the order of the port list. A link is needed by its caller,
  its field `links[<i>].to`; a part on the border by the field `border`.
- `--binding <file>` checks the architecture against the binding too; a certificate it names for
  an endpoint needs `certificates` (field `binding.certificates`).
- `check --json` carries the same list as `ports` on each architecture.

Each generate target serves some of the ports (`kubernetes`, `systemd`, `weft`; the list is
`crates/cloudspec/format/ports.yaml`) and refuses a needed port it does not serve as
`port_not_served` in its coverage report. Exit 0 with the answer, 1 on a violation, 2 on a usage
error.

## format

```text
cloudspec format --ir <blocks-ir.json> --table <table.yaml> --ports <ports.yaml> --out <format.json>
```

Compiles the format table, what the check knows about the architecture format, against the
compiled building blocks, with the runtime ports each construct of the table needs
(`crates/cloudspec/format/ports.yaml`) and the one kind vocabulary: every kind a part names, with
the block it belongs to. A construct that names no port and says no note why is refused, and so is
a kind name that two blocks give. Contributors run it through `task format` after a change of
`blocks/`; a user does not need it.

## reference

```text
cloudspec reference --ir <blocks-ir.json> --blocks <dir> --contracts <dir> --format <format.json>
    --out <dir> [--source-base <url>] [--page-bound <elements>]
```

Writes the building-block reference of the documentation site (its section Building blocks)
into `--out`: one Markdown page per layer directory of `--blocks` (`<N>-<layer>.md`) and
`index.md`. No page holds more than `--page-bound` elements (default 4000, counted as the site
renders the Markdown): a larger layer fills `<N>-<layer>.md`, then `<N>-<layer>-2.md` and on, an
entry split between its blocks with its headings repeated, and each of its pages opens with links
to every block of the layer. Each block lists the kinds an
architecture names it by, with their fields (from the format table), its actors, its entities with
fields and types, lifecycle states and moves, its commands with actor and outcomes, its events,
types and views (from the compiled blocks, `ess specify compile --format json`). Each contract of
`--contracts` lists its kinds and every field its document declares: its format, operations,
refusals, guarantees and KPIs, and the probes (each check and its path), the trusted caller (the
caller form, the secret, the refusal and the proxy), the event delivery and the durable state it
states, if any. `--source-base` is the URL each
page links its source files under. It refuses a domain whose file lies outside a numbered
directory and a kind whose block has neither a domain of the compiled blocks nor a contract,
writing nothing. `scripts/site.sh` runs it for the documentation site; a user does not need it.
Exit 0 with the pages, 1 on a refusal, 2 on a usage error.

## Rules of the check

One row per rule of `cloudspec check`. Each example is the minimal valid architecture with that
one rule broken; a rule of the load profile has a broken profile instead, checked with
`architectures/journeys.yaml`. A rule that reads a binding is broken by the
`<rule>.binding.yaml` beside its example and refused only with `--binding`; a rule that reads a
clone is checked with `--repositories`. A rule of a KPI binding or a measured snapshot has such a
document as its example, checked alone ([Measured KPIs](layers/measured.md)).
The row of a rule has the address `#rule-<rule>` on this page.

By family, the first word of a rule's name: [`activation`](#rule-activation_form),
[`agent`](#rule-agent_digest_missing),
[`beside`](#rule-beside_target), [`binding`](#rule-binding_address_form),
[`border`](#rule-border_without_part), [`certificate`](#rule-certificate_missing),
[`check`](#rule-check_form),
[`container`](#rule-container_cycle), [`contract`](#rule-contract_clone_missing),
[`data`](#rule-data_protocol), [`deployer`](#rule-deployer_path_without_deployer),
[`device`](#rule-device_count_invalid), [`endpoint`](#rule-endpoint_host_form),
[`ess`](#rule-ess_configuration_form), [`format`](#rule-format_retired),
[`frontend`](#rule-frontend_use_not_public), [`group`](#rule-group_via_contract),
[`guarantee`](#rule-guarantee_unknown), [`host`](#rule-host_path_relative),
[`image`](#rule-image_digest_missing), [`instance`](#rule-instance_without_per),
[`journey`](#rule-journey_broken), [`kpi`](#rule-kpi_binding_form),
[`link`](#rule-link_declared_twice), [`load`](#rule-load_form), [`measured`](#rule-measured_form),
[`metric`](#rule-metric_from_unknown), [`need`](#rule-need_engine_conflict),
[`node`](#rule-node_address_without_host_network),
[`package`](#rule-package_digest_missing), [`parity`](#rule-parity_form),
[`part`](#rule-part_block_removed), [`placement`](#rule-placement_form),
[`port`](#rule-port_kind_direction), [`program`](#rule-program_command_empty),
[`public`](#rule-public_channel_off_edge), [`reach`](#rule-reach_pods_form),
[`route`](#rule-route_upstream_unknown),
[`run`](#rule-run_as_missing), [`runtime`](#rule-runtime_digest_missing),
[`scale`](#rule-scale_signal_unknown),
[`scratch`](#rule-scratch_path_form), [`secret`](#rule-secret_file_path_not_admitted),
[`service`](#rule-service_form), [`session`](#rule-session_block_mismatch),
[`single`](#rule-single_point_of_failure), [`socket`](#rule-socket_cross_scope),
[`spread`](#rule-spread_single_instance), [`telemetry`](#rule-telemetry_route_kind),
[`tier`](#rule-tier_direction), [`trace`](#rule-trace_sampling_missing),
[`unknown`](#rule-unknown_block), [`use`](#rule-use_unresolved).


| rule | refused when | example |
|---|---|---|
| <a id="rule-activation_form"></a>`activation_form` | a port that is no unix socket or FIFO, such as a TCP port, asks for socket activation | [activation_form.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/activation_form.yaml) |
| <a id="rule-agent_digest_missing"></a>`agent_digest_missing` | an agent workload names no sha256 digest of its agent document (`package.agent.digest`), or no runtime (`package.runtime`, an image by digest or a role the binding gives one); the message names the missing setting, and a runtime image by tag is `image_digest_missing` | [agent_digest_missing.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/agent_digest_missing.yaml) |
| <a id="rule-beside_target"></a>`beside_target` | a part names in `beside` no deployed `ess_system` part of its own scope, names a part that is itself beside another, or is external, or names an external part | [beside_target.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/beside_target.yaml) |
| <a id="rule-binding_address_form"></a>`binding_address_form` | with `--binding`: an entry of the binding's `network.addresses` is not a DNS name mapped to one IP, one CIDR, the token `cluster-host` or pods `{namespace, labels}` of the form of [`reach_pods_form`](#rule-reach_pods_form), or maps to every address | [binding_address_form.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/binding_address_form.yaml) |
| <a id="rule-binding_unknown_part"></a>`binding_unknown_part` | with `--binding`: the binding names a part the architecture lacks, or a session port the part does not declare | [binding_unknown_part.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/binding_unknown_part.yaml) |
| <a id="rule-border_without_part"></a>`border_without_part` | a name on the border is no part | [border_without_part.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/border_without_part.yaml) |
| <a id="rule-certificate_missing"></a>`certificate_missing` | with `--binding`: a public endpoint reaches a `public_channel` port, and neither the endpoint nor the binding names its entry-point certificate | [certificate_missing.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/certificate_missing.yaml) |
| <a id="rule-check_form"></a>`check_form` | a check has a field of another kind of check, such as a TCP connect check with a request path | [check_form.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/check_form.yaml) |
| <a id="rule-container_cycle"></a>`container_cycle` | a chain of `in` comes back to its part, such as two groups that sit in each other | [container_cycle.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/container_cycle.yaml) |
| <a id="rule-contract_clone_missing"></a>`contract_clone_missing` | with `--repositories`: a contract named as `<repository>@<revision>:<path>` whose repository has no clone in the directory | [contract_clone_missing.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/contract_clone_missing.yaml) |
| <a id="rule-contract_domain_missing"></a>`contract_domain_missing` | a contract names an ESS system or domain its repository does not declare at that revision | [contract_domain_missing.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/contract_domain_missing.yaml) |
| <a id="rule-contract_form"></a>`contract_form` | a contract document the architecture names fails the form of `cloudspec-contract/1` | [contract_form.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/contract_form.yaml) |
| <a id="rule-contract_not_accepted"></a>`contract_not_accepted` | a need port names a contract that is not one of the published accepted contracts of the packs | [contract_not_accepted.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/contract_not_accepted.yaml) |
| <a id="rule-contract_operation_missing"></a>`contract_operation_missing` | a contract names a command, event or view its ESS domain does not declare | [contract_operation_missing.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/contract_operation_missing.yaml) |
| <a id="rule-contract_remote_unsupported"></a>`contract_remote_unsupported` | a named contract uses the reserved form `<repository>@<revision>:<path>` | [contract_remote_unsupported.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/contract_remote_unsupported.yaml) |
| <a id="rule-contract_revision_missing"></a>`contract_revision_missing` | with `--repositories`: a remote contract names a revision its clone does not have | [contract_revision_missing.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/contract_revision_missing.yaml) |
| <a id="rule-contract_version"></a>`contract_version` | a `provides` names another major version of a contract than its need and its document | [contract_version.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/contract_version.yaml) |
| <a id="rule-data_protocol"></a>`data_protocol` | a link moves a data set over a protocol that moves none, such as UDP | [data_protocol.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/data_protocol.yaml) |
| <a id="rule-deployer_path_without_deployer"></a>`deployer_path_without_deployer` | a path relative to the deploying user (`${home}`, `${runtime_dir}`) is used by a workload that does not run as that user | [deployer_path_without_deployer.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/deployer_path_without_deployer.yaml) |
| <a id="rule-device_count_invalid"></a>`device_count_invalid` | a device of a workload has no count, or one that is no whole number of at least 1 | [device_count_invalid.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/device_count_invalid.yaml) |
| <a id="rule-device_kind_unknown"></a>`device_kind_unknown` | a device of a workload has no kind, or one other than `gpu` or `accelerator` | [device_kind_unknown.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/device_kind_unknown.yaml) |
| <a id="rule-endpoint_host_form"></a>`endpoint_host_form` | an endpoint names a `host` that is no DNS name, such as one with an upper-case letter, an underscore or a dot at the end | [endpoint_host_form.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/endpoint_host_form.yaml) |
| <a id="rule-endpoint_host_path_twice"></a>`endpoint_host_path_twice` | two endpoints of layer l7 are on one host and one path; an endpoint with no `host` is on its part name | [endpoint_host_path_twice.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/endpoint_host_path_twice.yaml) |
| <a id="rule-ess_configuration_form"></a>`ess_configuration_form` | an entry of an `ess_system` workload's configuration has another form, such as no type | [ess_configuration_form.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/ess_configuration_form.yaml) |
| <a id="rule-ess_configuration_name_twice"></a>`ess_configuration_name_twice` | an `ess_system` workload's configuration names one entry twice | [ess_configuration_name_twice.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/ess_configuration_name_twice.yaml) |
| <a id="rule-ess_configuration_secret"></a>`ess_configuration_secret` | an `ess_system` workload's configuration holds a secret as a value; secrets go through `secrets` | [ess_configuration_secret.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/ess_configuration_secret.yaml) |
| <a id="rule-ess_configuration_type"></a>`ess_configuration_type` | an entry of an `ess_system` workload's configuration has a type outside the list | [ess_configuration_type.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/ess_configuration_type.yaml) |
| <a id="rule-ess_configuration_value"></a>`ess_configuration_value` | an entry of an `ess_system` workload's configuration has a value that is not of its type | [ess_configuration_value.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/ess_configuration_value.yaml) |
| <a id="rule-ess_package_form"></a>`ess_package_form` | the package of an `ess_system` workload names both a domain and a system | [ess_package_form.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/ess_package_form.yaml) |
| <a id="rule-ess_package_path_form"></a>`ess_package_path_form` | the package path of an `ess_system` workload is absolute, not relative to its repository | [ess_package_path_form.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/ess_package_path_form.yaml) |
| <a id="rule-ess_package_ref_form"></a>`ess_package_ref_form` | the package ref of an `ess_system` workload is not a full 40-digit revision | [ess_package_ref_form.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/ess_package_ref_form.yaml) |
| <a id="rule-ess_runtime_need_missing"></a>`ess_runtime_need_missing` | an `ess_system` workload has no contract need on `ess_runtime`, the runtime that runs it | [ess_runtime_need_missing.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/ess_runtime_need_missing.yaml) |
| <a id="rule-format_retired"></a>`format_retired` | a document of the retired version `cloudspec-architecture/1`, whose parts wrote `block` beside `kind` | [format_retired.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/format_retired.yaml) |
| <a id="rule-frontend_use_not_public"></a>`frontend_use_not_public` | a frontend's use port links to a service the browser cannot reach: not on the border and with no `public_channel` port | [frontend_use_not_public.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/frontend_use_not_public.yaml) |
| <a id="rule-group_via_contract"></a>`group_via_contract` | a group's `provides` names a `via` port that serves another contract or major, or none | [group_via_contract.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/group_via_contract.yaml) |
| <a id="rule-group_via_unknown"></a>`group_via_unknown` | a group's `provides` names a `via` that is no in port of a part inside the group | [group_via_unknown.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/group_via_unknown.yaml) |
| <a id="rule-guarantee_unknown"></a>`guarantee_unknown` | a `provides` or the floor of a need states a guarantee the contract does not declare | [guarantee_unknown.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/guarantee_unknown.yaml) |
| <a id="rule-guarantee_value"></a>`guarantee_value` | a `provides` or the floor of a need gives a guarantee a value outside the contract's list | [guarantee_value.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/guarantee_value.yaml) |
| <a id="rule-host_path_relative"></a>`host_path_relative` | a host directory is given by a relative path | [host_path_relative.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/host_path_relative.yaml) |
| <a id="rule-image_digest_missing"></a>`image_digest_missing` | a workload image is named by tag alone, without its sha256 digest | [image_digest_missing.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/image_digest_missing.yaml) |
| <a id="rule-instance_without_per"></a>`instance_without_per` | a process names `${instance}` in its command but declares no `per` | [instance_without_per.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/instance_without_per.yaml) |
| <a id="rule-journey_broken"></a>`journey_broken` | the links of a journey do not chain | [journey_broken.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/journey_broken.yaml) |
| <a id="rule-kpi_binding_form"></a>`kpi_binding_form` | a KPI binding has another form, such as a query with no language label | [kpi_binding_form.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/kpi_binding_form.yaml) |
| <a id="rule-kpi_unit_mismatch"></a>`kpi_unit_mismatch` | a measured figure has a unit other than its KPI's in the catalogue | [kpi_unit_mismatch.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/kpi_unit_mismatch.yaml) |
| <a id="rule-kpi_unknown"></a>`kpi_unknown` | a KPI binding or snapshot names a KPI the catalogue lacks | [kpi_unknown.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/kpi_unknown.yaml) |
| <a id="rule-link_declared_twice"></a>`link_declared_twice` | the same link is declared twice | [link_declared_twice.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/link_declared_twice.yaml) |
| <a id="rule-load_form"></a>`load_form` | a load profile has another form, such as a warm-up as long as the run | [load_form.load.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/load_form.load.yaml) |
| <a id="rule-load_rate_not_positive"></a>`load_rate_not_positive` | a journey or a step of a load profile has a rate of 0 or below | [load_rate_not_positive.load.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/load_rate_not_positive.load.yaml) |
| <a id="rule-load_unknown_field"></a>`load_unknown_field` | a journey's load has a field the format does not declare | [load_unknown_field.load.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/load_unknown_field.load.yaml) |
| <a id="rule-load_unknown_journey"></a>`load_unknown_journey` | a load profile names a journey the architecture does not declare | [load_unknown_journey.load.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/load_unknown_journey.load.yaml) |
| <a id="rule-load_unknown_part"></a>`load_unknown_part` | a load profile overrides a part the architecture does not declare | [load_unknown_part.load.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/load_unknown_part.load.yaml) |
| <a id="rule-measured_form"></a>`measured_form` | a measured snapshot has another form, such as a window that ends before it starts | [measured_form.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/measured_form.yaml) |
| <a id="rule-metric_from_unknown"></a>`metric_from_unknown` | a metric port reads `from` a domain on a part that is no `ess_system`, in another form, or naming a view, field or event the domain lacks | [metric_from_unknown.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/metric_from_unknown.yaml) |
| <a id="rule-metric_measure_unknown"></a>`metric_measure_unknown` | a metric port is measured other than `counter`, `gauge` or `histogram` | [metric_measure_unknown.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/metric_measure_unknown.yaml) |
| <a id="rule-need_engine_conflict"></a>`need_engine_conflict` | a need names one engine both in `engines.required` and in `engines.refused` | [need_engine_conflict.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/need_engine_conflict.yaml) |
| <a id="rule-need_format"></a>`need_format` | a need names a format its contract does not list, names none on a contract that lists formats (`package_registry`), or names one on a contract that lists none | [need_format.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/need_format.yaml) |
| <a id="rule-node_address_without_host_network"></a>`node_address_without_host_network` | an endpoint of visibility `node_address` stands before a workload on its pod's own network, which no node address reaches | [node_address_without_host_network.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/node_address_without_host_network.yaml) |
| <a id="rule-node_apart_unmet"></a>`node_apart_unmet` | a class of `node.apart` has more instances on one host or node pool than it holds nodes; a warning, a violation with `--strict` | [node_apart_unmet.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/node_apart_unmet.yaml) |
| <a id="rule-node_arch_unmet"></a>`node_arch_unmet` | a workload requires a CPU architecture its node pool does not have | [node_arch_unmet.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/node_arch_unmet.yaml) |
| <a id="rule-node_pool_form"></a>`node_pool_form` | a node pool has another form, such as an autoscaled pool that names no instance family | [node_pool_form.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/node_pool_form.yaml) |
| <a id="rule-node_pool_outside_scope"></a>`node_pool_outside_scope` | a workload names a node pool its scope does not allow | [node_pool_outside_scope.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/node_pool_outside_scope.yaml) |
| <a id="rule-node_taint_unmet"></a>`node_taint_unmet` | a workload on a tainted node pool does not tolerate the taint | [node_taint_unmet.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/node_taint_unmet.yaml) |
| <a id="rule-package_digest_missing"></a>`package_digest_missing` | a frontend's web bundle names no sha256 digest | [package_digest_missing.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/package_digest_missing.yaml) |
| <a id="rule-parity_form"></a>`parity_form` | a parity is not `{scopes, facts}` with at least two distinct scopes and one fact | [parity_form.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/parity_form.yaml) |
| <a id="rule-part_block_removed"></a>`part_block_removed` | a part writes `block`: a part names its `kind` alone, and the message names the kind to write | [part_block_removed.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/part_block_removed.yaml) |
| <a id="rule-part_name_form"></a>`part_name_form` | a part is named by no RFC 1123 label: other than 1 to 63 lower-case letters, digits and `-`, or with `-` at either end, so no target can name its container or label by it | [part_name_form.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/part_name_form.yaml) |
| <a id="rule-placement_form"></a>`placement_form` | a scope placement has another form, such as both a host and a pool | [placement_form.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/placement_form.yaml) |
| <a id="rule-port_kind_direction"></a>`port_kind_direction` | a port's kind does not fit its direction, such as an in port of a `use` kind | [port_kind_direction.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/port_kind_direction.yaml) |
| <a id="rule-port_name_duplicate"></a>`port_name_duplicate` | two ports of one workload have one name | [port_name_duplicate.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/port_name_duplicate.yaml) |
| <a id="rule-port_published_twice"></a>`port_published_twice` | two ports of one workload are published on one number | [port_published_twice.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/port_published_twice.yaml) |
| <a id="rule-port_transport_named"></a>`port_transport_named` | a session port names its transport, which the binding picks, never the workload | [port_transport_named.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/port_transport_named.yaml) |
| <a id="rule-program_command_empty"></a>`program_command_empty` | with `--binding`: a program of the binding for a process or a snippet has no command, or one that is no non-empty list of words | [program_command_empty.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/program_command_empty.yaml) |
| <a id="rule-program_environment_name"></a>`program_environment_name` | with `--binding`: a program of the binding gives an `environment` that is no map, a variable name outside the POSIX form `[A-Z_][A-Z0-9_]*`, or a value that is no literal string | [program_environment_name.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/program_environment_name.yaml) |
| <a id="rule-program_file_relative"></a>`program_file_relative` | with `--binding`: a program of the binding names an environment file by a relative path | [program_file_relative.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/program_file_relative.yaml) |
| <a id="rule-program_given_twice"></a>`program_given_twice` | with `--binding`: a part names its `command` or `environment_files`, or sets a variable of `environment`, and the binding's program gives it too | [program_given_twice.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/program_given_twice.yaml) |
| <a id="rule-program_part_kind"></a>`program_part_kind` | with `--binding`: the binding gives a program to a part that is no process, snippet, service or agent, environment files to a snippet, or a `command` or `environment_files` to a service or an agent, which takes `environment` alone | [program_part_kind.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/program_part_kind.yaml) |
| <a id="rule-public_channel_off_edge"></a>`public_channel_off_edge` | a `public_channel` port is on a service that is not on the border | [public_channel_off_edge.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/public_channel_off_edge.yaml) |
| <a id="rule-reach_pods_form"></a>`reach_pods_form` | an external part reached as pods (`reach: {pods: {namespace, labels}}`) names a namespace that is no RFC 1123 label, no label or empty labels, a label key or value that is no Kubernetes label, a field beside the two, or is reached at an address or by name as well; or a part reached as pods is not external | [reach_pods_form.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/reach_pods_form.yaml) |
| <a id="rule-route_upstream_unknown"></a>`route_upstream_unknown` | a route of a model gateway names an upstream that is no out need on `model_endpoint` of its part | [route_upstream_unknown.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/route_upstream_unknown.yaml) |
| <a id="rule-run_as_missing"></a>`run_as_missing` | a process under isolation `none` names no host user to run as | [run_as_missing.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/run_as_missing.yaml) |
| <a id="rule-runtime_digest_missing"></a>`runtime_digest_missing` | with `--binding`: an agent workload names its runtime by role (`package.runtime.role`) and the binding maps that role to an image (`roles.<role>.image`) without its sha256 digest; the message names the part, the role and the image | [runtime_digest_missing.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/runtime_digest_missing.yaml) |
| <a id="rule-scale_signal_unknown"></a>`scale_signal_unknown` | a `scale.signal` names no metric the part emits, neither a default series nor one of its metric ports | [scale_signal_unknown.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/scale_signal_unknown.yaml) |
| <a id="rule-scratch_path_form"></a>`scratch_path_form` | a scratch directory is given by a relative path | [scratch_path_form.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/scratch_path_form.yaml) |
| <a id="rule-scratch_path_overlaps"></a>`scratch_path_overlaps` | a scratch directory lies inside the mount of a volume of the same workload | [scratch_path_overlaps.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/scratch_path_overlaps.yaml) |
| <a id="rule-scratch_path_twice"></a>`scratch_path_twice` | two scratch directories are on one path | [scratch_path_twice.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/scratch_path_twice.yaml) |
| <a id="rule-secret_file_path_not_admitted"></a>`secret_file_path_not_admitted` | a secret file lies outside the admitted paths: a segment is empty, `.`, `..` or holds a character other than letters, digits, `.`, `_` and `-`, or the path is `/` or lies in `/proc`, `/sys`, `/dev` or `/run/credentials` ([Secrets](secrets.md#in-an-architecture)) | [secret_file_path_not_admitted.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/secret_file_path_not_admitted.yaml) |
| <a id="rule-secret_file_path_twice"></a>`secret_file_path_twice` | two secret files are mounted on one path | [secret_file_path_twice.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/secret_file_path_twice.yaml) |
| <a id="rule-secret_file_relative"></a>`secret_file_relative` | a secret file is given by a relative path | [secret_file_relative.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/secret_file_relative.yaml) |
| <a id="rule-secret_key_form"></a>`secret_key_form` | a key of a secret is no file name: other than 1 to 253 letters, digits, `-`, `_` and `.`, or `.` or `..` ([Secrets](secrets.md#in-an-architecture)) | [secret_key_form.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/secret_key_form.yaml) |
| <a id="rule-secret_name_form"></a>`secret_name_form` | a secret is named by no DNS label: other than 1 to 63 lower-case letters, digits and `-`, or with `-` at either end ([Secrets](secrets.md#in-an-architecture)) | [secret_name_form.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/secret_name_form.yaml) |
| <a id="rule-service_form"></a>`service_form` | a part's service figures have another form, such as a p99 below the median or a concurrency of 0 | [service_form.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/service_form.yaml) |
| <a id="rule-session_block_mismatch"></a>`session_block_mismatch` | a session port on a session block names another block in `over` | [session_block_mismatch.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/session_block_mismatch.yaml) |
| <a id="rule-session_block_not_session_port"></a>`session_block_not_session_port` | a port whose kind is not `session` names a session block in `over` | [session_block_not_session_port.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/session_block_not_session_port.yaml) |
| <a id="rule-session_block_unknown"></a>`session_block_unknown` | a session port names in `over` no session block of layer 0 (`media_session`, `text_session`, `request_session`) | [session_block_unknown.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/session_block_unknown.yaml) |
| <a id="rule-session_control_unknown"></a>`session_control_unknown` | a session port names in `controls` a control command its session block does not declare, or, on a service contract without `over`, one no session block declares; the message lists the controls of the block | [session_control_unknown.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/session_control_unknown.yaml) |
| <a id="rule-session_without_channel"></a>`session_without_channel` | with `--binding`: a required session port gets no transport from the binding, or one that does not carry its session or lacks a control command or codec it needs | [session_without_channel.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/session_without_channel.yaml) |
| <a id="rule-single_point_of_failure"></a>`single_point_of_failure` | a part whose failure fails a journey; a warning, a violation with `--strict` | [single_point_of_failure.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/single_point_of_failure.yaml) |
| <a id="rule-socket_cross_scope"></a>`socket_cross_scope` | a link reaches a unix socket port from outside the socket's scope | [socket_cross_scope.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/socket_cross_scope.yaml) |
| <a id="rule-spread_single_instance"></a>`spread_single_instance` | a workload of one instance requires a spread | [spread_single_instance.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/spread_single_instance.yaml) |
| <a id="rule-telemetry_route_kind"></a>`telemetry_route_kind` | a route of `telemetry` goes to a part that is no store of that signal and no collector of it | [telemetry_route_kind.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/telemetry_route_kind.yaml) |
| <a id="rule-telemetry_route_unknown"></a>`telemetry_route_unknown` | a route of `telemetry`, on the document or a scope, names no part | [telemetry_route_unknown.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/telemetry_route_unknown.yaml) |
| <a id="rule-tier_direction"></a>`tier_direction` | a link goes up the tiers: its `from` sits in a lower tier than its `to` (a part's own `tier`, else its nearest group's) | [tier_direction.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/tier_direction.yaml) |
| <a id="rule-tier_missing"></a>`tier_missing` | in a document with `tiers`, a link has an end of no tier, its part's own or its nearest group's; a warning, a violation with `--strict` | [tier_missing.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/tier_missing.yaml) |
| <a id="rule-tier_reach"></a>`tier_reach` | a link goes from a tier that lists `reaches` to another tier the list does not name | [tier_reach.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/tier_reach.yaml) |
| <a id="rule-tier_skip"></a>`tier_skip` | with `tiers_strict: true`, a link goes from a tier that lists no `reaches` past the next tier down | [tier_skip.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/tier_skip.yaml) |
| <a id="rule-trace_sampling_missing"></a>`trace_sampling_missing` | traces are routed for a workload and no share of traces kept is given, on the part, a scope above it or the document | [trace_sampling_missing.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/trace_sampling_missing.yaml) |
| <a id="rule-unknown_block"></a>`unknown_block` | a part's kind is no kind of the format, so it has no block | [unknown_block.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/unknown_block.yaml) |
| <a id="rule-unknown_container"></a>`unknown_container` | an `in` or a `per` names a part that is not declared | [unknown_container.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/unknown_container.yaml) |
| <a id="rule-unknown_contract"></a>`unknown_contract` | a need or a `provides` names a contract that is neither in a pack nor named by the architecture | [unknown_contract.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/unknown_contract.yaml) |
| <a id="rule-unknown_field"></a>`unknown_field` | a part or a link has a field its block or kind does not declare, or an entry of `tiers` a field other than `name`, `summary` and `reaches` | [unknown_field.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/unknown_field.yaml) |
| <a id="rule-unknown_link_parts"></a>`unknown_link_parts` | a link names a part that is not declared | [unknown_link_parts.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/unknown_link_parts.yaml) |
| <a id="rule-unknown_node_pool"></a>`unknown_node_pool` | a workload names a node pool no `node_pool` part declares | [unknown_node_pool.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/unknown_node_pool.yaml) |
| <a id="rule-unknown_parity_scope"></a>`unknown_parity_scope` | a parity names a scope no part declares | [unknown_parity_scope.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/unknown_parity_scope.yaml) |
| <a id="rule-unknown_protocol"></a>`unknown_protocol` | a link's protocol is not one of the format | [unknown_protocol.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/unknown_protocol.yaml) |
| <a id="rule-unknown_value"></a>`unknown_value` | a field has a value outside its type, such as an unknown isolation level or a `tier` the document does not declare | [unknown_value.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/unknown_value.yaml) |
| <a id="rule-use_unresolved"></a>`use_unresolved` | a required `use` port has no link to a part that provides its contract | [use_unresolved.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/use_unresolved.yaml) |
