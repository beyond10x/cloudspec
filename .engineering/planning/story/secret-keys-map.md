---
format: aep.planning-md/3
id: story:secret-keys-map
kind: story
status: implemented
title: A secret holds the keys an architecture names
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-30T07:37:35Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-30T07:37:35Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-30T07:37:35Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A secret of the secrets block holds the keys an architecture names: a version's value is a map
from key to text, and a grant names one key, so one rotation changes the keys that belong
together (a certificate and its private key) at once, and a runtime that grants one value to one
variable serves a secret with several keys.

Decided 2026-11-30 (the open owner question of `blocks/6-platform/secrets.yaml`, option B), needed
by weft's container runtime for `weft_secret_keys_unsupported`.

## Acceptance

- `cloud.secrets`: a version's value is a map from `SecretKey` to `SecretValue` with at least one
  entry; AddSecretVersion refuses an empty map, a key outside the key form and a value outside the
  value form by name; the size rule applies per value.
- A grant names the secret and one key; granting a key the latest version lacks is refused by name.
- The OPEN comment is replaced by the rule and its reason; the state baseline moves in the same
  change (`task check:state`), with the stored-row reading said in the summary.
- Scenarios cover a version with two keys, a grant of each key, and each refusal; `check:spec`
  passes.
- The format table, `format.json` (`task format`), the reference page and the coverage notes of
  the generators that name `weft_secret_keys_unsupported` say what the runtime must serve: one
  key granted to one variable or file.
