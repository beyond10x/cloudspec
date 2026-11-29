# 8. Services

An offering or a service instance also states the guarantees it meets per contract. A workload
gets access to one only through a service binding. The blocks page of this layer lists offerings,
instances and bindings with their fields and commands. The layer also holds the credential pool
(§ Credential pool), the build pool (§ Build pool) and the offerings a provider hosts (§ Models).

## Credential pool

A hosted service reached with many credentials, each with its own quota, sits behind one pool:
a caller's session is bound to one credential, and the caller never sees it. The pool is the
domain `cloud.credentials` (`blocks/8-services/credentials.yaml`), so a runtime that offers it,
and `cloudspec simulate` once it runs ESS, run the same specification.

| item | what |
|---|---|
| `Member` | one credential for one model: `secret`, the secret that holds it, by name (`cloud.secrets.SecretName`, layer 6), never a value; `model`; `live`, the sessions bound to it; `cap`, the most it takes; `remaining`, the tokens left in the window as the provider last reported them, less what sessions ended since spent; `resets_at`, when the window ends; `provider_id`, the provider that contributed it, when one did. `Active`, `Rejected` with `rejected_reason` (`expired`, `revoked`, `unauthorized`, `other`) and `rejected_at`, or `Retired` (terminal) |
| `Session` | a caller's session for one model: `Pending`, `Held` until `held_until`, `Bound` to `member_id` since `used_at`, or `Ended` with `tokens_spent`, `invocations_spent` and `ended_reason` (`ended`, `expired`, `credential_rejected`) |
| `AddMember` | the operator adds an `Active` member (`cloud.actors.ClusterOperator`), with `provider_id` when a provider contributes it: refused unless that provider is `Ready` and contributes `credentials` ([Providers](platform.md#providers)) |
| `RecordCredentialRejected` | a gateway records that the provider refused a member's credential: `Active` to `Rejected`, its bound sessions end (`MemberNotActive` for a member not active) |
| `ReinstateMember`, `RetireMember` | the operator reinstates a rejected member once its secret was replaced (`MemberNotRejected` otherwise), or retires a member for good (`MemberHasSessions` while a session is bound to it, `MemberRetired` when it is retired already) |
| `OpenSession`, `BindSession`, `ReleaseSession` | a gateway (`cloud.actors.Instance`) opens a session, binds it, and releases a held session once its hold is over (`HoldNotOver` before) |
| `EndSession`, `ExpireSession` | a gateway ends a bound session with what it spent, or expires one idle past the pool's limit; either lowers the member's counters in the same command |
| `CountSession`, `RecordLimit` | a gateway counts a bound session on its member and records the limit and reset its provider reported |
| `Members`, `Sessions` | the views of both, each with its `state` (§ Reading the pool) |
| `Capacity` | one row per model over its `Active` members (§ Reading the pool) |
| `PendingSessions` | the Pending sessions only, `session_id` and `model`: the view of the pool's level step |

`BindSession` picks the member with an ordered related head inside the command, among the
`Active` members only, so a rejected or retired member takes no new session:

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
| the capacity of each model | `Capacity`, one row per `model` over its `Active` members: `members_active`, `live`, `cap` and `remaining` summed, `free` (the sum of `cap - live`: the sessions the model still takes) and `next_reset` (the earliest `resets_at` of an active member with `remaining: 0`; absent when none is spent) |

So "which tokens expired" has two answers: a credential the provider refused as expired is a
`Members` row `state: Rejected, rejected_reason: expired` with `rejected_at`; a session that
expired idle is a `Sessions` row `state: Ended, ended_reason: expired`. A rejected or retired
member counts in no row of `Capacity`; a model whose members are all rejected or retired has no
row there.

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
