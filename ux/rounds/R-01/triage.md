# R-01 triage

Inputs: the owner's verdict on the site ("structure ok, ui bad, too many nesting scrollboxes, just
remove the nesting, make it 100%, also your paddings bad"), `report.md` and `round.json` of this
round, `review-heuristics.md` and `review-report.md`.

Levels not run, in every round of this unit: L4 (recorded sessions with people), L5 (paid tests), L6
(moderated sessions), L8 (field data) and the survey. The unit runs without people and without paid
levels; heuristics 6, 11 and 13 are judged from the screen-only user's traces instead.

## Priority

Priority = severity weight (S1 9, S2 3, S3 1) × frequency (share of the 42 pages, at least 0.1) ×
confidence (1 measured, 0.7 seen by eye) ÷ cost (S 1, M 2, L 4).

| id | severity | frequency | confidence | cost | priority | change |
|---|---|---|---|---|---|---|
| UXF-008 | S1 | 41/42 | 1 | S | 8.8 | 4 |
| UXF-006 | S1 | 1 task of 3 | 1 | S | 3.0 | 5 |
| UXF-001 | S1 | 3 pages | 1 | M | 0.45, first by the owner's verdict | 1 |
| UXF-002 | S1 | 3 pages | 1 | M | 0.45, first by the owner's verdict | 1 |
| UXF-003 | S1 | 3 pages | 0.7 | M | 0.32, first by the owner's verdict | 2 |
| UXF-007 | S1 | 15/42 | 1 | S | 3.2 | 3 |
| UXF-004 | S2 | 3 pages | 0.7 | S, with change 1 | 0.2 | 1 |
| UXF-005 | S3 | 3 pages | 0.7 | S, with change 1 | 0.1 | 1 |
| UXF-010 | S2 | 42/42 | 0.7 | M | 1.1 | next round |
| UXF-009 | S2 | 1 task of 3 | 0.7 | S | 0.7 | next round |
| UXF-011 | S2 | 41/42 | 0.7 | M | decided: needs `website/sidebars.ts`, kept out of this unit | none |

The owner's verdict names UXF-001 to UXF-003; they go first whatever their formula value.

## Change set (5)

1. Embed mode: `cloudspec render html --embeddable`. Framed, the page drops its graph and table
   panes, its heading, summary, theme switch and footer, follows the theme of the site, and posts
   its height; `website/src/drawing-frames.ts` sets each frame to that height and the frame is 100 %
   of the column wide with `scrolling="no"`. Closes UXF-001, UXF-002, UXF-004, UXF-005.
   Mechanism: the frame stays (the drawing keeps its own script and styles apart from the site), the
   page reports its height to the host page by a message. An inline copy of the drawing in the
   Markdown would mix the renderer's CSS with the site's; a fixed height cannot fit 20 drawings.
2. One spacing scale: inside a framed drawing the card heading, body and tables start at one inner
   padding, every padding a step of the site's `--b10x-space-*` scale; the frame draws no box.
   Closes UXF-003.
3. Tables wrap: every cell of a docs table may break a long identifier, so no table scrolls
   sideways (`website/src/site.css`). Closes UXF-007.
4. The docs sidebar is fixed to the screen at desktop widths, below the navbar to the bottom edge,
   and scrolls only its links (`website/src/site.css`). Closes UXF-008. The structure of the sidebar
   (UXF-011) is not changed: `website/sidebars.ts` stays out of this unit.
5. The gallery names every drawing at its top as a link to its section (`scripts/site.sh`). Closes
   UXF-006.

## Caveats

- The report reviewer counted 15 pages with a sideways table in the raw data where an earlier draft
  said 27; UXF-007 counts tables (30), the priority uses the 15 pages.
- The check runs with 4 workers, not 2: with 2 the 168 page units did not finish in the 120 s step
  budget.

## Tool defects of the report review

Fixed in this round, each with an L1 test that failed first: T1 (the round records the changed
files of the tree), T2 (the action cap), T3 (the reason when only the section was missed), T4 (a
heading anchor is no step), T5 (the widest box that is not allowed), T7 (gate 5 counts the units
axe ran on), T8 (a frame measured inside its border). Fixed without a test: T9 (contact sheets wait
for the frames) and the theme toggle checked from 997 px. Not fixed: T6 (the failure shot shows the
top of the page), T10 (a failure key holds the first 40 characters of the text), T11 (one rotating
card); none of them changes a gate.
