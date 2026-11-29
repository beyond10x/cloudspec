---
format: aep.planning-md/3
id: story:secret-managed-by
kind: story
status: implemented
title: A secret names the provider that manages it
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T22:04:09Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T22:04:09Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T22:04:09Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A secret that a provider creates and owns is marked with that provider's name, so a console can
hide provider-managed secrets by default and an operator can tell them from secrets a person made.

Found 2026-11-29 by the scheduler consumer: one of its providers creates a Platform secret per
account member; today the scheduler derives "managed" from its own providers file and stores it
nowhere.

## Acceptance

- `secrets.Secret` (blocks/6-platform/secrets.yaml) has an Optional field `managed_by` (a string,
  the provider's name); absent means not managed, the meaning every existing secret keeps.
- `CreateSecret` takes `managed_by` as an Optional input and sets it on the created secret; no
  other command changes it.
- The `Secrets` view has a `managed_by` column.
- `task check:state` stays green: the field is Optional and no invariant is added or removed.
- A scenario creates a secret with `managed_by` and reads it back from the view; a scenario
  without it reads no value.
- Generated reference pages, schemas and goldens move with it; the provider name in tests is made
  up.
