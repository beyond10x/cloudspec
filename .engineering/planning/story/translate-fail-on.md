---
format: aep.planning-md/3
id: story:translate-fail-on
kind: story
status: implemented
title: Translate exits 3 on the refusals its owner asked to be strict about
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T15:27:37Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T15:27:38Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T15:27:38Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A gate can fail on the refusals its owner asked to be strict about, without parsing the coverage:
translate gives them an exit code apart from the refusals every run has.

Found 2026-11-29 by an SRE consumer (gap N28): a `pool_undeclared` refusal under `--strict-pools`
exits 1, the same as the `foreign` refusals every one of its runs has, so translate and check still
pass in its gate when one selector names an undeclared pool.

## Acceptance

- `translate kubernetes --fail-on <rule>` (repeatable) exits 3 when any refusal of the run has one
  of the named rules, after writing what it writes today; `--strict-pools` implies
  `--fail-on pool_undeclared`.
- Without `--fail-on` and `--strict-pools` the exit codes are unchanged; exit 3 wins over exit 1.
- A `--fail-on` naming a rule that translate never emits is refused before the run (exit 2) with
  the list of rules it can emit.
- Tests: an undeclared selector under `--strict-pools` exits 3; the same input with only `foreign`
  refusals exits 1; the docs state the exit codes in one table.
