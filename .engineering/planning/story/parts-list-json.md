---
format: aep.planning-md/3
id: story:parts-list-json
kind: story
status: draft
title: cloudspec parts --json lists the parts of an architecture by name, kind and source
relations:
- serves: vision:cloudspec
revision: 1
---
## Outcome

A reader outside cloudspec resolves a locator `{architecture, part}` offline: one command prints
the parts of an architecture by name as JSON, each with its kind and its provenance, so a
recording of that answer is enough to check that a named part exists.

Asked 2026-11-30 by a composition checker that references cloudspec parts from its deployment
bindings and edges.

## Acceptance

- `cloudspec parts --json <architecture>` prints `{"parts": [{name, kind, source}]}`, sorted by
  name, the same bytes for the same file; nested parts carry their qualified name.
- Exit 1 with the check's violations when the architecture does not pass the check; exit 2 on a
  usage error.
- A golden answer under `fixtures/parts/`; `docs/cli.md` documents the command and its format id.
- Starts when the consumer schedules its story.
