---
format: aep.planning-md/3
id: story:site-serve-install
kind: story
status: implemented
title: task site:serve installs the site packages when they are missing
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-28T22:26:45Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-28T22:26:46Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-28T22:26:46Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

`task site:serve` serves the built site even when `task site` ran on a remote build server that
returned `website/build` but not `website/node_modules`.

## Acceptance

- With no `website/node_modules`, `task site:serve` runs `npm ci` first, then serves; before the
  change it failed with `docusaurus: command not found` (exit 127).
- With `website/node_modules` present, it serves without installing.
