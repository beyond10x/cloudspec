# 5. Workload ports

A workload declares its **ports**: what it accepts (`in`) and what it needs from others (`out`).
A port names a contract and its version, never a transport, an engine or a provider: which
provider serves an out port is a link of the architecture (layer 9), and which transport carries
an in port is a binding of the deployment (layer 10). These are the workload ports `epic:runtimes`
names; a sub-specification of any source brings them unchanged with its source named.

| field | what | example |
|---|---|---|
| name | unique within the workload | `call`, `stt`, `api_key` |
| direction | `in` or `out` | `in` |
| kind | one of the kinds of its direction, below | `session` |
| contract | the contract the port speaks, by name and major version | `media_session/1` |
| required | `true` or `false`; an optional port that resolves to nothing is listed as unbound in the admit report and refuses nothing | `true` |
| over | on a `session` port whose contract is a service contract: the session block of layer 0 it runs over, `media_session`, `text_session` or `request_session`; absent, every transport carries the port. A `session` port also takes `controls` and `codecs` (`docs/layers/runtimes.md` § Bindings in the check) | `media_session` |

`cloudspec check` refuses a port by the rules below (`crates/cloudspec/src/arch/ports.rs`). A
port of the table above is an entry of a workload's `ports` with `direction`; the other entries
are served ports (§ Published ports). Each violation has `subject` the part and `port` the port's
name:

| rule | what it refuses | it names |
|---|---|---|
| `port_kind_direction` | an in port of an out-kind or an out port of an in-kind; on a frontend, any port but an out `use` port (§ Frontends) | the part, the port, its direction and kind |
| `port_name_duplicate` | a port with the name of an earlier port of the same workload, served or not | the part, the port and the earlier one's path |
| `port_transport_named` | a port with a `transport` field | the part, the port and the transport |
| `session_block_unknown` | a `session` port whose `over` is not `media_session`, `text_session` or `request_session` | the part, the port and the value |
| `session_block_mismatch` | a `session` port on a session block whose `over` names another block | the part, the port, its contract and the block it names |
| `session_block_not_session_port` | a port of a kind other than `session` with an `over` | the part, the port, its kind and the block it names |
| `session_control_unknown` | an entry of a `session` port's `controls` its session block (its contract or `over`) does not declare (§ In-kinds); on a service contract without `over`, one no session block declares | the part, the port, the control and the control commands of the block, or of every block |
| `unknown_value` | a `direction` other than `in` or `out`, a `kind` of neither direction | the field's path and the value |

## In-kinds

| kind | contract | what it accepts | layers |
|---|---|---|---|
| `session` | a session block of layer 0 (`media_session`, or a text or request session of the same form), or a service contract a workload provides over one (streaming speech-to-text over `media_session`) | one live session, transport-neutral: media both ways, text messages, or requests with responses; the control commands on the live session it handles (`controls`: on `media_session` `digits`, `hang_up`, `hold`, `resume`, `transfer`, `record_start`, `record_stop`, `bridge`, `add_party`, `remove_party`, `set_variable`; on `text_session` `leave`, `typing`; on `request_session` none) and the metadata it needs, as the session block declares them; a port on a service contract names its block in `over` | 0, 10 |
| `public_channel` | a protocol block of layer 0 (`http`, `grpc`, `websocket`, `sip`) | traffic by protocol from outside the architecture. Only on an edge workload, a part on the border: it becomes an endpoint of layer 7 on that protocol's listener, and an endpoint open to the public needs an entry-point certificate (layer 7) | 0, 7 |
| `command` | a command set by name and version, declared by the workload's own specification | typed commands from a gateway workload, grouped by caller role: each group names the roles that may call it | 5, 6 |
| `event` | event names, each with its version | events read from a `stream` as a consumer group | 1 |

The text and request sessions are blocks of layer 0 not yet in the stack: a text session carries
messages both ways (over `websocket`, for example), a request session requests and responses (over
`http` or `grpc`). Like `media_session` each names no transport and lists the control commands it
supports; `epic:protocols` adds them.

## Out-kinds

| kind | contract | what it needs | layers |
|---|---|---|---|
| `use` | a contract another workload provides: a command set, or a service contract a workload plays (streaming speech-to-text, for example) | an in port of a provider in the same architecture, reached through a link | 5, 9 |
| `publish` | event names, each with its version | events appended to a `stream` | 1 |
| `need` | a contract of layer 1 | the contract need of § Contract needs, unchanged: contract, engines required and refused, floor. A need is an out port of this kind, not a second construct beside it; the "mode" a managed service is needed in is its floor | 1, 9, 10 |
| `secret` | a secret by name | a secret of layer 6 (`secrets`) delivered by the runtime; the port holds the name, never a value | 6 |
| `usage` | the usage contract of a metering workload, with the metered items (name and unit) | metered items sent to a metering workload, which provides that contract on an in port; resolved like `use` | 5, 9 |
| `metric` | a series by qualified id (`cloud.<name>`), with its measure, unit and labels (§ Metric ports) | a series emitted to observability (layer 6); a scale setting (layer 9) may name one as its signal | 6, 9 |

## Metric ports

An out port of kind `metric` is one series the part emits; `contract` is the series' qualified
name. Besides the fields of every port it takes these (`metric_port` of the format table, each
optional):

| field | what | example |
|---|---|---|
| `measure` | how the series is aggregated (`cloud.observability.MetricKind`): `counter` read as a rate, `gauge` as a value, `histogram` as quantiles | `counter` |
| `unit` | the unit of its samples, a text (`cloud.observability.MetricSeries.unit`) | `requests` |
| `labels` | the names of its labels, a list of texts (`MetricSeries.labels`) | `[model, upstream, outcome]` |
| `from` | on an `ess_system` only: read from its domain instead of pushed, `{view, field?, by?}` (a gauge of a field per row of the view, grouped by fields of it, or the count of its rows) or `{event}` (a counter of the event) | `{view: Members, field: live, by: [member_id, model]}` |

```yaml
pool:
  kind: ess_system
  package: {repository: https://git.example/example/specification.git, ref: <40 hex>, path: blocks, domain: credentials}
  ports:
  - {name: member_live, direction: out, kind: metric, contract: credentials.member_live,
     measure: gauge, unit: sessions, from: {view: Members, field: live, by: [member_id, model]}}
  - {name: moved, direction: out, kind: metric, contract: credentials.sessions_moved,
     measure: counter, unit: sessions, from: {event: SessionMoved}}
```

- `cloudspec check` refuses a `measure` outside the three (`metric_measure_unknown`), and a
  `from` on a part that is no `ess_system`, of another form, or naming a view, a field of it or an
  event the system's domain lacks (`metric_from_unknown`), each naming the part, the port and the
  field's path. A `unit` that is no text and `labels` that are no list of texts are
  `unknown_value`; `measure`, `unit`, `labels` and `from` on a port of another kind are
  `unknown_field` (`unit` on a `usage` port names its metered items).
- The domain of `from` is read from the working tree of the git repository holding the
  architecture, at the package's `path`: its `ess-inputs.yaml`, the system file and the file of
  the domain (`crates/cloudspec/src/arch/remote.rs`, `ess_domain`). When no specification there
  declares the domain, the package names a repository the check does not read, and the names are
  not judged.
- A `scale.signal` names a metric the part emits (`scale_signal_unknown` otherwise): the
  `contract` of one of its metric ports, or a default series of every workload, `cloud.requests`,
  `cloud.request_duration`, `cloud.busy`, `cloud.capacity` and `cloud.requests_per_second` (the
  rate of `cloud.requests`), and `cloud.check_passing` on a part with `checks`
  ([Observability](../observability.md#defaults-that-need-no-writing)).
- A frontend takes no metric port (`port_kind_direction`, § Frontends).

## Links and bindings

- **Link (layer 9).** An out `use` or `usage` port is connected by a link from the using part to
  the providing part, with `from_port` (the out port), `to_port` (an in port of kind `command`
  or `session` on the provider) and `carries` (the contract with its major version). The link
  holds only when both ports name the same contract and the same major version. `publish` and
  `event` ports do not link to each other: both parts link to one part that is a `stream` need,
  with `carries: stream.append` and `carries: stream.read`. A `need` port links to its need part as
  § Contract needs says. A `public_channel` port links to an endpoint on the border.
- **Binding (layer 10).** Per deployment the binding picks, for each `session` port, one
  transport the session block lists and the bound runtime or edge serves (`media_session` over
  `sip` + `rtp` or over `media_bridge` on `websocket`; a request session over `http`); for each
  `public_channel` port, the listener; for each `need`, an engine or offering (§ Contract needs).
  A workload never chooses a transport: a port has no transport field, and the same architecture
  deploys over another transport by changing only the binding.

## Ports of an agenticspec unit

A unit of an agenticspec deployment bundle lists the protocol ports of its parts under `ports`
(`{port, part, instances, settings}`). The served ports of its workload come from the bundle's
`ingress` alone (one entry per export, `{unit, part, ingress, protocol, port?, bind}`); a
protocol port stays in the unit's package, listed as mapped with loss.

From agenticspec 033f7f9 a unit that serves an export also lists its **Interface ports**, the
operations of the runtime UI interface (block `architecture`): `{port, part, instances: 1,
settings: {ingress, protocol}}`. An ingress entry gives its unit each port of `interface_ports`
in `translation/accepts.yaml` whose protocol is the entry's and whose operation kind the
ingress's interface has (`contract.document.ingress[].operations[].kind`):

| Interface port | export protocol | operation kind the interface needs |
|---|---|---|
| `architecture.actions` | `http` | `command` |
| `architecture.command` | `http` | `command` |
| `architecture.describe` | `http` | any |
| `architecture.feed` | `event_stream` | `feed` |
| `architecture.read` | `http` | `view` |

- A listed Interface port that an entry gives maps onto the served port of that entry,
  `parts.<unit>.ports[<k>]` (on a frontend its `route`): the operation and its protocol stay in
  the package. When the entry is bound to loopback with no port, nothing is served on the
  network, and the port is a loss.
- A listed Interface port that no entry of the unit gives (another part, ingress or protocol),
  and a port an entry gives that the unit does not list, are refused (`unit_ports_mismatch`),
  naming the unit, the port, its part and the export.
- A bundle that lists no Interface port is of an older agenticspec: its entries give none, and
  it translates as before.

## Rules, each refused by name

| refusal | where | what it refuses | it names |
|---|---|---|---|
| `use_unresolved` | the checker (`cloudspec check`) and admission | a required `use` or `usage` port with no link to an in port of a provider in the same architecture, or with a link whose ports differ in contract or major version | the part, the port, the contract and version |
| `session_without_channel` | the checker with `--binding` (§ Bindings in the check) and admission | a required `session` port for which the binding picks no transport, or picks one that does not offer the port's session block (its contract, or the block its `over` names) or lacks a control command or codec the port needs (§ 0 Media sessions) | the part, the port, the contract, and the transport with what it lacks |
| `contract_not_accepted` | the checker and admission | a `need` port whose contract is not on the published list of accepted contracts (`story:accepted-kinds-and-roles`) | the part, the port and the contract |
| `public_channel_off_edge` | the checker | a `public_channel` port on a part that is not on the border | the part and the port |
| `certificate_missing` | the checker with `--binding` (§ Bindings in the check) and admission | a `public_channel` port whose endpoint is public and has no entry-point certificate | the part, the port and the endpoint |

The checker reports each as a violation with `rule` set to the refusal name, `subject` the part
and `port` the port's name (§ Layout). Admission lists each in `Refused(missing[])`, beside the
refusals of § Contract needs. An optional port is never refused by these rules; it is listed as
unbound. A port without `required` is required.

What the checker reads for its three rules (`crates/cloudspec/src/arch/ports.rs`):

- `use_unresolved`: a link from the part with `from_port` the port's name, to a part whose
  contract port `to_port` is an in port on the same contract and major (`<name>/<major>`). Each
  link from the port that does not hold is named in the message with what its far port is (no
  in port, another contract or major). A frontend's `use` port with `exposed_by: forward`
  resolves through a `forward` entry of its part with the same `to` and `port` (§ Frontends).
- `contract_not_accepted`: the published list of accepted contracts is, until the accepted list
  of `story:accepted-kinds-and-roles` gains its `contracts` entry, the contract packs compiled
  into the CLI (§ Contract documents and packs). A `need` port on a contract the architecture
  names in `contracts` is refused; one on a contract named nowhere is `unknown_contract` alone.
  A `needs` entry is not a port and is not refused by this rule.
- `public_channel_off_edge`: the part's name is not in `border`.

## Frontends

A consumer's owner decided on 2026-11-28 (relayed) that an app is a frontend plus a service. A
frontend is a workload of kind `frontend`. Its package is a static web bundle that runs in the
caller's browser, not on a node of the architecture.

| field | what | example |
|---|---|---|
| `package.kind` | `web_bundle` | `web_bundle` |
| `package.source` | where the bundle is built from: `repository` and `commit` | `{repository: <url>, commit: <sha>}` |
| `package.build` | `command` and `output` (the directory holding the built files) | `{command: "npm run build", output: dist}` |
| `package.digest` | the digest of the built bundle, an artifact of layer 4 | `sha256:…` |
| `route` | the endpoint and path prefix it is served on (layer 7) | `{endpoint: web, path: /}` |
| `ports` | out ports only: `use` of a service's contract, of `http` (a request session) or `websocket` (a text session), and `use` of a platform contract (for example authentication) | `{name: api, direction: out, kind: use, contract: app-api/1}` |

- A frontend has no in port: the `route` is the only way in. It has no `need`, `secret`, `usage`
  or `metric` port either, because code in a browser holds no secret and reaches no managed
  service directly. The checker refuses any port of a frontend but an out `use` port
  (`port_kind_direction`), and a `package.kind` other than `web_bundle` (`unknown_value`, with the
  path `parts.<part>.package.kind`).
- The package names its built bundle by digest, `sha256:<64 hex>` in lower-case hex. The checker
  refuses a frontend with no package, or a package with no digest or a digest of another form,
  naming the part and the field (`package_digest_missing`, beside `image_digest_missing` of
  § Image by digest; the same name the agenticspec translator gives a static unit without its
  digest). An external part is never deployed and is not checked.
- Serving it is the edge's job (layer 7). The route serves the bundle's files by digest, and the
  binding (layer 10) picks what serves them: an edge server, an object store behind the edge, or a
  CDN.
- A `use` port of a frontend is reached from the browser. Its provider's in port must therefore be
  exposed through a `public_channel` on the border. The checker refuses a frontend `use` whose
  provider port is reached by no public endpoint (`frontend_use_not_public`), beside
  `use_unresolved`: a link from the port (`from_port`) to a part that is not on the border or
  declares no in port of kind `public_channel`. It names the frontend, the port, the provider and
  what the provider lacks, one violation per such link. A `use` port with `exposed_by: forward`
  (below) is exempt.
- The Kubernetes generator lowers a frontend to the edge serving its files (a route to a static
  server holding the bundle by digest). The build step is not run by cloudspec: the bundle is an
  input by digest, and `source` and `build` are provenance.

From an agenticspec deployment bundle, a unit of `kind: service` with `code: {kind: static,
archive, digest}` and a UI role (`operator-ui`, `control-plane-ui`, or `ui` for a UI of the
consumer's own; `translation/accepts.yaml`) is a frontend:

- `package: {kind: web_bundle, digest, archive}`: the unit's digest, its archive name as provenance;
- `route: {port, bind, path: /, name, protocol}`: from its one ingress entry. A UI that serves no
  export of the ingress (another UI serves it) has no ingress entry; its route is the port the
  bundle's binding gives it, `binding.document.ui.<key>.port`, with `bind` from there, else
  loopback (agenticspec's default); `<key>` is the role's `ui.key` in the accepted list
  (`operator`, `control-plane`, or the unit's own name for `ui`). A frontend served on no port or
  on several is refused (`route_form`);
- the unit's `upstream: {unit, port, path}` becomes `forward: [{path, to, port}]`, a route on the
  same endpoint at `path` forwarded to that unit's port, and the use port `{name, direction: out,
  kind: use, to, port, exposed_by: forward}`. The forward exposes its provider through the
  frontend's own route, so `frontend_use_not_public` does not apply to that port. An upstream that
  names no other unit is refused (`upstream_unknown`);
- `upstream.secret` (agenticspec 033f7f9, from the binding's `ui.<ui>.upstream.secret`: the name
  of the credential the UI's server presents to its upstream unit) is refused
  (`upstream_secret_unsupported`): a frontend holds no secret, and a forward presents no
  credential. Another member of `upstream` is listed as not read.

The Kubernetes lowering, where no edge of cloudspec serves files: the bundle is built into an image
through `image_build` with build kind `static` (a stock static-file server plus the files). With the
provider and the built image digest in the binding, the generator writes a Deployment of that image
(the package's kind, digest and archive and the provider in annotations of its pod template), a
Service on the route port, and an Ingress (`networking.k8s.io/v1`, no annotations, no class): one
`Prefix` path per forward to the Service of its unit on its port, then `/` to the frontend's own
Service, in one rule with no host, or in one rule per public endpoint before the frontend on the
endpoint's host ([An endpoint's host](edge.md#an-endpoints-host)). A forward to a part that serves
no such port on every address is refused
(`forward_unserved`). Without the provider and the digest the frontend is refused,
`image_build_unprovided`. An Ingress needs an ingress controller on the target; which one is the
target's. The binding's `target.ingress` names its class, or says `none`: then the static-file
server of the files lowering carries the forwards (`frontend.forward_args`), else they are refused
([A cluster without an ingress controller](../cli.md#a-cluster-without-an-ingress-controller)).

### The files lowering

A target with no image build provider and no registry (a local cluster that imports images)
serves the bundle as files instead. The binding selects it and names a static-file server image
pinned by digest; cloudspec names no image of its own:

```yaml
frontend:
  lowering: files            # or image, the lowering above (the default)
  root: /srv/www             # optional: where the files are mounted, default /srv/www
  args: [--port, "${port}", --root, "${root}"]   # optional: the server's arguments
images:
  static_server: <ref>@sha256:<64 hex>
```

`generate kubernetes` then reads the bundle's archive (`files.<archive>` of the agenticspec
bundle, by the package's digest) as a tar archive and writes:

- its files into ConfigMaps (`binaryData`, one key per file, `immutable: true`), split in path
  order over as many ConfigMaps as needed, each holding at most 1,000,000 encoded bytes (keys
  and base64 values; a Kubernetes object holds at most 1 MiB, the rest is room for metadata).
  A ConfigMap is named `<part>-files-<the first 12 hex digits of the digest>-<n>` and carries
  the digest in `cloudspec/package-digest`, so a new bundle gives new names and rolls the
  Deployment;
- a Deployment of `images.static_server` (resolved like any image, § Image by digest), the
  ConfigMaps mounted read-only as one projected volume at `root`, each file at its path in the
  archive; `args` with `${port}` (the route port) and `${root}` filled in, and the package's
  kind, digest and archive in annotations of its pod template. The server must serve `root` on
  the route port; which server does is the binding's choice.

The Service, the Ingress and the network rules are the same as for the image lowering. The
coverage entry of the part starts with `lowering files` or `lowering image`; the entry of the
package lists the ConfigMaps. The archive is read as ustar, with a GNU long name or a pax `path`
record for a long path; directories are skipped. Refused by name, naming the workload:

| rule | when |
|---|---|
| `static_server_unprovided` | the binding names no `images.static_server`, or one with no sha256 digest |
| `frontend_files_missing` | no bytes for the archive: the input is an architecture (the bytes are in the bundle; generate from the bundle), or the bundle holds no `files.<archive>` |
| `frontend_archive_digest_mismatch` | the archive's bytes do not hash to the package's digest |
| `frontend_archive_form` | no standard base64, no tar archive as above, an entry other than a regular file or a directory (a link), a path that is absolute or holds `.` or `..`, or a path that comes twice |
| `frontend_files_too_large` | the files total more than 4 MiB (4,194,304 bytes), or one file does not fit one ConfigMap; the size and the bound are named |
| `frontend_lowering_unknown` | `frontend.lowering` is neither `files` nor `image` (refused once, no frontend lowered) |

Without `frontend.lowering: files` a frontend with no built image stays refused,
`image_build_unprovided`. `check kubernetes --declared` needs the same objects of a frontend
(Deployment, Service, Ingress) for both lowerings.

## ESS systems

An ESS system run by a runtime is a workload of kind `ess_system` (package kind `EssSystem`,
`cloud.workloads.EssPackage` in `blocks/5-workloads/workloads.yaml`; `epic:runtimes` names the
runtime role `ess-runtime`). Its package names the system, or one domain of it, at a full
revision; the runtime loads it from there.

| field | what | example |
|---|---|---|
| `package.repository` | the repository holding the system, a text without white space | `https://git.example/example/pool.git` |
| `package.ref` | a full revision, 40 lower-case hexadecimal digits | `4b8d47c0e1f2a3b4c5d6e7f8091a2b3c4d5e6f70` |
| `package.path` | the directory of the system in the repository, relative to it, with no `..` segment | `spec` |
| `package.domain` or `package.system` | exactly one: the one domain it runs, or the whole system | `domain: pool` |
| `ports` | workload ports as any workload's (§ 5 Workload ports): `command` in ports for its commands, `use`, `need`, `publish` and the rest out | `{name: jobs, direction: in, kind: command, contract: job_queue/1}` |
| `needs` | contract needs (§ Contract needs) | `[{contract: ess_runtime}]` |
| `provides` | the contracts it serves on its ports (§ Contract documents and packs), a hosted contract whose operations are its own domain | `{contract: job_queue/1, port: jobs}` |
| `replicas` | the instances the runtime runs, as a service's (`cloud.workloads.Service.replicas`) | `2` |
| `scale` | the bounds and signal the runtime scales it by, as a service's (`cloud.workloads.Service.scale_rule`) | `{min: 2, max: 6, signal: cloud.requests_per_second}` |
| `secrets` | the secrets the runtime gives it, by name, as a service's (`cloud.secrets.Secret.name`) | `[pool-db-password]` |
| `egress` | the destinations outside the architecture its instances reach, as a service's (`cloud.claims.Claim.egress_allow`): rules of the NetworkPolicy of the runtime's pod | `['198.51.100.0/24:443']` |
| `configuration` | its settings, `[{name, type, required, value?}]` (`cloud.workloads.EssConfigurationEntry`): `name` unique within the part; `type` one of `string`, `integer`, `number`, `boolean`, `duration` (`<n>ms`, `s`, `m` or `h`; `cloud.workloads.EssConfigurationType`); `required` `true` when a deployment must give it; `value` the product's value, of that type, absent or given whether required or not | `{name: queue_limit, type: integer, required: false, value: 100}` |

- The runtime that runs it is a contract need on `ess_runtime` (pack `core`): a `needs` entry
  or a port of kind `need`. The binding maps it to a runtime that serves ESS systems, as it maps
  every need; the architecture names no runtime and no transport.
- `replicas`, `scale` and `secrets` live on the part, as on a `service`, because they are what
  the runtime does with this system, not what the system is: the package names the code, the
  part how it runs. `configuration` lives on the part for the same reason: the settings a
  product gives its system for one architecture. A secret is never a configuration value: it
  reaches the system by name through `secrets`, which the runtime resolves, so no value of a
  secret is written into an architecture (default deny).
- `cloudspec check` refuses, each by name, naming the part and the field:

  | rule | refused |
  |---|---|
  | `ess_package_form` | no `package`, a package that is no map, `repository`, `ref` or `path` missing, a field outside the five, both or neither of `domain` and `system`, or a field that is empty, not a text or holds white space |
  | `ess_package_ref_form` | a `ref` that is not 40 lower-case hexadecimal digits (a short or a symbolic revision) |
  | `ess_package_path_form` | a `path` that is absolute or holds a `..` segment |
  | `ess_runtime_need_missing` | no contract need on `ess_runtime` |
  | `ess_configuration_form` | a `configuration` that is no list, an entry that is no map, a field outside `name`, `type`, `required`, `value`, a missing or empty `name` or `type`, or a `required` that is missing or not `true` or `false` |
  | `ess_configuration_name_twice` | an entry with the name of an earlier one |
  | `ess_configuration_type` | a `type` outside the list |
  | `ess_configuration_value` | a `value` that is not of its type |
  | `ess_configuration_secret` | a `type: secret`, or a `value` `{secret: <name>}`: a secret goes through `secrets` |
  | `beside_target` | on a `service` that names the part in `beside`: the service is external, the part is external, is itself beside another or is in another scope |

- A `service` may run beside it (`beside: <part>`), a further container of the runtime's pod
  that the runtime reaches on loopback
  ([Parts beside the runtime](runtimes.md#parts-beside-the-runtime)).

- `generate kubernetes` runs it with the runtime the binding gives its need
  ([ESS systems on Kubernetes](runtimes.md#ess-systems-on-kubernetes)) and refuses it without
  one (`ess_runtime_unbound`). `generate systemd` (`ess_system_no_systemd_form`) and `generate
  weft` (`weft_ess_system_unsupported`) refuse it, each naming the part.

`architectures/ess-system.yaml` has two: one runs a domain and provides a hosted contract on its
command port, which a service uses; one runs a whole system and names its runtime need in
`needs`. Each names its trusted-caller Secret among its `secrets`. A service runs beside each; the one
beside the second takes its events on loopback, the second's binding giving it durable state
([Durable state](runtimes.md#durable-state)).

`architectures/model-gateway.yaml` runs the credential pool of `blocks/` (§ Credential pool) as a
domain: `{path: blocks, domain: credentials}`, its repository and revision placeholders a
deployment replaces.

## Model routes

A model gateway is a workload that provides `model_endpoint` and has one out port of kind
`need` on `model_endpoint` per upstream. Which model goes where is typed configuration of the
format table, the field `routes` of the kinds `service` and `process`:

| field | what | example |
|---|---|---|
| `model` | the model name a caller asks for | `chat` |
| `upstream` | the upstream it goes to: the name of an out port of kind `need` on `model_endpoint` of the part | `hosted` |
| `upstream_model` | the model name that upstream expects; the same as `model` when absent | `chat-large-2` |

```yaml
gateway:
  kind: service
  ports:
  - {name: models, direction: in, kind: session, contract: model_endpoint/1}
  - {name: hosted, direction: out, kind: need, contract: model_endpoint/1}
  provides:
  - {contract: model_endpoint/1, port: models}
  routes:
  - {model: chat, upstream: hosted, upstream_model: chat-large-2}
```

- `cloudspec check` refuses a route whose `upstream` names no such port
  (`route_upstream_unknown`, naming the part and the route's `upstream`), and `routes` that is
  no list or an entry that is not `{model, upstream, upstream_model?}` with each a non-empty text
  (`unknown_value`).
- A route needs no runtime port of its own: it is configuration the gateway reads, and each
  upstream is a need that names its own (§ Derived runtime ports).
- The program that serves the routes is not part of the architecture; a deployment binding gives
  it. `architectures/model-gateway.yaml` routes two models to its hosted upstream and one to a
  local model runtime ([A local model runtime](hosts.md#a-local-model-runtime));
  `architectures/broken/route_upstream_unknown.yaml` is the broken architecture of the rule.
