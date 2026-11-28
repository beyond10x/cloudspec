---
format: aep.planning-md/3
id: story:check-known-violations
kind: story
status: implemented
title: cloudspec check --known fails on new and on vanished accepted violations
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T21:45:19Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T21:45:19Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T21:45:19Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:translation`: `cloudspec check --known <file>` holds a list of accepted violations and fails on drift in either direction.

## Context

- A catalogue-translating consumer (request C4, 2026-11-28): it accepts some violations for now and needs the check to fail on a new one and on an accepted one that is gone.

## Acceptance

- `--known <file>` reads a list of `{rule, subject, reason}` (`reason` required, non-empty).
- The check fails (exit 1) on a violation the file does not list, and on a listed entry no longer reported; `check --json` names both kinds separately.
- A listed violation still reported does not fail the run and is reported as known.
- Works with `--batch` (one file per run, entries keyed additionally by the architecture's path) and with `--strict`.
- Tests for each case.
