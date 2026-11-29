# Derived runtime ports

A runtime is whatever serves the runtime ports an architecture needs: the capabilities it takes
from the place it runs, each with its operations and its refusals. The ports are not written by
hand for an architecture; they are derived from it, construct by construct.

- **The vocabulary.** `crates/cloudspec/format/ports.yaml` (`cloudspec-ports/1`) lists the ports,
  the node ports N1-N7 and the cloud ports C1-C9 (`exec`, `node-facts`, `workloads`, `endpoints`,
  `volumes`, `images`, `devices`, `machines`, `edge`, `dns`, `certificates`, `objects`,
  `secret-store`, `zone-volumes`, `managed-services`, `network`), each with its operations and its
  own refusals, the refusals every port shares (`Unavailable`, `NotServed`, `Invalid`), and the
  ports each generate target serves. The design of each port is in
  [Platform ports](../platform-ports.md).
- **The needs of a construct.** Every construct of the format table
  (`crates/cloudspec/format/table.yaml`: a block, a kind, a field, a value of a field, each
  top-level field of the document in `document_needs` and each field of `part` in `part_needs`)
  names the ports it needs in `needs`, or says in `ports_note` why it names none or only some
  (`none: ...` when the construct needs nothing of a runtime, `unclear: ...` when the design does
  not say which port serves it). `value_needs` gives the ports of one value of a field (a text
  equal to the key, a mapping with the key, or a `kind` or `contract` equal to it, in the value
  or one level below it), and `default` the value read when a part does not carry the field. A
  need may hold under a condition, `when`: `cross_node` (a link whose two ends may run on
  different nodes: not both in scopes placed on one host, and not from a caller outside the
  architecture), `unprovided` (a contract need no other part provides, on a contract the field
  gives no ports of its own) or `public` (an endpoint of `visibility: public`).
  `task format` compiles both files into `format.json` and refuses a construct that names no port
  and says no note why, and a port `ports.yaml` does not have.
- **Examples.** A process daemon (`shape: daemon`, a service when absent) needs `workloads`, a job
  `exec`; an image by digest `images`; a volume `per` a workload `volumes`, one `in` a workload
  `zone-volumes`; a public endpoint `edge`, and on layer l7 (the default) `dns` and
  `certificates`; a part on the border `edge`; a secret, a value from a secret or a secret file
  `secret-store`; a node pool, or a scope placed on a pool, `machines`; a contract part, or a
  contract need no part of the architecture provides, `managed-services` (a need on
  `container_registry` is the image of the workload, `images`); a served port or a check over
  HTTP or TCP `endpoints`; egress, an isolated network and a link between parts on different
  nodes `network`. An external part needs nothing; a group has no runtime meaning.
- **The answer.** `cloudspec ports [--json] [--binding <file>] <architecture>` runs the check, then
  answers `{architecture, ports}`, one entry per needed port in the order of `ports.yaml`:
  `{port, id, operations, needed_by: [{part, field}]}`. A link is needed by its caller, its field
  `links[<i>].to`; a part on the border by the field `border`; with a binding, an endpoint whose
  certificate it names by `binding.certificates`. `check --json` carries the same list as
  `ports` on each architecture. Golden answers: `fixtures/ports/<case>.ports.json`.
- **The targets.** Each generate target declares the ports it serves (`targets` of
  `ports.yaml`): a target serves a port when its generator gives the constructs that need it a
  form, mapped or mapped with loss, the work left to the place the target runs or to the binding
  where its coverage says so (a cluster makes the nodes of a pool; the binding names the engine
  of a contract need). All three serve `managed-services`: `generate weft` maps a contract part,
  and a contract need no part provides, to the player the binding names
  (`needs.<contract>.<name>.engine`, a built-in service of the runtime or an engine; `source:
  binding`), and refuses one no binding names a player for as `contract_unbound`
  ([11. Weft submission](translation.md#11-weft-submission)). All three serve `secret-store`:
  `generate weft` maps a variable of a host process from a secret to a grant of the secret to
  its part, which the runtime delivers at each start through a file of its own, mode 0600, and
  refuses every other secret form by name
  ([Secrets](../secrets.md#delivery-per-target)). A target's coverage refuses each
  needed port it does not serve as `port_not_served`, an entry with the port in `port` and the
  object `parts.<part>.<field>` (a link at `links[<i>].to`) that needs it; a target that writes
  one scope refuses for that scope's parts and links only.

## Level steps

Some rules need a runtime to act on every row that matches them, with no caller. `blocks/` writes
them as ESS level steps (format `ess/38`), in the `steps:` of a component in
`blocks/components.yaml`: `{form: level, view, command, actor, every}` runs `command` as `actor`
once for each row `view` answers, each input of the command read from the row's field of the
same name; `every` is the polling period a runtime may use.

| component | view | command | actor | every |
|---|---|---|---|---|
| `control` | `cloud.scheduling.ScaleRequestsOfFailedPools` | `cloud.scheduling.RecordScaleRefused` | `cloud.actors.ControlPlane` | `PT5S` |
| `credential-pool` | `cloud.credentials.PendingSessions` | `cloud.credentials.BindSession` | `cloud.actors.Instance` | `PT1S` |
| `credential-pool` | `cloud.credentials.UngrantedDeliveries` | `cloud.secrets.GrantPlatformSecret` | `cloud.actors.ControlPlane` | `PT5S` |
| `credential-pool` | `cloud.credentials.RetiredGrants` | `cloud.secrets.RevokePlatformGrant` | `cloud.actors.ControlPlane` | `PT5S` |
| `build-pool` | `cloud.builds.QueuedJobs` | `cloud.builds.AdmitJob` | `cloud.actors.Instance` | `PT1S` |
| `build-pool` | `cloud.builds.RecheckJobs` | `cloud.builds.RequeueJob` | `cloud.actors.Instance` | `PT1S` |
| `build-pool` | `cloud.builds.DueJobs` | `cloud.builds.KillJob` | `cloud.actors.Instance` | `PT1S` |

- **Scale refusal** ([6. Platform](platform.md#scale-refusal)): a scale-up open for a pool
  whose machine the provider could not make is refused with the provider's reason.
- **Credential pool** ([8. Services](services.md#credential-pool)): a Pending session is bound to
  an active member, or held until the earliest reset of one (with no reset to wait for when the
  model has no active member), with no bind call. The platform grants the Platform secret of
  each `Active` member, whose provider is `Ready` or absent, to the part named for it, and
  revokes the grant once the member is `Retired`, with no grant or revoke call
  ([A member's secret](services.md#a-members-secret)).
- **Build pool** ([8. Services](services.md#build-pool)): a queued job is admitted in arrival order
  or moved to Waiting, a waiting job marked for a recheck goes back to the queue, and a running job
  marked by the periodic step is killed once its deadline has passed, or unmarked.

A component may also declare a time step, `{form: time, command, actor, every}`: the command runs
once every period, with no input. `build-pool` has one, `cloud.builds.MarkDue` as
`cloud.actors.Instance` every `PT10S`, which marks the running jobs with a deadline for the kill
step (it marks them all, since a set effect's filter does not read `now` in ess 0.99.18). The
interpreter runs a time step once for each whole period of the scenario's clock, the runner's wall
clock, that has passed since the scenario's first command; a scenario runs in less than a period,
so it sends the command itself where it needs it. The record below names level steps only; a
runtime that does not run the time step has no line for it in `cloudspec-step-refusal/1` yet.

The ESS interpreter runs the steps after each command a scenario sends, in rounds: each round
runs every level step once per row its view answers, and the rounds end at the first round in
which no view answers a row. A command that refuses a row leaves the row in its view, so the
interpreter stops after 64 rounds (`STEP_ROUNDS`) with an unsupported answer that names the bound
and the views, never a silent stop. Each view above therefore holds only rows its command moves
out: a refused scale request is `Refused`, a Pending session is `Bound` or `Held`, a member's
secret is granted under the identity its record names or that grant is revoked, a queued job
`Running` or `Waiting`, a marked waiting job `Queued` and a marked running job `Killed` or
unmarked. The scenarios `infrastructure-machine-failed-refuses-scale`,
`infrastructure-machine-failed-keeps-scale-down`, `credentials-step-*`,
`credentials-bind-again-after-end` and the `builds-*` scenarios of admission, release, resize,
disk and kill (`task check:spec`) send no refusal, bind, grant, revoke, admission, requeue or
kill; the steps answer. A step's events are not claimed in the scenario step that started
it: the scenarios read the outcome through the views.

A runtime that serves `blocks/` runs each step or writes the record below for it. The ESS
generators of 0.99.18 refuse each step as `step_loop_deferred`, naming the form, component, command
and actor; synthesis names each step as not yet synthesized.

### The record of a refused step

For each step it does not run, a runtime writes one record, once, at start: one JSON line
(`cloudspec-step-refusal/1`) on standard error, and the same object in its own status where it
has one (a status endpoint or file). A step is run or named by this record, never left out
silently.

```json
{"format":"cloudspec-step-refusal/1","component":"credential-pool","view":"cloud.credentials.PendingSessions","command":"cloud.credentials.BindSession","actor":"cloud.actors.Instance","every":"PT1S","reason":"step_loop_deferred"}
```

| key | value |
|---|---|
| `format` | `cloudspec-step-refusal/1` |
| `component`, `view`, `command`, `actor`, `every` | the step as `blocks/components.yaml` declares it |
| `reason` | why the runtime does not run it, a snake_case name: `step_loop_deferred` when its code comes from an ESS generator that refuses the step under that name |

Every key is required and no other key is allowed. The JSON Schema is
`crates/cloudspec/format/step-refusal.schema.json`; `fixtures/step-refusal/every-step.jsonl` holds
the lines of a runtime that runs no step, one per step of the table at the top of § Level steps. The
tests of `crates/cloudspec/tests/step_refusal/` check each line against what the schema declares
(its `required` keys, no key outside `properties`, the `const` of `format`, string values and the
`pattern` of `reason`) with no validator linked, pin those parts of the schema so check and schema
cannot drift, refuse a line without `reason` or any other key, and compare the lines with the
steps of `blocks/components.yaml`.
