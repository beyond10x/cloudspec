---
format: aep.planning-md/3
id: story:binding-workload-environment
kind: story
status: implemented
title: The binding gives a Kubernetes workload its per-install environment
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T23:11:24Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T23:11:24Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T23:11:24Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

One architecture installs in many places: the values that differ per install (an address, a
region, a feature flag) come from the binding, not from the architecture, for workloads rendered
to Kubernetes as they already do for processes rendered to systemd.

Found 2026-11-29 by a consumer that renders one architecture per install and edits the generated
environment by hand.

## Acceptance

- The binding's `programs.<part>.environment` (today read for processes and snippets on systemd)
  also applies to a `service` or `agent` workload when
  `generate kubernetes` renders them: each variable is an `env[].value` after the variables the
  architecture sets, in name order.
- The rules of `programs` hold for it: a variable the architecture sets as well is refused
  (`program_given_twice`), a name outside `[A-Z_][A-Z0-9_]*` or a value that is no literal string
  is refused (`program_environment_name`); `command` and `environment_files` stay refused for a
  workload rendered to Kubernetes (`program_part_kind`, naming the field).
- `docs/layers/runtimes.md` and `docs/layers/workloads.md` say which target reads which field;
  goldens show one variable from the binding.
