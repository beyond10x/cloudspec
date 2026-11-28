---
format: aep.planning-md/3
id: story:accepted-kinds-and-roles
kind: story
status: draft
title: A published list of accepted unit kinds and roles with refusal names, scope as the target boundary (C4)
relations:
- decomposes: epic:translation
- serves: vision:cloudspec
- depends_on: story:translate-in-agenticspec
revision: 1
---
## Epic

Decomposes `epic:translation`; agenticspec request C4 (agenticspec `design/deployment.md`, branch
`design/ingress` at `a47e0c9`, § Requests to cloudspec; K16: agenticspec keeps a copy,
`bundles/cloudspec-accepts.yaml`).

## Context

- C4: a published list of the unit kinds and roles cloudspec's translator accepts, with the refusal
  name of each one it does not, and `scope` (`docs/boundary.md` D1 A) as the target boundary: one
  deployment's units, names and state in one scope.
- agenticspec's admission refuses a bundle with a kind or role outside the list (`unit_not_hosted`,
  K14, K16).

## Scope

- `translation/accepts.yaml` (proposed path): unit kinds, roles, refusal names, the format version
  it belongs to; generated from the translator's registration, never written by hand
- a check in `task check` that the file equals the translator's registration

## Acceptance

`task check` fails when the accepted list and the translator's registration differ, and a fixture
bundle with a unit kind outside the list is refused with the refusal name the list gives.
