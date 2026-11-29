# R-01 heuristic review

7 pass, 6 partial, 2 fail, 1 not observed

Inputs: `report.md`, `round.json`, the 58 files of `shots/` (42 contact sheets of 4 frames each,
8 failure shots, 8 key shots), the 3 task cards, the operator notes. No session was recorded and no
survey ran in R-01 (no people, no paid levels): there is no recording to replay and no questionnaire
result. Every verdict below cites a shot or a line of the round's own output; the screen-only user's
traces in `round.json` stand in for recordings. No extra shots were taken (no browser).

## 1. Heuristics

| # | heuristic | verdict | evidence |
|---|---|---|---|
| 1 | One next thing | pass | `shots/sheet-page-home.jpg`: one filled button "Get started" beside three text links, all four frames; `shots/sheet-page-docs-layers-actors.jpg`: Previous / Next at the page end |
| 2 | State in words | pass | every sheet: a breadcrumb and an eyebrow in words ("Building blocks · 8 of 13") on every page, both themes; `shots/fail-page-docs-blocks-6-platform-1440x900-light.jpg` |
| 3 | Nothing required hidden | fail | `shots/key-docs-architectures-1440x900-light-1.png`: 20 drawings, no list of them, no contents column; `round.json` screen_only task-journeys-drawing: not reached after 20 actions (UXF-006). `shots/fail-page-docs-blocks-6-platform-1440x900-light.jpg`: the sidebar ends at "12. Evaluation", Building blocks, Commands, Examples and Design notes below the cut; gate 2 164 of 168 units (UXF-008). `report.md` § Failures by kind: 30 tables scroll sideways (UXF-007) |
| 4 | Stable layout | pass | `report.md` § Metrics: layout_shift.after_ready max 0, layout_shift.load max 0 |
| 5 | Provenance of every value | partial | pass on text pages: each header card links its source (`shots/key-docs-layers-workloads-1440x900-dark-1.png`: `docs/layers/workloads.md`; block pages name `cloud.identity in blocks/6-platform/identity.yaml`). Drawings: `shots/key-docs-architectures-1440x900-light-2.png` heads the section "cluster-api" and the drawing "ops" with no link to the file in view; not filed, no measured time cost |
| 6 | Errors cheap | pass | `round.json` screen_only task-secret-fields: the wrong page at step 2 is left in 1 action (step 3, "Building blocks") |
| 7 | Words the user can say | partial | `shots/sheet-page-docs-layers-platform.jpg` and `shots/sheet-page-docs-blocks-6-platform.jpg`: two pages titled "6. Platform"; sidebar "1. Contracts" opens "1. Contracts of managed services" (`shots/sheet-page-docs-layers-contracts.jpg`); the drawing's "Same on every card of a group" (`shots/key-docs-architectures-1440x900-light-2.png`). Filed: UXF-009 |
| 8 | The reader's time respected | partial | `shots/fail-page-docs-blocks-6-platform-1440x900-light.jpg`: header card to y≈337, lede repeated by the next paragraph, first content at y≈540 of 900 (UXF-010); `shots/sheet-page-docs-layers-actors.jpg`, `shots/sheet-page-docs-layers-services.jpg`: a page of one bullet under a full card; each drawing repeats its section's summary (`shots/key-docs-architectures-1440x900-light-2.png`, UXF-005) |
| 9 | Keyboard and pointer parity | pass | `report.md`: keyboard.misses 0, gate 5 168 of 168 |
| 10 | Recognition over recall | partial | pass where a contents column lists the sections (`shots/sheet-page-docs-cli.jpg`, `shots/sheet-page-docs-platform-ports.jpg`); on Architectures the reader must know where `journeys` falls among 20 drawings (`shots/key-docs-architectures-1440x900-light-1.png`, UXF-006) |
| 11 | Calm by default | pass | no banner, toast or animated element in any of the 168 sheet frames; layout_shift 0 (`report.md`) |
| 12 | One state vocabulary | partial | two theme controls: the navbar toggle and the drawing's System/Light/Dark (`shots/key-docs-architectures-1440x900-dark-2.png`, UXF-004); the drawing uses another typeface and a neutral dark background against the site's green-tinted one (same shot); eyebrow counts mix schemes ("3 of 8", "Building blocks · 8 of 13" for layer 6, "13 of 13" for layer 13: `shots/sheet-page-docs-architectures.jpg`, `shots/sheet-page-docs-blocks-6-platform.jpg`, `shots/sheet-page-docs-blocks-13-actors.jpg`) |
| 13 | A wrong cue recovered in one action | pass | `round.json` screen_only task-secret-fields: the wrong "6. Platform" (step 2) recovered by one click (step 3) |
| 14 | Unmistakable end state | not observed | no shot shows a task's target (`#journeys`, `#secretssecret`, the `part_block_removed` row) |
| 15 | Readable in every theme; key data ≥ 14 px | partial | both themes readable in all 42 sheets, axe serious 0 (`report.md`); by eye from the 1440x900 PNGs, under 14 px: the drawing's tables and node kinds (`shots/key-docs-architectures-1440x900-light-2.png`), table column heads in letter-spaced capitals and the contents column (`shots/key-docs-layers-workloads-1440x900-light-2.png`), eyebrows; sizes not measured by a tool |
| 16 | Focus follows the work | fail | `shots/fail-page-docs-blocks-6-platform-1440x900-light.jpg`: breadcrumb "Building blocks › 6. Platform", no sidebar entry marked; same on `shots/sheet-page-docs-cli.jpg`, `sheet-page-docs-boundary.jpg`, `sheet-page-docs-vision.jpg`; marked entry below the cut on `sheet-page-docs-layers-hosts.jpg`, `sheet-page-docs-layers-actors.jpg`. Filed: UXF-008 |

## 2. Findings filed

| id | title | severity | class | sessions | cost |
|---|---|---|---|---|---|
| UXF-006 | The Architectures page lists none of its 20 drawings and has no contents column, so the journeys drawing is not reached | S1 | affordance | none recorded; task-journeys-drawing | S |
| UXF-007 | Thirty tables of the docs scroll sideways in a box of their own | S1 | layout | none recorded; no task card, 106 gate-1 units | M |
| UXF-008 | The sidebar does not show the page the reader is on: one long tree for the whole site, cut off at the bottom | S1 | layout | none recorded; task-secret-fields, 41 of 42 pages | M |
| UXF-009 | Two pages per layer carry one label, and the sidebar offers only the format page | S2 | copy | none recorded; task-secret-fields | S |
| UXF-010 | Every page opens with a boxed header card whose lede the first paragraph repeats, pushing the content below the middle of the screen | S2 | noise | none recorded; every docs page, all 3 task cards | S |

Partials not filed (no time cost shown): 5, 12 (its theme part is UXF-004), 15.

UXF-001 to UXF-005 cite `shots/before-architectures-1440x900-light.png` and `-dark.png`; neither file
is in `ux/rounds/R-01/shots/`.

## 3. Decision

No decision this round: the round dir holds the measurements of one version only.

Decision: no view, R-01 measured no A and B.

## 4. Not observed

- 14 Unmistakable end state: no shot at a task's target. Next round: a shot at the step where the
  screen-only user stops, per task card, at 1440x900 in both themes.
- Recordings and questionnaire: none in R-01 (no sessions, no survey). Heuristics 6, 11 and 13 are
  judged from the screen-only user's traces and the layout-shift metric; a recorded session would
  show them on a person.
- Drawings with edges: every drawing in the R-01 shots is `cluster-api` (2 nodes, 0 edges), so edge
  selection and the drawing's own keyboard use were not seen. Next round: a key shot of `journeys`.
