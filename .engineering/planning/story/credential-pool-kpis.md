---
format: aep.planning-md/3
id: story:credential-pool-kpis
kind: story
status: implemented
title: Every figure of the token pool page has a home in cloudspec
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T11:56:06Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T11:56:06Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T11:56:07Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

Every figure an operator reads today on the token pool page of the pool proxy this design replaces
has a typed home in cloudspec: a field of `cloud.credentials`, a view, or a KPI of the
`credential_pool` contract. So the runtime's console can show the same page from the model, and the
simulator can produce the same figures.

## The figures (read from the existing page's script, 2026-11-29)

- Capacity: usable now; usable with weekly room; usable and in use; weekly room in percent; per
  member the limit windows (a short window and a weekly window), each with used percent and reset
  instant; a member limited until an instant, per window and per model; a shared login that is not
  counted in capacity.
- Now: live sessions, queued requests, requests in flight, the cap of in-flight requests per member.
- Last 15 minutes, per minute: requests, refused, throttled, unauthorized, time to first byte.
- Sessions: member bound, attempts, rebinds, queue wait, last model, last time to first byte, last
  seen, in flight.
- Members: status, limited until, login required (with a retry instant), last status, last model,
  requests in the last 5 minutes, in flight.
- Recent requests: time, session, member, model, outcome, attempts, queue wait, time to first byte,
  duration.

## Acceptance

- `blocks/8-services/credentials.yaml`: a member has limit windows (name, length, used percent,
  resets_at), an optional limit per model, a `counted` flag (a shared member is not counted), and a
  login-required state with its retry instant; sessions carry attempts, rebinds, queue wait and the
  last model; the `Capacity` view gains usable_now, usable_with_weekly_room, usable_in_use and
  weekly_room_percent. Each with scenarios; each rule ESS cannot state is an OPEN naming the gap.
- `architectures/credential_pool.contract.yaml`: KPIs for requests, refused, throttled,
  unauthorized, queued, in flight, queue wait and time to first byte (p50 and p95), each with its
  event and unit; `kpis/catalogue.yaml` lists them.
- docs (the services page, § Reading the pool) has a table: figure, where it lives, how it is read.
- No product, tool or account name in the repository; the page this replaces is not named.
