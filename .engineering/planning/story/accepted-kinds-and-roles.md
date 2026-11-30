---
format: aep.planning-md/3
id: story:accepted-kinds-and-roles
kind: story
status: implemented
title: A published list of accepted workload kinds, shapes and roles, per source with refusal names; scope as the target boundary
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
- depends_on: story:translate-in-helm
revision: 6
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T13:30:42Z", actor: "human:operator", revision: 4}
- {from: "proposed", to: "active", at: "2026-11-30T13:30:42Z", actor: "human:operator", revision: 5}
- {from: "active", to: "implemented", at: "2026-11-30T13:30:42Z", actor: "human:operator", revision: 6, decided_on: {"recorded":{"test_result":1}}}
---
## Epic

Decomposes `epic:translation`: the vocabulary cloudspec publishes, the same for every source.

## Context

- One published list: the workload kinds and shapes cloudspec accepts (among them `agent`,
  `story:agent-workload-kind`), the roles a workload may ask for (for example "start jobs in the
  scope"), and per registered inbound translator the source object kinds it maps, with the refusal
  name of each one it does not.
- `scope` (`docs/boundary.md` D1 A) is the target boundary: one deployment's workloads, names and
  state in one scope.
- A tool that writes a source (a Compose file, a chart, a deployment bundle) may read the list to
  refuse early; cloudspec keeps no copy of any tool's list.
- An agenticspec deployment design asked for such a list; it is the format's own and serves every
  source.

## Scope

- `translation/accepts.yaml` (proposed path): workload kinds, shapes, roles, per translator the
  source kinds and refusal names, the format version it belongs to; generated from the format and
  the translators' registrations, never written by hand
- a check in `task check` that the file equals the format and the registrations

## Acceptance

`task check` fails when the accepted list and the format or a translator's registration differ,
and a Helm fixture with a source kind outside the list is refused with the refusal name the list
gives.
