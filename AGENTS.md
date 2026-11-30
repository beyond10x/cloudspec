# cloudspec: rules for agent sessions in this repository

These add to the shared beyond10x agent rules and do not loosen them.

## What this repository is

cloudspec is the specification level for infrastructure and cloud architectures: layered building
blocks written in ESS, architecture documents composed from them, KPIs per block, simulation and
search, ingestion of a live Kubernetes cluster into an architecture, and the ports a target must
serve to realize one. Its directories are listed in `docs/boundary.md` § Layout. A source
(a Compose file, a Helm chart, Kubernetes manifests, an ESS system, an agenticspec deployment
bundle) is a deployment artifact read by an inbound translator; no source tool gets a role beyond
that.

Status: planning, first code and the blocks moved in. The plan is `.engineering/planning/`
(`vision:cloudspec` and its epics). Code: `crates/cloudspec-sim/` (moved from weft) and
`crates/cloudspec/` (a first slice of translation and generation). Specification: `blocks/`, the
ESS system `cloud` moved from weft without its run-time records (`docs/boundary.md` § Moved). No
new code is written before the specification of what it implements.

## Layout

- `.engineering/`: the AEP planning store (`aep.project/5`, git store).
- `docs/vision.md`: the capabilities, each with what exists today and what is missing.
- `docs/boundary.md`: what moves here from weft, what stays in weft, what cloudspec takes from ESS,
  and the coupling that blocks a clean cut.
- `docs/layers.md`: the layer stack, bottom up (protocols, contracts of managed services, then
  the blocks from weft), the layer rule, and the index of the format pages `docs/layers/*.md`:
  one page per layer or group of layers, and one each for hosts, rendered Kubernetes manifests,
  rendering, derived runtime ports and the layout below. A citation `docs/layers.md § <section>`
  names a section of one of those pages; its § Pages lists each with its page.
- `docs/getting-started.md`, `docs/cli.md`, `docs/examples.md`, `docs/secrets.md`: the user pages of the
  documentation site; `website/`: the site (§ Documents).
- `blocks/`: one ESS system `cloud`: `blocks/system.yaml`, `blocks/ess-inputs.yaml`,
  `blocks/components.yaml`, one domain per block in `blocks/<N>-<layer>/<block>.yaml`. The layers
  are in `docs/layers.md`.
- `contracts/<pack>/<contract>.yaml` (`cloudspec-contract/1`): the contract packs (`core`, the
  layer 1 contracts; `ci`), compiled into the CLI by `crates/cloudspec/build.rs`; the built-in
  contracts the architecture check reads (`docs/layers.md` § Contract documents and packs).
- `scripts/check-layers.sh`: the layer check of `blocks/` and `contracts/`; it fails on any
  violation and warns on a higher block named in a comment. `scripts/test-layers.sh` runs it on
  `blocks/` and on `scripts/fixtures/layers/`.
- `docs/renames/`: one JSON list per change that renames or moves items of `blocks/`
  (`[{"old", "new"}]`, qualified names, sorted by old). `scripts/check-renames.sh` checks that each
  old name is gone and each new one exists; `scripts/test-renames.sh` proves its refusals.
- `scripts/check-state.sh` (`task check:state`): every change of an entity or a type of `blocks/`
  since its state baseline (the revision of the oldest state a runtime still holds) reads the rows
  stored under it: an added field is Optional and its summary says what absent means on an old
  row, no invariant is added, no field is removed or narrowed. It decides what `ess verify diff
  --compatibility` rates `unknown` for history. A break moves the baseline in the same change.
  `scripts/test-state.sh` proves its refusals on `scripts/fixtures/state/`.
- `scripts/check-outcomes.sh` (`task check:outcomes`): no command of `blocks/` declares an
  outcome an earlier one always answers first. It refuses a `when_related` with `exists: false`
  on the subject's own row (via the identity the command updates, moves or deletes the row by)
  beside an `unknown_instance` outcome, which answers that case first; a guard on the subject's
  row reads it as the subject (`when_subject`) or as a row set by its identity, never through
  `via`. `scripts/test-outcomes.sh` proves it on `scripts/fixtures/outcomes/` (`live`, `dead`).
- `scripts/vendor.sh`: a renamed copy of the blocks for another system (identifiers and `wire:`
  names), with `cloud.lock`; `--exclude` leaves a file out and the lock records it.
  `scripts/test-vendor.sh` proves it.
- `Taskfile.yml`: `task check` is the gate. It prints the wall time of each step
  (`scripts/step-time.sh`) and ends with the list of them. `scripts/test-gate-tools.sh`
  (`task check:gate-tools`) proves `scripts/step-time.sh`, `scripts/check-debuginfo.sh` and the
  CPU sets of `ux/test-step.sh`.
- `.cargo/config.toml`: the build profile every machine and the forge use (§ Builds and tests).
- `crates/cloudspec-sim/`: the in-memory explorer, simulator and search over an ESS spec (from
  weft's `tools/sim`, with its history). Root `Cargo.toml` is the workspace of `crates/*`;
  `task check:rust` tests every crate.
- `crates/cloudspec/`: the `cloudspec` CLI, a first slice: `translate agenticspec` (an
  `agenticspec-deployment/1` bundle to a `cloudspec-architecture/2` document), `translate
  kubernetes` (a directory of rendered manifests, a Helm chart rendered before and never by a
  test, to the same; `src/translate/kubernetes.rs`, `docs/layers.md` § Rendered Kubernetes
  manifests), `generate kubernetes`
  (plain manifests, one file per object, and the coverage report beside the directory as
  `<dir>.coverage.json`), `generate weft` (the
  `cloudspec-weft-submission/1` document, `docs/layers.md` § 11), `generate systemd` (the units
  of one scope and the coverage report beside them the same way, `docs/layers.md` § systemd units) and `check kubernetes` (R68 of
  `story:generate-out-kubernetes`). The constructs it uses are listed in its `src/main.rs`.
  `check [--json] [--strict] [--load <profile>] [--binding <file>] [--known <file>]
  [--repositories <dir>] <architecture>...` is the architecture check
  (`src/arch/`, `docs/layers.md` § Layout); `translate`, `generate` and `render` run it and refuse
  on a violation. `check --json
  [--strict] [--known <file>] [--repositories <dir>] --batch [--binding-beside] <path>...` checks
  many documents in one run for metaspec's search: one
  answer `{"results": [...]}`, each entry byte for byte the object `check --json <path>` prints
  for that path alone (a test compares them), exit 1 when an entry is not valid, exit 2 and no
  answer on a usage error. metaspec's pack manifest, not this repository, declares the batch and
  its `limit`. `simulate --load <profile> --seed <n> [--json] [--detail] <architecture>` runs
  the seeded load model (`src/simulate.rs`, `story:simulate-load-model`, `docs/layers.md`
  § Simulate) and prints one line `{"kpis", "per_part", "per_journey"}` with the six
  `cloud.*` KPIs: no timing, no path, the same bytes for the same seed. Exit 1 and `{"error"}`
  when the check refuses the architecture or the profile, exit 2 and no answer on a usage error.
  metaspec accepted these keys and exit codes; do not change them. A profile whose journey lists
  `requests` (each an entry part, a share and a path) adds `per_route` (the four
  `cloud.route_*` figures per part: the part and everything behind it); without `requests` the
  answer is byte for byte `fixtures/simulate/golden/` (`story:journey-requests-and-route-latency`).
  A profile whose journey declares a `session` (a hold time and the parts it holds, each with
  `parts.<part>.sessions` per instance, a whole number or `unlimited`) adds `per_session` (the four `cloud.sessions_*` figures
  per held part); without one the answer keeps its bytes (`story:held-sessions`).
  `--detail` (mean wait and service per part) is outside that answer. It reads `translation/block-service.yaml` once per
  run. `simulate ... --batch <architecture>...` (`story:simulate-batch`) runs many paths under
  the one profile and seed: one line `{"results": [...]}`, each entry byte for byte the line a
  single run of that path prints (a test compares them), exit 1 when an entry is an error
  object, 2 and no answer on a usage error. Like `check --batch`, metaspec's manifest declares
  its `limit`; the CLI sets none. `compare --measured <snapshot> --simulated <simulate json>
  [--tolerance <file>] [--seed <n>] [--json]` (`src/kpi/`, `story:measured-snapshots`,
  `docs/layers/measured.md`) compares a `cloudspec-measured/1` snapshot with a simulate answer per
  KPI: measured, simulated, difference, within or outside its tolerance (`cloudspec-tolerance/1`,
  default `{relative: 0.25}`); a figure not measured or not simulated is not comparable, never
  within; exit 1 when a comparable figure is outside, 2 on a usage error or a snapshot the check
  refuses; `--json` prints `cloudspec-compare/1`. It reads `per_route` and `per_session` (a part's `cloud.sessions_*` figures) of the answer when simulate
  reports them; a `no_field` figure with a value is listed apart as no KPI yet, never compared. `check` also takes a `cloudspec-kpi-binding/1` (a KPI of `kpis/catalogue.yaml`
  bound to an opaque query with a free-text language label) and a snapshot; cloudspec runs no
  query and names no query engine. What it knows
  about the format is `crates/cloudspec/format/table.yaml`, compiled with the runtime ports of
  `format/ports.yaml` against `blocks/` into `format/format.json` by `task format`; every construct
  of the table names the ports it needs or a note why (`docs/layers.md` § Derived runtime ports);
  `task check:format` fails when `blocks/`, the table or the ports changed since, so a change of
  `blocks/` runs `task format` in the same change.
  `reference --ir <blocks-ir.json> --blocks <dir> --contracts <dir> --format <format.json> --out
  <dir> [--source-base <url>] [--page-bound <elements>]` (`src/reference.rs`) writes the
  building-block reference of the site: one Markdown page per layer directory of `blocks/` (more
  for a layer over the page bound, § Documents) and an index, each block with its
  kinds and their fields (from `format.json`), actors, entities with fields, types, lifecycle
  states and moves, commands with actor and outcomes, events, types and views (from the compiled
  IR), each contract with its kinds and every field its document declares (a test fails when one
  is missing from its page). It refuses, writing
  nothing, a domain outside a numbered directory and a kind with neither a domain of the IR nor a
  contract. Its tests read the mini system `fixtures/reference/` (compiled `ir.json`, golden
  pages, both made by `task fixtures`).
- `translation/accepts.yaml` (`cloudspec-accepts/1`): the accepted workload kinds, shapes and
  roles, and per inbound translator the source kinds it maps with the refusal name of each one it
  does not (`story:accepted-kinds-and-roles`). It is compiled into the CLI; a translator decides
  by it alone.
- `translation/kubernetes-kinds.yaml` (`cloudspec-kubernetes-kinds/1`): what `translate
  kubernetes` makes of each `apiVersion` and `kind`, a construct of the format table, a field of
  the binding or `ignored` with its reason (`story:kubernetes-kinds-table`, `docs/layers.md` § The
  kinds table). Compiled into the CLI; a kind not listed is foreign. A new kind is a new row.
- `translation/block-service.yaml` (`cloudspec-block-service/1`): the default service figures
  per block kind (service time, concurrency, error rate) for the load model
  (`story:load-profile-format`, `docs/layers.md` § Service figures). A test fails when it names a
  block or kind the format table does not know.
- `kpis/catalogue.yaml` (`cloudspec-kpis/1`): one row per KPI with `id`, `block`, `measures` (the
  measure kind), `over`, `unit`, `summary`, `how`, `direction`, `gate` (bool), `reads` (events of
  the blocks), `status`, in a list `kpis`; metaspec reads it through its manifest's `kpis.path`.
  The `cloud.*` rows are `status: simulated`: `cloudspec simulate` computes them. One row per
  rule of the check, its name as `id`, is `status: checked`: the counts of `check --json`. So are
  the three KPIs the check measures on an architecture beside the counts (`src/arch/measured.rs`:
  `requested_cpu`, `requested_memory`, `spread_headroom`), each with a row in `docs/cli.md` § KPIs
  of the check. A test fails when a KPI either command reports has no row with a direction
  (`tests/kpis/`). A KPI of a contract is a row with `block` the contract and `status: planned` (a
  runtime that plays the contract measures it); a contract with one row has a row for each of its
  KPIs, `reads` its event.
- `architectures/` (`cloudspec-architecture/2`): the hand-written architectures, composed
  documents (`parts`, each naming its `kind` alone, its block worked out from the kind; `links`,
  `border`, containment by `in` or `per`), one per file, `architectures/<name>.yaml`
  (`minimal.yaml` is the valid example the broken ones are made from). metaspec reads a pack by
  this layout, so a change of a path here is a change for metaspec too. The `--binding` file of one beside it as `<name>.binding.yaml`; a contract document one
  names by a relative `from` beside it as `<contract>.contract.yaml`; a load profile
  (`cloudspec-load/1`, `cloudspec check --load`, `cloudspec simulate`) beside it as
  `<name>.load.yaml`; without `run` a profile runs 300 s with a warm-up of 30 s.
  `architectures/broken/`: `<rule>.yaml`, one architecture per rule of the architecture check,
  refused for that rule alone, with a contract document it names beside it as
  `<rule>.contract.yaml`; a rule of the load profile has `<rule>.load.yaml` instead, checked with
  `architectures/journeys.yaml`; a rule that reads a binding (`--binding`) has its binding beside
  as `<rule>.binding.yaml`. A rule of a KPI binding or a measured snapshot has such a
  document as `<rule>.yaml` instead. A reader of the architectures takes `architectures/*.yaml`
  without `*.binding.yaml`, `*.contract.yaml` and `*.load.yaml`. A
  test fails when a rule has no broken file, a hand-written architecture lies under
  `fixtures/cloudspec/`, or no architecture carries a value a search may change (`{value,
  vary}`; metaspec's search refuses a pack without one; `journeys.yaml` marks replicas).
  Layout and fields: `docs/layers.md` § Layout.
- `ux/`: the UI check of the documentation site (§ Documents).
- `fixtures/`: `agenticspec/` (input bundles with `SHA256SUMS`; a bundle copied from agenticspec
  has a `SOURCE` file with the repository and commit), `kubernetes-in/` (rendered manifests
  `translate kubernetes` reads, `<case>/`, written by hand, synthetic and neutral, and the
  architecture of node pools `--pools` reads for a case beside it as `<case>.pools.yaml`), `cloudspec/`
  (the architectures `translate agenticspec` and `translate kubernetes` wrote,
  `<case>/<stem>.yaml` with `<stem>.coverage.json`, and the
  `--binding` files of the bundles, `<name>.binding.yaml`: the runtime of role
  `agent-runtime`, an `image_build` provider with its built images, the target's registry, the
  resource of a device kind),
  `ess/` (the bindings `directory.binding.yaml` and `artifact.binding.yaml` of
  `architectures/ess-system.yaml` for `generate kubernetes`, and the made-up system files
  `pool/` and `ledger/` the first names, relative to it),
  `kubernetes/` (golden manifests, `<case>/` with `<case>.coverage.json` beside; `broken/<case>/`, the
  files that, laid over `refs/` and its coverage, make one
  refusal of the check),
  `weft/` (architectures and golden weft submissions; `every.yaml` reaches each row of the table;
  `model-gateway-host-secrets.yaml` is `architectures/model-gateway-host.yaml` with secret
  variables, a test compares the two; `broken/<rule>.yaml`, refused by `generate weft` for a rule
  outside the table alone, or by the check it runs first, writing nothing),
  `render/` (architectures, check results and coverage the page is drawn from, and golden page
  models), `systemd/` (golden units: `host-daemon/<scope>/` and `host-pool/<scope>/` with
  `<scope>.coverage.json` beside, the latter
  with `architectures/host-pool.binding.yaml`, one directory per scope, and `snippet/`),
  `ports/` (golden `cloudspec ports --json` answers, `<case>.ports.json`),
  `step-refusal/every-step.jsonl` (the `cloudspec-step-refusal/1` lines of a runtime that runs no
  level step, checked against `crates/cloudspec/format/step-refusal.schema.json`),
  `simulate/` (architectures with `<name>.load.yaml` beside: `mmc` the M/M/c known answer,
  `failures` the `on_failure` cases, `mid-size` the 30-part speed measurement, `routes` the
  requests of one journey and the per-route figures, `sessions` the held-sessions known answers
  (λ·h, Erlang B and `sessions: unlimited`); `golden/<name>.json`, the answers at seed 1 of each
  of them and of `architectures/journeys.yaml`, made by
  `task fixtures`). `measured/`: the worked example of
  `docs/layers/measured.md`, the binding and a snapshot of `architectures/journeys.yaml` in
  `journeys.measured/`, `journeys.simulated.json` (a copy of `simulate --seed 1` of that
  architecture, not regenerated), a tolerance file and `journeys.compare.txt` and
  `journeys.compare.json` (the answers of `compare` of that snapshot, the JSON with its paths and
  version as `<snapshot>`, `<simulated>`, `<tolerance>`, `<version>`; copies, not regenerated);
  every query and value made up. `repositories/hosting/`: the tree of a
  hosting repository (an ESS system and contract documents) that a test turns into a git
  repository of its own for `check --repositories`; no git repository is committed. The
  architectures of `weft/` and `render/` are inputs of the tests and golden files of that one
  generator and stay beside them. `task fixtures` regenerates the golden files.

### Planned: named here, not in the tree yet

The layout is the one orgspec and agenticspec share; metaspec reads a pack by it, so a change of a
path or a field below is a change for metaspec too.

- `profiles/`: behaviour profiles a simulation draws from (a load profile lies beside its
  architecture as `<name>.load.yaml`).
- `experiments/`: an architecture, a profile, faults, a horizon and the search over its open
  choices.
- `studio/`: a second ESS system for what only the studio app has (drafts, sessions, evaluations).
- `crates/`: the Rust workspace (checker, simulator, ingestion, ports).

## Rules for the specification

- Every noun is declared in `blocks/` before code uses it.
- A block names only blocks of its own or a lower layer. When a lower block needs to name a higher
  one, turn the edge around: the higher block holds the identifier of the lower one. A layer check
  in the gate refuses an upward reference (in an item, a text such as a summary or an external
  guard, a shared value type or a conversion), a name of a domain the system does not declare, a
  cycle inside one layer, a domain outside a numbered layer directory, and a contract document
  that names a block above layer 1 or that the stack of `docs/layers.md` and the pack table of
  `docs/layers/contracts.md` do not list as they list the files.
- The layer check runs with no known violations. A new upward reference or in-layer cycle is fixed
  by refactoring `blocks/` in the same change, never by listing it. `ess specify validate
  --strict-requires` prints no warning (`task check:spec` fails on one).
- Below the composition (layer 9) a block names a formation, environment or component by its
  workload-identity path (`cloud.shared.WorkloadIdentity`), never by a record of the composition;
  a record that ties a lower block to a part of the composition belongs to the composition.
- A change that renames or moves an item of `blocks/` lists every old and new qualified name in
  `docs/renames/<date>-<topic>.json`.
- `blocks/0-protocols/shared.yaml` holds every entity identifier and the value types more than
  one block uses. A new identifier goes there in the same change as the entity it identifies.
- A protocol (layer 0) says how bytes reach a part; a contract (layer 1) says what a managed
  service promises: operations, guarantees, KPIs. A contract names no product; what plays it is a
  binding.
- Actors live in one domain file only; components and bindings in `blocks/components.yaml` only.
- One domain file has one owner at a time. A session that writes `blocks/<layer>/<name>.yaml`
  edits no other domain file.
- A block carries no product concept: no tenant, no account, no price, no management API. An
  example specification (the multi-tenant cloud weft runs) adds those in its own repository.
- Isolation, secrets and identity default to deny: a guard refuses, never a silent fallback.
- Every block, command and view that comes from weft names its source as
  `weft@<commit>:<path>:<line>` in a comment, until the move is complete.
- `ess specify validate --path blocks --strict-requires` is part of the gate.
- The `requires: ess <release>` line of `blocks/ess-inputs.yaml` is the one ess pin. The gate in
  CI installs that release; `Taskfile.yml` sets `ESS_TOOLCHAIN` from it, so locally any installed
  `ess` (0.34.0 or later) hands every call of a task to that release and downloads it into
  `~/.cache/ess/toolchains/` on first use. Every other `ess-inputs.yaml` in the repository names
  the same release; a pin moves in all of them in one change.
- Generated files are never edited by hand.

## Documents

- The documentation site is `website/` (Docusaurus on `@beyond10x/docs-system`, pinned by commit
  in `website/package.json`). Its pages are `README.md`, `docs/*.md` and `docs/layers/*.md`, read
  in place;
  `website/docusaurus.config.ts` gives each its route, title and lede (`pages`),
  `website/sidebars.ts` its place, `website/product.json` is the landing page. A new page needs an
  entry in both. A broken link or anchor fails the build: link a file the site does not publish
  by its GitHub URL. `docs/getting-started.md`, `docs/cli.md`, `docs/examples.md` and `docs/secrets.md` are for
  users; a change to a command, a flag or an example updates its page in the same change, and the
  rule table of `docs/cli.md` lists every rule of the check (a test compares it with the CLI's),
  each row starting with its anchor `<a id="rule-<rule>"></a>`, and the paragraph above it links
  each rule family (the first word of a rule's name) at its first rule; a new family adds its link.
  `docs/layers.md` with `docs/layers/*.md`, `vision.md`, `boundary.md`, `platform-ports.md` and
  `observability.md` are the format reference and design notes. A format page stays under about 400 lines and holds
  one topic; a new section goes on the page of its layer or topic, and into the § Pages list of
  `docs/layers.md`. The CLI and the fixtures cite `docs/layers.md` § sections, which that list
  resolves; a new citation names the page (`docs/layers/hosts.md` § systemd units).
- Two parts of the site are generated, never written by hand: the building-block reference
  (section Building blocks, `cloudspec reference` over the compiled `blocks/`, `contracts/` and
  `format.json`) and the gallery Architectures (every `architectures/*.yaml` that passes the check,
  with its `.binding.yaml` where one exists, drawn by `cloudspec render html` and embedded).
  `scripts/site.sh` makes both into `website/generated/`, which git ignores: they are made anew
  from the sources on every build, so they cannot go stale and a change of `blocks/` needs no
  second step. A block or contract changes its page by changing its source. No page of the
  reference holds more than `PAGE_BOUND` elements (`crates/cloudspec/src/reference.rs`, counted as
  the site renders the Markdown): a larger layer fills `<N>-<layer>.md`, then `<N>-<layer>-2.md`
  and on, an entry split between its blocks with its headings repeated and each page opening with
  links to every block of the layer, so a new block adds a page instead of growing one, and the UI
  check's time per page stays flat. Inside a block's entry its own names are written without its
  domain, which the entry names at its top, and an entity's fields and moves are each one line of
  code spans (`name: type`, as a command's input), not a table: one element a field. The landing page and
  `docs/getting-started.md` embed one drawing each (`journeys`, `minimal`) by its URL
  `<baseUrl>architectures/<name>`.
- `task site` (`slot --timeout 20m task site`) runs `scripts/site.sh`: the generated pages, then
  the Docusaurus build into `website/build`, which fails when a file of it holds a machine path
  (`/home/` or `/Users/`; a plugin option of the docs is serialized into the client bundle, so it
  carries no absolute path); `scripts/site.sh --no-build` makes the generated pages only. It needs `ess` (the release of `blocks/ess-inputs.yaml`), `jq` and `npm`.
  `task site:serve` serves the build on http://127.0.0.1:3000/cloudspec/ (`PORT=<n>` for another
  port; no build, without `slot`). `website/build`, `website/generated`, `website/node_modules`
  and `website/.docusaurus` are ignored. `.github/workflows/pages.yml` runs `scripts/site.sh` on
  a pull request that changes a source of the site (answer `site` of `scripts/ci-paths.sh`).
  Deployment is not set up: no workflow publishes the site and GitHub Pages is not enabled;
  publishing waits for the owner.
- The UI of the site is checked by `ux/` (TypeScript and Playwright, the UI iteration loop):
  `adapter.ts` names what the site must keep (viewports, themes, the parts always in view, the
  sidebar reachable without a nested scroll, the boxes that may scroll: code blocks), `scenarios/`
  one page scenario per sitemap page (`task ui:scenarios`) and the task cards of the screen-only
  user, `findings/UXF-nnn.md` one record per problem with its regression asset (a test that failed
  before the fix), `baseline.json` the ratchet, `rounds/R-nn/` the measured rounds (report, key and
  failure shots and reviews; the contact sheets stay out of git). `task check:ui` runs the check
  on `website/build`, each test within 60 s, with no request beyond the local site
  (the browser sends every other request to a closed proxy of the global setup); every page it
  loads is read once it has hydrated (`adapter.ready`); `pages.yml` runs it after the build. Its
  test step is `ux/test-step.sh` for the task and the workflow alike: 4 workers on 4 logical CPUs, 2
  cores with their SMT siblings, as the forge's runner has. In CI (`CI=true`, which the forge's
  runner sets) the step fails past 120 s of wall time. Locally its work bounds it, held by the
  ratchet: the instructions its processes retire in user space (`perf stat -e instructions:u`,
  value `step work.instructions`, within 5 % both ways; the same tree moved by up to 2.0 % between
  runs on one host at load 20 to 38) and per page the requests and bytes the page and its frames
  load (`network.requests`, `network.bytes`, exact; read from the browser's resource timing, a
  copy from the cache counted as the server sent it, a speculative prefetch left out). The wall
  time and the load average are printed and bound nothing locally. A host without a counter (no
  `perf`, or one that counts nothing; the build node `slot` sends jobs to has none) says
  `instructions not counted` and skips that value, and so does CI; the network is always held. A
  test over 60 s is killed and fails everywhere, and a hang guard ends the step after 480 s
  (`UX_HANG_S`). Two UI checks on one machine never share a core: each
  holds its cores by an flock on a file per core in a runtime directory (`UX_CPU_LOCKS`, else
  `XDG_RUNTIME_DIR`), and one that finds no 4 free waits outside the step's time. The script's
  header lists what else differs from the runner. The regression assets of the findings are the
  module `tests/l2-findings.ts` (a record names one `ux/tests/l2-findings.ts::UXF-nnn`), whose tests
  `tests/l2-layout.spec.ts` registers. A worker keeps one page per system theme (`Tabs`,
  `ux/tests/env.ts`), in which L2 loads each page; the assets of a page of L2 run right after its L2
  test of their theme, in one describe named by the path, and read the page that test loaded and
  measured, so a page loads once per theme in a run. The assets of a page in a theme chosen through
  its address share one load of it (`check`). The local server lets the browser keep every file but a
  page and a font for the run (`ux/core/site.ts`), so a page loaded again takes its scripts and
  styles from the cache; a font is fetched by each page that uses it, since a kept font is put into
  every later page that declares it and its bytes would depend on the pages loaded before. The
  keyboard walk reads the page L2 loaded: it tabs from the top, then presses the skip link. A wait after a resize counts the frames the page
  draws, not milliseconds, and L2 measures each size in one call into the page. The step prints its
  ten slowest tests, the time per spec file, its work and the ten heaviest pages. A value of the
  ratchet made worse needs a decision id
  (`task ui:ratchet -- --update --decision <id>`). `task ui:round` measures a round at every
  viewport (not part of any gate).
- A drawing on a page of the site is `cloudspec render html --embeddable`: in a frame it drops its
  inner panes and its own heading, follows the theme of the site and sends its height, and
  `website/src/drawing-frames.ts` sizes the frame to it, so the frame is the column wide and the
  drawing high and only the page scrolls. A new embed uses that page with `scrolling="no"`.
  Framed, the drawing also takes the canvas, surfaces, lines, text and fonts of the site.
- Nothing on a docs page scrolls sideways. `website/src/rehype-table-breaks.ts` puts a break point
  into each name in a table cell (before an inner `.`, after `_`, `/`, `:`, `-`, at a case change,
  in a long hex run), `website/src/theme/MDXComponents.tsx` keeps such a code span inline, and
  `website/src/site.css` lets no cell break inside a word. `website/src/table-fit.ts` fits a table
  in three steps: its names whole, then broken at their parts, then every word broken anywhere.
  It and `website/src/drawing-frames.ts` change the layout through `website/src/keep-hash.ts`, which
  keeps the element the address's hash names where it was on the screen.
  `website/src/rehype-code-flags.ts` (inline code) and `website/src/theme/CodeBlock/Line/Token`
  (code blocks) keep a flag (`--coverage`) whole, so a command wraps at its spaces and a code block
  does not scroll sideways. `site.css` also pads table cells and the page header on the site's
  spacing scale (`--b10x-space-*`). Only the page scrolls: neither navigation column (the docs
  sidebar, the table of contents) scrolls its own links. `website/src/column-fit.ts` marks a column
  that fits the screen, and `site.css` keeps that one in view (the sidebar fixed, the table of
  contents sticky); a longer one lies in the page.
- A claim about existing code cites `file:line` or a command's output. An unknown is written as
  unknown.
- Documents state the product in its own words. They quote no person and no session, and carry no
  decision history; where a decision came from belongs in the commit message or the planning
  store.
- The design names the runtime abstractly: a runtime is whatever serves the ports the compiled
  cloudspec specification yields. No runtime product is named in the design notes except as a
  generator target (`generate weft`, `generate kubernetes`, `generate systemd`). The name of the
  runtime product the design notes once named appears nowhere in the repository outside
  `.engineering/evidence/`: `scripts/check-names.sh` (`task check:names`, also run by the gate
  workflow on every pull request) fails on it in a file's content or path.
- No `*.md` file has a broken relative link or anchor: `scripts/check-links.sh` (`task check:links`,
  also run by the gate workflow on every pull request) fails on one, and reports without failing
  one under `.engineering/evidence/`.

## This repository is public

No person's name, e-mail address, session name, private repository, host name, host path,
employer or customer goes into a tracked file, a commit message, a fixture or a test. A fixture
uses neutral names (`operator`, `tenant-a`, `shop`). An observation of a real cluster enters only
in sanitized form (secret values never, names replaced) and only as a fixture that says so.

## Commits and pull requests

The repository is enrolled in the organization's Gates policy. Every commit and push is a bot
commit through `b10x-gates`; the hooks (`b10x-gates install`) and the shared source gates refuse
any other author.

- Work on a branch, never on `main`. A change reaches `main` through a pull request.
- Commit: `b10x-gates bot --repository beyond10x/cloudspec --policy <policy file> -- commit -F
  <file>`, with the policy file the operator names. Every commit has a body.
- Push: the same with `-- push …`. Pull requests and every other GitHub write:
  `b10x-gates api --method POST --path /repos/beyond10x/cloudspec/pulls …`.
- `cherry-pick` and `rebase` re-create commits under another author: use `merge` or a new bot
  commit.
- A tag, a release or any other publication waits for the owner's order.

## Builds and tests

- Every build and test runs through `slot`: `slot task check`. `cargo` is wrapped by the host's
  shim already. A script that measures, profiles, probes, watches or waits runs without `slot`.
- A job in the pool ends within 10 minutes; a longer one names its time with `slot --timeout`, at
  most 30 minutes.
- The test step of the gate ends within 120 s; no single test runs longer than 60 s, and the
  runner kills it at 60 s. The step prints its ten slowest tests.
- An expensive product (a synthesized conformance suite, a simulation result, a generated docs
  page) is made once, never per test: a committed file with a digest of its sources, or one cached
  fixture keyed by that digest under `target/`. Full regeneration runs in the `slow` lane and
  compares bytes.
- The test step makes no network request and no call to a real cluster or vendor API: it reads
  recorded, sanitized observations.
- One integration-test binary per crate (`tests/main.rs` with modules).
- `rust-toolchain.toml` pins one rustc for the local gate and CI, once a crate exists.
- `.cargo/config.toml` sets `[profile.dev] debug = false`: the local gate and the forge build
  without debug information, and the gate fails when a binary it built has a `.debug_*` section
  (`scripts/check-debuginfo.sh`). A cargo config file wins over the manifest, so the setting is not
  repeated in `Cargo.toml`; do not set `debug` to another value anywhere.
- The workspace crates build at `opt-level = 0`, their dependencies at 2 (`Cargo.toml`). Built
  fresh on four CPUs, as the forge builds them, the test targets compiled in about 5 s instead of
  about 24 s at level 1, and the tests ran about 7 s instead of about 4 s. A change of these levels
  names both times, measured the same way.
- `scripts/ci-paths.sh` is the one path list of the CI: `gate` (`.github/workflows/gate.yml`
  runs `task check` unless every changed file is planning, prose or a docs-site source:
  `.engineering/`, `*.md` outside `scripts/`, `website/`, `ux/`) and `site`
  (`.github/workflows/pages.yml` builds the site when a changed file is `docs/*.md`,
  `docs/layers/*.md`, `README.md`, `website/`, `ux/`, `pages.yml` or `scripts/site.sh`, or a
  source of what the site generates: `blocks/`, `contracts/`, `architectures/` but `broken/`,
  `crates/cloudspec/format/format.json`, `crates/cloudspec/src/reference.rs` or
  `crates/cloudspec/src/render/`).
  `scripts/test-ci-paths.sh` (`task check:ci-paths`) holds a case for each side of both; a new
  source of the site goes into the list with a case.

## No Python

No Python in anything committed: tools, tasks, gates, CI steps, generators, test helpers. Tools are
POSIX sh or Rust.
