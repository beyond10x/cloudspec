---
format: aep.planning-md/3
id: story:check-batch-scoring
kind: story
status: draft
title: check scores many candidate documents in one run
relations:
- decomposes: epic:simulation-and-search
- serves: vision:cloudspec
revision: 1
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
- cloudspec's pack manifest for metaspec declares `batch` for `check` with `at: /results` and a `limit` measured on the shared host (the measurement is in the change).
