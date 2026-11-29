# R-04 heuristic review

7 pass, 7 partial, 1 fail, 1 not observed

Inputs: `report.md`, `round.json`, the 50 files of `shots/` (42 contact sheets of 4 frames each,
8 key shots; no failure shots, no gate failed), the 3 task cards, the operator notes, the findings
UXF-001 to UXF-017, the R-03 review and triage. No session was recorded and no survey ran in R-04
(no people, no paid levels): there is no recording to replay and no questionnaire result. The
screen-only user's traces in `round.json` stand in for recordings. No extra shots were taken (no
browser). Sizes and positions are read by eye from the sheets and the 1440x900 PNGs; no tool
measured them. Source lines were read to confirm where a text comes from.

Changed since R-03, seen in the shots: flags in inline code stay whole ("[--coverage" on one line
in the paragraph of Rendered Kubernetes manifests, both viewports,
`shots/sheet-page-docs-layers-kubernetes-manifests.jpg`); first-column names stay whole
("shared.ArtifactDigest", "node_pool" on one line, `shots/sheet-page-docs-blocks-0-protocols.jpg`,
`shots/sheet-page-docs-blocks-2-infrastructure.jpg`); Architectures, Building blocks, 4. Resources,
12. Evaluation and 13. Actors no longer say their lede twice (`shots/sheet-page-docs-architectures.jpg`,
`shots/sheet-page-docs-blocks.jpg`, `shots/sheet-page-docs-layers-resources.jpg`,
`shots/sheet-page-docs-layers-evaluation.jpg`, `shots/sheet-page-docs-layers-actors.jpg`). New: code
blocks keep their lines and scroll sideways; the count of every scroll container rose from 178 to
286 at the gating viewports, 0 to 110 at 390x844 (`report.md:47`, `:109`; UXF-019).

## 1. Heuristics

| # | heuristic | verdict | evidence |
|---|---|---|---|
| 1 | One next thing | pass | `shots/sheet-page-home.jpg`: one filled button "Get started" beside three text links, all four frames; `shots/sheet-page-docs-layers-actors.jpg`, `shots/sheet-page-docs-layers-services.jpg`: Previous / Next at the page end |
| 2 | State in words | pass | every sheet: breadcrumb and eyebrow in words, both themes; the marked sidebar entry on format pages ("5. Workloads", `shots/key-docs-layers-workloads-1440x900-light-1.png`); the contents column marks "Checks" (`shots/key-docs-layers-workloads-1440x900-light-2.png`) |
| 3 | Nothing required hidden | partial | new: at 1280x800 the usage block of Commands cuts 7 of its first 12 lines at the right edge behind a fade ("[--covera", "[--bin", "--scope <scop"; `shots/sheet-page-docs-cli.jpg`, lower frames; filed UXF-019). Unchanged: the sidebar ends at "12. Evaluation" at 1440x900 with no entry for Building blocks, Commands, Examples or the design notes in view (`shots/key-docs-architectures-1440x900-light-1.png`; UXF-011, decided); "Secrets" on `/docs/blocks` needs a PageDown (`round.json` task-secret-fields step 4) |
| 4 | Stable layout | pass | `report.md` § Metrics: layout_shift.after_ready max 0, layout_shift.load max 0 |
| 5 | Provenance of every value | partial | text pages link their source under the title (`docs/layers/workloads.md`, `shots/key-docs-layers-workloads-1440x900-light-1.png`); block pages name block and file (`cloud.identity in blocks/6-platform/identity.yaml`, `shots/sheet-page-docs-blocks-6-platform.jpg`). Unchanged: the drawing "cluster-api" has no link to its file (`shots/key-docs-architectures-1440x900-light-2.png`); kind `scope` has an empty WHAT cell (`shots/sheet-page-docs-blocks-3-scope.jpg`). Not filed, no time cost shown |
| 6 | Errors cheap | pass | `round.json` screen_only task-secret-fields: the wrong page at step 2 is left in 1 action (step 3, "Building blocks") |
| 7 | Words the user can say | partial | fixed: flags whole (`shots/sheet-page-docs-layers-kubernetes-manifests.jpg`, `shots/sheet-page-docs-layers-runtimes.jpg`); first-column names whole (`shots/sheet-page-docs-blocks-0-protocols.jpg`). Left: names in later columns still break at every part, "cloud." / "claims." / "Instance" / "Holder" at 1280x800 (`shots/sheet-page-docs-layers-resources.jpg`), "api_" / "key" (`shots/sheet-page-docs-layers-workload-ports.jpg`); a break after a dot reads as a sentence end, "placement." / "pools" (`shots/sheet-page-docs-blocks-2-infrastructure.jpg`), "(cloud." / "architecture.Group.parent)" (`shots/sheet-page-docs-blocks-9-composition.jpg`), "127.0.0." / "1" (`shots/sheet-page-docs-layers-hosts.jpg`); filed UXF-018. Still: ids the reader cannot open, "(D7 A)" on 8. Services blocks, 11. Translation blocks and Hosts, "(D1 A)" on 2-3. Infrastructure and scope, "Decision D6 … (default A)" and `epic:realization` on 1. Contracts, `story:translate-kubernetes-round-3` on Rendered Kubernetes manifests (`shots/sheet-page-docs-blocks-8-services.jpg`, `shots/sheet-page-docs-blocks-11-translation.jpg`, `shots/sheet-page-docs-layers-hosts.jpg`, `shots/sheet-page-docs-layers-infrastructure.jpg`, `shots/sheet-page-docs-layers-contracts.jpg`, `shots/sheet-page-docs-layers-kubernetes-manifests.jpg`; UXF-013 open) |
| 8 | The reader's time respected | partial | fixed: the ledes are said once on the pages UXF-016 named (sheets listed above). Left: task-rule-part-block takes 5 PageDowns from "Rules of the check" to its row, unchanged since R-02 (`round.json`), not filed; the end of a command line on Commands needs a sideways scroll of its block (`shots/sheet-page-docs-cli.jpg`; UXF-019) |
| 9 | Keyboard and pointer parity | pass | `report.md`: keyboard.misses 0, gate 5 84 of 84, axe serious 0 (the sideways-scrolling code blocks raise no axe serious) |
| 10 | Recognition over recall | partial | the gallery's link list names each drawing (`shots/key-docs-architectures-1440x900-light-1.png`); contents columns on long pages (`shots/sheet-page-docs-cli.jpg`, `shots/sheet-page-docs-blocks-6-platform.jpg`). Left: 8. Services and 13. Actors name their block page in plain text, "on the page 8. Services blocks under Building blocks", with no link, and no format page links its block page (`shots/sheet-page-docs-layers-services.jpg`, `shots/sheet-page-docs-layers-actors.jpg`, `shots/sheet-page-docs-layers-platform.jpg`); task-secret-fields goes 6. Platform → Building blocks → PageDown → Secrets, 5 actions (`round.json`); filed UXF-020 |
| 11 | Calm by default | pass | no banner, toast or animated element in any of the 168 sheet frames; layout_shift 0 (`report.md`) |
| 12 | One state vocabulary | partial | unchanged: eyebrow counts mix schemes, "3 OF 8" on Architectures, "BUILDING BLOCKS · 8 OF 13" on 6. Platform blocks, "WORKLOADS · 2 OF 4" on 5. Workloads (`shots/key-docs-architectures-1440x900-light-1.png`, `shots/sheet-page-docs-blocks-6-platform.jpg`, `shots/key-docs-layers-workloads-1440x900-light-1.png`); only Platform ports has a contents heading "Contents" and numbered entries (`shots/sheet-page-docs-platform-ports.jpg`). Seen this round: on Layout the status value `planned` is drawn as a pill badge "PLANNED" with a ring icon while `simulated`, `checked`, `observed`, `both` beside it are inline code (`shots/sheet-page-docs-layers-layout.jpg`; source `docs/layers/layout.md:13` writes all five as code). Not filed, no time cost shown |
| 13 | A wrong cue recovered in one action | pass | `round.json` screen_only task-secret-fields: the sidebar's "6. Platform" (step 2, the format page) recovered by one click (step 3) |
| 14 | Unmistakable end state | not observed | no shot shows a task's target (`#journeys`, `#secrets` on `/docs/blocks/6-platform`, the `part_block_removed` row); the key shots of Architectures show `cluster-api` |
| 15 | Readable in every theme; key data ≥ 14 px | partial | both themes readable in all 42 sheets, axe serious 0 (`report.md`). Under 14 px by eye: table column heads in letter-spaced capitals ("KIND", "FIELDS", "KUBERNETES PROBE", `shots/key-docs-layers-workloads-1440x900-light-2.png`), the drawing's legend and table heads (`shots/key-docs-architectures-1440x900-light-2.png`), the contents column and the eyebrows. Names over three and four lines in a later column (UXF-018) |
| 16 | Focus follows the work | fail | `shots/sheet-page-docs-blocks-6-platform.jpg`: breadcrumb "Building blocks › 6. Platform blocks", no sidebar entry marked; the same on every block page and on `sheet-page-docs-cli.jpg`, `sheet-page-docs-boundary.jpg`, `sheet-page-docs-vision.jpg`, `sheet-page-docs-platform-ports.jpg`, `sheet-page-docs-examples.jpg`. At 1440x900 the marked entry of 13. Actors lies below the visible sidebar (`sheet-page-docs-layers-actors.jpg`, a strip of the mark at the bottom edge); the group "Sources, targets and outputs" of Hosts, Rendered Kubernetes manifests, Rendering by layer and Derived runtime ports is not in view (`sheet-page-docs-layers-hosts.jpg`, `sheet-page-docs-layers-kubernetes-manifests.jpg`, `sheet-page-docs-layers-rendering.jpg`, `sheet-page-docs-layers-runtime-ports.jpg`). task-secret-fields: actions 5, looks 9, steps 6, the same as R-02 and R-03 (`report.md` § Screen-only user). Covered by UXF-011 (decided, out of this unit); not filed again |

## 2. Findings filed

| id | title | severity | class | sessions | cost |
|---|---|---|---|---|---|
| UXF-018 | Names outside a table's first column still break at every part, and a break after a dot reads as the end of a sentence | S3 | layout | none recorded; no task card reads these cells | S |
| UXF-019 | Since code blocks keep their lines, long command lines are cut at the column edge and their blocks scroll sideways, on Commands and other pages | S2 | layout | none recorded; no task card reads a command | M |
| UXF-020 | A format page names its building-block page in plain text, not as a link, so the reader goes back through Building blocks | S3 | affordance | none recorded; task-secret-fields of the screen-only user | S |

UXF-018 holds the two cases of UXF-017 (closed) that lie outside the first column
(`docs/layers/resources.md:11-12`, `docs/layers/workload-ports.md:11`); the UXF-017 asset checks
first columns only.

UXF-019 follows from the R-03 fix of UXF-015 (`website/src/site.css:21`). Gate 1 allows a code
block to scroll (`ux/adapter.ts:36`, `AGENTS.md` § Documents), and the owner's verdict before R-01
asked to remove nested scroll boxes; the record leaves that choice to the triage.

UXF-020: the two plain-text mentions came in with the R-03 fix of UXF-016
(`docs/layers/services.md:5`, `docs/layers/actors.md:5`).

Partials not filed (no time cost shown): 5, 12, 15. Fails and partials already covered by an open
or decided record: 3 and 16 (UXF-011), 7 (UXF-013).

## 3. Decision

No decision this round: the round dir holds the measurements of one version only.

Decision: no view, R-04 measured no A and B.

## 4. Not observed

- 14 Unmistakable end state: no shot at a task's target, the same gap as R-01 to R-03. Next round:
  a shot at the step where the screen-only user stops, per task card, at 1440x900 in both themes.
- Recordings and questionnaire: none in R-04 (no sessions, no survey). Heuristics 6, 11 and 13 are
  judged from the screen-only user's traces and the layout-shift metric.
- Code blocks below the first screen: the counts of `report.md:61-64` and `:105-109` say how many
  boxes scroll, not which, and the sheets show first screens only; only the usage block of
  Commands was seen cut. Next round: a key shot of each code block that scrolls sideways at
  1280x800, and the element list behind the count.
- Drawings with edges: the key shots show only `cluster-api` (2 nodes, 0 edges), the same gap as
  R-01 to R-03. Next round: a key shot of `journeys`.
- The tables marked `cloudspec-table-tight` and `cloudspec-table-names` (Boundary, Platform ports):
  not in any first screen, so heuristics 7 and 15 were not judged there.
- Narrow viewports: 1024x768, 768x1024 and 390x844 have no contact sheet; heuristics 3, 15 and 16
  were not seen there, and the 110 scroll containers at 390x844 were not seen.
