---
format: aep.planning-md/3
id: story:rule-rows-by-anchor
kind: story
status: implemented
title: Every rule row of the CLI reference is reached by its anchor
relations:
- serves: vision:cloudspec
revision: 4
transitions:
- {from: "draft", to: "proposed", at: "2026-11-29T15:27:37Z", actor: "human:operator", revision: 2}
- {from: "proposed", to: "active", at: "2026-11-29T16:06:13Z", actor: "human:operator", revision: 3}
- {from: "active", to: "implemented", at: "2026-11-29T16:06:13Z", actor: "human:operator", revision: 4, decided_on: {"recorded":{"test_result":1}}}
---
## Outcome

A reader, and the screen-only UI bot, reach any rule's row on the CLI reference in a fixed number of
actions however many rules the table holds, so adding a rule no longer makes the UI ratchet worse.

Found 2026-11-29: four rules added by the measured-snapshots unit and two by the translate-fail-on
unit each moved `part_block_removed` one PageDown further; the worse values were accepted with
decision `rules-table-growth-2026-11-29` until this lands.

## Acceptance

- Every rule row on `docs/cli.md` has a stable anchor (`#rule-<id>`), and the page's contents link
  each rule family; a check message that names a rule links its anchor.
- The screen-only bot's scenario for a rule follows the visible link or anchor; its actions and steps
  do not change when a rule is added (a test adds a dummy rule row to a copy of the page and shows
  the counts unchanged).
- The ratchet values improve, are taken into the baseline in the same merge, and the decision id
  `rules-table-growth-2026-11-29` is removed from the values it covered.
- The test that requires one row per rule in order still holds.
