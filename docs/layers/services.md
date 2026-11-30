# 8. Services

An offering or a service instance also states the guarantees it meets per contract. A workload
gets access to one only through a service binding. The blocks page of this layer lists offerings,
instances and bindings with their fields and commands. The layer also holds the credential pool
(§ Credential pool), the build pool (§ Build pool) and the offerings a provider hosts (§ Models).

## Catalog categories

Every offering of the catalog (`cloud.services.Offering`) has a kind (`OfferingKind`), and every
kind names its category (`OfferingCategory`), so a console or a control plane lists the AI
offerings apart from the rest:

| category | kinds |
|---|---|
| `ai` | `model-endpoint`, `vector`, `knowledge` (a knowledge store, one store per service instance) |
| `data` | `cache`, `kv`, `sql`, `object-store`, `search` |
| `messaging` | `queue`, `stream` |
| `identity` | `sso` |
| `operations` | `scheduler` |
| `development` | `go-proxy`, `maven-repository`, `npm-registry`, `helm-repository`, `crate-registry` (a package registry of one format each), `container-registry` |

The map is the attribute `category` on each variant of `OfferingKind`. It is required, so a kind
without a category is refused when the block is read (`task check:spec`). `PublishOffering` sets
the offering's `category` from its kind, one outcome per category (`published-ai` to
`published-development`, and `published-operations`, the default that holds no guard); the
publisher does not choose it and no other command changes it.
`OfferingPublished` carries it, and the view `OfferingCatalog` shows it. The field is optional:
absent on an offering published before it, read as not yet categorised. The scenarios
`blocks/scenarios/services-publish-offering-*.yaml` read one offering of each category back from
`OfferingCatalog`, and one of each `development` kind.

A kind also names the contract of layer 1 it serves (attribute `contract`, `OfferingContract`)
and, for a package registry, its one package format (attribute `format`, `PackageFormat`):

| kind | contract | format |
|---|---|---|
| `go-proxy` | `package_registry` | `go_module` |
| `maven-repository` | `package_registry` | `maven` |
| `npm-registry` | `package_registry` | `npm` |
| `helm-repository` | `package_registry` | `helm` |
| `crate-registry` | `package_registry` | `crate` |
| `container-registry` | `container_registry` | |

Both attributes are optional enum attributes, the smallest form ESS gives a fact per kind: a kind
whose contract no attribute names yet leaves them out. The formats are the values of the guarantee
`format` of `package_registry` ([Package registries](contracts.md#package-registries)).

## Credential pool

A hosted service reached with many credentials, each with its own quota, sits behind one pool:
a caller's session is bound to one credential, and the caller never sees it. The pool is the
domain `cloud.credentials` (`blocks/8-services/credentials.yaml`), so a runtime that offers it,
and `cloudspec simulate` once it runs ESS, run the same specification.

| item | what |
|---|---|
| `Member` | one credential for one model: `secret`, the secret that holds it, by name (`cloud.secrets.SecretName`, layer 6), never a value; `model`; `live`, the sessions bound to it; `cap`, the most it takes; `remaining`, the tokens left in the window as the provider last reported them, less what sessions ended since spent; `resets_at`, when the window ends; `provider_id`, the provider that contributed it, when one did; `counted`, false for a member shared with callers outside the pool, which counts in no usable figure (absent on a member added before the field, read as true); `in_flight_cap`, the requests in flight it takes at most; `windows`, its limit windows as last reported (`LimitWindow`: `name`, `length`, `used_percent`, `resets_at`, `limited_until` while the window limits it, `model` when the window limits one model only), with `weekly_used_percent` and `limited_until` beside them; `last_outcome` and `last_model` of the last request it took. `Active`, `LoginRequired` with `login_retry_at`, `Rejected` with `rejected_reason` (`expired`, `revoked`, `unauthorized`, `other`) and `rejected_at`, or `Retired` (terminal) |
| `Session` | a caller's session for one model: `Pending`, `Held` until `held_until`, `Bound` to `member_id` since `used_at`, or `Ended` with `tokens_spent`, `invocations_spent` and `ended_reason` (`ended`, `expired`, `credential_rejected`); `attempts` and `rebinds` of its requests summed (absent on a session opened before them, read as 0), and `queue_wait_ms`, `last_model`, `last_ttfb_ms` and `last_seen` of its last request |
| `AddMember` | the operator adds an `Active` member (`cloud.actors.ClusterOperator`), `counted` or shared, with `provider_id` when a provider contributes it: refused unless that provider is `Ready` and contributes `credentials` ([Providers](platform.md#providers)) |
| `RequireLogin`, `CompleteLogin` | a gateway records that the provider asks for a new login of a member's credential, `Active` to `LoginRequired` with `login_retry_at` (`MemberNotActive` otherwise; its bound sessions stay), and that the login was renewed, back to `Active` (`LoginNotRequired` otherwise) |
| `QueueRequest`, `StartRequest`, `RecordRequest` | a gateway queues a request of a session (`SessionEnded` for an ended one), starts it on the member the session is bound to after its queue wait (`NotBound` otherwise), and records how it ended: `outcome` (`ok`, `refused`, `throttled`, `unauthorized`, `failed`), attempts, rebinds, queue wait, time to first byte and duration; events `RequestQueued`, `RequestStarted`, `RequestRecorded` |
| `RecordCredentialRejected` | a gateway records that the provider refused a member's credential: `Active` to `Rejected`, its bound sessions end (`MemberNotActive` for a member not active) |
| `ReinstateMember`, `RetireMember` | the operator reinstates a rejected member once its secret was replaced (`MemberNotRejected` otherwise), or retires a member for good (`MemberHasSessions` while a session is bound to it, `MemberRetired` when it is retired already) |
| `OpenSession`, `BindSession`, `ReleaseSession` | a gateway (`cloud.actors.Instance`) opens a session, binds it, and releases a held session once its hold is over (`HoldNotOver` before) |
| `EndSession`, `ExpireSession` | a gateway ends a bound session with what it spent, or expires one idle past the pool's limit; either lowers the member's counters in the same command |
| `CountSession`, `RecordLimit` | a gateway counts a bound session on its member and records the limit and reset its provider reported, with the member's windows from the same report; a report with no `limited_until` lifts the limit |
| `Members`, `Sessions` | the views of both, each with its `state` (§ Reading the pool) |
| `Capacity` | one row per model over its `Active` members, with the usable figures (§ Reading the pool) |
| `PendingSessions` | the Pending sessions only, `session_id` and `model`: the view of the pool's level step |
| `MemberDelivery`, `DeliverMemberSecret` | the operator names the part of the platform a member's secret is granted to: `grantee` (its workload identity), `delivery` (`File` or `EnvVar`), `target` and `grant_id`, the identity of the grant the platform writes; the record names the key it grants, `key`, always `value` (§ A member's secret) |
| `MemberDeliveries`, `UngrantedDeliveries`, `RetiredGrants` | every such record; the records the grant step works on; the records whose member is `Retired` and whose grant is still `Active`, which the revoke step works on |

`BindSession` picks the member with an ordered related head inside the command, among the
`Active` members only, so a rejected, retired or login-required member takes no new session:

- `bound`: `member_id` is the first `Active` member of the session's model that has room
  (`live < cap`) and quota left or a window that has reset (`remaining > 0` or
  `resets_at <= now`), ordered by `live`, then `remaining` from the most, then `member_id`;
- `held`: when no member qualifies, the session is held, `held_until` the earliest `resets_at`
  of an `Active` member of its model;
- `held-no-active-member`: when no member of the model is `Active` (all rejected or retired, or
  none added), the session is held with no `held_until`, never refused;
- a session that is not pending is refused (`NotPending`).

A member whose credential the provider refused moves in one command,
`RecordCredentialRejected {member_id, reason, at}`, `rejected`: the member goes `Rejected` with
`rejected_reason` and `rejected_at`, every session bound to it goes `Ended` with
`ended_reason: credential_rejected` and nothing spent (`tokens_spent` and `invocations_spent` 0),
and its `live` goes to 0. `ReinstateMember {member_id}`, `reinstated`, makes it `Active` again
and clears both fields; `RetireMember {member_id}`, `retired`, makes an `Active` or `Rejected`
member `Retired`, and a retired member keeps its `rejected_reason`.

The pool binds its Pending sessions itself: the level step of component `credential-pool`
(`blocks/components.yaml`, [Level steps](runtime-ports.md#level-steps)) runs `BindSession` as
`cloud.actors.Instance` once per row of `PendingSessions`, so a gateway opens a session and reads
its member from `Sessions`, and sends no bind. Every Pending session moves, bound or held, so no
row stays in the view; no branch of `BindSession` refuses a Pending session, because a refused
row would stay and the interpreter would stop at 64 rounds.

`BindSession` takes `used_at`, the instant of the bind, and writes it on the session; it is
optional. A level step fills an input only from its row, and no ESS command value reads the clock
yet (ESS story
`a-command-value-may-read-the-clock-and-a-generated-view-query-reads-the-instant-of-its-read`),
so a session the step bound has no `used_at`, and `ExpireSession` does not take it as idle.

A bound session ends in one of two ways, each one command:

- `EndSession {session_id, member_id, tokens_spent, invocations_spent}`, `ended`: the session goes
  `Ended` with what it spent and `ended_reason: ended`; the member's `live` goes down by one and
  its `remaining` by `tokens_spent`;
- `ExpireSession {session_id, member_id}`, `expired`: a session whose `used_at` lies more than 30
  minutes back goes `Ended` with `ended_reason: expired`; the member's `live` goes down by one,
  its `remaining` stays; `NotIdle` for a session used within the limit or with no `used_at`;
- a session that is not bound to the named member, pending, held or ended, is refused by both
  (`NotBound`).

So a member at its cap takes a session again once one of its sessions has ended, and two
callers ending sessions of one member at once each lower its counters: neither reads a count and
writes it back. The member is the subject of both commands, and the session is moved beside it by
its identity, because an ESS outcome writes a computed value only on its subject (an effect on
another row takes a literal or an input); so the caller names the member it was bound to. `CountSession` and `RecordLimit` stay: one counts a bound session, the
other records the limit and reset a provider reports, never a quota a session spent.

### A member's secret

A member names its secret, a Platform secret ([Secrets](../secrets.md#a-members-secret)), and
the part that forwards with its credential needs that secret. The members a provider contributes
come and go while the pool runs, so no architecture part and no binding grants their secrets; the
platform does:

- The operator sends `DeliverMemberSecret {delivery_id, grant_id, member_id, secret, grantee,
  delivery, target}` once per member and part: the part that holds the pool's sessions, how it
  takes a secret and where; the record names the key `value`, the one key the grant delivers. The
  target is derived from the member id: as a file
  `/etc/credential-pool/members/<member id>`, as a variable `CREDENTIAL_` and the 32 hex digits
  of the member id upper-case, without `-`. It is refused, by name, for a target the grant would
  not admit, a member never added (`NoSuchMember`) or `Retired`, a secret that is not the member's
  (`SecretNotMembers`), a secret that is not an active Platform secret of the platform's scope
  (`secret-not-platform`, `cloud.secrets.NotPlatformSecret`), a part that no defined workload of
  that scope is (`grantee-not-platform-part`), a secret whose latest version holds no key `value`
  (`key-not-in-latest`, `cloud.secrets.KeyNotInVersion`, as the grant refuses it), a part or
  grant identity named already
  (`DeliveryTaken`), and a target another record or an active grant of the part delivers to
  (`cloud.secrets.TargetTaken`).
- A level step of component `credential-pool` runs `cloud.secrets.GrantPlatformSecret` as
  `cloud.actors.ControlPlane` once per row of `UngrantedDeliveries`: a record whose member is
  `Active`, whose provider is `Ready` or absent, and whose grant does not exist yet. The grant
  follows `latest` and carries the record's `grant_id`, so the row leaves the view.
- A `Rejected` member keeps its grant: a replaced value reaches the part when the member is
  reinstated. A second level step runs `cloud.secrets.RevokePlatformGrant` once per row of
  `RetiredGrants`, so the grant of a `Retired` member is revoked.

What ESS 0.99.18 does not let the block say is written as an open point beside it: the target
rule above is the operator's, since no ESS value composes a text from an identity; each member
names its part on its own record, since a view has one source and reads another row only through
a reference of its own; and a record whose secret was deleted or whose part was retired after it
was made stays in `UngrantedDeliveries`, refused by the grant: a runtime retries it every period,
the interpreter stops at 64 rounds.

### Reading the pool

An operator reads the pool from two views, `Members` (one row per credential) and `Sessions` (one
row per caller's session), and the sum per model from `Capacity`:

| question | where |
|---|---|
| which members work | `Members` rows with `state: Active`, `live < cap`, and `remaining > 0` or `resets_at` passed: the members `BindSession` binds to |
| which are exhausted, and until when | `Members` rows with `state: Active` and `remaining: 0` (no quota until `resets_at`) or `live` equal to `cap` (full until a session ends) |
| which credentials the provider refused, and why | `Members` rows with `state: Rejected`: `rejected_reason` (`expired`, `revoked`, `unauthorized`, `other`) and `rejected_at`. Such a member takes no session until the operator replaces its secret and runs `ReinstateMember` |
| which members are gone | `Members` rows with `state: Retired`; one that was rejected first keeps its `rejected_reason` |
| how each session ended | `Sessions` rows with `state: Ended`: `ended_reason` `ended` (the caller ended it, with `tokens_spent`), `expired` (idle past 30 minutes) or `credential_rejected` (its member was rejected; nothing spent) |
| which callers wait | `Sessions` rows with `state: Held`: until `held_until`, the earliest reset of an active member; with no `held_until` when the model has no active member |
| the capacity of each model | `Capacity`, one row per `model` over its `Active` members: `members_active`, `live`, `cap` and `remaining` summed, `free` (the sum of `cap - live`: the sessions the model still takes) and `next_reset` (the earliest `resets_at` of an active member with `remaining: 0`; absent when none is spent); the usable figures `usable_now`, `usable_with_weekly_room`, `usable_in_use` and `weekly_room_percent` (the table below) |

So "which tokens expired" has two answers: a credential the provider refused as expired is a
`Members` row `state: Rejected, rejected_reason: expired` with `rejected_at`; a session that
expired idle is a `Sessions` row `state: Ended, ended_reason: expired`. A rejected or retired
member counts in no row of `Capacity`; a model whose members are all rejected or retired has no
row there.

Every figure an operator reads of a pool, and of the model gateway in front of it, has one home:
a field of a view or an event of `cloud.credentials`, or a KPI of the contract `credential_pool`
(`architectures/credential_pool.contract.yaml`) or `model_endpoint`
(`contracts/core/model_endpoint.yaml`). A view answers from the stored rows; a KPI is measured by
a runtime that plays the contract, from the event it names (its row in `kpis/catalogue.yaml`,
`status: planned`). A runtime's console can draw the page from this table, and a simulator that
emits the same events computes the same KPIs.

| figure | where it lives | how it is read |
|---|---|---|
| capacity: usable now | `Capacity.usable_now` | counted `Active` members of the model with no `limited_until` |
| capacity: usable with weekly room | `Capacity.usable_with_weekly_room` | of those, the members whose `weekly_used_percent` is below 100 or absent |
| capacity: usable and in use | `Capacity.usable_in_use` | of the usable members, those with `live > 0` |
| capacity: weekly room in percent | `Capacity.weekly_room_percent` | mean of `100 - weekly_used_percent` over the counted members that reported a weekly window; absent when none did |
| capacity: limit windows of a member | `Members.windows` | one `LimitWindow` per window (a short one and a weekly one, for example): `name`, `length`, `used_percent`, `resets_at` |
| capacity: weekly used percent | `Members.weekly_used_percent` | the weekly window's `used_percent`, written beside `windows` by `RecordLimit` |
| capacity: limited until, per window | `Members.windows` | `limited_until` of the window, while it limits the member |
| capacity: limited until, per model | `Members.windows` | a window with `model` limits that model only |
| capacity: shared login, not counted | `Members.counted` | `false`: the member counts in no usable figure of `Capacity` |
| now: live sessions | `Capacity.live`, `Members.live` | sessions bound now, per model and per member |
| now: queued requests | `credential_pool.queued` | `RequestQueued` less the requests started or refused since |
| now: requests in flight | `credential_pool.in_flight` | `RequestStarted` less `RequestRecorded` with a member since |
| now: in-flight cap per member | `Members.in_flight_cap` | absent when no cap is set; read against `credential_pool.in_flight` per member |
| last 15 minutes: requests | `credential_pool.requests` | `RequestRecorded` counted per minute |
| last 15 minutes: refused | `credential_pool.refused` | `outcome: refused`, per minute |
| last 15 minutes: throttled | `credential_pool.throttled` | `outcome: throttled`, per minute |
| last 15 minutes: unauthorized | `credential_pool.unauthorized` | `outcome: unauthorized`, per minute |
| last 15 minutes: time to first byte | `credential_pool.time_to_first_byte_p50`, `credential_pool.time_to_first_byte_p95` | `ttfb_ms` of `RequestRecorded`, p50 and p95 per minute |
| sessions: member bound | `Sessions.member_id` | the member `BindSession` chose |
| sessions: attempts | `Sessions.attempts` | the attempts of the session's requests, summed by `RecordRequest` |
| sessions: rebinds | `Sessions.rebinds` | the times a request moved to another member, summed |
| sessions: queue wait | `Sessions.queue_wait_ms`, `credential_pool.queue_wait_p50`, `credential_pool.queue_wait_p95` | the last request's wait; over all requests p50 and p95 of `RequestStarted` |
| sessions: last model | `Sessions.last_model` | the model of the last request started or recorded |
| sessions: last time to first byte | `Sessions.last_ttfb_ms` | of the last request recorded with one |
| sessions: last seen | `Sessions.last_seen` | when a request was last queued or recorded |
| sessions: in flight | `credential_pool.in_flight` | per session |
| members: status | `Members.state` | `Active`, `LoginRequired`, `Rejected`, `Retired` |
| members: limited until | `Members.limited_until` | the latest `limited_until` of its windows |
| members: login required, with retry instant | `Members.state`, `Members.login_retry_at` | `state: LoginRequired`, retried at `login_retry_at` |
| members: last status | `Members.last_outcome` | `outcome` of the last request it took |
| members: last model | `Members.last_model` | the model of the last request it took |
| members: requests in the last 5 minutes | `credential_pool.requests` | per member over 5 minutes |
| members: in flight | `credential_pool.in_flight` | per member |
| recent requests: time | `RequestRecorded.at` | one event per request, newest first |
| recent requests: session | `RequestRecorded.session_id` | |
| recent requests: member | `RequestRecorded.member_id` | absent for a request refused before a member took it |
| recent requests: model | `RequestRecorded.model` | |
| recent requests: outcome | `RequestRecorded.outcome` | `ok`, `refused`, `throttled`, `unauthorized`, `failed` |
| recent requests: attempts | `RequestRecorded.attempts` | with `rebinds` beside it |
| recent requests: queue wait | `RequestRecorded.queue_wait_ms` | |
| recent requests: time to first byte | `RequestRecorded.ttfb_ms` | absent when no byte came |
| recent requests: duration | `RequestRecorded.duration_ms` | |
| model gateway: requests | `model_endpoint.requests` | `answered` counted |
| model gateway: success | `model_endpoint.success` | `answered` with status class `success` |
| model gateway: client errors | `model_endpoint.client_error` | status class `client_error` (`model_unknown`, `input_too_large`) |
| model gateway: throttled | `model_endpoint.throttled` | status class `throttled` (`limit_exceeded`) |
| model gateway: server errors | `model_endpoint.server_error` | status class `server_error` (`timeout` and other errors of the endpoint) |
| model gateway: time to first byte | `model_endpoint.time_to_first_byte_p50`, `model_endpoint.time_to_first_byte_p95` | p50 and p95 of the time to the first byte `answered` carries |
| model gateway: duration | `model_endpoint.duration_p50`, `model_endpoint.duration_p95` | p50 and p95 of the duration `answered` carries |
| model gateway: in flight | `model_endpoint.in_flight` | `invoke` and `invoke_streaming` started less `answered` |

What ESS cannot state is open, and the table names a KPI there instead of a view:

- No view states a percentile: an ESS view aggregate is `count`, `count_distinct`, `sum`, `min`,
  `max` or `avg`, so every p50 and p95 is a KPI.
- No view or command reads the clock (ESS story
  `a-command-value-may-read-the-clock-and-a-generated-view-query-reads-the-instant-of-its-read`):
  the figures per minute of the last 15 minutes and per member of the last 5 minutes are KPIs;
  `last_seen` and a recorded request's `at` are inputs; and `limited_until` is compared with
  nothing, so a member counts as limited until a `RecordLimit` lifts its limit, even past that
  instant.
- No view or command reads one element of a list by a value of it or folds a list, so the weekly
  window's `used_percent` and the member's `limited_until` are written beside `windows` from the
  same report.
- A rebind moves a session to another member and changes two members' `live`; an ESS outcome
  computes a value only on its subject, so the gateway reports the rebinds of each request in
  `RecordRequest`, and the session's `member_id` stays the one `BindSession` chose.
- `model_endpoint` is a pack contract with inline operations, so `answered` and its status class,
  time to first byte and duration are named in the operations' summaries, not typed fields.

The scenarios `blocks/scenarios/credentials-*.yaml` prove each outcome against the interpreted
model (`task check:spec`). A runtime that cannot choose a row by order does not serve the pool.

An architecture runs the pool as a part of kind `ess_system` with the package `{path: blocks,
domain: credentials}` and the hosted contract `credential_pool`
(`architectures/credential_pool.contract.yaml`, whose operations the check holds to this domain,
§ Hosted contracts against their domain). The gateway that uses it holds the members' secrets by
name and forwards with the one the pool chose (§ Model routes, § Groups that provide a
contract; `architectures/model-gateway.yaml`).

## Build pool

A shared pool of build slots is the domain `cloud.builds` (`blocks/8-services/build-pool.yaml`):
the state and rules a runtime that plays the `build_pool` contract
([Build pool](contracts.md#build-pool)) runs, and the one `cloudspec simulate` is to run. A slot
is one unit of the pool's capacity, a token a job's claim on one slot. The tokens are a counter on
the pool, never a row per slot. The pool admits first in, first out (`queue_order: fifo`) and holds
admission below its disk floor (`disk_floor: admission_held`).

| item | what |
|---|---|
| `Pool` | `size` (the tokens in all, the slots of its machines), `free` (the tokens no running job holds), `default_limit` and `ceiling` (seconds), `disk_free` and `disk_floor` (bytes); one state, `Active` |
| `Job` | `pool_id`, `tokens`, `limit` (seconds, counted from the start), `ceiling` (the pool's when the job arrived), `queued_at`, `started_at`, `deadline` (the start moved by the limit), `cpu_seconds`; `Queued`, `Waiting` (an older job waits before it, too few free tokens, or free disk below the floor), `Running`, `Released` or `Killed` (both terminal); two marks for the pool's steps, `recheck` and `due_check` |
| `OpenPool` | the operator (`cloud.actors.ClusterOperator`) opens a pool, every token free |
| `ResizePool` | a machine, named as its node of layer 2, joins (`grown`: its slots added to `size` and `free`) or leaves (`shrunk`: taken from both); `ShrinkBelowHeld` when its slots are more than `free`, since the size would fall below the tokens held |
| `Acquire` | a job's client (`cloud.actors.Instance`) queues a job: `queued`, or `queued-default-limit` with the pool's `default_limit`; `TokensInvalid` (below 1), `LimitInvalid` (below 1 s), `PoolUnknown`, `TokensOverPool` (more than `size`) |
| `AdmitJob` | the admission step: `admitted` takes the job's tokens from `free` and marks the pool's waiting jobs `recheck`; `waiting-behind`, `waiting-disk`, `waiting-room` move it to `Waiting` |
| `RequeueJob` | the requeue step: a marked waiting job back to `Queued` |
| `RecordStart` | the runtime records an admitted job's start (stamped by its clock) and with it the deadline; `StartRecorded` for a second start |
| `Release` | a job gives its tokens back with the CPU seconds it used: `released` raises `free` by its tokens, `released-unadmitted` for a job that was queued or waiting; both mark the waiting jobs; `JobUnknown` for a job, pool or tokens it does not hold |
| `Extend` | a running job's new limit (`extended`), the ceiling when it asks for more (`extended-to-ceiling`), a new deadline when its start is recorded; `CeilingReached` at the ceiling |
| `RecordDisk` | the runtime reports free disk; at or above the floor (`recorded-above-floor`) the waiting jobs are marked |
| `MarkDue`, `KillJob` | the kill: every period the running jobs with a deadline are marked `due_check`; the kill step kills each marked job whose deadline has passed (`killed`, its tokens back to `free`, the waiting jobs marked) or clears the mark (`not-due`) |
| `Pools`, `Jobs` | the views of both, with `state` |
| `QueuedJobs`, `RecheckJobs`, `DueJobs` | the views of the three level steps |

The order of the queue is `queued_at`, an instant the runtime stamps
(`cloud.shared.StampedAt`); two jobs stamped at one instant have no order between them.
`AdmitJob` decides in this order: a job waits behind an older job of its pool that is `Queued` or
`Waiting`, then while the free disk is below the floor, then while its tokens do not fit in `free`;
otherwise it is admitted. The pool is the subject of each command that changes `free`, and the
job is changed beside it by its identity, so the caller (or the step's row) names the job's pool and
tokens, and a job that does not hold them is refused (`JobUnknown`, `NotQueued`, `NotRunning`).

The pool runs four steps of component `build-pool` (`blocks/components.yaml`,
[Level steps](runtime-ports.md#level-steps)), as `cloud.actors.Instance`:

- `AdmitJob` once per row of `QueuedJobs`, in arrival order; every row moves to `Running` or
  `Waiting`, so the rounds end;
- `RequeueJob` once per row of `RecheckJobs`. A command that can make room for a waiting job (an
  admission, a release, a kill, a machine that joins, a disk report at or above the floor) marks the
  pool's waiting jobs `recheck`, a field and no transition, because an ESS outcome takes one
  transition per entity and these already move a job; the step moves each marked job back to the
  queue, where `AdmitJob` judges it again. A job held back only by an older one is admitted in the
  round after that one;
- `MarkDue` every 10 s (a time step), then `KillJob` once per row of `DueJobs`.

Three things `ess` 0.99.18 cannot say shape this, each an `OPEN:` in the block:

- No command value reads the clock, so the admission writes no start; the runtime sends
  `RecordStart`, and a job whose start is not recorded has no deadline and is never killed. Once
  the ESS story
  `a-command-value-may-read-the-clock-and-a-generated-view-query-reads-the-instant-of-its-read`
  lands, the admission sets the start and the deadline from `now`, and `RecordStart` goes.
- A set effect's filter does not read `now`, so `MarkDue` marks every running job with a deadline,
  and `KillJob` decides by the clock.
- A Duration has no ordering, so the limits are whole seconds, and a deadline is the start moved
  by `1s * limit`.

A scenario runs against the interpreter's wall clock, so no scenario lets 10 s pass for the time
step: `builds-kill-at-deadline` sends `MarkDue` itself and lets the kill step answer, with deadlines
far in the past and far ahead. The scenarios `blocks/scenarios/builds-*.yaml` prove each outcome
(`task check:spec`); `builds-admit-burst-over-round-bound` admits 70 jobs released at once, more
than the 64 rounds of the steps.

## Models

An architecture reaches a model through a need on `model_endpoint`, usually the upstream need of a
model gateway ([Model routes](workload-ports.md#model-routes)). A provider the
operator activated ([Providers](platform.md#providers)) serves it on one of two paths, by what it
contributes:

- **An offering behind the gateway** (`offerings`): the provider hosts the model endpoint itself.
  `PublishProviderOffering {provider_offering_id, provider_id, contract, models}` records a
  `ProviderOffering` of the contract (`model_endpoint`, the one value of `HostedContract` so far)
  with the model names the provider serves. A binding maps the gateway's need on that contract to
  one of the rows of `ProviderOfferings {contract}`; no engine of the cloud runs it and no service
  instance is provisioned from it.
- **A credential pool in front of it** (`credentials`): the provider's credentials are members of
  the pool (§ Credential pool), each `AddMember` naming the provider by `provider_id`; the
  gateway binds each caller's session to a member and forwards with that member's credential.

Either command refuses a provider never registered (`NoSuchProvider`), one that is not `Ready`
(`ProviderNotReady`), and one that does not contribute that kind (`NotContributed`). The
scenarios `blocks/scenarios/services-publish-provider-offering*.yaml` and
`blocks/scenarios/credentials-add-member-*.yaml` prove each outcome against the interpreted model.
