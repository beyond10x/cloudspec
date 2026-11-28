---
format: aep.planning-md/3
id: epic:load-model
kind: epic
status: draft
title: 'A quantitative load model: cloudspec simulate under a load profile'
relations:
- serves: vision:cloudspec
revision: 2
---
## Outcome

`cloudspec simulate <architecture> --load <profile> --seed <n>` computes, from the architecture alone, throughput, latency percentiles and failure rate per part and per journey under a load profile, as one deterministic JSON answer on stdout, fast enough that metaspec's shared search scores candidates in batches (metaspec story:search-batch-scoring, story:search-simulate-adapter). Serves objective 3 of `vision:cloudspec`.

## Decision

Owner, 2026-11-28 (relayed by the host operator): option B of the fork in story:cloudspec-simulate. A second, quantitative model per block, separate from the ESS-model engine of `cloudspec-sim` (which stays for experiments over the interpreted model). Options A (check only) and C (wrap the ESS-model engine) were not taken.

## Scope

- A load-profile format (`cloudspec-load/1`): arrivals per journey (rate, shape over time), request mix, payload sizes; checked by the format table.
- Per-block service figures: service time distribution, concurrency per instance, error rate, retry policy; defaults per block kind in a data table, overridable per part in the architecture or in the profile.
- The model: each journey's requests walk its links; each part is a queue with `replicas x concurrency` servers; latency percentiles and failure rate come from a seeded discrete-event run (or closed-form where exact), deterministic per seed at any thread count; saturation, retries and fallbacks (`on_failure`, `fallback`) follow the architecture.
- `cloudspec simulate` in the `cloudspec` binary, the answer contract below, and a batch form like `check --batch`.
- KPI ids in a catalogue with direction words, for metaspec's `kpis.directions`.

## Out of scope

- The search itself (metaspec runs it); cost figures (a later epic); the ESS-model engine of `cloudspec-sim`.

## Answer contract (sent to metaspec)

- `cloudspec simulate --load <profile> --seed <n> [--json] <architecture>`; the document is the last argument; stdin closed; no network.
- stdout: `{"kpis": {<kpi id>: number}, "per_part": {<part>: {<kpi id>: number}}, "per_journey": {<journey>: {<kpi id>: number}}}`; no timings, no paths; the same bytes for the same document, profile and seed.
- A refused architecture or profile: `{"error": "<text>"}` with exit 1; exit 0 with an answer otherwise; exit 2 without an answer (usage).
- Batch: `cloudspec simulate --load <profile> --seed <n> --batch <p1> ... <pn>` prints `{"results": [...]}`, one entry per path, each byte-equal to its single run, refusals as entries.
- KPI ids (first set, qualified as story:external-dependencies-and-kpi-ids requires): `cloud.throughput_rps` (higher), `cloud.latency_p50_ms`, `cloud.latency_p95_ms`, `cloud.latency_p99_ms` (lower), `cloud.failure_rate` (lower), `cloud.saturation` (lower, the busiest part's utilisation); rows in `kpis/catalogue.yaml` (story:load-profile-format).

## Acceptance

- The three stories under this epic are implemented; metaspec's story:cloudspec-runs scores a candidate of a fixture architecture through `simulate --batch`.
- One candidate of a mid-size architecture (about 30 parts, 3 journeys) simulates in under 50 ms on the shared host at the default run length; the measurement is in the change.
- The test step stays within 60 s per test and 120 s for the step.
