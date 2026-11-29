---
format: aep.planning-md/3
id: story:credential-member-state
kind: story
status: implemented
title: A credential pool member shows whether its credential works
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T10:01:45Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T10:01:45Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T10:01:45Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

An operator sees which credentials of a pool work: a member whose credential the provider refused
(expired, revoked) is marked with the reason and the time, takes no new session, and comes back
when its secret is replaced; the views show each member's and each session's state.

## Acceptance

- `cloud.credentials.Member` gains the states Active, Rejected and Retired, and the fields
  `rejected_reason` (expired | revoked | unauthorized | other) and `rejected_at`.
- Commands: `RecordCredentialRejected {member_id, reason, at}` (Active -> Rejected; its bound
  sessions end with nothing spent), `ReinstateMember {member_id}` (Rejected -> Active, after the
  secret was replaced), `RetireMember {member_id}` (-> Retired, terminal). Each refusal by name.
- `BindSession` never binds a member that is not Active (scenario: the only member is Rejected, the
  session is held).
- Views: `Members` gains `state`, `rejected_reason`, `rejected_at`; `Sessions` gains `state`
  (Pending, Held, Bound, Ended) and `ended_reason` (ended | expired | credential_rejected).
- Scenarios for every outcome; the services page describes how an operator reads the pool: which
  members work, which are exhausted until `resets_at`, which were rejected and why.
