# R-04 review: report reviewer

Verdict: **not fit to send as is**. Every number of `report.md` and `round.json` matches the raw
result files, but the report does not say what the one moved number means: the code blocks of the
UXF-015 fix add 108 boxes that scroll sideways at the gating viewports (178 to 286 scroll
containers, the allowed included), against the owner's verdict on nested scroll boxes, and no gate,
ratchet value or trend column shows it. Default action: send `report.md` with § 4 added and the
sideways code boxes put to triage as a finding of this round.

Inputs read: `report.md`, `round.json`, `shots/` (42 contact sheets, 8 key shots; 6 sheets
viewed: Commands, Getting started, What cloudspec is, 0. Protocols blocks, 13. Actors, and the
R-03 sheets by reference), the 423 raw result files under `ux/.out/round/results/`,
`ux/.out/round/playwright.json`, the operator notes, `rounds/trend.md`, R-03's `report.md`,
`review-report.md`, `triage.md` and `round.json`, `findings/UXF-015.md`, `UXF-016.md`,
`UXF-017.md`, the sources `ux/core/round.ts`, `results.ts`, `layout.ts`, `ux/adapter.ts`,
`ux/tests/l2-findings.spec.ts`, the diff of `c869a88` to `website/src/site.css`, and the
`ui:round` task of `Taskfile.yml`. Not available: a round README (none in `rounds/R-04/`),
session recordings (none were recorded this round), questionnaire results (no survey ran, no
sessions, no paid levels). L4 and L5 were not run.

## 1. Are the numbers right and meaningful?

Recomputed with jq over `ux/.out/round/results/*.json`. No number differs from `round.json` or
`report.md`:

- Units: 420 of 420 (42 pages × 5 viewports × 2 themes), 168 at the gating viewports;
  `themeApplied` true in all 420.
- Failures: 0 in all 420 units.
- Gates: gate 1 0 of 168, gate 2 0 of 168, gate 4 0 of 3, gate 5 0 of 84. Axe ran on 84 units;
  the keyboard walk on 4 units, 0 misses.
- Gating totals: page_scroll 0, overflow 0, disallowed scroll containers 0, frame_overflow 0,
  always-visible misses 0 (8 `n/a`, the sidebar on `/cloudspec/`), axe critical 0, serious 0,
  moderate 4, minor 2, layout shift 0 at load and 0 after ready.
- Scroll containers, the allowed included: 286 at the gating viewports; the page table sums to 286.
- Frames: 220 over all viewports.
- Measured-only scroll containers: 1024x768 198, 768x1024 58, 390x844 110, none disallowed, page
  scroll 0 and overflow 0 at each.
- Playwright `stats`: 245 expected, 0 unexpected, 0 flaky, 0 skipped; start 05:45:47 CET,
  176.1 s. By file: l1-core 31, l2-findings 80, l2-layout 85, l3 3, round-shots 46. L1 plus
  l2-findings is 111, as the report says.
- Screen-only, from the traces: journeys 2/3/3, rule-part-block 7/2/8, secret-fields 5/9/6; sums
  14 actions and 14 looks, as in `trend.md`.

What the numbers mean this round:

- **The one value that moved is the count of allowed scroll boxes, and it rose by 108.** Every
  added box is a code block (`pre.prism-code`) that scrolls sideways (axis `x`); R-03 had none.
  At the gating viewports: Commands 58 (44 at 1280x800, 14 at 1440x900), Getting started 18,
  What cloudspec is 16, 9. Composition 8, Edge, Evaluation, Workload ports and Platform ports 2
  each. On Commands at 1280x800, 22 of its code blocks per theme are wider than their 701 px box,
  by 14 px to 814 px (the widest a line of 1515 px). Cause: `c869a88` sets `white-space: pre` on
  every code block (`website/src/site.css`, the rule after `.cloudspec-flag`).
- **The rise is larger at the measured-only viewports.** Sideways code boxes: 1024x768 106 on 10
  pages (198 boxes in all, 92 in R-03), 768x1024 58 on 6 pages (0 in R-03), 390x844 110 on 10
  pages (0 in R-03); the widest line at 390x844 is 1498 px in a 356 px box (Commands).
- **"Ratchet: green" holds because the allowed boxes are not in the ratchet.**
  `layout.scroll_containers` counts disallowed boxes only (`core/results.ts:100`); code blocks are
  allowed (`adapter.ts:36`). Every value of `measured` and `screen_only` in `round.json` equals
  R-03's (jq `-S` diff: no difference). `baseline.json` was last written 04:37 CET, before R-02.
- **UXF-015 is closed by a fix other than its fix direction.** The record asks to "break code only
  at spaces"; the fix breaks inline code at spaces and code blocks nowhere. In
  `shots/sheet-page-docs-cli.jpg` at 1280x800 the usage block ends its lines inside a flag at the
  right edge ("[--covera", "[--bin", "--out <sub"); the reader scrolls the box to read the rest.
  The UXF-015 asset reads only whether a flag spans two lines, which no code block can do under
  `white-space: pre` (T8).
- **The build is `6acd974`'s site; inferred from file times, not proven.** Every file of
  `website/build` was written 05:43:29–05:43:31 CET; the three commits are 05:45:33–05:45:37 CET;
  the files of those commits written after the build are the closing notes of
  `findings/UXF-015.md`, `UXF-016.md` and `UXF-017.md` (05:45:21 CET), which the build does not
  read. `ui:round` runs no build (`Taskfile.yml:78-82`). The "+ 0 changed files" of slot that the
  report quotes is not in any file this reviewer read.
- **The commit line was edited by hand in `report.md`; `round.json` and `trend.md` read
  `6acd974` with no mark.** Known as T1.
- **The screen-only counts did not move and the R-03 detours remain.** secret-fields still clicks
  "6. Platform" and "Building blocks" back (2 of 5 actions); rule-part-block still takes 5 PageDowns.

## 2. Findings the report misses

Compared with `ux/findings/` UXF-001 to UXF-017 as they were when the round ended.

- **108 code blocks scroll sideways at the gating viewports, 274 at the measured-only ones** (§ 1).
  The report lists the per-page counts (Commands 4 to 62) and says nothing about them; its "widest"
  column names the sidebar on every page (T6). Against the owner's verdict before R-01 ("too many
  nesting scrollboxes, just remove the nesting, make it 100%"). `AGENTS.md` § Documents allows a
  code block to scroll sideways; whether 22 per theme on one page is what the owner meant is not
  in any file. No finding record filed: the operator writes none before both reviews are done.
- **The ends of the usage lines on Commands are hidden at 1280x800**
  (`shots/sheet-page-docs-cli.jpg`, both 1280x800 frames; light and dark the same). The usage
  block is the first content of the page.
- The R-03 changes are visible in the sheets: names of the first column whole on 0. Protocols
  blocks (`shots/sheet-page-docs-blocks-0-protocols.jpg`, "shared.ArtifactDigest" on one line at
  both gating viewports); 13. Actors has a lede and a body that differ
  (`shots/sheet-page-docs-layers-actors.jpg`). Seen by eye; no metric reads either.
- No shot shows the code blocks of What cloudspec is, 9. Composition or Getting started that
  scroll: they lie below the first screen (T4).

## 3. Tool defects

- **T1** `ux/core/round.ts:153-154`: the commit line counts `git status` of the directory the run
  executes in; under `slot` that was the build node's copy. Input: this round, "+ 2 changed files"
  (operator note). No field of `round.json` records the hand correction. R-03 T1, not fixed.
- **T2** `ux/core/round.ts:270` and `:301`: an empty "Failures by kind" prints a header with no
  rows, an empty "Worst moments" a bare heading. Input: `report.md` lines 24-27 and 111-112.
- **T3** `ux/core/round.ts:288`: the path column lists clicks only. Input: rule-part-block,
  "Commands → Rules of the check" for 7 actions.
- **T4** `ux/tests/round-shots.spec.ts:25`: a contact sheet is the first screen of each gating
  unit. Input: What cloudspec is has 7 sideways code boxes per theme at 1280x800, none in its sheet.
- **T5** No measure of tables marked `cloudspec-table-tight` or, new in R-03,
  `cloudspec-table-names`: `website/src/table-fit.ts` sets them in the browser and no result field
  records them. Input: which tables took step 2 or 3 of the fit in this round is unknown.
- **T6** `ux/core/round.ts` `scrollContainerPages`: the "widest" column takes the box with the
  largest `scroll - client` over both axes; the sidebar (y, 947 px over at 1280x800) wins on every
  page, so no sideways code box is ever named. Input: Commands, widest code box 1515 in 701 (x) at
  1280x800; the report row reads "1673 in 726 (y)".
- **T7** No baseline, ratchet value or trend column for allowed scroll boxes: the report row
  "scroll containers, the allowed ones included" has baseline "–" (`ux/core/round.ts:282`, the
  `scroll_containers_gating` line), and `trend.md` has no column for it. Input: 178 to 286 shows in
  one report row only; the R-04 trend row equals R-03's in every column but the commit.
- **T8** `ux/tests/l2-findings.spec.ts:389-431`: the UXF-015 asset checks that no flag spans two
  lines. A code block under `white-space: pre` passes it by never wrapping, so the asset cannot
  tell the record's fix direction (wrap at spaces) from no wrap at all, and checks nothing about
  the box's width. Input: the 22 code boxes of Commands at 1280x800, all passing.

R-03 T6 and T7 are fixed: the UXF-002 asset reads the body's height
(`ux/tests/l2-findings.spec.ts:60-63`), and the UXF-014 asset runs on the three pages that embed
drawings (6 tests in this run).

## 4. Caveats to send with the round

- No sessions were recorded and no survey ran: no recordings, no questionnaire results, no paid
  levels. L4 and L5 were not run.
- All gates pass and every ratchet value equals R-03's; the ratchet does not hold allowed boxes.
- The UXF-015 fix makes 108 code blocks scroll sideways at the gating viewports (0 in R-03), 22
  per theme on Commands at 1280x800, and 274 at the measured-only viewports.
- UXF-015 is closed with code blocks that never wrap; its record asked for wrapping at spaces.
- The commit line of `report.md` was corrected by hand; that the build is `6acd974`'s site is
  inferred from file times.
- The secret-fields detour (2 of 5 actions) and the 5 PageDowns of rule-part-block remain.
- The heuristic reviewer may file findings from UXF-018 on; this reviewer did not read them.

## 5. Decision

No decision this round: the round dir holds measurements of one version only.

Decision: no view, the round dir holds measurements of one version and no A/B pair.
