---
format: aep.planning-md/3
id: story:member-secret-grants
kind: story
status: implemented
title: The platform grants each pool member's Platform secret to the pool's part
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T14:26:08Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T14:26:08Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T14:26:08Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A provider's credential members reach the part that uses them without a secret in a binding: the
secret of each Active member of the credential pool is granted to the parts that play the pool and
the gateway, by the platform, as members come and go.

Found 2026-11-29 by the runtime team: grants come only from an architecture part and a binding may
not carry a secret, so the members a provider contributes (one secret each) can no longer be
granted to the gateway once the pool routes by `provider_id`.

## Acceptance

- `cloud.credentials` and `cloud.secrets`: when a member is Active and its secret (a Platform
  secret) has no grant to the part that holds the pool's sessions, a level step of component
  `credential-pool` grants it (GrantSecret by the platform, mode EnvVar or File as the part takes,
  target derived from the member id); when the member is Retired or Rejected for good, the grant
  is revoked. Scenarios for add, retire, a member of a provider not Ready, and a secret that is not
  Platform (refused by name).
- Where ESS cannot read across the two domains in one guard, an OPEN names the gap and the step is
  written as far as ESS allows.
- `generate weft` writes no grant for a member (the runtime's platform does it); the docs (services
  § the pool, secrets) say who grants a member's secret and when.
- The step refusal record covers the new level step.
