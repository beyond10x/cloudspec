# R-02 triage

Inputs: `report.md` and `round.json` of this round (the build of `de0c10b`), `review-heuristics.md`
and `review-report.md`. Levels not run: L4, L5, L6, L8 and the survey (no people, no paid levels).

All hard gates passed at the gating viewports. The open findings are the reviewers' and the two of
R-01 left for this round.

## Priority

Priority = severity weight (S1 9, S2 3, S3 1) × frequency (share of the 42 pages, at least 0.1) ×
confidence (1 measured, 0.7 seen by eye) ÷ cost (S 1, M 2, L 4).

| id | severity | frequency | confidence | cost | priority | change |
|---|---|---|---|---|---|---|
| UXF-010 | S2 | 41/42 | 0.7 | S | 2.0 | 2 |
| UXF-014 | S2 | 3 pages, every drawing | 1 | S | 0.3, the nesting of the owner's verdict | 4 |
| UXF-012 | S2 | 9/42 | 0.7 | M | 0.2 | 1 |
| UXF-009 | S2 | 1 task of 3 | 1 | S | 1.0 | 3 |
| UXF-013 | S3 | 8/42 | 0.7 | M | 0.07 | next round |
| UXF-011 | S2 | 41/42 | 0.7 | M | decided: needs `website/sidebars.ts`, kept out of this unit | none |

UXF-014 goes in although its formula value is low: it is a box inside the page, the nesting the
owner's verdict names.

## Change set (4)

1. Table cells break between words; an identifier in a code span breaks only after `.`, `_`, `/`,
   `:` or `-`, where a rehype plugin of the docs (`website/src/rehype-table-code-breaks.ts`) puts a
   `<wbr>`. Replaces the R-01 rule that let a cell break at any letter. Closes UXF-012.
2. The page header (eyebrow, title, lede, source) stands on the page without border, background,
   shadow or padding; the building-block pages say what they hold and where it comes from once, in
   the lede, with no first paragraph repeating it. Closes UXF-010.
3. A building-block page is titled and labelled "6. Platform blocks", apart from the format page
   "6. Platform" (`cloudspec reference`; `website/sidebars.ts` is unchanged). Closes UXF-009.
4. A framed drawing paints the canvas of its host and takes its surface, line, text and font tokens
   (`embed.js`, `embed.css`). Closes UXF-014.

## Tool defects of the report review

Fixed, each with an L1 test that failed first: T1 (the changed files of the tree leave out the
rounds dir, also when `git()` trimmed the first line), T2 (a hidden box such as the closed menu
drawer is no scroll container), T3 (a frame taller than what its document holds fails gate 1). Not
fixed: T4 (empty sections print a bare heading), T5 (the path column lists clicks only), T6 (the
contact sheets show first screens only); none changes a gate.

## Not taken

- UXF-013 (decision and planning ids in the format pages and block sources): S3, next round.
- Heuristic 15: table heads and the drawing's text under 14 px; not filed, no time cost shown.
- Heuristic 12: the eyebrow counts mix schemes ("3 of 8", "Building blocks · 8 of 13"); they come
  from the shared docs theme; not filed.
