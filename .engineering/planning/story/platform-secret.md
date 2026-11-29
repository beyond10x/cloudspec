---
format: aep.planning-md/3
id: story:platform-secret
kind: story
status: implemented
title: A secret can live in the platform scope
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T10:47:17Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T10:47:17Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T10:47:18Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A secret can live in the platform's scope: the Operator alone creates it, adds its versions and
grants it, and it reaches only the platform's own managed-service parts. A provider's token (a model
credential, a cloud machine account) is such a secret, so no account admin can read or rotate it.

## Acceptance

- `cloud.secrets.SecretScope` gains `Platform`.
- `CreateSecret` with scope Platform by an account actor is refused by name; by the Operator it
  creates the secret. The same for `AddSecretVersion` and every rotate, disable, destroy or revoke
  command on a Platform secret.
- `GrantSecret` of a Platform secret is refused by name unless the Operator grants it, and unless
  the grantee is a platform part (use the model's existing marker of a platform or managed-service
  workload; if there is none, add the smallest one and say so).
- An account-scope secret keeps every current rule; no existing scenario changes its answer.
- Scenarios: each refusal above, and one Operator create, version and grant that succeeds.
- `cloud.providers.Provider.secret` and `cloud.credentials.Member.secret` say in their summary that
  they name a Platform secret.
- docs (the secrets page of the platform layer) say so in one paragraph.
- A rename list is not needed (an added variant).
</content>
</invoke>
