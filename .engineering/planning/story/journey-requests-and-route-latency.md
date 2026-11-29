---
format: aep.planning-md/3
id: story:journey-requests-and-route-latency
kind: story
status: implemented
title: A journey sends several requests and simulate reports latency per route
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T15:27:36Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T15:27:37Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T15:27:37Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A simulated figure can be compared with what an edge measures per route, and a journey whose actor
sends several separate requests (a page load and its API calls) counts each backend request once.

Found 2026-11-29 by an SRE consumer with a load profile measured from real traffic (gaps N26, N27):
the edge measures the latency of a part plus everything behind it per route, while simulate gives
a part's own time or the whole journey only (api client measured p50 40 ms, p99 718 ms; simulated
11.9 / 67.8 ms with block defaults, not comparable). A web app's page load and its API calls share
the backend route, so the backend's simulated rate counts them twice (6.53 rps against 4.63 rps
measured).

## Acceptance

- A journey may list several requests from its actor, each with its own entry part and rate share;
  `check --load` refuses a request with no entry part, a share outside (0, 1] and shares of one
  journey that do not sum to 1 when declared as shares.
- simulate reports a per-route figure (`per_route`: p50, p95, p99 of the latency of the entry part
  plus everything behind it, and its rate), beside `per_part` and `per_journey`.
- The KPI catalogue has the per-route latency row, status simulated.
- A known-answer test: two requests of one journey that share a backend route give that route the
  sum of their rates, not twice a journey's rate; a chain of two parts gives a route latency equal
  to the sum of both parts' times within the stated tolerance.
- The existing simulate outputs for architectures without the new fields are unchanged byte for
  byte.
