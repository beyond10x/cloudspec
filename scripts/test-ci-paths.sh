#!/bin/sh
# Both sides of each answer of scripts/ci-paths.sh: lists that run the gate and lists that skip
# it, lists that build the documentation site and lists that do not. The site is built from the
# pages and from what it generates: the block reference (blocks/, contracts/, format.json, the
# generator) and the rendered architectures (architectures/ but broken/, the renderer).
here=$(dirname "$0")
fail=0
cases=0
expect() {
  want="gate=$1 site=$2"; shift 2
  cases=$((cases + 1))
  got=$(printf '%s\n' "$@" | "$here/ci-paths.sh" | tr '\n' ' ' | sed 's/ $//')
  if [ "$got" != "$want" ]; then echo "FAIL: want [$want] got [$got] for: $*"; fail=1; fi
}
expect false false .engineering/planning/epic/runtimes.md
expect false false .engineering/project.yaml
expect false false AGENTS.md
expect false false CLAUDE.md
expect false false crates/cloudspec/NOTES.md
expect false false docs/renames/README.md
expect false true .engineering/planning/epic/runtimes.md docs/vision.md README.md AGENTS.md
expect false true docs/platform-ports.md
expect false true docs/layers.md
expect false true docs/layers/hosts.md
expect true false docs/layers/notes.txt
expect false true README.md
expect false true website/docusaurus.config.ts
expect false true website/sidebars.ts
expect false true website/package-lock.json
expect false true website/src/pages/index.tsx
expect false true ux/tests/l2-layout.spec.ts
expect false true ux/package-lock.json
expect false true ux/findings/UXF-001.md
expect false true ux/baseline.json website/src/site.css
expect true false crates/cloudspec-sim/src/report.rs
expect true false docs/renames/2026-11-28-layers.json
expect true false Cargo.toml
expect true false Cargo.lock
expect true false rust-toolchain.toml
expect true false .config/nextest.toml
expect true false Taskfile.yml
expect true false .github/workflows/gate.yml
expect true false scripts/ci-paths.sh
expect true true blocks/ess-inputs.yaml
expect true false README.md.orig
expect true false scripts/fixtures/links/valid/tree/docs/a.md
expect true true architectures/minimal.yaml
expect true true architectures/l4-media.binding.yaml
expect true false architectures/broken/unknown_block.yaml
expect true true contracts/core/queue.yaml
expect true true crates/cloudspec/format/format.json
expect true true crates/cloudspec/src/reference.rs
expect true true crates/cloudspec/src/render/page.rs
expect true false crates/cloudspec/src/render.rs.orig
expect true true scripts/site.sh
expect true true docs/vision.md crates/cloudspec-sim/src/page.html
expect true true website/docusaurus.config.ts crates/cloudspec/src/main.rs
expect true true .github/workflows/pages.yml
expect true true ""
cases=$((cases + 1))
got=$("$here/ci-paths.sh" < /dev/null | tr '\n' ' ' | sed 's/ $//')
if [ "$got" != "gate=true site=true" ]; then echo "FAIL: want [gate=true site=true] got [$got] for: no input"; fail=1; fi
[ "$fail" = 0 ] && echo "ci-paths: $cases cases pass"
exit "$fail"
