# R-02 review: report reviewer

Verdict: **not fit to send as is.** Every number in `round.json` and `report.md` matches the raw
result files exactly. Three things in the report are wrong or misleading. The commit line
"`de0c10b + 3 changed files`" implies the measured build differs from `de0c10b`; by the file times,
the build was made from `de0c10b`. The ratchet's "green" is true by construction, because the
baseline was recorded from these sources. And the measured-only table lists 164 gate-1 failures at
768x1024 and 390x844 without saying they are failures. Those failures come from a closed menu
drawer that the reader never sees (T2). Default action: send `report.md` unchanged with the caveats
of § 4 added; the first caveat corrects the commit line.

Inputs read: `report.md`, `round.json`, `shots/` (42 contact sheets, 8 key shots), the 423 raw
result files under `ux/.out/round/results/`, `ux/.out/round/playwright.json`, the operator notes,
`rounds/trend.md`, the last round's `report.md`, `review-report.md` and `triage.md`, the task cards,
`ux/findings/` UXF-001 to UXF-011, `ux/baseline.json`, the sources of `ux/core/`, `ux/tests/`,
`ux/cli.ts`, `ux/adapter.ts`, `website/src/drawing-frames.ts`,
`crates/cloudspec/src/render/embed.css`, and the CSS of `website/build`. Not available: a round
README (none in `rounds/R-02/`), session recordings (none were recorded this round), questionnaire
results (no survey ran, no sessions, no paid levels). L4 and L5 were not run.

## 1. Are the numbers right and meaningful?

I recomputed these from the raw result files with jq over `ux/.out/round/results/*.json`. None
differs from `round.json`:

- Units: 420 of 420 (42 pages × 5 viewports × 2 themes), 168 at the gating viewports.
  `themeApplied` is true in all 420.
- Gates: gate 1 fails 0 of 168, gate 2 fails 0 of 168, gate 4 fails 0 of 3. Gate 5 fails 0 of 84,
  and 84 is the number of units where axe ran (`axeRan` true in 84). The keyboard walk ran on 4
  units, all at 1440x900 light, with 0 misses.
- Totals at the gating viewports: page_scroll 0, overflow 0, disallowed scroll containers 0,
  frames 88 with 0 overflowing, clipped 0, axe critical 0, serious 0, moderate 4, minor 2. Layout
  shift was 0 at load and 0 after ready. There were 178 scroll containers in total, all allowed.
- Always-visible statuses at the gating viewports: the only statuses other than `ok` are 8 `n/a`
  (the sidebar on `/cloudspec/`), and the count excludes `n/a`, so misses are 0.
- Playwright: 193 passed. By file: l1-core 28, l2-findings 31, l2-layout 85, l3 3,
  round-shots 46. That is 59 for L1 plus l2-findings, as the report says.
- Screen-only user, recounted from the traces: journeys 2 actions, 3 looks, 3 steps; rule-part-block
  7/2/8; secret-fields 5/9/6. Actions match the trace length and looks match the summed `glance`.
  The trend's 14 actions and 14 looks are these sums.
- Measured-only viewports: 1024x768 has 92 scroll containers, all allowed. 768x1024 and 390x844
  have 82 each, all disallowed (see the gate-1 bullet below).

What the numbers mean this round:

- **The build is `de0c10b`; the "+ 3 changed files" is not about the site.** These are inferred
  from file times (CET), not proven:
  - every file of `website/build` was written 04:39:26–27;
  - the commit was at 04:38:39;
  - the last write of a site source was `crates/cloudspec/src/render/embed.rs` at 04:32:12;
  - the run started at 04:39:33 (`playwright.json` `startTime`) and lasted 124.6 s.

  The round tool that wrote the line (the committed `ux/core/round.ts`) counted every line of
  `git status --porcelain` and kept no names, so which 3 files were counted is unknown. One was
  `ux/rounds/R-02/`, because the key shots were already in it. `ux/core/round.ts` and
  `ux/tests/l1-core.spec.ts` are modified now (last written 04:42:49 and 04:42:39). If they were
  already modified during the run, they are the other two; that is a guess. The run itself used the
  committed `l1-core.spec.ts`: it ran 28 tests, and the file now holds 29.
- **The ratchet's "green" is true by construction.** `baseline.json` was committed at 04:38:39 from
  a check run on the same sources. Its values equal R-02's in all 45 scenarios, with 0 differences.
  So "no improvement untaken" only shows that the run did not change any value. What this does show
  is that two runs on one build gave identical values, the screen-only traces included.
- **The "last round" column compares against a different build.** R-01 measured `00cddb2` plus
  uncommitted changes (R-01 review § 1). The drops (gate 1 from 68 to 0, gate 2 from 164 to 0,
  axe moderate from 18 to 4, allowed scroll boxes from 284 to 178) compare against that build, not
  against `00cddb2`.
- **`layout.scroll_containers` 0 does not mean "no nested scroll box".** The adapter allows the
  docs sidebar and the table of contents to scroll (`adapter.ts`, `scrollContainersAllowed`):
  - the sidebar scrolls in 164 of the 164 docs units at the gating viewports, with 2.0 to 2.9 times
    its height in links;
  - the table of contents scrolls in 14 more units;
  - 150 units have 1 inner scroll box, 14 have 2, and 4 (`/cloudspec/`) have none.

  The owner's verdict was about nested scroll boxes. The remaining ones are these two columns,
  whose structure is UXF-011 (deferred).
- **The 164 failures at 768x1024 and 390x844 are not what a reader sees.** Each is
  `div.theme-layout-navbar-sidebar-panel.menu`, 82 per viewport, one in every docs unit, with key
  `gate1|…|scroll-y:…`. This is the mobile menu drawer, and it is closed in every unit. The
  built CSS gives a closed `.navbar-sidebar` `visibility:hidden` and `translate(-100%)`
  (`website/build/assets/css/styles.*.css`), and the scan does not skip hidden elements (T2). The
  report shows them only as "scroll containers 82", which reads as allowed boxes. If these
  viewports ever gate, every docs page fails gate 1 on them.
- **The always-visible check at 768x1024 and 390x844 covers the navbar alone.** The theme toggle
  and the sidebar are `n/a` in 336 of the 504 checks at each of these viewports (`minWidth` 997).
  "0 misses" there covers 1 of the 3 items.
- **Gate 1 cannot see a frame that is too tall** (T3). In all 220 frames, the document height
  equals the frame height exactly, at every viewport. The frame takes the height the drawing posts
  (`website/src/drawing-frames.ts:15`), and `scrollHeight` is never less than the frame's own
  height. So the check passes a frame with empty space below its drawing.
- **Gate 4 rule-part-block now has a margin.** The truth text appears after 5 PageDowns, where
  `maxScrolls` is 8; in R-01 it took 8. The bot now goes in through the table-of-contents link
  "Rules of the check".
- **Gate 5:** axe ran at 1440x900 only (84 units). The 84 units at 1280x800 had no axe check and
  are no longer counted as checked; the T7 fix of R-01 holds.

## 2. Findings the report misses

These are compared with `ux/findings/` as it was when the round ended (UXF-001 to UXF-011).

- **In the dark theme, every drawing sits in a box of its own colour.** Pixel samples of
  `shots/key-docs-architectures-1440x900-dark-2.png`:
  - the page is rgb(16,26,27);
  - inside the frame, between the cards, it is rgb(18,18,18);
  - the box edge runs x 316 to 1423 and starts at y 242, covering the frame from its "2 nodes /
    0 edges" row down;
  - `-dark-1.png` shows the same at y 785;
  - in the light shots, inside and outside the frame are both rgb(246,248,245).

  This is a box inside the page, in dark only. The UXF-003 test checks the frame's border,
  padding and shadow in light only (`tests/l2-findings.spec.ts:12` opens in light by default), and
  no metric reads the colour, so nothing catches it. The cause is unknown; `embed.css:9` sets
  `background: transparent`.
- **The secret-fields task still spends 2 of its 5 actions on the UXF-009 detour.** The bot follows
  the sidebar link "6. Platform" to `/cloudspec/docs/layers/platform` (the format page), then
  "Building blocks" back. The sidebar has two links labelled "6. Platform", one per page. The count
  is 5/9/6, the same as R-01. The report lists the path without saying it is UXF-009.
- **No shot shows a drawing on `/cloudspec/` or `/cloudspec/docs/getting-started`, or any gallery
  drawing other than cluster-api.** The contact sheets are first screens. Waiting for the frames
  (the T9 fix of R-01) does not bring drawings into them; `shots/sheet-page-home.jpg` and
  `sheet-page-docs-getting-started.jpg` show none. The key shots are taken at 1440x900 only.
- **The axe rules behind the ungated counts are not named.** They are:
  - `landmark-unique` on `/cloudspec/` (`#b10x-product-main`) and on getting-started (`main`), 2
    nodes each;
  - `empty-table-header` on `/cloudspec/docs/boundary`, 2 nodes, the first `th` of the table at
    `.b10x-table-wrap:nth-child(9)`.

  These are the same rules as in R-01; `landmark-unique` is down from 7 pages to 2.
- The "Worst moments" section and the "Failures by kind" table are empty, with no word that
  there was nothing to list (T4).

## 3. Tool defects

- **T1** `ux/core/round.ts`, the committed version (`git show HEAD:ux/core/round.ts`): the commit
  line counts every porcelain line, the round's own dir included, and keeps no file names. Input:
  this round, "+ 3 changed files". There is an uncommitted fix (`changedFiles`, written 04:42), and
  it has a defect of its own. `git()` returns `.trim()`ed output (`round.ts:129`), which removes the
  leading space of the first porcelain line. A first line such as ` M ux/rounds/trend.md` then
  becomes `M ux/rounds/trend.md`, its `slice(3)` is `x/rounds/trend.md`, and the line is counted.
  The new L1 test passes the porcelain text directly and never goes through `git()`, so it cannot
  see this.
- **T2** `ux/core/layout.ts:87`: the scan skips `display:none` and zero-size elements but not
  `visibility:hidden` ones. Input: `page-*__390x844__*.json` and `page-*__768x1024__*.json`,
  164 failures, all on the closed drawer `div.theme-layout-navbar-sidebar-panel.menu`.
- **T3** `ux/core/layout.ts:184` (`frameOverflows`) and `tests/l2-findings.spec.ts:60-61`
  (UXF-002): both compare the frame with `documentElement.scrollHeight`, which is never less than
  the frame's own height. A frame taller than its drawing passes. Input: all 220 frames, with
  `docHeight` equal to `height` in every one.
- **T4** `ux/core/round.ts:269-270` and `:300-303`: an empty "Failures by kind" prints a table
  header with no rows, and an empty "Worst moments" prints a bare heading. Input: `report.md`
  lines 24-27 and 111-112.
- **T5** `ux/core/round.ts:287`: the "path" column lists the clicks only, so scrolls are dropped.
  rule-part-block shows "Commands → Rules of the check" for 7 actions, 5 of which are PageDown.
  Input: `report.md` line 54.
- **T6** `tests/round-shots.spec.ts:22-25`: a contact sheet is the first screen at each gating
  viewport. On the 3 pages with drawings, no drawing is in the first screen at 1280x800, and on 2 of
  them none is in the first screen at 1440x900. Input: `shots/sheet-page-home.jpg`,
  `shots/sheet-page-docs-getting-started.jpg`.

R-01 defects that are still not fixed, as R-01's `triage.md` records: R-01's T6 (the failure shot
shows the top of the page; no failure this round), R-01's T10 (the failure key holds the first 40
characters of the element's text) and R-01's T11 (a rotating list of one card).

## 4. Caveats to send with the round

- The measured build is `de0c10b`, inferred from file times (§ 1). The "+ 3 changed files" in the
  report and in `trend.md` comes from the round's own dir and up to two `ux/` tool files, not from
  site sources.
- No sessions were recorded and no survey ran: there are no recordings, no questionnaire results
  and no paid levels. L4 and L5 were not run. Heuristics that need people are judged from the
  screen-only user's traces only.
- The ratchet's "green" is by construction: the baseline was recorded from this build, and all 45
  scenarios are equal.
- Gate 1's 0 counts disallowed scroll boxes only. The docs sidebar still scrolls on every docs page
  at the gating viewports (2.0 to 2.9 times its height), and the table of contents scrolls on 14
  units more.
- The 164 failures at 768x1024 and 390x844 are a closed drawer the reader does not see (T2). They
  are not gated.
- Drawings in the dark theme sit in an rgb(18,18,18) box on an rgb(16,26,27) page (§ 2). No gate
  or test checks this.
- The "last round" column compares against R-01's build, which was `00cddb2` plus uncommitted
  changes.
- The heuristic reviewer added UXF-012 and UXF-013 during this review. This reviewer did not read
  them.

## 5. Decision

No decision this round: the round dir holds measurements of one version only.

Decision: no view, the round dir holds measurements of one version and no A/B pair.
