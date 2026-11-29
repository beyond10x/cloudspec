# R-03 heuristic review

8 pass, 6 partial, 1 fail, 1 not observed

Inputs: `report.md`, `round.json`, the 50 files of `shots/` (42 contact sheets of 4 frames each,
8 key shots; no failure shots, no gate failed), the 3 task cards, the operator notes, the findings
UXF-001 to UXF-014. No session was recorded and no survey ran in R-03 (no people, no paid levels):
there is no recording to replay and no questionnaire result. The screen-only user's traces in
`round.json` stand in for recordings. No extra shots were taken (no browser). Sizes and positions
below are read by eye from the 1440x900 PNGs and the sheets; no tool measured them. Source lines
were read to confirm where a text comes from.

Changed since R-02, seen in the shots: table cells keep their words whole ("0. Protocols blocks",
"CONTAINMENT", "direction", "addressing" on one line each: `shots/sheet-page-docs-blocks.jpg`,
`shots/sheet-page-docs-layers-resources.jpg`, `shots/sheet-page-docs-layers-workload-ports.jpg`,
`shots/sheet-page-docs-layers-protocols.jpg`); the page header stands without a box and the first
content starts at about y≈370 on 5. Workloads (`shots/key-docs-layers-workloads-1440x900-light-1.png`);
building-block pages are titled "N. Name blocks" and say their lede once
(`shots/sheet-page-docs-blocks-6-platform.jpg`); in dark the drawing's cards take the site's
surface and text colours (`shots/key-docs-architectures-1440x900-dark-2.png`).

## 1. Heuristics

| # | heuristic | verdict | evidence |
|---|---|---|---|
| 1 | One next thing | pass | `shots/sheet-page-home.jpg`: one filled button "Get started" beside three text links, all four frames; `shots/sheet-page-docs-layers-actors.jpg`, `shots/sheet-page-docs-layers-services.jpg`: Previous / Next at the page end |
| 2 | State in words | pass | every sheet: a breadcrumb and an eyebrow in words, both themes; the marked sidebar entry on format pages (`shots/key-docs-layers-workloads-1440x900-light-1.png`: "5. Workloads"); the contents column marks the section in view ("Checks", `shots/key-docs-layers-workloads-1440x900-light-2.png`) |
| 3 | Nothing required hidden | partial | the 20 drawings are linked at the top of Architectures (`shots/key-docs-architectures-1440x900-light-1.png`, y≈446 to 472); no table hides a column (gate 1, 168 of 168). Left: at 1440x900 the sidebar ends at "12. Evaluation" (y≈876) and has no entry for Building blocks, Commands, Examples or the design notes in view (same shot; UXF-011, decided); on `/docs/blocks` the "Secrets" link is out of view and needs a PageDown (`round.json` task-secret-fields steps 4 to 5, glance 3) |
| 4 | Stable layout | pass | `report.md` § Metrics: layout_shift.after_ready max 0, layout_shift.load max 0 |
| 5 | Provenance of every value | partial | text pages link their source under the title (`shots/key-docs-layers-workloads-1440x900-light-1.png`: `docs/layers/workloads.md`); block pages name block and file (`cloud.identity in blocks/6-platform/identity.yaml`, `shots/sheet-page-docs-blocks-6-platform.jpg`). The drawing section "cluster-api" still has no link to its file in view (`shots/key-docs-architectures-1440x900-light-2.png`); the kind `scope` has an empty WHAT cell (`shots/sheet-page-docs-blocks-3-scope.jpg`). Not filed, no time cost shown |
| 6 | Errors cheap | pass | `round.json` screen_only task-secret-fields: the wrong page at step 2 is left in 1 action (step 3, "Building blocks") |
| 7 | Words the user can say | partial | fixed: no word split inside a table cell in any of the 168 sheet frames; block pages "6. Platform blocks" apart from "6. Platform" (`shots/sheet-page-docs-blocks-6-platform.jpg`, `shots/sheet-page-docs-layers-platform.jpg`). New: command flags break after a dash, "cargo run -" / "p cloudspec" on Getting started at 1440x900, "[--" / "coverage <file>]" in the usage block of Commands at 1280x800 (`shots/sheet-page-docs-getting-started.jpg`, `shots/sheet-page-docs-cli.jpg`; filed UXF-015); names wrap at every part in a narrow column, "shared.Artifact" / "Digest", "node_" / "pool" (`shots/sheet-page-docs-blocks-0-protocols.jpg`, `shots/sheet-page-docs-blocks-2-infrastructure.jpg`; filed UXF-017). Still: ids the reader cannot open, "(D7 A)" on 8. Services blocks and 11. Translation blocks, "(D1 A)" on 2-3. Infrastructure and scope, "Decision D6 … (default A)", `epic:realization (.engineering/planning/epic/realization.md)` (`shots/sheet-page-docs-blocks-8-services.jpg`, `shots/sheet-page-docs-blocks-11-translation.jpg`, `shots/sheet-page-docs-layers-infrastructure.jpg`, `shots/sheet-page-docs-layers-contracts.jpg`, `shots/sheet-page-docs-platform-ports.jpg`; UXF-013 open) |
| 8 | The reader's time respected | partial | fixed: no header card; the block pages say their lede once (`shots/sheet-page-docs-blocks-6-platform.jpg`). Left: the format pages open with a bullet that says the lede again, and 13. Actors holds nothing else ("Layer 13: cloudspec's actor set." then "13 actors: cloudspec's actor set.", `shots/sheet-page-docs-layers-actors.jpg`; also 4. Resources, 12. Evaluation, `shots/sheet-page-docs-layers-resources.jpg`, `shots/sheet-page-docs-layers-evaluation.jpg`); Architectures and Building blocks repeat their lede in the first paragraph (`shots/sheet-page-docs-architectures.jpg`, `shots/sheet-page-docs-blocks.jpg`); filed UXF-016. task-rule-part-block: 5 PageDowns from "Rules of the check" to its row (`round.json`), unchanged since R-02, not filed |
| 9 | Keyboard and pointer parity | pass | `report.md`: keyboard.misses 0, gate 5 84 of 84 |
| 10 | Recognition over recall | pass | the gallery's link list names each drawing (`shots/key-docs-architectures-1440x900-light-1.png`); a contents column on the long pages (`shots/sheet-page-docs-cli.jpg`, `shots/sheet-page-docs-platform-ports.jpg`, `shots/sheet-page-docs-blocks-6-platform.jpg`); task-journeys-drawing 2 actions (`round.json`) |
| 11 | Calm by default | pass | no banner, toast or animated element in any of the 168 sheet frames; layout_shift 0 (`report.md`) |
| 12 | One state vocabulary | partial | fixed: the drawing's cards in dark take the site's surface, lines and text (`shots/key-docs-architectures-1440x900-dark-2.png`, y≈280 to 900). Left: eyebrow counts mix schemes, "3 OF 8" on Architectures, "BUILDING BLOCKS · 8 OF 13" on 6. Platform blocks, "WORKLOADS · 2 OF 4" on 5. Workloads (`shots/key-docs-architectures-1440x900-light-1.png`, `shots/sheet-page-docs-blocks-6-platform.jpg`, `shots/key-docs-layers-workloads-1440x900-light-1.png`); the contents column of Platform ports has a heading "Contents" and numbered entries, no other page has (`shots/sheet-page-docs-platform-ports.jpg`). Not filed, no time cost shown |
| 13 | A wrong cue recovered in one action | pass | `round.json` screen_only task-secret-fields: the sidebar's "6. Platform" (step 2, the format page) recovered by one click (step 3) |
| 14 | Unmistakable end state | not observed | no shot shows a task's target (`#journeys`, `#secrets` on `/docs/blocks/6-platform`, the `part_block_removed` row); the key shots of Architectures show `cluster-api` |
| 15 | Readable in every theme; key data ≥ 14 px | partial | both themes readable in all 42 sheets, axe serious 0 (`report.md`). Under 14 px by eye: table column heads in letter-spaced capitals ("KIND", "FIELDS", "KUBERNETES PROBE", `shots/key-docs-layers-workloads-1440x900-light-2.png`), the drawing's legend, column heads and cells (`shots/key-docs-architectures-1440x900-light-2.png`), the contents column and the eyebrows. Names over two or three lines in a narrow column (UXF-017) |
| 16 | Focus follows the work | fail | `shots/sheet-page-docs-blocks-6-platform.jpg`: breadcrumb "Building blocks › 6. Platform blocks", no sidebar entry marked; the same on every block page and on `sheet-page-docs-cli.jpg`, `sheet-page-docs-boundary.jpg`, `sheet-page-docs-vision.jpg`, `sheet-page-docs-platform-ports.jpg`. At 1440x900 the marked entry of 13. Actors lies below the visible sidebar (`sheet-page-docs-layers-actors.jpg`, a strip of the mark at the bottom edge), and the group of Hosts, Rendering by layer and Derived runtime ports is not in view (`sheet-page-docs-layers-hosts.jpg`, `sheet-page-docs-layers-rendering.jpg`, `sheet-page-docs-layers-runtime-ports.jpg`). task-secret-fields still takes the sidebar's "6. Platform" first: actions 5, looks 9, steps 6, the same as R-02 (`report.md` § Screen-only user). Covered by UXF-011 (decided, deferred); not filed again |

## 2. Findings filed

| id | title | severity | class | sessions | cost |
|---|---|---|---|---|---|
| UXF-015 | Command lines and flags in code break after a dash, on Getting started, Commands, Hosts and Rendered Kubernetes manifests | S2 | layout | none recorded; no task card types a command | not estimated |
| UXF-016 | Format pages, Architectures and Building blocks say their lede again in the first bullet or paragraph; 13. Actors says nothing else | S3 | copy | none recorded; task-secret-fields passes `/docs/blocks` | not estimated |
| UXF-017 | A table's name column is a few letters wide, so its names wrap at every part while the next column has room | S3 | layout | none recorded; no task card | not estimated |

Cost is not estimated in this review; the triage sets it.

UXF-015 holds the `/docs/cli` usage case that UXF-012 named as related; in a table cell the break
after a dash comes from `website/src/rehype-table-breaks.ts:4`. UXF-017 follows from the R-02 fix of
UXF-012: a name breaks only between its parts, and nothing gives its column the width of the whole
name.

Partials not filed (no time cost shown): 5, 12, 15. Fails and partials already covered by an open
or decided record: 3 and 16 (UXF-011), 7 (UXF-013).

## 3. Decision

No decision this round: the round dir holds the measurements of one version only.

Decision: no view, R-03 measured no A and B.

## 4. Not observed

- 14 Unmistakable end state: no shot at a task's target, the same gap as R-01 and R-02. Next round:
  a shot at the step where the screen-only user stops, per task card, at 1440x900 in both themes.
- Recordings and questionnaire: none in R-03 (no sessions, no survey). Heuristics 6, 11 and 13 are
  judged from the screen-only user's traces and the layout-shift metric; a recorded session would
  show them on a person.
- Drawings with edges: the key shots show only `cluster-api` (2 nodes, 0 edges), so edge selection
  and the drawing's keyboard use were not seen, the same gap as R-01 and R-02. Next round: a key
  shot of `journeys`.
- The tables marked `cloudspec-table-tight` (Boundary at both gating viewports, Platform ports at
  1280x800, where words break anywhere): the sheets show first screens only and neither table is in
  them, so heuristics 7 and 15 were not judged there. Next round: a key shot of each tight table.
- Narrow viewports: 1024x768, 768x1024 and 390x844 are measured in `report.md` but have no contact
  sheet, so heuristics 3, 15 and 16 were not seen there.
