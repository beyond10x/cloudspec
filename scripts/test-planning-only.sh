#!/bin/sh
# Both sides of scripts/planning-only.sh: lists that skip the gate and lists that run it.
here=$(dirname "$0")
fail=0
cases=0
expect() {
  want=$1; shift
  cases=$((cases + 1))
  printf '%s\n' "$@" | "$here/planning-only.sh" > /dev/null
  got=$?
  if [ "$got" != "$want" ]; then echo "FAIL: want $want got $got for: $*"; fail=1; fi
}
expect 0 .engineering/planning/epic/runtimes.md
expect 0 .engineering/project.yaml
expect 0 .engineering/planning/epic/runtimes.md docs/vision.md README.md AGENTS.md
expect 0 docs/platform-ports.md
expect 1 crates/cloudspec-sim/src/report.rs
expect 1 docs/vision.md crates/cloudspec-sim/src/page.html
expect 1 Cargo.toml
expect 1 Cargo.lock
expect 1 rust-toolchain.toml
expect 1 .config/nextest.toml
expect 1 Taskfile.yml
expect 1 .github/workflows/gate.yml
expect 1 scripts/planning-only.sh
expect 1 blocks/ess-inputs.yaml
expect 1 README.md.orig
expect 1 ""
cases=$((cases + 1))
"$here/planning-only.sh" < /dev/null > /dev/null
got=$?
if [ "$got" != 1 ]; then echo "FAIL: want 1 got $got for: no input"; fail=1; fi
[ "$fail" = 0 ] && echo "planning-only: $cases cases pass"
exit "$fail"
