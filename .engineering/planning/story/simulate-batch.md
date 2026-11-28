---
format: aep.planning-md/3
id: story:simulate-batch
kind: story
status: draft
title: cloudspec simulate scores many architectures in one run
relations:
- decomposes: epic:load-model
- serves: vision:cloudspec
- depends_on: story:simulate-load-model
revision: 1
---
## Epic

Decomposes `epic:load-model`; depends on story:simulate-load-model.

## Acceptance

- `cloudspec simulate --load <profile> --seed <n> --batch <p1> ... <pn>` prints `{"results": [...]}`, one entry per path in argument order, each byte-equal to the single run of that path (test, as for `check --batch`); a refused document is an `{"error": ...}` entry and the others are still answered; exit 0 when every entry has an answer without error, 1 otherwise, 2 for usage.
- The order of the paths and the batch size do not change an entry (test).
- A `limit` is measured on the shared host (largest batch under 2 s) and sent to metaspec with the main sha, with the KPI ids and their direction words for `kpis.directions`.
