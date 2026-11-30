---
format: aep.planning-md/3
id: story:credential-pool
kind: story
status: implemented
title: A service reached with many credentials is one instance with a credential pool
relations:
- serves: vision:cloudspec
revision: 10
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T13:30:42Z", actor: "human:operator", revision: 8}
- {from: "proposed", to: "active", at: "2026-11-30T13:30:42Z", actor: "human:operator", revision: 9}
- {from: "active", to: "implemented", at: "2026-11-30T13:30:42Z", actor: "human:operator", revision: 10, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A hosted service reached with many credentials, each with its own quota, is one service instance
with a credential pool: callers bind to the pool and never see a credential, and a runtime can offer
the pool as a managed service.

## Acceptance

- Layer 8 (`services`) declares a credential pool on a service instance: its members are secret
  grants of layer 6 (one secret per credential, by reference, never a value), each with the limits
  of the contract it fulfils (for `model_endpoint`: invocations and tokens per window, concurrent
  invocations), and a selection rule: affinity key (a request header or the caller's identity),
  least live sessions, rank by remaining quota, hold or refuse when every member is at its limit.
- Commands with scenarios for every outcome: add a member, remove a member, bind a caller,
  rebind when the member reaches a limit, record a measured limit and its reset, expire an idle
  binding. A member at its limit takes no new caller; a hold ends at the earliest reset or with
  `limit_exceeded`.
- An architecture states the pool on a binding of a `model_endpoint` need (or any contract with
  declared limits); the check refuses a pool member that names no secret and a pool on a contract
  without limits, each by a named rule with a broken example.
- `docs/` describes the pool and the managed service a runtime offers for it; the runtime ports it
  needs (`managed-services`, `secret-store`) are named in `ports.yaml`.
- An example architecture, the owner's setup (2026-11-29): a client (a human's agent session)
  -> a pool service (the session-to-credential selection; fulfils `model_endpoint`) -> the LLM
  gateway (a `model_endpoint` need; forwards with the credential the pool chose) -> a hosted
  provider. Three credential members.

## One logic for production and simulation (owner, 2026-11-29)

- The specification names no image, binary, engine or repository.
- The selection is ESS, inside the bind command (ess/27): `sets:` picks the member with
  `{related: {entity: Seat, where: …, order_by: [live, remaining desc, seat_id], first: seat_id}}`,
  one Seat per (member, model) with a stored `live` counter; a session is Pending, Held or Bound; a
  `held` branch sets `held_until` from the earliest reset. A level step (ess/38, ess 0.99.18) binds
  Pending sessions from a view that holds only Pending rows. A validating draft from the ESS
  maintainers is the starting point.
- The ESS interpreter runs it in `cloudspec simulate` with simulated sessions, clock and a provider
  with quota windows (story:simulate-credential-pool). A runtime that offers the pool runs the same
  specification in production; one that cannot run the row choice (an ordered related head) does
  not serve the pool's port, and the check says so by name.
