# 9. Composition, groups and journeys

The composition is the block behind the composed documents of `architectures/` (§ Layout). A part
whose block is a contract is a contract need. It owns the records that tie lower blocks to its
parts: the routes of its border and the workload that realizes a component in a revision and
environment. Below it, a block names a formation, environment or component by its
workload-identity path (`cloud.shared.WorkloadIdentity`), never by a record of the composition. A
group (§ Groups) gathers parts of the document with no runtime meaning, and a tier (§ Tiers) orders
them so links flow one way.

## Groups

A large architecture reads as a few subsystems, each opened on demand. A **group** is a part of
the document with `kind: group`, layer 9 (`cloud.architecture.Group` in
`blocks/9-composition/architecture.yaml`, created by `CreateGroup` and removed by `RemoveGroup`):
a name, a `summary` and the part it sits in. It has no runtime meaning.

```yaml
parts:
  shop: {kind: scope}
  storefront: {kind: group, summary: What a customer browses, in: shop}
  catalog: {kind: group, summary: The products, in: storefront}
  web: {kind: service, in: storefront, ...}
```

- A group takes `summary`, `in` and `provides` only (the format table's `part: [kind, in]` for the
  block, and its fields; `provides`: § Groups that provide a contract):
  any other field, `per`, `external`, `reach` and `source` included, is `unknown_field`.
- Parts and groups name a group with `in`. A group sits in a scope, in another group or at the
  top; a scope may sit in a group. A group whose `in` names any other part is `unknown_value`.
- `container_cycle`: a part whose chain of `in` comes back to it, one violation on each part of
  the cycle, at its `in`: `parts.shop.in: shop sits in itself: shop in catalog in storefront in
  shop`.
- The generators ignore groups. `generate kubernetes`, `generate systemd`, `generate weft` and
  `check kubernetes --declared` read the architecture with its groups stripped: each group removed,
  and a part whose `in` names a group moved to the first container above it that is no group
  (`crates/cloudspec/src/arch/groups.rs`, `ungrouped`). A part's scope is still its innermost
  scope, and the output is the same as for the architecture written without groups: the weft
  submission byte for byte, the manifests, units and coverage of the other two but for the
  source digest, the sha256 of the file read.
- `render html` draws each group as a region nested where it sits: in its scope's region, in its
  group's region, or at the top of the band that holds the scope regions (§ Rendering by layer).
  A workload whose `in` names a group is drawn in that region; a part of another layer stays in
  its band and names its scope and its nearest group in the badges `scope` and `group`. A group
  with no group above it is top-level, and its region is `collapsed: true` in the page model
  (`region` and `open_empty` in `crates/cloudspec/src/render/map.rs`): the page as served draws
  it as one card with its label and the number of nodes inside it, nested regions included;
  edges between two collapsed groups, or between one and a node outside it, are merged into one
  edge per pair of visible ends, which reads `×<n>` when it stands for more than one. Selecting
  the card (click, Enter or Space) opens the group in place: its nodes and its inner groups, each
  edge on its own; a `close` control on its frame closes it. Every collapsed region of the page
  is a top-level group, so one group is open at a time, and opening another closes it. An inner
  group is not collapsed: it is drawn open inside its top-level group.
- A top-level group that holds no node is not collapsed: it holds no workload at any depth, and
  a part of another layer sits in the band of its layer, not in the group's region. The renderer
  refuses a collapsed region with no node (`region_collapsed_empty`, `Page::check`, which
  `render html` runs before it writes).
- Two panels name what the collapsed cards sum. "Groups" (below the graph): each group with the
  part it sits in, whether it is top-level, the number of the other parts inside it at any depth,
  and its summary. "Links between groups" (beside the graph): the links counted as the collapsed
  page draws them, `from`, `to` and `links`; an end is the top-level group its part sits in, or
  the part when it sits in no group. A link inside one top-level group, between two parts in no
  group, or with an end that is a scope or no part is not counted.
- `architectures/groups.yaml` is a neutral example of 40 parts in 6 groups, with a group in a
  scope, a scope in a group and a group in a group; `architectures/groups-host.yaml` is one of
  process workloads for `generate systemd`; `architectures/broken/container_cycle.yaml` is the
  broken architecture of the rule.

## Groups that provide a contract

A group may provide a contract on behalf of its parts. Its callers then see one contract and
nothing of the inside: a link to the group reaches the port that serves the contract.

```yaml
parts:
  llm:
    kind: group
    summary: One model endpoint
    provides:
    - {contract: model_endpoint/1, via: gateway.models}
  gateway:
    kind: service
    in: llm
    ports:
    - {name: models, direction: in, kind: session, contract: model_endpoint/1}
links:
- {from: client, to: llm, carries: model_endpoint/1}
```

- `provides` is a list of `{contract, via}`. `contract` is a contract of a pack or one the
  architecture names, by name and major (`unknown_contract`, `contract_version`, § Contract
  documents and packs). `via` is `<part>.<port>`: an in port of a part that sits in the group, at
  any depth. A served port counts as an in port, and its contract is the one its part `provides`
  on it (§ Hosts: a host process serves a TCP port and provides the contract there).
- A link to the group reaches the port its `via` names. The entry is the one on the contract of
  the caller's `from_port`, else on the contract `carries` names (`<contract>/<major>` or
  `<contract>.<operation>`), else the group's one entry. A `use` port linked to the group resolves
  when the group provides the port's contract and major through a port that serves it
  (`use_unresolved` otherwise, naming what the group provides). A group on the border puts the
  parts its `via`s name on the border.
- `generate kubernetes`, `generate systemd`, `generate weft`, `cloudspec ports` and the page of
  `render html` read each such link as a link to that port (`reached` in
  `crates/cloudspec/src/arch/groups.rs`, before the groups are stripped). The page draws it to
  the part inside; while the group's card is collapsed the edge ends at the card.
- `cloudspec check` refuses, each naming the group and the entry's `via`:

  | rule | refused |
  |---|---|
  | `group_via_unknown` | a `via` that is not `<part>.<port>`, names no part, a part that does not sit in the group, a port the part does not declare, or an out port |
  | `group_via_contract` | a `via` whose port serves another contract or major than the entry names, or serves none (no `contract` on the port and no `provides` of its part naming it) |
  | `unknown_value` | `provides` that is no list, or an entry that is not `{contract, via}` |

`architectures/model-gateway.yaml` is a group `llm` that provides `model_endpoint` through its
gateway; `architectures/model-gateway-host.yaml` the same with host processes, a served port,
the gateway's `provides` on it and a local model runtime inside the group.
`architectures/broken/group_via_unknown.yaml` and `group_via_contract.yaml` are the broken architectures of the two rules.

## Addresses of contract ports

The parts of an architecture share one network, the private network of its formation
(`cloud.architecture.Formation.internal_domain`, runtime port `network`). Every part on it has
its internal name (`cloud.architecture.Component.internal_name`), and a link is what lets a
caller resolve and reach it: no link, no reach. The network spans every scope of the
architecture; a scope is an ownership boundary, not a network.

```yaml
gateway:
  kind: service
  ports:
  - {name: models, direction: in, kind: session, contract: model_endpoint/1, tcp: 8080}
  - {name: pool, direction: out, kind: use, contract: credential_pool/1}
links:
- {from: gateway, to: pool, carries: credential_pool/1, from_port: pool, to_port: sessions}
```

- **The address of an in port** of kind `session` or `command` is the part's internal name and
  the port's number: its `published` number, else its `tcp` (`cloud.workloads.ServedPort`,
  [Published ports](workloads.md#published-ports)). On an `ess_system` the number is the port
  the runtime the binding gives it serves (`ess_runtime.<part>.port`), and the port takes no
  `tcp` of its own. Each target writes the internal name its own way; the form is `host:port`
  everywhere.
- **A linked caller** gets the address of the port its link reaches as one variable,
  `<PORT>_ADDRESS=<host>:<port>`, `PORT` the link's `from_port` (`cloud.architecture.Link.from_port`)
  upper-cased with `-` as `_`: above, `POOL_ADDRESS`. A link to a group reaches the port its
  `via` names (§ Groups that provide a contract). A link with no `from_port` gives no variable.
- **An out port linked to an external part** is carried by the egress rule of that part's
  reach, the rule an egress entry `{to: <part>}` writes ([`reach_pods_form`](../cli.md#rule-reach_pods_form),
  the binding's `network.addresses`). Its address is the one the architecture writes: `reach.address`
  when it is `host:port`, else its host and the link's numeric `to_port`; a CIDR, pods or no reach
  give no address.

`generate kubernetes` writes the host of an internal name as `<part>.<scope>.svc`, the part's
Service in the namespace of its scope:

- A contract in port of a service or an agent with a number is a containerPort and a Service port
  named after the port, `port` the number callers name and `targetPort` the one it is served on;
  its coverage entry `parts.<part>.ports[<i>]` names its address. One of kind `session`, `command`
  or `public_channel` without a number is refused on its port, `contract_port_unnumbered`; an
  `event` port is read from its stream and has no address.
- An `ess_system`'s in ports are served by its runtime on `ess_runtime.<part>.port`, each entry
  naming its address; a number on one is refused, `ess_port_number`. A link to the part is allowed
  on that port, not on every port of the unit.
- A contract in port is open to any source only when its part is on the border; any other is
  reached by the peers of its links alone (default deny), and its coverage entry says so.
- A service or an agent gets `<PORT>_ADDRESS` as an `env[].value` for each link that names its
  out port, after the variables the generator writes itself and before the part's own `environment`,
  each named in the coverage entry of its out port. An out port whose name makes no variable
  name (`[A-Z_][A-Z0-9_]*`), one that gives the name of an earlier out port, and one carried by
  two links are refused on that port, `address_variable_form`; a variable of that name the part
  declares, or the binding's programs give it, is refused as one the generator writes itself,
  `environment_reserved`. A link to a part that runs `per` a scope, to a port with no number, or
  to an external part with no single host gives no variable, with loss. `check kubernetes
  --declared` reads no text variable, so it holds the set as written; the Service of the far
  part is an object the architecture needs.
- A link that names an out port of a unit to an external part is that unit's egress entry
  `{to: <part>}`: a rule to the part's reach, written once when the unit has that entry, its
  coverage entry `links[<i>].network`; `check kubernetes --declared` holds it as declared. A link
  that names no out port keeps its form: an egress entry of the source decides.

`architectures/model-gateway.yaml` with the binding `fixtures/ess/model-gateway.binding.yaml`
gives the gateway `POOL_ADDRESS=pool.platform.svc:8080` (the port the pool's runtime serves) and
`LOCAL_ADDRESS=local-models.platform.svc:8080`; its hosted provider has no reach, so
`HOSTED_ADDRESS` is lost by name (golden `fixtures/kubernetes/model-gateway`).

`generate weft` serves no contract port yet and refuses each by name, `weft_network_unsupported`
([§ 11](translation.md#11-weft-submission)), named with what it would be on the formation's
network, the host being the part's internal name: an in port with its address `<part>:<n>`, or
`no number`; an out port a link names with the variable its caller would get,
`<PORT>_ADDRESS=<part>:<n>`, or why it has none; an out port linked to an external part with the
egress to its reach; any other out port with its direction.

## Tiers

An architecture may order its parts in logical **tiers**, top first, such as edge, application,
domain and data, so data flows one way: every link goes from a tier to the same tier or a lower
one. A tier is layer 9 (`cloud.architecture.Tier` in `blocks/9-composition/architecture.yaml`,
created by `CreateTier` and removed by `RemoveTier`): a name, a `summary`, its place in the
order and the tiers it `reaches`. Like a group, it has no runtime meaning. The name is `tier`
because "layer" names the layers of the building blocks (§ The stack).

```yaml
tiers:
- {name: edge, summary: What faces the customer}
- {name: application, summary: The pages and the requests they make, reaches: [data]}
- {name: data, summary: Where the records are kept}
tiers_strict: true
parts:
  shop: {kind: scope}
  storefront: {kind: group, summary: What a customer browses, in: shop, tier: application}
  gateway: {kind: service, in: shop, tier: edge, ...}
  web: {kind: service, in: storefront, ...}
  search-index: {kind: service, in: storefront, tier: data, ...}
```

- `tiers` is a list of `{name, summary, reaches?}` (the format table's `tier`), top first.
  Another field of an entry is `unknown_field`; `tiers` that is no list, an entry without a name
  or a summary, a name given before, a `reaches` that is no list or names no tier below its own,
  and a `tiers_strict` (`cloud.architecture.Formation.tiers_strict`) that is no boolean or stands
  without `tiers` are `unknown_value`.
- A part names its tier with `tier`: a workload, a frontend, a volume, an actor, an external part,
  a contract need, a group. A part with no `tier` takes the tier of the nearest group above it
  that names one, so a group's tier is the default for the parts in it at any depth, and a part's
  own `tier` wins (`web` above is in application, `search-index` in data). A scope and a node pool
  take no `tier` (`unknown_field`): a scope holds parts of any tier. A `tier` that names no
  declared tier, or any `tier` in a document without `tiers`, is `unknown_value`.
- A link is judged as written (a link to a group by the group's tier), by one rule at most, each
  refused at the link naming both tiers. A link between parts of one tier passes.
  - `tier_direction`: its `from` part sits in a lower tier than its `to` part, so it goes up:
    `links[3]: api (application) -> web (edge) goes up`.
  - `tier_reach`: its `from` tier lists `reaches` and the `to` tier is not in the list (`[]`
    reaches no other tier): `links[1]: api (edge) -> store (data) reaches a tier edge does not
    list`.
  - `tier_skip`: the document sets `tiers_strict: true`, the `from` tier lists no `reaches`, and
    the link passes the next tier down: `links[1]: api (edge) -> store (data) skips
    application`. Without `tiers_strict` (absent is false) such a link passes.
  - `tier_missing`: in a document with `tiers`, an end has no tier. A warning (`gate: false`), a
    violation with `cloudspec check --strict`, so under `--strict` every end of a link sits in
    a tier.
- The generators ignore tiers. `generate kubernetes`, `generate systemd`, `generate weft` and
  `check kubernetes --declared` read the architecture with its tiers stripped (`tiers`,
  `tiers_strict` and each `tier` removed, `crates/cloudspec/src/arch/tiers.rs`, `untiered`,
  applied by `ungrouped`), so the output is the same as for the architecture written without
  them, the source digest aside.
- `render html` draws one band per tier in the declared order in place of the bands of the layers
  (§ Rendering by layer), and a last band "no tier" for the parts of none and a binding's node. A
  part sits in its tier's band and names its tier in the badge `tier`. Scopes and groups nest
  inside each band that holds a workload in them, as without tiers: a scope with workloads in
  three tiers is a region in each of the three bands, the first (top first) under the scope's own
  name and each further one as `<scope>@<band id>`. A container with no workload in it is drawn
  once, in the band of its own tier, else in "no tier". The panel "Tiers" lists each tier with
  its summary, the number of its parts and what a link from it reaches beside itself: its
  `reaches`, else the next tier down with `tiers_strict`, else "every tier below" ("none" for no
  tier). Without `tiers` the page is as before.

`architectures/tiers.yaml` is a neutral shop in four strict tiers, one that lists what it reaches,
two groups that give their tier to their parts and two parts that name their own;
`architectures/broken/<rule>.yaml` is the broken architecture of each rule.

## Journeys and single points of failure

A **journey** is a path a user takes through an architecture: from an actor outside the border,
over links, to the parts it reaches (`cloud.architecture.Journey`, `Formation.journeys`, layer 9).
A link says what its caller loses when the target fails, `criticality: required | degraded |
optional` (default `required`, `cloud.architecture.Link.criticality`), and what the caller does
then, `on_failure: fail | retry | fallback | queue` (`Link.on_failure`); with `fallback` the link
names the part it calls instead, `fallback: <part>` (`Link.fallback_component_id`). The check
judges the document alone, with no simulation.

```yaml
links:
- {from: customer, to: gateway, carries: http, protocol: http}
- {from: gateway, to: cart, carries: http, protocol: http, on_failure: retry}
- {from: orders, to: payments, carries: http, protocol: http, on_failure: fallback, fallback: ledger}
- {from: search, to: reviews, carries: http, protocol: http, criticality: optional}
journeys:
- {name: checkout, from: customer, path: [customer->gateway, gateway->cart:http, cart->orders, orders->payments]}
```

- A link of a path is written `from->to`, or `from->to:carries` when more than one link joins
  the two parts. `journey_broken`, at `journeys[<i>]...`, subject the journey's name: a journey
  that is no `{name, from, path}`, a name used before, a `from` that is no part or no actor
  (`kind: human` or `kind: remote_agent`, block `actors`), an empty path, a link reference naming no link or more than one, a path
  that does not start at `from` or whose links do not chain (each starts where the one before
  it ends), and a first link whose target is not on the border.
- `on_failure: fallback` without `fallback`, and `fallback` with another `on_failure`, are
  `unknown_value`; a `fallback` naming no part is `unknown_link_parts`.
- A link with `on_failure: retry` or `queue` may say how often and after what wait its caller
  calls again, `retry: {attempts, backoff_ms?}` (`attempts` a whole number of at least 2,
  `backoff_ms` a number of at least 0; read by `cloudspec simulate`, § Simulate). Another form,
  and `retry` on another link, are `unknown_value`.
- **Blast radius** of a journey: walking its path from the actor, each part a `required` link
  reaches, up to the first link that is `degraded` or `optional` or falls back. The caller of
  such a link survives the failure of its target, and so of every part past it.
- `single_point_of_failure`: a workload in the blast radius of a journey (not external) that
  - has one instance (`one_instance`; no `replicas` is one, `{value, vary}` judged by its value);
  - has more, but no required `spread` (§ Spread) keeps them apart (`one_failure_domain`; a
    workload on the host network that serves a port counts as spread over nodes, required,
    § Host network); in a document that declares node pools (§ Node pools), on a pool of one
    zone whatever its spread, and on a pool of several zones unless the spread required is over
    `zone`;
  - holds an exclusive volume (`exclusive_volume`): a `resources` volume `per` it of access
    `read_write_once` (the default) or sharing `exclusive`, which one instance alone reaches, a
    volume `in` it of the same access or sharing, which one node alone mounts, or a host
    directory (`volumes`), which ties an instance to its host. The warning names the workload
    and the volume; a volume of access `read_write_many` and another sharing is none.

  One finding per journey, part and reason. A part of another block is not judged. A finding is
  a warning: the file stays valid and `cloudspec check` exits 0. With `--strict` every warning is
  a violation (`gate: true`) and the file is refused.
- Failure domains judged: the instance count, a required spread over `node` or `zone`, and
  exclusive volumes; in a document that declares node pools also the pool of each workload (its
  `node.pool`, else the pool its scope is placed on) and the zones of that pool. A document that
  declares none judges no pool and no zone; nor is a workload of no declared pool judged by
  them. The blast radius follows links, not containment: a scope, a volume or a node pool is in
  no journey's blast radius by itself.

`cloudspec check --json` adds to the object of each file:

- `warnings`: the findings that do not gate, each `{rule, gate: false, message, subject, journey,
  part, reason}`, `subject` the part; with `--strict` the same objects are in `violations` with
  `gate: true` and `warnings` is empty. `kpis` counts a rule's warnings and violations alike.
  Present (empty) on every architecture and contract document.
- `resilience`, on a document that declares `journeys`: `journeys` (the names of the journeys
  that passed the check, in document order), `judged` (`instances`, `spread`,
  `exclusive_volume`, and `node_pool` and `zone` when the document declares a node pool),
  `not_judged` (`node_pool` and `zone` when it declares none, else empty), `note` (what each word
  means), and
  `blast_radius`: every part of the document, by name, with the sorted names of the journeys that
  fail when it fails (empty when none).

```json
"warnings": [{"rule": "single_point_of_failure", "gate": false, "subject": "cart",
  "journey": "checkout", "part": "cart", "reason": "one_instance", "message": "journeys[1] checkout: cart has one instance; ..."}],
"resilience": {"journeys": ["browse", "checkout"], "judged": ["instances", "spread", "exclusive_volume"],
  "not_judged": ["node_pool", "zone"], "note": "...",
  "blast_radius": {"cart": ["checkout"], "gateway": ["browse", "checkout"], "payments": [], "...": []}}
```

The text report prints `<file>: valid, <n> warnings` and one line per warning,
`<file>: <part> [single_point_of_failure] warning: <message>`. `render html` with that check
result (`--check`) marks each finding's part at level `info` and lists the findings in the panel
"Warnings" and the blast radius in the panel "Blast radius". `architectures/journeys.yaml` shows
each reason once on two journeys, none on a part of two instances spread over nodes, and each
spread in its manifests (`fixtures/kubernetes/journeys`). `architectures/node-pools.yaml` shows
a workload of two instances spread over nodes on a pool of one zone, found `one_failure_domain`.
A journey enters over any link: `architectures/l4-media.yaml` holds a call journey from a caller
across an L4 endpoint over UDP to a signalling workload and on to a media workload, both on the
host network, and a media journey straight to the media workload over its range of UDP ports;
the check finds the signalling workload of one instance and nothing on the two media instances.

## Telemetry

What each part emits is declared on the part; where each signal goes, on the document or a scope
([Observability](../observability.md#3-the-architecture-format)).

```yaml
telemetry:
  logs: {to: logs, retention_days: 14}
  metrics: {to: metrics, retention_days: 30}
  traces: {to: traces, retention_days: 7, sampling: 0.05, keep_errors: true}
parts:
  platform: {kind: scope}
  logs: {kind: log_store, in: platform}
  metrics: {kind: metric_store, in: platform}
  traces: {kind: trace_store, external: true}
  gateway:
    kind: service
    logs:
    - {stream: access, process: main, format: json}
    traces: {sampling: 0.1, keep_errors: true}
links:
- {from: client, to: gateway, carries: http, protocol: http, trace: propagate}
```

- On a workload of kind `service`, `agent`, `process`, `snippet` or `ess_system`: `logs`, named
  streams beyond the default one per process (`cloud.observability.LogStream`), each `{stream,
  process?, format?: text | json}`; `traces`, `{sampling?, keep_errors?}` of the part's
  `cloud.observability.TraceStream`, the share of traces kept (0 to 1) and whether a trace with
  an error is kept whatever the share. A frontend emits nothing: both are `unknown_field` there.
  A metric is an out port of kind `metric` ([Metric ports](workload-ports.md#metric-ports)).
- On a link, `trace: propagate | none`: whether the trace context travels with the call.
- `telemetry`, on the document and on a `scope` part, routes each signal (`logs`, `metrics`,
  `traces`) to one part: `{to, retention_days?}` (1 to 365), and for traces also `sampling?` and
  `keep_errors?`. Each resolves to a `cloud.observability.TelemetryPolicy`. A part's signal takes
  the route of the innermost scope above it that routes that signal, else the document's.
- `cloudspec check` refuses, each by name: a route with no `to` or to no part
  (`telemetry_route_unknown`); a route to a part that is no store of that signal (`log_store`,
  `metric_store`, `trace_store`, inside or `external`) and no collector of it, a workload with a
  need on that store's contract (`telemetry_route_kind`); a workload whose traces are routed with
  a share of traces kept given nowhere, not on the part, a scope above it nor the document
  (`trace_sampling_missing`, at `parts.<part>.traces`: there is no safe default share). Another
  form of `logs`, `traces`, a route or `trace` is `unknown_value`.
- A signal with no route is kept by the runtime and forwarded nowhere. How a signal reaches its
  sink is the binding's; the architecture names no protocol.
