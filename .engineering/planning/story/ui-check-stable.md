---
format: aep.planning-md/3
id: story:ui-check-stable
kind: story
status: implemented
title: The docs site UI check gives the same answer on every run
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T11:56:06Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T11:56:06Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T11:56:07Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

The docs site UI check gives the same answer on every run of the same build, and the "Secrets"
link on the building blocks page opens with its heading in view.

## Acceptance

- UXF-009 on `/docs/blocks` (the label "Workloads" names both a sidebar group linking to
  `layers/workloads` and links in the page to `blocks/5-workloads`) fails or passes the same way on
  every run: the cause of the timing dependence is found and fixed (a label that names one target,
  or a check that waits for the state it reads), with a finding record and its regression asset.
- The "Secrets" link on `/docs/blocks` lands with `#secrets` inside the viewport at 1440x900 (it
  landed scrolled past it); a Playwright assertion pins it.
- `task check:ui` passes three runs in a row on the same build; the step stays under 120 s; the
  ratchet is not worse.
