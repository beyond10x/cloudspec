---
format: aep.planning-md/3
id: story:secret-key-follow-ups
kind: story
status: implemented
title: Every record that grants or delivers a secret names its key
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T09:04:19Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T09:04:19Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T09:04:19Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

Every record that grants or delivers a secret names the key it grants, and a secret version is
bounded in the number and total size of its keys, so a runtime and an event reader see which value
went where and no version is larger than a runtime's secret object can hold.

Found 2026-11-30 by the units of story secret-keys-map (merged in e3d24e0), which left four places
that still treat a secret as one value.

## Acceptance

- `cloud.secrets.SecretGranted` carries `key`; scenarios that expect the event state it.
- `cloud.credentials.DeliverMemberSecret` names the key it delivers (the platform form grants the
  key `value`, as `GrantPlatformSecret` does); its refusals mirror the grant's key refusals.
- The submission grants `generate weft` writes carry the key of each grant.
- `AddSecretVersion` refuses a version with more keys than a declared bound and one whose values
  together exceed a declared total size, each by name; the bound and its reason are written beside
  the rule (a runtime's secret object of 1 MiB).
- The state baseline (`task check:state`) moves only if a stored row's reading changes, and the
  summary says so; event fields added are stated as old-event compatible or not.
- `check:spec` passes; format table, `format.json` and `docs/secrets.md` name the new fields.
