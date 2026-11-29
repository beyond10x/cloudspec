# R-03 triage

Inputs: `report.md` and `round.json` of this round (the build of `2109c37`), `review-heuristics.md`
and `review-report.md`. Levels not run: L4, L5, L6, L8 and the survey (no people, no paid levels).

All hard gates passed at the gating viewports and no measured value moved since R-02. The open
findings are the three the heuristic reviewer filed in this round and UXF-013 of R-02.

## Priority

Priority = severity weight (S1 9, S2 3, S3 1) × frequency (share of the 42 pages, at least 0.1) ×
confidence (1 measured, 0.7 seen by eye) ÷ cost (S 1, M 2, L 4).

| id | severity | frequency | confidence | cost | priority | change |
|---|---|---|---|---|---|---|
| UXF-015 | S2 | 4/42 | 0.7 | S | 0.2 | 1 |
| UXF-017 | S3 | 4/42 seen | 0.7 | S | 0.07 | 2 |
| UXF-016 | S3 | 8/42 | 0.7 | S | 0.1 | 3 |
| UXF-013 | S3 | 8/42 | 0.7 | M | 0.07 | next round |
| UXF-011 | S2 | 41/42 | 0.7 | M | decided: needs `website/sidebars.ts`, kept out of this unit | none |

UXF-015 is the only open S2 that this unit may fix; UXF-017 and UXF-016 are cheap and touch the same
files.

## Change set (3, and two tool defects)

1. A flag in inline code (`-p`, `--coverage`) is kept whole by a rehype plugin of the docs
   (`website/src/rehype-code-flags.ts`, `<span class="cloudspec-flag">`, `white-space: nowrap`), and
   the table break points skip it; a code block keeps its lines as written (`white-space: pre`) and
   scrolls sideways when a line is longer than the column. Closes UXF-015.
2. A name in the first column of a table stays whole while the table fits; `table-fit.ts` fits in
   three steps: whole names, then names broken between their parts (`cloudspec-table-names`), then
   words broken anywhere (`cloudspec-table-tight`). Chrome breaks at a `<wbr>` even in `nowrap`
   text, so the whole-name step hides the break points (`display: none`). Closes UXF-017.
3. Format pages, Architectures and Building blocks say their summary once, in the lede: the opening
   bullet of 4. Resources, 6. Platform, 8. Services, 9. Composition and 12. Evaluation is gone or
   starts with what the lede does not say; 13. Actors says what an actor is and where the list is;
   the first paragraphs of Architectures (`scripts/site.sh`) and Building blocks (`cloudspec
   reference`) start with the source, not the lede again. Closes UXF-016.

Tool defects of the report review fixed in the assets: T6 (the UXF-014 asset checks every frame and
every card on the three pages that embed drawings, not the first 3 frames of the gallery) and T7 (the
UXF-002 asset compares a frame with the height of its body, not `scrollHeight`). Not fixed: T1 (the
commit line counts the build node's copy), T2 (empty sections print a bare header), T3 (the path
column lists clicks only), T4 (contact sheets are first screens only), T5 (no measure of the tables
marked tight); none changes a gate.

## Not taken

- UXF-013 (decision and planning ids in the format pages and block sources): S3, next round.
- Heuristic 8: task-rule-part-block takes 5 PageDowns from "Rules of the check" to its row; not filed.
- Heuristic 15: table heads, the drawing's legend and the eyebrows under 14 px; not filed, no time
  cost shown.
- Heuristic 16 (no sidebar entry marked on block pages, the marked entry below the visible sidebar):
  UXF-011, decided.
