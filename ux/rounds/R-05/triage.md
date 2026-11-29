# R-05 triage

Inputs: `report.md` and `round.json` of this round (the build of `fb308c7`), `review-heuristics.md`
and `review-report.md`. Levels not run: L4, L5, L6, L8 and the survey (no people, no paid levels).

## Stop

The hill climb stops here: R-05 is the last round the brief allows, no S1 or S2 finding is open
(UXF-011, S2, is decided and needs `website/sidebars.ts`, which is out of this unit), and R-05
improved no ratchet key against the baseline taken from its own build. No change set is built in
this round.

## Open findings

| id | severity | what | why not built |
|---|---|---|---|
| UXF-013 | S3 | decision and planning ids in the format pages and block sources | content of the format |
| UXF-021 | S3 | in the light theme a code block paints the dark code colours until hydration (measured: `rgb(12, 21, 22)` at load, `rgb(244, 247, 244)` 250 ms later, both gating viewports) | last round |
| UXF-022 | S3 | with every name kept whole, the prose column of the Resources table is one or two words wide at 1280x800 | last round |
| UXF-011 | S2, decided | the sidebar is one long tree and scrolls its links on every docs page | needs `website/sidebars.ts` |

## Not filed

- Command lines wrap with a flag whole but its value on the next line ("--out" / "<submission.json>"),
  and a wrapped line is indented two spaces less than a written continuation (report review § 2).
- task-secret-fields keeps one detour through the format page (the sidebar of UXF-011);
  task-rule-part-block keeps 5 PageDowns on Commands.

## Tool defects not fixed

T1 (commit line counted in the build node's copy), T2 (the measured-only axe column prints 0 for
"not run"), T3 (the gate table heading names both viewports for gate 5, which runs at 1440x900), T4
(layout shift read once per page and theme), T5 (contact sheets do not wait for hydration), T6 (the
"last round" cell of a new key reads "–"; `trend.md` has no column for allowed boxes), and from
earlier rounds: bare headings of empty sections, the path column lists clicks only, contact sheets
are first screens only, no measure of the tables `table-fit.ts` marks.
