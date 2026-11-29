# R-01 review: report reviewer

Verdict: **not fit to send as is.** Every number of `round.json` recomputes exactly from the raw
results, but the round measured a build of uncommitted sources that no longer exists, and four
counts say more than they measure (§ 1). Default action: send `report.md` with the caveats of § 4
added and its commit line changed to "`00cddb2` plus uncommitted changes (build not kept)".

Inputs read: `report.md`, `round.json`, `shots/` (58 files), the 423 raw result files under
`ux/.out/round/results/`, `ux/.out/round/playwright.json`, the operator notes, `rounds/trend.md`,
the task cards, `ux/findings/`, the sources of `ux/core/`, `ux/tests/`, `ux/adapter.ts`. Absent:
a round README (none in `rounds/R-01/`), a last round (R-01 is the first), session recordings (none
recorded this round), questionnaire results (no survey ran, no sessions, no paid levels).

## 1. Are the numbers right and meaningful?

Recomputed from the raw result files (jq over `ux/.out/round/results/*.json`), no difference from
`round.json`:

- units 420 of 420 (42 pages × 5 viewports × 2 themes), 168 at the gating viewports;
  `themeApplied` true in all 420.
- gate 1: 68 fail of 168; gate 2: 164 fail; gate 5: 0 fail; gate 4: 1 fail of 3; 0 waived.
- totals: page_scroll 0, overflow 0, scroll_containers 106 (284 with the allowed ones),
  frame_overflow 86 (of 88 frames), always_visible.misses 164, keyboard.misses 0, axe critical 0,
  serious 0, moderate 18, minor 2, layout shift 0 and 0.
- Playwright: 73 passed (l1-core 24, round-shots 46, l2-layout 1, l3 2), 98 failed (l2-layout 84,
  l2-findings 13, l3 1).
- screen-only: journeys 20 actions / 10 looks / 21 steps, rule-part-block 11/3/12, secret-fields
  5/9/6; actions and steps recount from the traces, looks from the summed `glance`.

What the numbers mean this round:

- **The commit is not what was measured.** At session start the tree held 12 modified and 6
  untracked paths, among them `crates/cloudspec/src/render/embed.{rs,css,js}` and
  `website/src/drawing-frames.ts`. `embed.css` and `embed.rs` were last written 03:49:48 CET, inside
  the run (03:48:12 to 03:53:47 CET, from `playwright.json` `startTime` and `duration`).
  `website/build` was rebuilt at 04:19 CET. Which sources the measured build held is unknown; the
  round cannot be re-run from `00cddb2`.
- **gate 2 (164) is one defect.** Every miss is `sidebar:clipped@bottom`; the sidebar box sits at
  y = −276 or −277 px at the end of all 41 docs pages, in both gating viewports and both themes. The
  4 passing units are `/cloudspec/` × 4, where the sidebar does not apply. At 768x1024 and 390x844
  the 168 misses each are `theme toggle: missing` top and bottom: the toggle sits in the collapsed
  menu at those widths and the adapter (`adapter.ts:28`) gives it no `minWidth`.
- **gate 1 (68 units) has two causes.** 106 of 106 disallowed scroll containers are
  `div.b10x-table-wrap` on the x axis: 30 distinct tables on 15 pages. The other failures are the
  86 frame overflows on 3 pages (`/docs/architectures` 20 frames, `/` journeys,
  `/docs/getting-started` minimal). No scroll container was found inside any frame at a gating
  viewport (0 of the 30 in-frame containers; all 30 are table wraps at 390x844). The nesting a
  reader meets at desktop sizes is the frame itself, counted in `layout.frame_overflow`, not in
  `layout.scroll_containers`.
- **gate 5 checked 84 units, not 168.** axe runs only at the first gating viewport
  (`tests/l2-layout.spec.ts:123`); the 84 units at 1280x800 pass with no check. The keyboard walk ran
  on 4 pages. axe leaves out the 20 frames of `/docs/architectures` (`adapter.ts:41`).
- **gate 4 journeys: the stated reason is wrong and the cap was overrun.** The reason says "not at
  /cloudspec/docs/architectures after 20 actions"; the bot was on that path in 18 of its 20 steps
  and missed the hash `#journeys`. `maxActions` is 15 (`adapter.ts:52`); the bot took 20, so the
  trend's 36 screen-only actions hold 5 past the cap.
- **gate 4 rule-part-block passed on its last allowed scroll.** The truth text appeared on the 8th
  PageDown; `maxScrolls` is 8. One more table row before `part_block_removed` turns it red.
- **L2 page tests cannot show a gate-1 fix yet.** 84 of 84 page tests fail; gate 2 alone fails
  every docs page, so a gate-1 fix turns only the 2 tests of `/` green and leaves 82 red.
- Ratchet and trend: no `baseline.json`, no last round; the trend has one row.

## 2. Findings the report misses

At the time the report was written, `ux/findings/` held UXF-001 to UXF-005, all about the drawings.

- No finding covered the 106 table scroll boxes on 15 pages (gate 1, `layout.scroll_containers`).
  UXF-001 names table panes inside the frames, which this round did not measure scrolling at
  1440x900 or 1280x800.
- No finding covered the 164 gate-2 misses (one cause, § 1).
- The gallery `/docs/architectures` has no table of contents at 1440x900 or 1280x800
  (`shots/key-docs-architectures-1440x900-light-1.png`,
  `shots/fail-page-docs-architectures-1280x800-dark.jpg`); the reference pages have one
  (`shots/fail-page-docs-blocks-6-platform-1280x800-light.jpg`). Journeys is the 9th of 20 drawings,
  past what 8 PageDowns reach. Frames sized to their content (UXF-002) put it lower: the 8 drawings
  above it are 774 to 5107 px tall inside, 14 082 px in sum at 1440x900.
- The journeys drawing is on the task's start page: `/cloudspec/` embeds it (frame 720 px, document
  1891 px at 1440x900). The bot left by the navbar link on its first action; the truth counts only
  the gallery.
- The bot clicked the heading's own anchor link "Direct link to Rules of the check" on the page it
  was on: one action and one look that a reader would not spend.
- axe rules behind the ungated counts: `landmark-unique` (18 nodes: `/`, getting-started,
  blocks/2, 4, 5, 6, platform-ports) and `empty-table-header` (2 nodes, boundary).
- UXF-001's evidence line cites failure kind "gate1 scroll-y"; `round.json` has no such kind. The
  evidence screenshot `shots/before-architectures-1440x900-{light,dark}.png` of UXF-001 to UXF-005
  is not in `shots/`.

## 3. Tool defects

- **T1** `ux/core/round.ts:141`: the commit comes from `git rev-parse` alone; a dirty tree is not
  recorded and the build is not kept. Input: this round (§ 1, first bullet).
- **T2** `ux/core/screen-only.ts:193-232`: the scroll loop does not check `maxActions`, so a task
  can run up to `maxScrolls` + 1 actions past the cap. Input:
  `ux/.out/round/results/task-journeys-drawing.json`, 20 actions with `maxActions` 15.
- **T3** `ux/core/screen-only.ts:262`: the reason "not at <path>" is written when the path matches
  and the hash or text does not. Input: the same file, 18 of 20 steps on the truth's path.
- **T4** `ux/core/screen-only.ts:190-191`: a link to a hash of the current page (a heading's anchor)
  stays a candidate. Input: `task-rule-part-block.json`, step 3.
- **T5** `ux/core/round.ts:44-47`: the "widest" column takes the largest container, the allowed ones
  included, so all 41 rows show the navigation menu (y axis) and none names a failing table. Input:
  `report.md` § Scroll containers.
- **T6** `ux/tests/l2-layout.spec.ts:131-136`: the failure shot is taken at the top of the page;
  the failing table or frame and the page-end state of gate 2 are not in it. Input:
  `shots/fail-page-docs-blocks-6-platform-1280x800-light.jpg` shows no table.
- **T7** `ux/core/results.ts:127-130` with `ux/tests/l2-layout.spec.ts:123`: gate 5 counts every
  gating unit as checked; axe ran on half of them. Input: `round.json` gate5 checked 168.
- **T8** `ux/core/layout.ts:182-184`: `frameOverflows` compares the document with the frame's border
  box; a document up to the border's width (2 px here) taller than the content box passes while it
  scrolls. Input: workload-scratch-host at 1440x900, document 718 in a 720 px frame with 1 px borders
  (passes at an exact fit).
- **T9** `ux/tests/round-shots.spec.ts:13-27`: contact sheets are the first screen, frames not
  loaded; no sheet shows a drawing (`shots/sheet-page-home.jpg`). Its comment says 0.75 s; the
  adapter's `settleMs` is 250 (`adapter.ts:53`). Key shots cover 1440x900 only.
- **T10** `ux/core/layout.ts:76`: a failure key holds the first 40 characters of the element's text,
  so a waiver for a table breaks when the table's text changes.
- **T11** `ux/core/round.ts:148`: the rotating card is picked by round number from a list of one;
  it never rotates.

## 4. Caveats to send with the round

- No sessions were recorded and no survey ran: no recordings, no questionnaire results, no paid
  levels; L4 and L5 not run.
- First round: no baseline, no last round to compare with.
- The measured build is `00cddb2` plus uncommitted changes, some written during the run; that
  build was replaced at 04:19 CET.
- gate 2's 164 is one cause; gate 5's 168 is 84 axe checks; gate 4's journeys reason is wrong and
  its 20 actions exceed the cap of 15.
- Gate 1 at desktop sizes is the frames (86) and the wide tables (106), with no scroll box found
  inside a frame.
- During this review `ux/findings/` gained UXF-006 to UXF-008 (not written by this reviewer; read
  as records of the findings dir). UXF-007 says 27 pages; the raw results show 15 pages, 30 distinct
  tables.

## 5. Decision

No decision this round: the round dir holds the measurements of one version only.

Decision: no view, the round dir holds measurements of one version and no A/B pair.
