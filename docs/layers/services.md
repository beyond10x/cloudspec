# 8. Services

An offering or a service instance also states the guarantees it meets per contract. A workload
gets access to one only through a service binding. The blocks page of this layer lists offerings,
instances and bindings with their fields and commands. The layer also holds the credential pool
(§ Credential pool) and the offerings a provider hosts (§ Models).

## Credential pool

A hosted service reached with many credentials, each with its own quota, sits behind one pool:
a caller's session is bound to one credential, and the caller never sees it. The pool is the
domain `cloud.credentials` (`blocks/8-services/credentials.yaml`), so a runtime that offers it,
and `cloudspec simulate` once it runs ESS, run the same specification.

| item | what |
|---|---|
| `Member` | one credential for one model: `secret`, the secret that holds it, by name (`cloud.secrets.SecretName`, layer 6), never a value; `model`; `live`, the sessions bound to it; `cap`, the most it takes; `remaining`, the tokens left in the window as the provider last reported them, less what sessions ended since spent; `resets_at`, when the window ends |
| `Session` | a caller's session for one model: `Pending`, `Held` until `held_until`, `Bound` to `member_id` since `used_at`, or `Ended` with `tokens_spent` and `invocations_spent` |
| `AddMember` | the operator adds a member (`cloud.actors.ClusterOperator`), with `provider_id` when a provider contributes it: refused unless that provider is `Ready` and contributes `credentials` ([Providers](platform.md#providers)) |
| `OpenSession`, `BindSession`, `ReleaseSession` | a gateway (`cloud.actors.Instance`) opens a session, binds it, and releases a held session once its hold is over (`HoldNotOver` before) |
| `EndSession`, `ExpireSession` | a gateway ends a bound session with what it spent, or expires one idle past the pool's limit; either lowers the member's counters in the same command |
| `CountSession`, `RecordLimit` | a gateway counts a bound session on its member and records the limit and reset its provider reported |
| `Members`, `Sessions` | the views of both |
| `PendingSessions` | the Pending sessions only, `session_id` and `model`: the view of the pool's level step |

`BindSession` picks the member with an ordered related head inside the command:

- `bound`: `member_id` is the first member of the session's model that has room (`live < cap`)
  and quota left or a window that has reset (`remaining > 0` or `resets_at <= now`), ordered by
  `live`, then `remaining` from the most, then `member_id`;
- `held`: when no member qualifies, the session is held, `held_until` the earliest `resets_at`
  of a member of its model;
- a session that is not pending is refused (`NotPending`).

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
  `Ended` with what it spent; the member's `live` goes down by one and its `remaining` by
  `tokens_spent`;
- `ExpireSession {session_id, member_id}`, `expired`: a session whose `used_at` lies more than 30
  minutes back goes `Ended`; the member's `live` goes down by one, its `remaining` stays;
  `NotIdle` for a session used within the limit or with no `used_at`;
- a session that is not bound to the named member, pending, held or ended, is refused by both
  (`NotBound`).

So a member at its cap takes a session again once one of its sessions has ended, and two
callers ending sessions of one member at once each lower its counters: neither reads a count and
writes it back. The member is the subject of both commands, and the session is moved beside it by
its identity, because an ESS outcome writes a computed value only on its subject (an effect on
another row takes a literal or an input); so the caller names the member it was bound to. `CountSession` and `RecordLimit` stay: one counts a bound session, the
other records the limit and reset a provider reports, never a quota a session spent.

The scenarios `blocks/scenarios/credentials-*.yaml` prove each outcome against the interpreted
model (`task check:spec`). A runtime that cannot choose a row by order does not serve the pool.

An architecture runs the pool as a part of kind `ess_system` with the package `{path: blocks,
domain: credentials}` and the hosted contract `credential_pool`
(`architectures/credential_pool.contract.yaml`, whose operations the check holds to this domain,
§ Hosted contracts against their domain). The gateway that uses it holds the members' secrets by
name and forwards with the one the pool chose (§ Model routes, § Groups that provide a
contract; `architectures/model-gateway.yaml`).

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
