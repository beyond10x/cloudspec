---
format: aep.planning-md/3
id: story:translate-secret-names
kind: story
status: implemented
title: translate kubernetes writes Secret names that are DNS subdomains
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T11:56:07Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T11:56:07Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T11:56:07Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

`cloudspec translate kubernetes` writes an architecture for a cluster whose Secret names are DNS
subdomains (dots, up to 253 characters): each such name is written as a valid secret name with a
recorded loss, and one refused object never drops the whole architecture.

## Acceptance

- A Secret name that is not an RFC 1123 label (it has a dot, or is over 63 characters) is written
  under a derived label: dots become `-`, and a name still over 63 characters is cut to 54
  characters plus `-` and the first 8 hex digits of the SHA-256 of the original name. The same
  input gives the same label every time; two originals that would give one label are refused by
  name (`secret_name_collision`) and both are listed.
- Every derived name is a loss entry of the translation (kind, object, the original name, the label
  written), and every reference to the secret in the architecture (env, volume, binding) uses the
  label.
- `cloud.secrets.SecretName` stays an RFC 1123 label; the check's `secret_name_form` rule is
  unchanged.
- When the translation holds refused objects, the architecture of the rest is still written with
  the refusals listed (the rule "a refused object no longer stops the run"); only a result the check
  refuses as a whole writes nothing, and that case is named in the output.
- Tests: a fixture with a dotted name, a 90-character name and a colliding pair, red first; golden
  outputs. Fixture names are generic (`app.yaml-web-config`, `service-a-database-user-...`), no
  product or vendor name.
- docs (the translation layer, the Kubernetes source) say how a Secret name is mapped.
