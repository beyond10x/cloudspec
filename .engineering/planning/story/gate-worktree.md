---
format: aep.planning-md/3
id: story:gate-worktree
kind: story
status: implemented
title: Every gate step tests the working tree
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T09:18:34Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T09:18:34Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T09:18:34Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

Every step of `task check` and `task fixtures` tests the working tree, so a unit's local gate fails
on an uncommitted change the same way it fails after the commit.

## Acceptance

- `check-names` lists tracked and untracked paths that exist in the working tree; a name only the
  index holds no longer fails it (a case in `test-names.sh`).
- `test-vendor` vendors the working tree, takes the format of `blocks/system.yaml`, and its `--ref`
  case vendors a commit made from the working tree; an uncommitted change shows in both copies.
- Steps that read commits on purpose (the CI path list against the pull request base, the vendor
  tool's commit mode) are named and left.
