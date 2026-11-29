# R-05 review: report reviewer

Verdict: **not fit to send as is**. Every number of `report.md` and `round.json` matches the raw
result files, but one column states a measurement that was not made: the measured-only table
reports "axe serious+critical nodes 0" at 1024x768, 768x1024 and 390x844, where axe ran on none of
the 252 units (T2 below). Default action: send `report.md` with that column read as "not run" and
§ 4 of this review added.

Inputs read: `report.md`, `round.json`, `shots/` (42 contact sheets, 8 key shots; viewed: What
cloudspec is, Getting started, Commands, Building blocks, 1. Contracts blocks, 6. Platform (format),
the landing page, and `key-docs-architectures-1440x900-dark-2.png`; R-04's Commands sheet for
comparison), the 423 raw result files under `ux/.out/round/results/`, `ux/.out/round/playwright.json`,
the operator notes, `rounds/trend.md`, R-04's `report.md`, `review-report.md`, `triage.md` and
`round.json`, `ux/baseline.json` and its change in `fd567ab`, `findings/UXF-019.md`, `UXF-020.md`,
the sources `ux/core/round.ts`, `results.ts`, `layout.ts`, `screen-only.ts`, `ux/adapter.ts`,
`ux/tests/l2-layout.spec.ts`, `round-shots.spec.ts`, `l1-core.spec.ts`, the diff of `3b59f28` to
the tools, `website/src/remark-block-links.ts` and `website/src/theme/CodeBlock/Line/Token/index.tsx`.
Not available: a round README (none in `rounds/R-05/`), session recordings (none were recorded this
round), questionnaire results (no survey ran, no sessions, no paid levels). L4 and L5 were not run.

## 1. Are the numbers right and meaningful?

Recomputed with jq over `ux/.out/round/results/*.json`. No number differs from `round.json` or
`report.md`:

- Units: 420 of 420 (42 pages × 5 viewports × 2 themes), 168 at the gating viewports;
  `themeApplied` true in all 420. Failures: 0 in all 420 units.
- Gates: gate 1 0 of 168, gate 2 0 of 168, gate 4 0 of 3, gate 5 0 of 84. The keyboard walk ran on
  4 units (1440x900 light), 0 misses.
- Gating totals: page_scroll 0, overflow 0, disallowed scroll containers 0, allowed 178,
  frame_overflow 0 (88 frames), always-visible misses 0 (8 `n/a`: the sidebar on `/cloudspec/`),
  axe critical, serious, moderate and minor 0, layout shift after ready 0, at load max 0.0261.
- Per scenario: the ten page keys recomputed from the raw files equal `round.json` `measured` for
  all 42 page scenarios (`diff`: no difference); `layout.scroll_containers_allowed` equals
  `baseline.json` for all 42.
- The 178 allowed boxes: 164 docs sidebars (`nav.menu`, 41 docs pages × 4 units) and 14 tables of
  contents (`.theme-doc-toc-desktop`); no code block scrolls (R-04: 108).
- Measured-only scroll containers: 1024x768 92 (82 sidebars, 10 tables of contents), 768x1024 0,
  390x844 0; page scroll 0 and overflow 0 at each.
- Playwright `stats`: 264 expected, 0 unexpected, 0 flaky, 0 skipped; start 06:13:47 CET, 162.8 s.
  By file: l1-core 33, l2-findings 97, l2-layout 85, l3 3, round-shots 46. L1 plus l2-findings is
  130, as the report says; the report lists all 97 finding tests.
- Screen-only, from the traces: journeys 2/3/3, rule-part-block 7/2/8, secret-fields 4/6/5; sums
  13 actions and 11 looks, as in `trend.md`.

What the numbers mean this round:

- **The build is the site of `fd567ab`; inferred from file times, not proven.** Every file of
  `website/build` was written 05:59:32–05:59:36 CET; the last source of the site that `fd567ab`
  changed was written 05:58:34 CET (`docs/layers/actors.md`); the commits are 06:13:32–06:13:36
  CET. The commit line was corrected by hand in `report.md`, `round.json` and `trend.md` (T1, known).
- **"Ratchet: green" compares the build with itself.** `ux/baseline.json` was written 06:12:00 CET
  from the check run of the same build and committed in `fd567ab`; the round ran 06:13:47 CET. The
  "baseline" column of the report equals "this round" by construction; the change against R-04 is
  in the "last round" column only.
- **axe.moderate 4 to 0 and axe.minor 2 to 0 are not comparable with R-04.** The rule set changed
  (best-practice rules dropped, `3b59f28`); the operator notes say so.
- **Gate 5 ran at 1440x900 only.** All 84 units with `axeRan` true are at 1440x900 (42 pages × 2
  themes); none at 1280x800, though the gate table's heading names both gating viewports (T3). In
  the dark theme only `color-contrast` and `link-in-text-block` ran (`l2-layout.spec.ts`).
- **The fall of scroll boxes, 286 to 178 at the gating viewports, is comparable and real.** Same
  measure, same pages; all 108 sideways code boxes of R-04 are gone, and 768x1024 (58 to 0) and
  390x844 (110 to 0) show the same.
- **The screen-only sums are comparable.** All three cards ran in R-04 and R-05. The change is
  secret-fields alone: 5/9/6 to 4/6/5.
- **layout_shift.load 0.0261 is new (R-04: 0) and the report names no page.** It is
  `/cloudspec/docs/layers/hosts` in all four gating units; Rendered Kubernetes manifests 0.0012 and
  Runtimes 0.0006. The value is measured once per page and theme at 1440x900 and copied into every
  viewport's unit (T4). Under the bar of 0.1.

## 2. Findings the report misses

Compared with `ux/findings/` UXF-001 to UXF-020 as they were when the round ended.

- **Every docs page still has a box that scrolls: the sidebar.** 164 of the 178 boxes; at 1440x900
  1673 px of links in 826 px, 2074 px on the 14 building-block pages (2.0 to 2.5 screens), and the
  same lengths in 726 px at 1280x800. The table of contents scrolls on 4 pages more: 1. Contracts
  blocks 2236 px in 794 px at 1440x900 (2.8 screens), Platform ports 1806 px in 694 px at 1280x800,
  6. Platform blocks and Boundary 868 px at 1280x800. `ux/adapter.ts` allows both columns and the
  gate's name says so; the owner's verdict before R-01 was "too many nesting scrollboxes, just
  remove the nesting". Whether the navigation columns are inside what the owner asked to remove is
  in no file.
- **Command lines now wrap with a flag whole but its value on the next line.** Commands usage
  block, both gating viewports, light and dark: "… [--binding <file>] --out" then
  "<submission.json>"; at 1280x800 "… --out <dir> [--scope" then the rest on the next line, a
  bracketed option split (`shots/sheet-page-docs-cli.jpg`). The UXF-015 asset reads only whether a
  flag spans two lines.
- **A wrapped line and a new line of the source differ by two spaces of indent.** Same block at
  1280x800: "[--coverage <file>]" (wrap) sits two spaces in, "[--namespace <name>] …" (written so in
  `docs/cli.md`) four spaces in (`shots/sheet-page-docs-cli.jpg`, lower frames). Seen by eye.
- **The Commands code block is dark in the light theme at 1280x800.** One frame of
  `shots/sheet-page-docs-cli.jpg` (1280x800 light): the block is black with light text under a
  light "PLAIN TEXT" bar; at 1440x900 light, and in R-04's sheet at 1280x800 light, it is light.
  Getting started and What cloudspec is at 1280x800 light show light blocks. Cause unknown; no
  measure reads it, and the colour rules of axe do not run at 1280x800.
- **secret-fields still takes one detour.** From Building blocks the screen-only user clicks the
  sidebar's "6. Platform" (the format page), then the new link "6. Platform blocks", then
  "Secrets": 4 actions where 3 reach it. In the first screen of Building blocks the sidebar lists
  the format pages and no building-block page (`shots/sheet-page-docs-blocks.jpg`, all four
  frames). This is the sidebar structure of UXF-011, decided and out of this unit.
- **rule-part-block still takes 5 PageDowns** on Commands after "Rules of the check" (trace);
  unchanged since R-03.

## 3. Tool defects

- **T1** `ux/core/round.ts:153-154`: the commit line counts `git status` of the directory the run
  executes in; under `slot` that was the build node's copy. Input: this round, "+ 2 changed files"
  (operator note). Corrected by hand in `report.md`, `round.json` and `trend.md`; only
  `report.md` says so. Known, not fixed since R-03.
- **T2** `ux/core/round.ts:202` and `:299`: the measured-only column "axe serious+critical nodes"
  sums `axe.counts`, which `ux/tests/l2-layout.spec.ts:153` sets to `{}` for every unit but the
  first viewport. Input: all 252 measured-only units have `axeRan: false`; the report prints 0 in
  all three rows.
- **T3** `ux/core/round.ts:260`: the gate table's heading names both gating viewports for every
  gate; gate 5 (axe, keyboard) runs at 1440x900 only (`l2-layout.spec.ts:153-154`). Input: 84 of
  84 gate-5 units at 1440x900.
- **T4** `ux/tests/l2-layout.spec.ts:68`: layout shift is read once per page and theme, at the
  first viewport, and copied into the unit of every viewport. Input: `/cloudspec/docs/layers/hosts`
  0.0261 in its 1440x900 and 1280x800 units alike; no shift is measured at 1280x800.
- **T5** `ux/tests/round-shots.spec.ts:23`: a contact-sheet frame is taken `settleMs` (250 ms)
  after load and does not wait for `adapter.keyboard.ready` (`html[data-has-hydrated="true"]`,
  `ux/adapter.ts:47`). Input: the dark code block of Commands at 1280x800 light; whether hydration
  explains it is unknown.
- **T6** `ux/core/round.ts:278`: the "last round" cell of `layout.scroll_containers_allowed` reads
  "–" because R-04's `totals` had no such key; R-04's value, 286, is in `scroll_containers_gating`
  and shows two rows lower. `trend.md` has no column for allowed boxes (R-04 T7, half fixed).
- Not fixed since R-04 (its T2, T3, T4, T5): empty "Failures by kind" and "Worst moments" print bare
  headings (`round.ts:270`, `:301`); the path column lists clicks only (rule-part-block shows 2 of
  7 actions); contact sheets are first screens only; no measure of the tables `table-fit.ts` marks.

## 4. Caveats to send with the round

- No sessions were recorded and no survey ran: no recordings, no questionnaire results, no paid
  levels. L4 and L5 were not run.
- All gates pass; the ratchet's baseline was taken from the same build two minutes before the
  round, so "green" says nothing about R-04.
- No code block scrolls any more (286 to 178 boxes at the gating viewports, 0 at 768x1024 and
  390x844).
- The 178 boxes left are the docs sidebar on all 41 docs pages and the table of contents on 4;
  the adapter allows both.
- axe ran at 1440x900 only; the measured-only "0" for axe is "not run".
- axe moderate and minor went to 0 by a change of the rule set, not of the site.
- Commands wraps a flag apart from its value; its code block was dark in one light frame.
- secret-fields keeps one detour through the format page (UXF-011, decided, out of unit).
- The commit line was corrected by hand; that the build is `fd567ab`'s site is inferred from
  file times.
- The heuristic reviewer may file findings from UXF-021 on; this reviewer did not read them.

## 5. Decision

No decision this round: the round dir holds measurements of one version only.

Decision: no view, the round dir holds measurements of one version and no A/B pair.
