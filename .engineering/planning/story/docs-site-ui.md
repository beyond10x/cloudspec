---
format: aep.planning-md/3
id: story:docs-site-ui
kind: story
status: implemented
title: The documentation site scrolls only as a page
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T06:03:46Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T06:03:46Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T06:03:46Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

The documentation site scrolls only as a page: no nested scroll box around a drawing, a table, the
sidebar or the table of contents; drawings take the full column width; paddings follow one spacing
scale. A UI check on every site change keeps it that way.

## Acceptance

- `ux/` holds the UI iteration loop's core, the site's adapter, scenarios, findings `UXF-nnn`, rounds
  and `ux/baseline.json`; `task check:ui` runs layout, always-visible, axe, keyboard and the
  screen-only user within the 120 s step budget, then the ratchet.
- Gate 1 (no element scrolls except code blocks) and gate 2 (always-visible parts reachable) report
  0 failures over every docs page at 1440x900 and 1280x800 in both themes;
  `layout.scroll_containers_allowed` is 0.
- Every closed S1/S2 finding has a regression asset that failed before its fix.
- The documentation-site workflow runs the UI check after the build on a site change.
