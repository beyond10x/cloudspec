#!/bin/sh
# The test step of the UI check, as `task check:ui` and the documentation-site workflow run it: the
# Playwright specs with 4 workers on 4 logical CPUs, the step's wall time (`step check:ui:test`,
# ../scripts/step-time.sh; the run fails past 120 s, playwright.config.ts), then the ten slowest
# tests. Runs from any directory. No build of its own.
#
#   test-step.sh             the step
#   test-step.sh --cpus [n]  print the CPU list the step runs on (n logical CPUs, default 4)
#
# The forge runs the step on a hosted ubuntu runner with 4 vCPUs, 2 cores with 2 threads
# each. What differs on another machine, and what the step does about it:
#   - More CPUs: the step runs on 4 logical CPUs, whole cores with their SMT siblings, lowest core
#     first (taskset; read from /sys/devices/system/cpu, or UX_CPU_SYSFS). On the runner that is
#     all 4. Without taskset the step says so and runs on every CPU, and may pass here and fail
#     there.
#   - Workers: 4 on both.
#   - The speed of a core and other load on the same CPUs are not bounded: a faster core passes
#     sooner, other processes make a run here slower.
#   - Browser and Node: the Chromium of the Playwright that package-lock.json pins on both, and
#     Node 22 on the runner.
set -u
here=$(cd "$(dirname "$0")" && pwd)

cpus() {
  n=${1:-4}
  sys=${UX_CPU_SYSFS:-/sys/devices/system/cpu}
  if ! ls "$sys"/cpu[0-9]*/topology/thread_siblings_list > /dev/null 2>&1; then
    seq -s, 0 $((n - 1))
    return
  fi
  # One line per core, its CPUs from the sibling list ("0-1" and "0,16" both read "0 16"), cores
  # in the order of their lowest CPU; then CPUs from the first cores until there are n.
  for f in "$sys"/cpu[0-9]*/topology/thread_siblings_list; do
    tr ',' '\n' < "$f" | awk -F- '{ if (NF == 2) for (i = $1; i <= $2; i++) printf "%d ", i; else printf "%d ", $1 } END { print "" }'
  done | sort -u | sort -n -k1,1 | awk -v n="$n" '
    { for (i = 1; i <= NF && got < n; i++) { out = out (got ? "," : "") $i; got++ } }
    got >= n { exit }
    END { print out }
  '
}

if [ "${1:-}" = "--cpus" ]; then
  cpus "${2:-4}"
  exit 0
fi

cd "$here" || exit 1
if command -v taskset > /dev/null 2>&1; then
  list=$(cpus 4)
  echo "check:ui:test: 4 workers on CPUs $list"
  set -- taskset -c "$list"
else
  echo "check:ui:test: no taskset, so the step runs on every CPU of this machine, unlike the runner's 4" >&2
  set --
fi
CHECK_STEPS=${CHECK_STEPS:-../target/check-steps.txt} sh ../scripts/step-time.sh check:ui:test "$@" npx playwright test --workers=4
s=$?
node cli.ts slowest
exit "$s"
