---
format: aep.planning-md/3
id: story:held-sessions
kind: story
status: implemented
title: The load model holds sessions and counts sessions held at once
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T15:27:36Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T15:27:37Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T15:27:37Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

The load model expresses long-held sessions: a call held for minutes, capacity counted in sessions
held at once, and a KPI for the sessions held at once, so a telephony stack's media path can be
specified and simulated.

Found 2026-11-29 by an SRE consumer (gap N25): requests with a service time do not express a
session held for minutes; concurrent media channels at peak are in the thousands and are measured
on the consumer's side.

## Acceptance

- A load profile may declare a session kind of request: arrival rate, a hold time distribution
  (mean, and a shape the model already supports), and the parts it holds for that time.
- A part may declare a capacity in sessions held at once; `check --load` refuses a held session on
  a part with no session capacity, and a hold time that is not positive.
- simulate reports per part `sessions_held` (mean, p95, max) and `sessions_refused` when the
  capacity is reached, and the KPI catalogue has a row for sessions held at once, status simulated.
- A known-answer test: arrivals at rate λ with mean hold h and unbounded capacity give a mean of
  λ·h sessions held within the stated tolerance; with capacity c the refused share matches the
  Erlang B value within the stated tolerance.
- Simulate outputs for profiles without sessions are unchanged byte for byte.
