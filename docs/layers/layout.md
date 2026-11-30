# Layout

The layout is the one orgspec and agenticspec share, so metaspec reads cloudspec as a pack with no
work on either side (`vision.md` § 15).

- `blocks/system.yaml`, `blocks/ess-inputs.yaml`, `blocks/<N>-<layer>/<block>.yaml`: the system
  `cloud`, one domain per block, the layer in the directory name, dependencies downward only.
  `blocks/components.yaml`: components and bindings. `blocks/scenarios/<block>/`: hand-written
  scenarios.
- `kpis/catalogue.yaml`, format `cloudspec-kpis/1`: one row per KPI with `id` (qualified,
  `cloud.<name>`; a count of the check has the name of its rule), `block`, `measures` (the
  measure kind), `over`, `unit`, `summary`, `how`, `direction`, `gate` (bool), `reads` (events of
  the blocks), `status` (`planned`, `simulated`, `checked`, `observed`, `both`). Rows in a list
  `kpis`, as metaspec reads them through its manifest's `kpis.path`; `direction` is `higher` or
  `lower`. It holds the KPIs of the load model (§ Load profiles and service figures) and the
  counts and the measured KPIs of the check (§ KPIs), and a test checks the form of each row and fails when a KPI
  `check --json` or `simulate` reports has no row with a direction.
- `architectures/<name>.yaml`, format `cloudspec-architecture/2`: composed documents.
  - `parts`: a map from a name to `{kind, ...fields}`. The name is an RFC 1123 label, 1 to 63
    lower-case letters, digits and `-`, a letter or a digit at either end, since a target gives
    the part's container and its label values that name (`part_name_form`). A part names what it is with `kind` alone
    (`kind: service`); its block is worked out from the kind through the one kind vocabulary of
    the format table (`kinds` of `format/format.json`): each kind of a block with kinds
    (`workloads`: `service`, `process`, `agent`, `frontend`, `snippet`, `ess_system`;
    `resources`: `volume`; `actors`: `human`, `remote_agent`; `endpoints`: `endpoint`, whose
    `visibility` is `public`, `internal` or `node_address`), and the name of a block without kinds
    (`scope`, `group`, `node_pool`, a contract such as `queue`). No two blocks give one kind name.
    A part writes no `block` (`part_block_removed`, the message naming the `kind` to write), and a
    document of the retired version `cloudspec-architecture/1`, whose parts wrote `block` beside
    `kind`, is refused as `format_retired`. An external part may keep a kind of its source that is
    no kind of the format (`kind: model`), with the source's own kind as `variant`;
  - `links`: a list of `{from, to, carries, ...fields}`; `carries` names a protocol (a link a
    client opens to an endpoint) or a contract operation (`store.put`, `queue.enqueue`,
    `pubsub.publish`); a link between workload ports adds `from_port` and `to_port` and carries
    the ports' contract with its major version (§ 5 Workload ports);
  - a part whose kind is a contract is a contract need, with the fields `engines`
    (`{required, refused}`) and `floor` (§ Contract needs);
  - `contracts`: the contracts outside the packs it names, `[{name, version?, from}]`, and on a
    workload `provides: [{contract, port?, guarantees?}]` (§ Contract documents and packs);
  - `border`: the names of the parts that face outside (the ingresses and the external
    dependencies);
  - `journeys`: the paths users take, `[{name, from: <actor>, path: [<link>...]}]`, and on a link
    `criticality`, `on_failure`, `fallback` and `retry` (§ Journeys and single points of
    failure);
  - `service` on a part: its service figures for the load model (§ Load profiles and service
    figures);
  - `telemetry`, on the document and on a scope, routes each signal (`logs`, `metrics`, `traces`)
    to a store part or a collector, and a workload names `logs` and `traces`, a metric port
    `measure`, `unit`, `labels` and `from`, a link `trace` (§ Telemetry, § Metric ports);
  - `tiers`: the logical tiers of the parts, top first, `[{name, summary, reaches?}]`, with
    `tiers_strict` beside it and on a part `tier`; a link flows from a tier to the same tier or a
    lower one it reaches (§ Tiers);
  - containment: `in: <part>` places a part inside another (a component in a zone, a scope, a
    group or a node pool, a volume in the workload that mounts it; no chain of `in` comes back to
    its part, `container_cycle`); `per: <part>` makes one copy per instance of another part (a
    store per agent, a volume per instance of a workload; § Volumes of a workload);
  - a value a search may change is written `{value, vary}`, in place of a plain value at any
    depth of a part or a link: a mapping of exactly `value` and `vary`, where `vary` is a
    non-empty list of values (`replicas: {value: 2, vary: [2, 3, 4]}`) or a range
    `{min, max, step}`, each a number or each a text of a number with one unit suffix
    (`size: {value: 1Gi, vary: {min: 1Gi, max: 4Gi, step: 1Gi}}`), `step` above 0, `min` not
    above `max`, at most 100000 values. These are the forms metaspec's search reads. The check
    judges such a value by its `value` and holds each entry of a list to the values of an enum
    field (`unknown_value`); `simulate` and the generators read `value`. A mapping of `value` and
    `vary` in another form is no such value: it is judged as the field it is.

  Every file `architectures/<name>.yaml` is written by hand and passes the check;
  `architectures/minimal.yaml` is the valid example the broken ones are made from. At least one
  of them carries a value a search may change in a part or a link, and a test fails when none
  does: `architectures/journeys.yaml` marks the replicas of search (`{min: 3, max: 6, step: 1}`)
  and of payments (`[2, 3, 4]`), the parts its load profile drives. Beside an
  architecture lie the files it is used with, each with its own suffix, so a reader of the
  architectures takes `architectures/*.yaml` without them:
  - `<name>.binding.yaml`: the `--binding` file `generate`, `render` and `check` read with
    `<name>.yaml` (a runtime, a registry, an `image_build` provider, systemd settings, session
    transports, certificates); `check --batch --binding-beside` finds it by this name
    (§ 5 Bindings in the check);
  - `<contract>.contract.yaml`, format `cloudspec-contract/1`: a contract document an
    architecture there names by a relative `from`;
  - `<name>.load.yaml`, format `cloudspec-load/1`: a load profile `cloudspec check --load` and
    `cloudspec simulate` read with `<name>.yaml` (§ Load profiles and service figures).

  An architecture `translate` writes is no hand-written one: it stays under `fixtures/cloudspec/`
  with its coverage, and the bindings of the bundles stay beside them; the rendered manifests
  `translate kubernetes` reads lie under `fixtures/kubernetes-in/<case>/`, written by hand,
  synthetic, and its architecture under `fixtures/cloudspec/kubernetes-<case>/`. The architectures under
  `fixtures/weft/` and `fixtures/render/` are inputs of the tests and golden files of that one
  generator and stay there. The pairs under `fixtures/simulate/` (an architecture and its
  `<name>.load.yaml`) are the inputs of the known answers and the speed measurement of
  `cloudspec simulate` (§ Simulate).
- `architectures/broken/<rule_id>.yaml`: one architecture per rule, valid except for that rule and
  refused for it alone; a contract document it names lies beside it as
  `<rule_id>.contract.yaml`. The file of a rule whose findings are warnings
  (`node_apart_unmet`, `single_point_of_failure`) is valid with warnings of that rule alone and
  refused for it alone with `--strict`. A rule of the load profile has a broken profile here instead,
  `<rule_id>.load.yaml`, checked with `architectures/journeys.yaml` and refused for that rule
  alone beside what that architecture counts by itself. A rule of a KPI binding or a measured
  snapshot (`kpi_binding_form`, `measured_form`, `kpi_unknown`, `kpi_unit_mismatch`) has such a
  document here instead, refused for that rule alone ([Measured KPIs](measured.md)). A rule that
  reads a binding has its binding beside its file, `<rule_id>.binding.yaml`: the architecture is valid without
  `--binding` and refused for that rule alone with it (§ 5 Bindings in the check). A rule that reads a
  clone (`contract_clone_missing`, `contract_revision_missing`) is checked with `--repositories`
  and the clones a test builds from `fixtures/repositories/` (§ Hosted contracts against their
  domain). A test fails
  when a rule of the check has
  no file here, unless the test lists the rule as covered elsewhere with the reason.
- `translation/block-service.yaml`, format `cloudspec-block-service/1`: the default service
  figures per block kind (§ Service figures).
- `contracts/<pack>/<contract>.yaml`, format `cloudspec-contract/1`: the contract packs
  (§ Contract documents and packs), compiled into the CLI.
- The checker: `cloudspec check --json [--strict] [--load <profile>] [--binding <file>]
  [--known <file>] [--repositories <dir>] <architecture>...` prints a
  JSON array, one object per file: `file`, `format` (the document's own `format` string as read; null
  when it has none or could not be read), `architecture`, `parts`, `links`, `valid`, `violations` (each `{rule,
  gate, message, subject}`; `subject` is a part name, or a link written `from->to:carries`; a
  rule on a workload port adds `port`, the port's name, § 5 Workload ports),
  `warnings` (the findings that do not gate, `gate: false`; violations with `--strict`),
  `resilience` (on a document with journeys: the blast radius of each part, § Journeys and single
  points of failure), `load` (with `--load`: the profile it was checked against, § Load profiles
  and service figures), `binding` (with `--binding`: the binding it was checked against) or
  `not_run` (without it, on an architecture: the rules that read a binding, § 5 Bindings in the
  check), `known` and `stale` (with `--known`, below), and `kpis`, the count per rule; on an
  architecture `kpis` also holds the measured KPIs `requested_cpu`, `requested_memory` and
  `spread_headroom` (§ KPIs), with `kpi_notes` naming a workload a KPI counted 0 for want of a
  claim. On an architecture, `ports`: the runtime ports it needs, as `cloudspec ports` answers them (§ Derived
  runtime ports). An
  unreadable file gives `{file, format, valid: false, error}`. Exit 0 when valid, 1
  when a gate counts a violation. Reference: `orgspec check --json`. `parts` and `links` are
  counts. The rules are in `crates/cloudspec/src/arch/mod.rs`; one broken architecture per rule
  is under `architectures/broken/`, and `architectures/minimal.yaml` is the valid example they
  are made from.
- The batch form of the checker: `cloudspec check --json [--strict] [--known <file>]
  [--repositories <dir>] --batch [--binding-beside] <path-1> ... <path-n>` checks n documents in one run (stdin unread, no network). It prints one JSON object,
  `{"results": [...]}`, with exactly one entry per path, in argument order; each entry is, byte
  for byte, the object `cloudspec check --json [--strict] <path>` prints for that path alone (the
  single answer's element `/0`; with `--binding-beside`, the run with `--binding
  <name>.binding.yaml` when that file lies beside the path), whatever the entry's position or the batch size. A file that
  cannot be read or parsed is its entry `{file, format, valid: false, error}` with the error text of the
  single run, and the other entries are still answered. Exit 0 when every entry is valid, 1 when
  one is not (a violation or an error entry), both with the answer. No path, no `--json` or an
  unknown flag exits 2 with nothing on stdout and the reason on stderr. A search scores its
  candidates with it: metaspec's pack manifest declares `batch: {args: [check, --json, --batch],
  limit, at: /results}`; on a 20-core host under shared load one run took about 0.7 ms per copy
  of `architectures/groups.yaml` (0.18 s for 256, 0.74 s for 1024).
- Known violations: `cloudspec check [--json] [--strict] --known <file> ...`, also with
  `--batch`, holds each report to a list of the violations a consumer accepts for now
  (`crates/cloudspec/src/arch/known.rs`). The file is a YAML or JSON list of `{rule, subject,
  reason, file?}`: `rule` a rule of the check, `subject` the violation's subject, `reason` a
  non-empty text saying why it is accepted, `file` the path of the document as the run is given
  it. With `--batch` every entry names its `file`; without it an entry with no `file` holds for
  every document of the run. An entry whose `file` is no document of the run is not read, so each
  batch entry stays the single run of its path with the same list. A finding an entry names
  (same rule and subject; with `--strict` a warning is a violation first) moves from
  `violations` or `warnings` to `known`, each with the entry's `reason`, and does not fail the
  run. A violation no entry names stays in `violations`; an entry for the document with no such
  finding is listed in `stale` (`{rule, subject, reason}`). Both fail the run: `valid` is false
  and the exit is 1. `kpis` still counts every finding. A list that cannot be read, is not a
  list, has an entry without `rule`, `subject` or a non-empty `reason`, a rule that is not one
  of the check, a field outside these four, the same entry twice, or (with `--batch`) an entry
  without `file`, exits 2 with nothing on stdout and the entry named on stderr.
- The coverage report, format `cloudspec-coverage/1` (`crates/cloudspec/src/cover.rs`):
  `{format, steps}`, one step per translation or generation, `{step, status, source: {format,
  digest}, counts: {mapped, mapped_with_loss, refused, not_expressed?}, entries}`. Each entry is
  `{object, status, to?, rule?, reason?, gap?, note, port?, placement?, unit?, digest?, source?,
  renamed?}`: `status` is `mapped`, `mapped_with_loss`, `refused` (with its `rule`) or
  `not_expressed` (with its `reason` and, when one is known, the id of the `gap` that will
  express it); `to` names what the object became. A refused entry stops the run.
  A `not_expressed` entry is an object the source holds and cloudspec does not express yet: it
  is left out of what the step writes, the rest is written and the run goes on. It never fails a
  step: a step's `status` is the worst of its entries, `refused`, else `mapped_with_loss`, else
  `mapped`, and a `not_expressed` entry counts there as a loss, so a step whose entries are all
  `not_expressed` is `mapped_with_loss`. `counts.not_expressed` counts such entries apart; it is
  absent when there is none. `check kubernetes` and `render` read such an entry as left out: no
  `generated_with_refusal`, a column of its own in the panel "Coverage by layer"
  ([Rendering by layer](rendering.md)). A translator lists an object as `not_expressed` only
  when what it writes stays true without the object (`translate agenticspec`: a unit's
  `claims.accelerators` on an agent or a frontend, kinds that hold no devices, the workload
  written with its other claims); one it would have to write
  as something else (a plain job unit, a schedule on a unit that is no agent) stays refused, and
  so does a kind `translate kubernetes` does not know (`foreign`). A refused entry of rule
  `port_not_served` names the runtime port in `port` (§ Derived runtime ports). An entry whose `object` is a
  source part of a bundle (`architecture.document.parts.<id>`, or
  `nested.<digest>.document.parts.<part>` for a part of a nested document) and that is not
  refused carries `placement`:
  - `packed_in`, with `unit: <target part id>`: the part runs inside the workload of that unit,
    a part of another id (`to` is `parts.<unit>`);
  - `kept`: the part is written under its own id (`to` is `parts.<id>`): the part a unit is
    named after, now its workload, an external part, a volume;
  - `nested`, with `digest: <pin>`: the part nests another architecture, read from the bundle's
    `nested.<pin>` ([Nested architectures](../cli.md#nested-architectures)); it is written as
    nothing itself, and each part of the nested document is a source part
    `nested.<pin>.document.parts.<part>` of its own, placed as above.

  No other entry carries `placement`, `unit` or `digest`. An entry of a field a binding's
  `programs` gave a part (`parts.<part>.command`, `parts.<part>.environment.<NAME>`,
  `parts.<part>.environment_files[<i>]`, `docs/layers/hosts.md`
  § Programs), and of a contract need or contract part whose player the binding names
  (`generate weft`, `docs/layers/translation.md` § 11), and of a scope's tolerations a binding's
  `scope_tolerations: admission` leaves to the cluster (`generate kubernetes`,
  `docs/layers/infrastructure.md` § Node pools), carries `source: binding`; no other
  entry carries `source`. A translate step lists each object of its source once. An object
  whose name the translator wrote under a label (a unit or part name that is no RFC 1123
  label, a Kubernetes workload or Secret name, `docs/layers/translation.md`) has that one
  entry, mapped with loss, with `renamed: {kind, original, label}`: the kind of the source
  object, the name in the source and the label written. Its note says what the object became,
  then the rename. The rename is not an entry of its own: a reader that took it from a second
  entry of the same `object` reads `renamed` of the object's one entry. The fields
  `placement`, `unit`, `digest`, `port`, `source` and `renamed` are additive within
  `cloudspec-coverage/1`: no reader of the format in this repository refuses a field it does not
  know (`check kubernetes` and `render` read the report as untyped JSON and check `format`
  alone), so a reader of the earlier entries reads the same report. The status `not_expressed`,
  its fields `reason` and `gap` and `counts.not_expressed` stay within `cloudspec-coverage/1`
  too, because no reader misreads them: a report without such an entry keeps its bytes; a step's
  `status` keeps its three values and reads as a loss, which the step has; a reader that decides
  by `status: refused` (`check kubernetes`, `generate weft`, the exit of every command) reads such
  an entry as not refused, which it is, and finds nothing of it in the output to apply. A reader
  that holds an entry's `status` to the three earlier values refuses the report instead of
  misreading it.
- The output of `cloudspec generate kubernetes --from <bundle-or-architecture> --out <dir>
  [--coverage <file>]`: one manifest per object in `<dir>`, and the coverage report
  (`cloudspec-coverage/1`) at `--coverage`, else beside the directory as `<dir>.coverage.json`
  (`--out manifests` gives `manifests.coverage.json`), never inside it: `kubectl apply -f <dir>`
  reads every `.yaml`, `.yml` and `.json` file of the directory, and every file there is a
  Kubernetes object with `apiVersion` and `kind`. Each run writes the report over an older one at
  that path; a run refused before any step (an architecture file the architecture check refuses)
  removes it, so no report of an earlier run lies beside a new directory. `generate systemd` takes the same `--coverage` with the same default
  (§ systemd units). The golden sets follow it: `fixtures/kubernetes/<case>/` and
  `fixtures/kubernetes/<case>.coverage.json`, `fixtures/systemd/<set>/<scope>/` and
  `fixtures/systemd/<set>/<scope>.coverage.json`.

  A StatefulSet's `volumeClaimTemplates` cannot be changed in place: `kubectl apply` refuses a
  StatefulSet whose claim templates changed. A claim template is written from the volume alone
  (its name, the labels, `cloudspec/part`, the access mode and the size), with no source digest
  or path, so a change of the architecture outside the volume (an egress destination, any other
  part) leaves it byte-equal and the StatefulSet applies in place: only its metadata and its pod
  template change. A change of the volume itself (its `size` or `access`, a volume added to or
  removed from the workload; the architecture names no storage class) needs the StatefulSet
  deleted and applied again, and its claims replaced when their size or access mode changed. The
  generator writes from the architecture alone and does not see the previous output; `check
  kubernetes --dir <previous output> --declared <new architecture>` names each such StatefulSet
  with `claim_template_changed` before it is applied.
- The manifest check: `cloudspec check kubernetes --dir <dir> --declared
  <bundle-or-architecture> [--coverage <file>]` prints a `cloudspec-check/1` report, `valid` and
  `violations` (each `{manifest, document, path, rule, message}`), exit 0 when valid, 1
  otherwise. Beside the rules on the manifests (secrets and egress,
  `crates/cloudspec/src/check.rs`) it holds the directory to the generate that wrote it and to the
  declared architecture; the coverage report is read from `--coverage`, else from
  `<dir>.coverage.json`, the default of `generate kubernetes`:
  - `coverage_missing`: there is no coverage report at that path; `manifest` names the path;
  - `generated_with_refusal`: one violation per refused entry of the coverage report, with the
    entry's `object` and its rule as `refusal` and the report's path as `manifest`; a refused
    `generate kubernetes` writes the report and no manifest, so its directory never checks valid;
  - `object_missing`: an object the declared architecture needs is not in the directory, with
    its `part` and `kind`: each workload part's workload object (`Deployment`, `StatefulSet` when
    a volume is `per` it, `Job` or `CronJob` for an agent of shape `job` or `schedule`, `workload`
    for a part with no Kubernetes form), its `Service` when it serves a port on every address,
    the `Ingress` of a frontend's route that is not bound to loopback, and the
    `PersistentVolumeClaim` of each volume `in` a workload part (with the volume as `part`). An
    object is matched by kind, name and namespace;
  - `claim_template_changed`: a StatefulSet of a workload part whose claim templates differ from
    the volumes `per` that part in the declared architecture: a template with another access
    mode or size than its volume, a template whose volume is no longer declared, a declared
    volume with no template. With its `part`; the StatefulSet must be replaced, as `kubectl
    apply` cannot change its claim templates;
  - `scratch_mount_differs`: a workload object of a workload part whose `emptyDir` mounts differ
    from the part's `scratch` (§ Scratch directories): a mount at a path no entry declares, of
    another medium or size limit, or read-only, and a declared entry with no mount. With its
    `part` and `kind`;
  - `shared_volume_unmounted`: a workload object of a workload part that does not mount a volume
    `in` that part (§ Volumes of a workload): no pod volume whose `persistentVolumeClaim` names
    the volume, or no container mount of it at the volume's `mount`. With its `part` and `kind`;
  - `placeholder_list_missing`: a manifest holds a placeholder of an address resolved at apply
    time (`<cluster-host:<host name>>`, `docs/cli.md` § An address resolved at apply time) and
    there is no list `<dir>.placeholders.json`; `manifest` names the list's path;
  - `placeholder_unlisted`: a placeholder that list does not hold with its host name;
  - `placeholder_unresolved`: with `--cluster-host <cidr>` (the check after the apply step), a
    placeholder left in a manifest;
  - `ingress_not_served`: with a binding whose `target.ingress` is `none` (the cluster serves no
    Ingress, `docs/cli.md` § A cluster without an ingress controller), an Ingress in the
    directory; a frontend then needs no Ingress;
  - `forward_unrouted`: with that binding, a frontend's forward that no container of the frontend
    carries by the arguments of the binding's `frontend.forward_args`, with its `part`.

  Every complete set under `fixtures/kubernetes/` checks valid against the source it was
  generated from; `fixtures/kubernetes/broken/<case>/` holds the files that, laid over
  `fixtures/kubernetes/refs`, make one refusal of a manifest rule.
- What the checker knows about the format: `crates/cloudspec/format/table.yaml` lists the fields
  of the document, of a link, of a part by block and kind, of a part's service figures
  (`service`), of a metric port (`metric_port`) and of an entry of `tiers` (`tier`). Each field cites where `blocks/`
  declares it (`from`) or says that `blocks/` does not declare it yet (`note`); an enum field names
  its type in `blocks/`, and `extra` lists values the CLI accepts that the type lacks. A block's
  `part` lists the fields every part has that a part of that block takes (a group: `kind`, `in`
  and `tier`; a scope all but `tier`); without it, all of them. The compiled `kinds` maps every kind name to its block, and
  `task format` refuses a kind name two blocks give. `task format` compiles the table against `ess specify compile
  --path blocks --format json` into `format/format.json`, compiled into the CLI: it refuses a
  citation that resolves to nothing, a `part` entry that is no field every part has, and an
  `extra` value that the type has gained. `format/SHA256SUMS` holds the digests of the table
  and of every file under `blocks/`; `task check:format` compares them without a build, so a
  change of `blocks/` fails the gate until `task format` has run and its diff was reviewed.
- metaspec's manifest takes both containment fields, `in` and `per`, for one document class, and
  one part may carry both: part `sandbox` of `fixtures/render/shop.yaml` has `in: tenant-a` and
  `per: agent`. orgspec uses `in` and agenticspec `per`.
