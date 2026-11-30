---
format: aep.planning-md/3
id: story:cloudspec-simulate
kind: story
status: archived
title: cloudspec simulate answers KPI values for metaspec's search
relations:
- decomposes: epic:simulation-and-search
- serves: vision:cloudspec
revision: 3
transitions:
- {from: "draft", to: "archived", at: "2026-11-30T13:30:43Z", actor: "human:operator", revision: 3}
---
## Epic

Decomposes `epic:simulation-and-search`: `cloudspec simulate <document>` answers KPI values in JSON on stdout for metaspec's shared search.

## Context

- metaspec (2026-11-28, story:search-simulate-adapter): one `tool.run` per manifest, so simulate lives in the `cloudspec` binary beside check. Contract: `cloudspec <args> <document>` with the document last, stdin closed, no network; one JSON answer on stdout with KPI values keyed by catalogue KPI id, optionally per part by part name; deterministic per document with the seed in `args`; no timings or paths; a refused document carries `error`; every exit code with an answer is listed; a batch like check (`{results: [...]}`).
- Today `cloudspec-sim simulate` takes an experiment file plus a `--spec` directory, compiles the ESS model every run, writes `result.json` and `index.html` into `--out`, prints only to stderr, and its result carries timings and paths. Synthesis of blocks/ alone runs over 300 s on ess 0.99.13 (measured 2026-11-28), so compiling per candidate is not viable.
- Open ambiguity of the epic: one engine over the interpreted ESS model (weft-sim) or a second, quantitative model per block. That choice is an architecture fork for the owner (asked through the host operator, 2026-11-28).

## Acceptance

- Set after the owner's answer to the fork; until then this story stays draft and metaspec scores cloudspec on `check` alone.

## Decided (owner, 2026-11-28)

Option B: a quantitative model per block. The work moved to `epic:load-model` (stories load-profile-format, simulate-load-model, simulate-batch); this story is closed by that epic.
