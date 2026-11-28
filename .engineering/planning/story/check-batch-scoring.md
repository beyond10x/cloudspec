---
format: aep.planning-md/3
id: story:check-batch-scoring
kind: story
status: implemented
title: check scores many candidate documents in one run
relations:
- decomposes: epic:simulation-and-search
- serves: vision:cloudspec
revision: 5
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T18:13:34Z", actor: "human:operator", revision: 3}
- {from: "proposed", to: "active", at: "2026-11-28T18:13:34Z", actor: "human:operator", revision: 4}
- {from: "active", to: "implemented", at: "2026-11-28T18:13:34Z", actor: "human:operator", revision: 5, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:simulation-and-search`: cloudspec scores many candidate documents in one run for metaspec's shared search.

## Context

- metaspec story:search-batch-scoring (metaspec PR #18, head 803aec6): a pack manifest may declare `batch: {args, limit, at}` inside the adapter of `check` and of `simulate`; a search then runs the tool once per group of up to `limit` candidates instead of once per candidate. A pack that wants it files its side from that story.
- cloudspec's single-document answer today: `cloudspec check --json <file>`; `cloudspec-sim simulate` writes `result.json`.

## Acceptance

- `cloudspec check --json --batch <path-1> ... <path-n>` (1 to n paths, stdin closed, no network) prints one JSON answer whose list `results` has exactly one entry per path, in argument order, each entry the single-document answer of that path; a refused document is an entry with the error text the single answer carries, and the other entries are still answered; any other failure exits non-zero.
- The answer of a document is the same whatever its position or the batch size; a test checks a batch of 4 against 4 single runs byte for byte per entry.
- `cloudspec-sim simulate` gets the same batch form, or the story records why it is left out (for example a run that is not deterministic across a batch).
- The pack manifest is metaspec's (`packs/cloudspec.yaml`, metaspec story:cloudspec-runs); cloudspec holds none. The change measures a `limit` on the shared host (documents per run against wall time) and sends it to metaspec, which writes `batch: {args: [check, --json, --batch], limit, at: /results}` there (shape confirmed by metaspec 2026-11-28).
- metaspec story:cloudspec-runs also waits on a `simulate` verb of cloudspec answering JSON on one document (today `cloudspec-sim simulate` writes `result.json`); whether that is `cloudspec simulate` or the existing binary is settled with metaspec in this change.
