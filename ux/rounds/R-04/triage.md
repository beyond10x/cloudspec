# R-04 triage

Inputs: `report.md` and `round.json` of this round (the build of `6acd974`), `review-heuristics.md`
and `review-report.md`. Levels not run: L4, L5, L6, L8 and the survey (no people, no paid levels).

All hard gates passed at the gating viewports. Both reviews found that the R-03 fix of UXF-015 made
108 code blocks scroll sideways at the gating viewports (`white-space: pre`), against the owner's
verdict on nested scroll boxes; no gate counts them because gate 1 allows a code block to scroll.

## Priority

Priority = severity weight (S1 9, S2 3, S3 1) × frequency (share of the 42 pages, at least 0.1) ×
confidence (1 measured, 0.7 seen by eye) ÷ cost (S 1, M 2, L 4).

| id | severity | frequency | confidence | cost | priority | change |
|---|---|---|---|---|---|---|
| UXF-019 | S2 | 10/42 (pages with a code block wider than the column) | 1 | M | 0.4 | 1 |
| UXF-020 | S3 | 12/42 (format pages of a layer), 1 task of 3 | 1 | S | 0.3 | 2 |
| UXF-018 | S3 | 6/42 seen | 0.7 | S | 0.1 | 3 |
| UXF-013 | S3 | 8/42 | 0.7 | M | 0.07 | not taken |
| UXF-011 | S2 | 41/42 | 0.7 | M | decided: needs `website/sidebars.ts`, kept out of this unit | none |

## Change set (3, and three tool defects)

1. Code blocks wrap again; a swizzled token of the highlighted code
   (`website/src/theme/CodeBlock/Line/Token`) keeps each flag on one line with the same rule as the
   inline-code plugin (`website/src/code-flags.ts`). The UXF-015 asset now also fails on a code block
   that scrolls sideways (the report review's T8). Closes UXF-019.
2. Each format page of a layer opens with a link to its building-block page, added by a remark
   plugin of the docs (`website/src/remark-block-links.ts`): the block pages exist only in a built
   site, and the Markdown links only to files of the repository (`scripts/check-links.sh`).
   Closes UXF-020.
3. Every name in a table cell stays whole while the table fits, in every column; a dotted name
   breaks before its dot. Closes UXF-018.

Tool defects fixed, each with a test that failed first:

- T7: the ratchet holds the allowed scroll boxes (code blocks, navigation columns) as
  `layout.scroll_containers_allowed`, so a change like the one of R-03 shows as a worse value.
- Found while fixing the test budget: axe ran every rule, best practices included, not the rules of
  the adapter's tags: `AxeBuilder.options()` replaces the rule selection `withTags()` set before it
  (`ux/core/layout.ts` `axeBuilder` now sets the options first). In the second theme axe runs only
  the colour rules (`color-contrast`, `link-in-text-block`); the document is the same in both
  themes. The UI check step had grown to 116 to 125 s with the new assets and the slower block
  pages; it is 98 s after this fix (axe time of the L2 tests: 220 s to about 130 s summed).

Not fixed: T1 (the commit line counts the build node's copy), T2 (empty sections print a bare
header), T3 (the path column lists clicks only), T4 (contact sheets are first screens only), T5 (no
measure of the tables marked names or tight), T6 (the "widest" column names the sidebar on every
page); none changes a gate.

## Ratchet

Updated in this round's build commit. Improved: task-secret-fields 5/9/6 actions/looks/steps to
4/6/5 (UXF-020). Changed by the measurement, not by the site: axe.moderate 4 to 0 and axe.minor 2 to
0 (best-practice rules no longer run); new key `layout.scroll_containers_allowed`, 178.

## Not taken

- UXF-013 (decision and planning ids in the format pages and block sources): S3, content of the
  format, left open.
- Heuristic 15 (small table heads and legend): not filed, no time cost shown.
