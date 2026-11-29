---
format: aep.planning-md/3
id: story:platform-scope-marker
kind: story
status: implemented
title: The platform scope is marked by a field, not a reserved name
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T11:56:06Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T11:56:06Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T11:56:07Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

The platform's scope and its parts are marked by a field of the model, not by a reserved name, so
the Platform secret rules (story:platform-secret) hold without a naming convention.

## Acceptance

- `cloud.scope.Scope` carries a field that says the scope is the platform's (set only by the
  Operator when the scope is opened; at most one open platform scope, refused by name otherwise).
- `CreateSecret` with scope Platform reads that field instead of the scope name `platform`;
  `GrantSecret` of a Platform secret reads the grantee's scope through the field instead of the
  identity prefix `platform/`.
- Every scenario of story:platform-secret keeps its answer; scenarios added for: opening a second
  platform scope (refused), an account actor marking a scope as the platform's (refused), a grant to
  a part of a scope named `platform` that is not the platform scope (refused).
- `cloud.providers.Provider.secret` says in its summary that it names a Platform secret.
- The OPEN in blocks/6-platform/secrets.yaml about the reserved name is removed; docs/secrets.md
  says how the platform scope is marked.
- A rename list if a field or error is renamed.
