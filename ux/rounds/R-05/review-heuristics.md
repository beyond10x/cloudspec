# R-05 heuristic review

8 pass, 6 partial, 1 fail, 1 not observed

Inputs: `report.md`, `round.json`, the 50 files of `shots/` (42 contact sheets of 4 frames each,
8 key shots; no failure shots, no gate failed), the 3 task cards, the operator notes, the findings
UXF-001 to UXF-020, the R-04 review and triage. No session was recorded and no survey ran in R-05
(no people, no paid levels): there is no recording to replay and no questionnaire result. The
screen-only user's traces in `round.json` stand in for recordings. No extra shots were taken (no
browser); crops of the sheets were made in a scratch directory outside the repository to read small
text. Sizes and positions are read by eye; no tool measured them. Source lines were read to confirm
where a text comes from.

Changed since R-04, seen in the shots: code blocks wrap again with flags whole, the usage block of
Commands shows every line within the column at both viewports (`shots/sheet-page-docs-cli.jpg`);
every format page of a layer with a block directory opens with "Blocks of this layer:" and a link,
the 2-3 page with two (`shots/sheet-page-docs-layers-infrastructure.jpg`); names in later columns
stay whole ("cloud.claims.InstanceHolder" on one line, `shots/sheet-page-docs-layers-resources.jpg`;
"api_key" whole, `shots/sheet-page-docs-layers-workload-ports.jpg`) and a dotted name in prose
breaks before its dot ("placement" / ".pools", `shots/sheet-page-docs-blocks-2-infrastructure.jpg`
at 1440x900). Scroll containers at the gating viewports fell from 286 to 178, at 1024x768 from 198 to
92 and at 390x844 from 110 to 0 (`report.md:48`, `:108-110`; R-04 `report.md:120-122`). New: in one light frame the usage block of Commands is
drawn dark (UXF-021); the Resources table's WHAT column is one or two words wide at 1280x800
(UXF-022).

## 1. Heuristics

| # | heuristic | verdict | evidence |
|---|---|---|---|
| 1 | One next thing | pass | `shots/sheet-page-home.jpg`: one filled button "Get started" beside three text links, all four frames; format pages open with one link to their block page (`shots/key-docs-layers-workloads-1440x900-light-1.png`, "Blocks of this layer: 5. Workloads blocks."); Previous / Next at the end of 8. Services and 13. Actors (`shots/sheet-page-docs-layers-services.jpg`, `shots/sheet-page-docs-layers-actors.jpg`) |
| 2 | State in words | pass | every sheet: breadcrumb and eyebrow in words, both themes; the marked sidebar entry on format pages ("5. Workloads", `shots/key-docs-layers-workloads-1440x900-dark-1.png`); the contents column marks "Checks" (`shots/key-docs-layers-workloads-1440x900-light-2.png`) |
| 3 | Nothing required hidden | partial | fixed: no line of the Commands usage block is cut at the column edge, 1280x800 included (`shots/sheet-page-docs-cli.jpg`, lower frames; UXF-019 closed). Unchanged: at 1440x900 the sidebar ends at "12. Evaluation" with no entry for Hosts, Building blocks or the design notes in view (`shots/key-docs-architectures-1440x900-light-1.png`; UXF-011, decided) |
| 4 | Stable layout | pass | `report.md:46-47`: layout_shift.after_ready max 0; layout_shift.load max 0.0261, under the bar 0.1 (0 in R-04; the report says it varies with machine load) |
| 5 | Provenance of every value | partial | text pages link their source under the lede (`docs/layers/workloads.md`, `shots/key-docs-layers-workloads-1440x900-light-1.png`); block pages name block and file (`cloud.identity in blocks/6-platform/identity.yaml`, `shots/sheet-page-docs-blocks-6-platform.jpg`). Unchanged: the drawing "cluster-api" has no link to its file (`shots/key-docs-architectures-1440x900-light-2.png`); kind `scope` has an empty WHAT cell (`shots/sheet-page-docs-blocks-3-scope.jpg`). Not filed, no time cost shown |
| 6 | Errors cheap | pass | `round.json` screen_only task-secret-fields: the format page reached at step 2 is left in 1 action by its own link "6. Platform blocks" (step 3) |
| 7 | Words the user can say | partial | fixed: later-column names whole, a dotted name breaks before the dot (sheets named above; UXF-018 closed). A flag in a wrapped code line keeps its dash but parts from its value: "[--scope" / "<scope>]" at 1280x800 (`shots/sheet-page-docs-cli.jpg`), "[--coverage" / "<file>]" at 1440x900 (`shots/sheet-page-docs-layers-kubernetes-manifests.jpg`); not filed, the line reads as written. Still: ids the reader cannot open, "(D7 A)" on 8. Services blocks, 11. Translation blocks and Hosts, "(D1 A)" on 2-3. Infrastructure and scope, "Decision D6 … (default A)" and `epic:realization` on 1. Contracts, `epic:translation`, `epic:ingestion` on 11. Translation, "D7 A", "decision D1, default A", "decision D2, default A" in the contents of Boundary (`shots/sheet-page-docs-blocks-8-services.jpg`, `shots/sheet-page-docs-blocks-11-translation.jpg`, `shots/sheet-page-docs-layers-hosts.jpg`, `shots/sheet-page-docs-layers-infrastructure.jpg`, `shots/sheet-page-docs-layers-contracts.jpg`, `shots/sheet-page-docs-layers-translation.jpg`, `shots/sheet-page-docs-boundary.jpg`; UXF-013 open) |
| 8 | The reader's time respected | partial | fixed: the end of a command line is read without a sideways scroll (`shots/sheet-page-docs-cli.jpg`). Left: task-rule-part-block takes 5 PageDowns from "Rules of the check" to its row, 7 actions, the same since R-02 (`round.json`; `part_block_removed` is row 47 of 74, `docs/cli.md:461`); not filed, a reader with the rule name from the refusal can use the browser's find. New: the WHAT column of the Resources table at 1280x800 reads one or two words per line (`shots/sheet-page-docs-layers-resources.jpg`; filed UXF-022) |
| 9 | Keyboard and pointer parity | pass | `report.md:14`, `:41`: gate 5 84 of 84, keyboard.misses 0, axe serious 0 |
| 10 | Recognition over recall | pass | every format page of a layer with a block directory links its block page under the lede (`shots/sheet-page-docs-layers-protocols.jpg` … `shots/sheet-page-docs-layers-actors.jpg`; 10. Runtimes and bindings and 12. Evaluation have none, and `blocks/` has no directory for layers 10 and 12); task-secret-fields down from 5/9/6 to 4/6/5 actions/looks/steps (`report.md:56`); the gallery's link list names each drawing (`shots/key-docs-architectures-1440x900-light-1.png`) |
| 11 | Calm by default | pass | no banner, toast or animated element in any of the 168 sheet frames; layout_shift after ready 0 (`report.md:46`). The dark usage block of UXF-021 may be a colour change at load; no shot shows it change |
| 12 | One state vocabulary | partial | unchanged: eyebrow counts mix schemes, "3 OF 8" on Architectures, "BUILDING BLOCKS · 8 OF 13" on 6. Platform blocks, "WORKLOADS · 2 OF 4" on 5. Workloads (`shots/key-docs-architectures-1440x900-light-1.png`, `shots/sheet-page-docs-blocks-6-platform.jpg`, `shots/key-docs-layers-workloads-1440x900-light-1.png`); only Platform ports has a contents heading "Contents" and numbered entries (`shots/sheet-page-docs-platform-ports.jpg`); on Layout the status `planned` is a pill badge "PLANNED" with a ring icon while `simulated`, `checked`, `observed`, `both` beside it are inline code (`shots/sheet-page-docs-layers-layout.jpg`). Not filed, no time cost shown |
| 13 | A wrong cue recovered in one action | pass | `round.json` screen_only task-secret-fields: the sidebar's "6. Platform" leads to the format page (step 2), recovered by one click on "6. Platform blocks" (step 3) |
| 14 | Unmistakable end state | not observed | no shot shows a task's target (`#journeys`, `#secretssecret` on `/docs/blocks/6-platform`, the `part_block_removed` row); the key shots of Architectures show `cluster-api` |
| 15 | Readable in every theme; key data ≥ 14 px | partial | both themes readable in all 42 sheets, axe serious 0 in both (`report.md:43`). New: in the frame 1280x800 light the usage block of Commands has a near-black body with light text inside a light page; light in the 1440x900 light frame and in R-03 and R-04 (`shots/sheet-page-docs-cli.jpg`; filed UXF-021). New: one-to-two-word lines in the WHAT column of Resources at 1280x800 (UXF-022). Under 14 px by eye: table column heads in letter-spaced capitals ("KIND", "FIELDS", "KUBERNETES PROBE", `shots/key-docs-layers-workloads-1440x900-light-2.png`), the drawing's legend and table heads (`shots/key-docs-architectures-1440x900-light-2.png`), the contents column and the eyebrows; not filed |
| 16 | Focus follows the work | fail | `shots/sheet-page-docs-blocks-6-platform.jpg`: breadcrumb "Building blocks › 6. Platform blocks", no sidebar entry marked; the same on every block page and on `sheet-page-docs-cli.jpg`, `sheet-page-docs-boundary.jpg`, `sheet-page-docs-vision.jpg`, `sheet-page-docs-platform-ports.jpg`, `sheet-page-docs-examples.jpg`. At 1440x900 the marked entry of 13. Actors lies below the visible sidebar (`sheet-page-docs-layers-actors.jpg`, a strip of the mark at the bottom edge); the group "Sources, targets and outputs" of Hosts, Rendered Kubernetes manifests, Rendering by layer and Derived runtime ports is not in view (`sheet-page-docs-layers-hosts.jpg`, `sheet-page-docs-layers-kubernetes-manifests.jpg`, `sheet-page-docs-layers-rendering.jpg`, `sheet-page-docs-layers-runtime-ports.jpg`). Covered by UXF-011 (decided, out of this unit); not filed again |

## 2. Findings filed

| id | title | severity | class | sessions | cost |
|---|---|---|---|---|---|
| UXF-021 | In the light theme at 1280x800 the usage block of Commands is drawn in the dark code colours | S3 | noise | none recorded; no task card reads the usage block | S |
| UXF-022 | With every name in a table kept whole, a prose column of the Resources table is one or two words wide at 1280x800 | S3 | layout | none recorded; no task card reads this table | S |

UXF-021 is new in R-05: the same frame is light in R-03 and R-04. Each sheet frame is its own page
load in its theme (`ux/tests/round-shots.spec.ts:19-25`), so it is not left over from a theme
switch. Whether the block stays dark or turns light after the 250 ms the shot waits is unknown; the
record says what would decide it. The swizzled `Token` of R-04
(`website/src/theme/CodeBlock/Line/Token/index.tsx`) is the change in that path; that it causes the
dark block is inferred, not checked.

UXF-022 follows from the R-04 fix of UXF-018 (`website/src/table-fit.ts:9-17`, names whole first):
the HOLDER names are whole and the WHAT column beside them got narrower than in R-04.

Partials not filed (no time cost shown): 5, 12, and the rule row of 8. Fails and partials already
covered by an open or decided record: 3 and 16 (UXF-011), 7 (UXF-013).

## 3. Decision

No decision this round: the round dir holds the measurements of one version only.

Decision: no view, R-05 measured no A and B.

## 4. Not observed

- 14 Unmistakable end state: no shot at a task's target, the same gap as R-01 to R-04. Next round:
  a shot at the step where the screen-only user stops, per task card, at 1440x900 in both themes.
- Recordings and questionnaire: none in R-05 (no sessions, no survey). Heuristics 6, 11 and 13 are
  judged from the screen-only user's traces and the layout-shift metric.
- UXF-021 over time: a shot is one moment 250 ms after load. Next round: the background of each
  code block in the light theme at load and 2 s later, or two shots of Commands at those times.
- Code blocks below the first screen: the sheets show first screens only, so only the blocks of
  What cloudspec is, Commands, Getting started, Examples and 9. Composition were seen. Next round:
  a key shot of the longest code block of each page that has one.
- Tables below the first screen: UXF-022 was seen on the one table whose first rows are in view;
  other tables with a long name beside a prose column, and the tables marked
  `cloudspec-table-names` or `cloudspec-table-tight`, were not seen.
- Drawings with edges: the key shots show only `cluster-api` (2 nodes, 0 edges), the same gap as
  R-01 to R-04. Next round: a key shot of `journeys`.
- Narrow viewports: 1024x768, 768x1024 and 390x844 have no contact sheet; heuristics 3, 15 and 16
  were not seen there, and the 92 scroll containers at 1024x768 (`report.md:108`) were not seen.
