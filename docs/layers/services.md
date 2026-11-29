# 8. Services

- **8 services**: managed services by name. An offering or a service instance names the
  contracts it fulfils, the guarantees it meets per contract and its engine; a service binding
  gives a workload access to it.
- **8 credentials**: the credential pool (§ Credential pool).

## Credential pool

A hosted service reached with many credentials, each with its own quota, sits behind one pool:
a caller's session is bound to one credential, and the caller never sees it. The pool is the
domain `cloud.credentials` (`blocks/8-services/credentials.yaml`), so a runtime that offers it,
and `cloudspec simulate` once it runs ESS, run the same specification.

| item | what |
|---|---|
| `Member` | one credential for one model: `secret`, the secret that holds it, by name (`cloud.secrets.SecretName`, layer 6), never a value; `model`; `live`, the sessions bound to it; `cap`, the most it takes; `remaining`, the quota left in the window as last measured; `resets_at`, when the window ends |
| `Session` | a caller's session for one model: `Pending`, `Held` until `held_until`, or `Bound` to `member_id` |
| `AddMember` | the operator adds a member (`cloud.actors.ClusterOperator`) |
| `OpenSession`, `BindSession`, `ReleaseSession` | a gateway (`cloud.actors.Instance`) opens a session, binds it, and releases a held session once its hold is over (`HoldNotOver` before) |
| `CountSession`, `RecordLimit` | a gateway counts a bound session on its member and records the limit and reset its upstream measured |
| `Members`, `Sessions` | the views of both |

`BindSession` picks the member with an ordered related head inside the command:

- `bound`: `member_id` is the first member of the session's model that has room (`live < cap`)
  and quota left or a window that has reset (`remaining > 0` or `resets_at <= now`), ordered by
  `live`, then `remaining` from the most, then `member_id`;
- `held`: when no member qualifies, the session is held, `held_until` the earliest `resets_at`
  of a member of its model;
- a session that is not pending is refused (`NotPending`).

The scenarios `blocks/scenarios/credentials-bind-fewest-live-most-remaining.yaml` and
`credentials-bind-held-until-earliest-reset.yaml` prove both outcomes against the interpreted
model (`task check:spec`). A runtime that cannot choose a row by order does not serve the pool.

An architecture runs the pool as a part of kind `ess_system` with the package `{path: blocks,
domain: credentials}` and the hosted contract `credential_pool`
(`architectures/credential_pool.contract.yaml`, whose operations the check holds to this domain,
§ Hosted contracts against their domain). The gateway that uses it holds the members' secrets by
name and forwards with the one the pool chose (§ Model routes, § Groups that provide a
contract; `architectures/model-gateway.yaml`).
