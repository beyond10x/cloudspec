---
format: aep.planning-md/3
id: story:delivery-file
kind: story
status: implemented
title: A secret delivered as a variable to a host program has a file of its own
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T10:47:18Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T10:47:18Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T10:47:18Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

The design says which file a secret delivered as an environment variable to a host program goes
into: a file of its own, read after the program's `environment_files`, so a delivered value wins
over a value of the same name in those files.

## Acceptance

- docs/layers/hosts.md (the `environment_files` row and the programs section) and the secrets
  block's delivery comment say: an EnvVar delivery to a host program is written by the runtime to a
  file of its own, mode 0600, read after every entry of `environment_files`, and removed when the
  process ends; the binding names no path for it.
- `generate weft` (or the translation layer doc, § 11) says the same where it maps a program's
  environment files, so a runtime reading the submission knows the order.
- If the model holds the order anywhere (an entity field, a view), a test pins it; otherwise the
  doc text is the deliverable and the check-links and site build stay green.
</content>
</invoke>
