---
format: aep.planning-md/3
id: story:ess-files-no-symlinks
kind: story
status: implemented
title: An ess_system's system files reach the runtime as plain files, not symlinks
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T19:36:51Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T19:36:51Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T19:36:52Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

The runtime of an `ess_system` part sees its system files as plain files, not symlinks, when they
come from ConfigMaps, so a runtime that refuses a symlinked input starts.

Found 2026-11-29 by the enterprise-planning consumer on a real pod run: a ConfigMap or projected
volume is mounted as a directory of symlinks into `..data/`, and its runtime refused the system
("lists system.yaml, which passes a symlink") and crash-looped; mounting each file with its own
`subPath` fixed it.

## Acceptance

- In the directory form, every system file is mounted on its own `volumeMount` with `subPath` at
  its path under the system directory; no mount of the whole volume remains.
- The coverage report says that a `subPath` mount does not follow a ConfigMap update, and that the
  digest in each ConfigMap's name rolls the pods when the files change.
- The `ess-directory` golden manifests show one mount per file; the artifact form is unchanged.
- A test fails when a system file is reachable only through the volume's root mount.
