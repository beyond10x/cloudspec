# Commands

`cloudspec` is one command with a verb and, for most verbs, a target. Run without arguments it
prints this usage and exits 2:

```text
cloudspec translate agenticspec --from <bundle> --out <architecture.yaml> [--coverage <file>]
cloudspec translate kubernetes --from <directory> --out <architecture.yaml> [--coverage <file>]
    [--namespace <name>] [--node-group-label <key>]... [--pools <architecture>]
cloudspec generate kubernetes --from <bundle-or-architecture> --out <dir>
    [--image-pull <always|if-not-present|never>] [--image-tag <unit>=<tag>]... [--binding <file>]
    [--coverage <file>]
cloudspec generate weft --from <bundle-or-architecture> [--binding <file>] --out <submission.json>
cloudspec generate systemd --from <bundle-or-architecture> --out <dir> [--scope <scope>]
    [--binding <file>] [--coverage <file>]
cloudspec check kubernetes --dir <dir> --declared <bundle-or-architecture> [--coverage <file>]
cloudspec render html --from <bundle-or-architecture> [--coverage <coverage.json>]
    [--check <check.json>] [--binding <file>] --out <page.html> [--model <model.json>]
cloudspec check [--json] [--strict] [--load <profile>] <architecture-or-contract>...
cloudspec check --json [--strict] --batch <architecture-or-contract>...
cloudspec simulate --load <profile> --seed <n> [--json] [--detail] <architecture>
cloudspec simulate --load <profile> --seed <n> [--json] [--detail] --batch <architecture>...
cloudspec format --ir <blocks-ir.json> --table <table.yaml> --out <format.json>
```

Build it as [Getting started](getting-started.md) shows; the examples below run it with
`cargo run -p cloudspec --`.

## Common to every command

- **Inputs.** An architecture is a `cloudspec-architecture/1` document
  ([The architecture format](layers.md#layout)). Where a command takes
  `<bundle-or-architecture>`, it also reads an agenticspec deployment bundle and translates it in
  memory first.
- **The check runs first.** `translate`, `generate` and `render` run the architecture check on
  the architecture they write or read. On a violation they print the check's report and exit 1;
  a translation lists each violation as refused, by rule name.
- **Coverage.** Every translation and generation writes a coverage report (`cloudspec-coverage/1`):
  each object of the input, mapped, mapped with loss, or refused by rule. A refused object stops
  the run with exit 1, and the report is still written and names the rule.
- **Deterministic.** The same input gives the same bytes.
- **Exit codes.** 0: done, or valid. 1: a refusal or a violation, with the report. 2: a usage
  error (a missing or unknown flag), with the reason on stderr.

## check

```text
cloudspec check [--json] [--strict] [--load <profile>] <architecture-or-contract>...
cloudspec check --json [--strict] --batch <architecture-or-contract>...
```

The architecture check reads `cloudspec-architecture/1` documents and contract documents
(`cloudspec-contract/1`) and refuses each violation by the name of its rule. Without `--json` it
prints one line per file, then one line per violation and per warning:

```console
cargo run -p cloudspec -- check architectures/journeys.yaml
```

```text
architectures/journeys.yaml: valid, 3 warnings
architectures/journeys.yaml: cart [single_point_of_failure] warning: journeys[1] checkout: cart has one instance; required links lead to it from customer, so its failure fails checkout
...
```

- `--json` prints a JSON array, one object per file: `file`, `architecture`, `parts` and `links`
  (counts), `valid`, `violations` (each `{rule, gate, message, subject}`), `warnings`,
  `resilience` (on a document with journeys), `load` (with `--load`) and `kpis`, the count per
  rule. A file that cannot be read gives `{file, valid: false, error}`.
- `--strict` makes warnings violations. The only rule whose findings are warnings is
  `single_point_of_failure`.
- `--load <profile>` also checks a load profile (`cloudspec-load/1`) against each architecture.
- `--batch` checks many documents in one run and prints one object, `{"results": [...]}`, one
  entry per path in argument order. Each entry is, byte for byte, the object a run on that path
  alone prints. It needs `--json`.

Exit 0 when every file is valid, 1 when one is not. The fields of the JSON answer are in
[The architecture format](layers.md#layout); the rules are listed under
[Rules of the check](#rules-of-the-check).

## check kubernetes

```text
cloudspec check kubernetes --dir <dir> --declared <bundle-or-architecture> [--coverage <file>]
```

The manifest check holds a directory of manifests to the architecture it was generated from. It
prints a `cloudspec-check/1` report, `valid` and `violations` (each `{manifest, document, path,
rule, message}`), and exits 0 when valid, 1 otherwise. It refuses a secret or an egress reference
the architecture does not declare and a secret value, an object the architecture needs that is
missing, a refused entry in the coverage report, and a StatefulSet whose claim templates changed
and must be replaced. The coverage report is read from `--coverage`, else from
`<dir>.coverage.json`.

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
on its own output and prints its report. Network rules are NetworkPolicies, default deny.

- `--binding <file>` names, for one deployment, the runtime of a role, the engine of a contract
  need, the images an image build provider built and the target's registry. It changes nothing
  in the architecture.
- `--image-pull` sets `imagePullPolicy` on every container. Without it, a bundle whose binding
  says `target.images: local` gets `Never`.
- `--image-tag <unit>=<tag>` (repeatable) names the tag of a locally built image, which a local
  cluster finds by `name:tag` only. A registry image is always written as `name@sha256:<digest>`.

```console
cargo run -p cloudspec -- generate kubernetes \
  --from fixtures/agenticspec/workload/workload.bundle.yaml --out manifests-worker \
  --image-pull if-not-present
```

What each construct becomes: [Container workloads](layers.md#container-workloads).

## generate systemd

```text
cloudspec generate systemd --from <bundle-or-architecture> --out <dir> [--scope <scope>]
    [--binding <file>] [--coverage <file>]
```

Writes the systemd units of one scope, one file per unit (`user/` for units of the deploying
user, `system/` for units of a named user), and the coverage report as `generate kubernetes`
does. The scope is the one `--scope` names, else the one scope that holds a workload; with
several and no `--scope` the run stops with exit 2. A binding's `systemd` entry passes settings
the architecture has no construct for.

```console
cargo run -p cloudspec -- generate systemd --from architectures/host-daemon.yaml \
  --scope workstation --out units
```

What each construct becomes: [systemd units](layers.md#systemd-units).

## generate weft

```text
cloudspec generate weft --from <bundle-or-architecture> [--binding <file>] --out <submission.json>
```

Writes one `cloudspec-weft-submission/1` document for weft, which runs an architecture itself:
the architecture, the binding, the coverage report and the digests of the first two. It prints
the sha256 of the file it wrote.

```console
cargo run -p cloudspec -- generate weft --from fixtures/weft/snippet.yaml \
  --out snippet.submission.json
```

The members and what weft does with them: [Weft submission](layers.md#11-weft-submission).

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

What a bundle's parts become: [Frontends](layers.md#frontends) and
[Workload ports](layers.md#5-workload-ports).

## translate kubernetes

```text
cloudspec translate kubernetes --from <directory> --out <architecture.yaml> [--coverage <file>]
    [--namespace <name>] [--node-group-label <key>]... [--pools <architecture>]
```

Reads a directory of rendered manifests and writes an architecture named after the directory,
with its coverage report. A Helm chart is rendered first (`helm template`); cloudspec never
renders one. A Secret is read by name, never its values. A kind the kinds table does not list,
such as a custom resource, is refused by name and left out: the architecture is written without
it when the check passes, and the run exits 1.

- `--namespace <name>` sets the scope of objects that name none.
- `--node-group-label <key>` (repeatable) names a provider's node label whose value is a node
  pool.
- `--pools <architecture>` reads the node pools of that architecture and selects each by its
  label value.

```console
cargo run -p cloudspec -- translate kubernetes --from fixtures/kubernetes-in/shop --out shop.yaml
```

What each kind becomes: [Rendered Kubernetes manifests](layers.md#rendered-kubernetes-manifests).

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
rate and saturation. The same seed gives the same bytes.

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

The model and its figures: [Load profiles and service figures](layers.md#load-profiles-and-service-figures).

## render html

```text
cloudspec render html --from <bundle-or-architecture> [--coverage <coverage.json>]
    [--check <check.json>] [--binding <file>] --out <page.html> [--model <model.json>]
```

Draws an architecture as one self-contained HTML page that loads nothing from the network: one
band per layer, scopes as regions inside the workload band, parts with their ports, and links
labelled with what they carry. Given, it adds the refusals of a check result (`--check`), the
transports a binding picks for session ports (`--binding`) and the coverage report
(`--coverage`), totalled per layer. Without `--check` the page marks each required `use` port
that no link leaves from as `use_unresolved` itself. `--model` also writes the page model as
JSON.

```console
cargo run -p cloudspec -- render html --from fixtures/render/shop.yaml \
  --coverage fixtures/render/shop.coverage.json --check fixtures/render/shop.check.json \
  --binding fixtures/render/shop.binding.yaml --out shop.html
```

The layout of the page: [Rendering by layer](layers.md#rendering-by-layer).

## format

```text
cloudspec format --ir <blocks-ir.json> --table <table.yaml> --out <format.json>
```

Compiles the format table, what the check knows about the architecture format, against the
compiled building blocks. Contributors run it through `task format` after a change of `blocks/`;
a user does not need it.

## Rules of the check

One row per rule of `cloudspec check`. Each example is the minimal valid architecture with that
one rule broken; a rule of the load profile has a broken profile instead, checked with
`architectures/journeys.yaml`.

| rule | refused when | example |
|---|---|---|
| `activation_form` | a port that is no unix socket or FIFO, such as a TCP port, asks for socket activation | [activation_form.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/activation_form.yaml) |
| `border_without_part` | a name on the border is no part | [border_without_part.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/border_without_part.yaml) |
| `check_form` | a check has a field of another kind of check, such as a TCP connect check with a request path | [check_form.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/check_form.yaml) |
| `container_cycle` | a chain of `in` comes back to its part, such as two groups that sit in each other | [container_cycle.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/container_cycle.yaml) |
| `contract_form` | a contract document the architecture names fails the form of `cloudspec-contract/1` | [contract_form.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/contract_form.yaml) |
| `contract_not_accepted` | a need port names a contract that is not one of the published accepted contracts of the packs | [contract_not_accepted.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/contract_not_accepted.yaml) |
| `contract_remote_unsupported` | a named contract uses the reserved form `<repository>@<revision>:<path>` | [contract_remote_unsupported.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/contract_remote_unsupported.yaml) |
| `contract_version` | a `provides` names another major version of a contract than its need and its document | [contract_version.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/contract_version.yaml) |
| `data_protocol` | a link moves a data set over a protocol that moves none, such as UDP | [data_protocol.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/data_protocol.yaml) |
| `deployer_path_without_deployer` | a path relative to the deploying user (`${home}`, `${runtime_dir}`) is used by a workload that does not run as that user | [deployer_path_without_deployer.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/deployer_path_without_deployer.yaml) |
| `ess_package_form` | the package of an `ess_system` workload names both a domain and a system | [ess_package_form.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/ess_package_form.yaml) |
| `ess_package_path_form` | the package path of an `ess_system` workload is absolute, not relative to its repository | [ess_package_path_form.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/ess_package_path_form.yaml) |
| `ess_package_ref_form` | the package ref of an `ess_system` workload is not a full 40-digit revision | [ess_package_ref_form.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/ess_package_ref_form.yaml) |
| `ess_runtime_need_missing` | an `ess_system` workload has no contract need on `ess_runtime`, the runtime that runs it | [ess_runtime_need_missing.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/ess_runtime_need_missing.yaml) |
| `frontend_use_not_public` | a frontend's use port links to a service the browser cannot reach: not on the border and with no `public_channel` port | [frontend_use_not_public.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/frontend_use_not_public.yaml) |
| `guarantee_unknown` | a `provides` states a guarantee the contract does not declare | [guarantee_unknown.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/guarantee_unknown.yaml) |
| `guarantee_value` | a `provides` gives a guarantee a value outside the contract's list | [guarantee_value.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/guarantee_value.yaml) |
| `host_path_relative` | a host directory is given by a relative path | [host_path_relative.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/host_path_relative.yaml) |
| `image_digest_missing` | a workload image is named by tag alone, without its sha256 digest | [image_digest_missing.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/image_digest_missing.yaml) |
| `instance_without_per` | a process names `${instance}` in its command but declares no `per` | [instance_without_per.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/instance_without_per.yaml) |
| `journey_broken` | the links of a journey do not chain | [journey_broken.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/journey_broken.yaml) |
| `link_declared_twice` | the same link is declared twice | [link_declared_twice.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/link_declared_twice.yaml) |
| `load_form` | a load profile has another form, such as a warm-up as long as the run | [load_form.load.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/load_form.load.yaml) |
| `load_rate_not_positive` | a journey or a step of a load profile has a rate of 0 or below | [load_rate_not_positive.load.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/load_rate_not_positive.load.yaml) |
| `load_unknown_field` | a journey's load has a field the format does not declare | [load_unknown_field.load.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/load_unknown_field.load.yaml) |
| `load_unknown_journey` | a load profile names a journey the architecture does not declare | [load_unknown_journey.load.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/load_unknown_journey.load.yaml) |
| `load_unknown_part` | a load profile overrides a part the architecture does not declare | [load_unknown_part.load.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/load_unknown_part.load.yaml) |
| `node_address_without_host_network` | an endpoint of kind `node_address` stands before a workload on its pod's own network, which no node address reaches | [node_address_without_host_network.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/node_address_without_host_network.yaml) |
| `node_arch_unmet` | a workload requires a CPU architecture its node pool does not have | [node_arch_unmet.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/node_arch_unmet.yaml) |
| `node_pool_form` | a node pool has another form, such as an autoscaled pool that names no instance family | [node_pool_form.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/node_pool_form.yaml) |
| `node_pool_outside_scope` | a workload names a node pool its scope does not allow | [node_pool_outside_scope.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/node_pool_outside_scope.yaml) |
| `node_taint_unmet` | a workload on a tainted node pool does not tolerate the taint | [node_taint_unmet.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/node_taint_unmet.yaml) |
| `package_digest_missing` | a frontend's web bundle names no sha256 digest | [package_digest_missing.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/package_digest_missing.yaml) |
| `parity_form` | a parity is not `{scopes, facts}` with at least two distinct scopes and one fact | [parity_form.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/parity_form.yaml) |
| `placement_form` | a scope placement has another form, such as both a host and a pool | [placement_form.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/placement_form.yaml) |
| `port_kind_direction` | a port's kind does not fit its direction, such as an in port of a `use` kind | [port_kind_direction.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/port_kind_direction.yaml) |
| `port_name_duplicate` | two ports of one workload have one name | [port_name_duplicate.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/port_name_duplicate.yaml) |
| `port_published_twice` | two ports of one workload are published on one number | [port_published_twice.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/port_published_twice.yaml) |
| `port_transport_named` | a session port names its transport, which the binding picks, never the workload | [port_transport_named.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/port_transport_named.yaml) |
| `public_channel_off_edge` | a `public_channel` port is on a service that is not on the border | [public_channel_off_edge.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/public_channel_off_edge.yaml) |
| `run_as_missing` | a process under isolation `none` names no host user to run as | [run_as_missing.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/run_as_missing.yaml) |
| `scratch_path_form` | a scratch directory is given by a relative path | [scratch_path_form.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/scratch_path_form.yaml) |
| `scratch_path_overlaps` | a scratch directory lies inside the mount of a volume of the same workload | [scratch_path_overlaps.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/scratch_path_overlaps.yaml) |
| `scratch_path_twice` | two scratch directories are on one path | [scratch_path_twice.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/scratch_path_twice.yaml) |
| `secret_file_path_twice` | two secret files are mounted on one path | [secret_file_path_twice.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/secret_file_path_twice.yaml) |
| `secret_file_relative` | a secret file is given by a relative path | [secret_file_relative.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/secret_file_relative.yaml) |
| `service_form` | a part's service figures have another form, such as a p99 below the median or a concurrency of 0 | [service_form.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/service_form.yaml) |
| `single_point_of_failure` | a part whose failure fails a journey; a warning, a violation with `--strict` | [single_point_of_failure.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/single_point_of_failure.yaml) |
| `socket_cross_scope` | a link reaches a unix socket port from outside the socket's scope | [socket_cross_scope.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/socket_cross_scope.yaml) |
| `spread_single_instance` | a workload of one instance requires a spread | [spread_single_instance.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/spread_single_instance.yaml) |
| `unknown_block` | a part's block is no block of the format | [unknown_block.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/unknown_block.yaml) |
| `unknown_container` | an `in` or a `per` names a part that is not declared | [unknown_container.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/unknown_container.yaml) |
| `unknown_contract` | a need or a `provides` names a contract that is neither in a pack nor named by the architecture | [unknown_contract.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/unknown_contract.yaml) |
| `unknown_field` | a part or a link has a field its block does not declare | [unknown_field.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/unknown_field.yaml) |
| `unknown_link_parts` | a link names a part that is not declared | [unknown_link_parts.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/unknown_link_parts.yaml) |
| `unknown_node_pool` | a workload names a node pool no `node_pool` part declares | [unknown_node_pool.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/unknown_node_pool.yaml) |
| `unknown_parity_scope` | a parity names a scope no part declares | [unknown_parity_scope.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/unknown_parity_scope.yaml) |
| `unknown_protocol` | a link's protocol is not one of the format | [unknown_protocol.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/unknown_protocol.yaml) |
| `unknown_value` | a field has a value outside its type, such as an unknown isolation level | [unknown_value.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/unknown_value.yaml) |
| `use_unresolved` | a required `use` port has no link to a part that provides its contract | [use_unresolved.yaml](https://github.com/beyond10x/cloudspec/blob/main/architectures/broken/use_unresolved.yaml) |
