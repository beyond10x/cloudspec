---
format: aep.planning-md/3
id: story:secrets-refined
kind: story
status: implemented
title: Secrets are modelled end to end
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T02:26:59Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T02:26:59Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T02:26:59Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

Secrets are modelled end to end: their whole life in the `secrets` block, the rules an
architecture's secret references must meet, and delivery by every target that can deliver them.

## Acceptance

- Every `# OPEN:` in `blocks/6-platform/secrets.yaml` is either closed with a declared rule and a
  scenario, or kept with a written reason why the owner must decide it:
  - secret names: allowed characters and length; value size and binary values;
  - delivery targets: admitted file paths and variable names;
  - delete a secret and destroy its values in the backend; a compromised secret;
  - rotation: a new version, the grants that follow `latest`, a deadline after which the old
    version is disabled;
  - retiring and replacing a backend; moving values between backends;
  - whether grants are written by a deployer or derived from a formation revision;
  - whether `latest` skips a disabled newest version;
  - a secret created without a backend named.
- Each new command has a scenario for every outcome. The layer check stays green.
- The architecture check refuses a secret reference that breaks the declared name rule, and a
  `secret_files` path outside the admitted paths, each by a named rule with one broken example.
- `generate systemd` delivers secrets (systemd credentials, `LoadCredential=` or
  `SetCredential=`-free, no value written into a unit) and serves the `secret-store` port, or the
  story says why it cannot.
- One documentation page, `docs/secrets.md`, describes the life of a secret and how an architecture
  uses one, linked from the existing pages.
