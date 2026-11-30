---
format: aep.planning-md/3
id: story:simulate-load-model
kind: story
status: implemented
title: cloudspec simulate computes throughput, latency and failure rate per part
relations:
- decomposes: epic:load-model
- serves: vision:cloudspec
- depends_on: story:load-profile-format
- supersedes: story:cloudspec-simulate
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T19:56:04Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T19:56:04Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T19:56:04Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:load-model`; depends on story:load-profile-format.

## Acceptance

- `cloudspec simulate --load <profile> --seed <n> <architecture>` prints the answer of the epic's contract: `kpis`, `per_part`, `per_journey` with `throughput_rps`, `latency_p50_ms`, `latency_p95_ms`, `latency_p99_ms`, `failure_rate`, `saturation`.
- The model: each journey request walks the journey's links in order; each part is a queue with `replicas x concurrency` servers and the part's service time; a part over capacity queues; a failed call follows `on_failure` (`fail`, `retry` with the policy, `fallback` to the named part); a required link with no fallback fails the request; failure domains are not simulated (left to the check).
- Determinism: the same architecture, profile and seed give the same bytes at any thread count (test with 1 and 4 threads); a different seed changes the figures within a stated tolerance.
- Known answers: an M/M/c test case (one part, Poisson arrivals, exponential service) matches the closed-form mean wait within 5 % at the default run length; doubling replicas of the busiest part lowers `latency_p95_ms` and `saturation` on a fixture (test).
- Speed: a 30-part, 3-journey architecture simulates in under 50 ms on the shared host; the measurement is in the change.
- Refusals: an architecture the check refuses, or a profile that does not fit it, answers `{"error": ...}` with exit 1.
