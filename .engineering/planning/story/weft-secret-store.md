---
format: aep.planning-md/3
id: story:weft-secret-store
kind: story
status: implemented
title: generate weft serves the secret store
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T11:56:06Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T11:56:06Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T11:56:07Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

`generate weft` serves the runtime port `secret-store`: a part's environment variable that names a
secret maps to a secret grant in the submission (the secret by its name, the variable as the grant
target, delivered through a file of its own), where it was refused as `weft_secret_unsupported`.

## Acceptance

- `targets.weft` in `crates/cloudspec/format/ports.yaml` lists `secret-store`.
- A variable `{secret: <name>, key?: <key>}` on a part maps to a grant: the secret name (an RFC 1123
  label, refused by name otherwise), the variable name as the target, delivery mode EnvVar, read
  after the part's environment files (story:delivery-file); coverage says where it went.
- A secret name that is not a label is refused by name with a broken example; `weft_secret_unsupported`
  is gone, and the rename or removal is recorded where the repository records refusals.
- A golden submission under `fixtures/weft/` for `architectures/model-gateway-host.yaml` (or a copy
  with a member's credential as a secret variable) maps the variable and refuses nothing for it.
- docs/layers/translation.md § 11 and the runtime ports page say so.
