---
format: aep.planning-md/3
id: story:credential-session-end
kind: story
status: implemented
title: A credential pool session ends
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T04:12:52Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T04:12:52Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T04:12:52Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A credential pool session ends: a Bound session can be ended or expire, the member's live count
goes down and the quota the session spent is recorded in the same command, so a member serves
sessions for its whole life and concurrent callers lose no decrement.

## Acceptance

- `cloud.credentials.EndSession {session_id, tokens_spent, invocations_spent}`: Bound -> Ended; in
  one command the member's `live` goes down by one and its remaining quota for the model goes down
  by what was spent. A session in any other state is refused by name.
- `cloud.credentials.ExpireSession {session_id}`: a Bound session idle past the pool's idle limit
  goes Ended with `live` lowered and nothing spent recorded; a session that is not idle is refused.
- A member at its cap takes a new session again after one of its sessions ended (scenario).
- The read-then-write pair (`CountSession` then `RecordLimit`) is no longer needed for spent
  quota; it stays only for a limit the provider reports.
- Scenarios for every outcome; the layer check stays green; docs/layers/services.md describes the
  session's life.
