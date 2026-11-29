# R-03 review: report reviewer

Verdict: **fit to send**, with the caveats of § 4. Every number of `report.md` and `round.json`
matches the raw result files. The report leaves out one fact that changes how it reads: every
measured value of R-03 is equal to R-02's, so none of the four R-02 changes moved a ratchet value
or a screen-only count; only the `l2-findings.spec.ts` assets show them. Default action: send
`report.md` unchanged with § 4 added.

Inputs read: `report.md`, `round.json`, `shots/` (42 contact sheets, 8 key shots, 5 of them
viewed), the 423 raw result files under `ux/.out/round/results/`, `ux/.out/round/playwright.json`,
the operator notes, `rounds/trend.md`, R-02's `report.md`, `review-report.md`, `triage.md` and
`round.json`, the card `scenarios/task-secret-fields/`, `findings/UXF-009.md` and `UXF-012.md`,
the sources `ux/core/round.ts`, `results.ts`, `layout.ts`, `screen-only.ts`, `ux/cli.ts`,
`ux/adapter.ts`, `ux/tests/l2-findings.spec.ts`, `ux/tests/round-shots.spec.ts`,
`website/src/table-fit.ts`, `website/src/drawing-frames.ts`,
`crates/cloudspec/src/render/embed.css`, `website/generated/blocks/index.md`. Not available: a
round README (none in `rounds/R-03/`), session recordings (none were recorded this round),
questionnaire results (no survey ran, no sessions, no paid levels). L4 and L5 were not run.

## 1. Are the numbers right and meaningful?

Recomputed with jq over `ux/.out/round/results/*.json`. No number differs from `round.json` or
`report.md`:

- Units: 420 of 420 (42 pages × 5 viewports × 2 themes), 168 at the gating viewports;
  `themeApplied` true in all 420.
- Failures: 0 in all 420 units, at every viewport.
- Gates: gate 1 0 of 168, gate 2 0 of 168, gate 4 0 of 3, gate 5 0 of 84. Axe ran on 84 units,
  all at 1440x900. The keyboard walk ran on 4 units (1440x900 light), 0 misses.
- Gating totals: page_scroll 0, overflow 0, disallowed scroll containers 0, frame_overflow 0,
  always-visible misses 0 (8 `n/a`, the sidebar on `/cloudspec/`), axe critical 0, serious 0,
  moderate 4, minor 2, layout shift 0 at load and 0 after ready.
- Scroll containers, the allowed included: 178; the page table of the report sums to 178.
- Frames: 220 over all viewports, all loaded, `height` = `docHeight` = `contentHeight` in all 220.
- Measured-only: 1024x768 has 92 scroll containers, all allowed; 768x1024 and 390x844 have 0.
- Playwright (`stats`): 219 expected, 0 unexpected, 0 flaky, 0 skipped; start 05:19:26 CET,
  187.1 s. By file: l1-core 31, l2-findings 54, l2-layout 85, l3 3, round-shots 46. L1 plus
  l2-findings is 85, as the report says.
- Screen-only, from the traces: journeys 2/3/3, rule-part-block 7/2/8, secret-fields 5/9/6; sums
  14 actions and 14 looks, as in `trend.md`.
- Axe rules behind the ungated counts: `landmark-unique` on `/cloudspec/` and on
  `/cloudspec/docs/getting-started` (moderate, 1 node per unit), `empty-table-header` on
  `/cloudspec/docs/boundary` (minor, 1 node per unit). Same rules as R-02.

What the numbers mean this round:

- **R-03 measured R-02's changes and none of its numbers moved.** `measured` and `screen_only` of
  R-02's and R-03's `round.json` are equal (jq `-S` diff: no difference). R-02 measured `de0c10b`;
  R-03 measures `2109c37`, which holds `390ac98` (the R-02 change set). The "last round" column
  and the trend row read as "no change"; the changes show only in the passing assets of UXF-009,
  UXF-010, UXF-012 and UXF-014 (`report.md` § Regression assets). No metric reads table word
  breaks, header boxes, page titles or the colour of a framed drawing.
- **"Ratchet: green" means no value changed.** `baseline.json` was last written 04:37 CET, before
  R-02; its values equal R-02's and R-03's. "No improvement untaken" holds because nothing
  improved.
- **UXF-009 is closed and its metric did not move.** Its header names `screen_only.actions
  (task-secret-fields)`; the count is 5, as in R-01 and R-02. The trace still clicks the sidebar's
  "6. Platform" on `/cloudspec/docs/blocks`, lands on `/cloudspec/docs/layers/platform` and clicks
  "Building blocks" back: 2 of 5 actions. Cause, inferred: "6. Platform" and "6. Platform blocks"
  both score 2 on the card's cues (`core/screen-only.ts:108`, the cue "building blocks" needs both
  words), the bot takes a strong match in view before it scrolls (`core/screen-only.ts:206`), and
  the index row "6. Platform blocks" is below the first screen at 1440x900
  (`shots/sheet-page-docs-blocks.jpg` shows rows 0 to 3). `findings/UXF-009.md` § Closed in R-02
  says this; the report does not.
- **The build is `2109c37`; inferred from file times, not proven.** Commit 05:18:01 CET; every file
  of `website/build` written 05:19:16–05:19:18 CET; run start 05:19:26 CET; every `ux/core/` and
  `ux/tests/` file last written before the commit; `git status` now lists only `ux/rounds/trend.md`
  and `ux/rounds/R-03/`. The "+ 2 changed files" the tool first wrote came from the copy of the
  tree the run executed in (report line 3); which 2 files is unknown.
- **The commit line was edited by hand in three files.** `round.ts:154` writes `+ N changed files`
  when N > 0. The text of `report.md` line 3 after the date is not tool output (`round.ts:258`);
  `round.json` `commit` and the R-03 row of `trend.md` read `2109c37` with no mark that they were
  changed.
- **`layout.scroll_containers` 0 still allows the two navigation columns.** The docs sidebar
  scrolls in 164 of 164 docs units at the gating viewports, holding 2.03 to 2.86 times its height
  in links; the table of contents scrolls in 14 more units (150 units with 1 box, 14 with 2, 4 with
  none). Their structure is UXF-011 (decided, deferred).
- **The tables marked `cloudspec-table-tight` are not measured.** `website/src/table-fit.ts` marks
  them in the browser, so the built HTML does not show them, and no result field records them.
  Which tables were tight in this run, and whether their words broke inside, is unknown from this
  round's files. `findings/UXF-012.md` names Boundary (both gating viewports) and Platform ports
  (1280x800); the operator notes name the same two pages.

## 2. Findings the report misses

Compared with `ux/findings/` UXF-001 to UXF-014, as they were when the round ended.

- The secret-fields detour (§ 1): 2 of 5 actions on the format page, after UXF-009's fix. The
  report lists the path without saying so. No new finding filed: the record of UXF-009 says it.
- No shot shows a table of Boundary or Platform ports, the pages whose tables break words
  anywhere: the contact sheets are first screens (`shots/sheet-page-docs-boundary.jpg`,
  `shots/sheet-page-docs-platform-ports.jpg` end above the first table). Whether those words now
  break as UXF-012 described is not shown.
- The dark-theme box of R-02 (UXF-014) is not visible in `shots/key-docs-architectures-1440x900-
  dark-1.png` or `-dark-2.png`: the canvas inside and outside the frame looks the same. Seen by
  eye; no pixel sample taken.
- No shot shows a drawing on `/cloudspec/` or `/cloudspec/docs/getting-started` (R-02 T6, still).

## 3. Tool defects

- **T1** `ux/core/round.ts:153-154`: the commit line counts `git status` of the directory the run
  executes in. Under `slot` that was a synced copy of the tree, which counted 2 files the worktree
  does not show. Input: this round, "+ 2 changed files" (report line 3). After the hand
  correction, no field of `round.json` records that the line was changed.
- **T2** `ux/core/round.ts:270` and `:301`: an empty "Failures by kind" prints a table header with
  no rows, and an empty "Worst moments" prints a bare heading. Input: `report.md` lines 24-27 and
  111-112. R-02 T4, not fixed.
- **T3** `ux/core/round.ts:288`: the path column lists clicks only. Input: rule-part-block,
  "Commands → Rules of the check" for 7 actions; secret-fields lists 4 clicks for 5 actions (the
  PageDown is dropped). R-02 T5, not fixed.
- **T4** `ux/tests/round-shots.spec.ts:25`: a contact sheet is the first screen of each gating
  unit. Input: the Boundary and Platform ports sheets show no table (§ 2). R-02 T6, not fixed.
- **T5** No measure of tight tables. `ux/core/layout.ts` records no `cloudspec-table-tight` table,
  and the UXF-012 asset reads 6 pages (`ux/tests/l2-findings.spec.ts:285`), neither of them
  Boundary or Platform ports. Input: the two pages `findings/UXF-012.md` names.
- **T6** `ux/tests/l2-findings.spec.ts:367`: the UXF-014 asset checks the first 3 of the 20
  frames, on the gallery only, and reads the background of `html`, `body` and `.card`; a frame on
  `/cloudspec/` or getting-started, or an inner element of another colour, is not checked.
  Input: the 20 frames of `/cloudspec/docs/architectures`.
- **T7** `ux/tests/l2-findings.spec.ts:60`: the UXF-002 asset still compares the frame with
  `documentElement.scrollHeight`, which is never less than the frame. Gate 1 now catches a frame
  taller than its drawing (`ux/core/layout.ts:188`, `contentHeight`); this asset does not. Input:
  the 20 gallery frames. Second half of R-02 T3.

## 4. Caveats to send with the round

- No sessions were recorded and no survey ran: no recordings, no questionnaire results, no paid
  levels. L4 and L5 were not run.
- Every measured value equals R-02's: the R-02 changes show in the regression assets only, not in
  any ratchet value or screen-only count. The ratchet's "green" means no value changed.
- UXF-009 is closed; its metric, secret-fields actions, is still 5, 2 of them on the format page.
- The commit line of `report.md`, `round.json` and `trend.md` was corrected by hand from
  "+ 2 changed files"; that the build is `2109c37` is inferred from file times.
- Gate 1's 0 counts disallowed scroll boxes only: the sidebar scrolls on every docs page at the
  gating viewports (2.03 to 2.86 times its height), the table of contents on 14 units more.
- Which tables broke words anywhere this round is not measured and not shown in a shot.
- The heuristic reviewer may file findings from UXF-015 on during this review; this reviewer did
  not read them.

## 5. Decision

No decision this round: the round dir holds measurements of one version only.

Decision: no view, the round dir holds measurements of one version and no A/B pair.
