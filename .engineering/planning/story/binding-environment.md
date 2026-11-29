---
format: aep.planning-md/3
id: story:binding-environment
kind: story
status: implemented
title: A binding gives a process part plain environment values
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T05:43:59Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T05:43:59Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T05:43:59Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A binding gives a process part plain environment values beside its command, so a runtime starts a
program without writing an environment file of its own.

## Acceptance

- The binding's `programs.<part>` gains `environment: {<NAME>: <string>}`. A name follows the POSIX
  form (`[A-Z_][A-Z0-9_]*`); a value is a literal string.
- `check --binding` refuses by name: `program_environment_name` (a name outside the form),
  `program_given_twice` covers a name the architecture already sets; each with a broken example, a
  row in the rule table and in `kpis/catalogue.yaml`.
- `generate weft --binding` maps it to the process environment (coverage `source: binding`);
  `generate systemd --binding` writes `Environment=` lines.
- The fixture binding of the gateway's host variant gives `local-models` its environment through the
  map; the golden is regenerated and stays exit 0, 0 refused.
- The hosts page says a secret never goes in this map: secrets reach a process through the
  secret-store port or an environment file.
