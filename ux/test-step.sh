#!/bin/sh
# The test step of the UI check, as `task check:ui` and the documentation-site workflow run it: the
# Playwright specs with 4 workers on 4 logical CPUs that no other running UI check holds, the step's
# wall time (`step check:ui:test`, ../scripts/step-time.sh), its work count, then the ten slowest
# tests, the time per spec file and the heaviest pages. Runs from any directory. No build of its own.
#
# What bounds the step:
#   - In CI (CI=true, as on the forge) its wall time: the step fails past 120 s (UX_STEP_BUDGET_S;
#     Playwright's globalTimeout ends the run there, playwright.config.ts).
#   - Elsewhere its work, which the ratchet holds against baseline.json (`node cli.ts ratchet`, next
#     in `task check:ui`): the instructions its processes retire in user space, counted by
#     `perf stat -e instructions:u` over the command and every process it starts (the runner, the
#     server, the browsers) where the host has a counter (UX_PERF names perf), and the requests and
#     bytes each page loads, which the tests read from the browser. A host without perf, or one where
#     perf counts nothing (perf_event_paranoid, a machine without a hardware counter), says so and
#     skips the instructions; CI skips them too. The wall time and the load average are printed and
#     bound nothing there: on a loaded host the same tree runs longer, not heavier.
#   - Everywhere a test over 60 s is killed and fails (playwright.config.ts), and the hang guard
#     ends the whole step after UX_HANG_S seconds of wall time (480).
# The count goes to <UX_OUT>/work/work.json (UX_OUT: .out/check).
#
#   test-step.sh                       the step
#   test-step.sh --run command...      run the command as the step runs Playwright: its bounds and
#                                      its work count, without taking CPUs
#   test-step.sh --cpus [n]            print the first n logical CPUs in core order (default 4),
#                                      whether held or not
#   test-step.sh --take n [command...] take n logical CPUs as the step does, print them, and run
#                                      the command while holding them (UX_CPUS names them; no
#                                      taskset)
#
# The forge runs the step on a hosted ubuntu runner with 4 vCPUs, 2 cores with 2 threads
# each. What differs on another machine, and what the step does about it:
#   - More CPUs: the step runs on 4 logical CPUs, whole cores with their SMT siblings (taskset;
#     read from /sys/devices/system/cpu, or UX_CPU_SYSFS), the lowest cores no other running UI
#     check holds. A run holds each of its cores by an flock on a file per core in UX_CPU_LOCKS
#     (default: ux-cpus in XDG_RUNTIME_DIR, else in TMPDIR, else in /tmp); the kernel releases it
#     when the run and its children end. When no 4 are free the step waits, says so, and prints
#     the wait, which is not part of the step's time. On the runner that is all 4. Without taskset
#     the step says so and runs on every CPU, and may pass here and fail there; without flock it
#     says so and takes the lowest cores.
#   - Workers: 4 on both.
#   - The speed of a core and other load on the same CPUs are not bounded: a faster core passes
#     sooner, other processes make a run here slower.
#   - Browser and Node: the Chromium of the Playwright that package-lock.json pins on both, and
#     Node 22 on the runner.
set -u
here=$(cd "$(dirname "$0")" && pwd)

# One word per core, its CPUs joined by commas ("0-1" and "0,16" both read "0,16"), cores in the
# order of their lowest CPU. Without a sibling list, CPUs 0 to n-1, one core each.
cores() {
  sys=${UX_CPU_SYSFS:-/sys/devices/system/cpu}
  if ! ls "$sys"/cpu[0-9]*/topology/thread_siblings_list > /dev/null 2>&1; then
    seq 0 $((${1:-4} - 1))
    return
  fi
  for f in "$sys"/cpu[0-9]*/topology/thread_siblings_list; do
    tr ',' '\n' < "$f" | awk -F- '{ if (NF == 2) for (i = $1; i <= $2; i++) printf "%d ", i; else printf "%d ", $1 } END { print "" }'
  done | sort -u | sort -n -k1,1 | awk '{ out = $1; for (i = 2; i <= NF; i++) out = out "," $i; print out }'
}

# CPUs from the first cores until there are n.
cpus() {
  n=${1:-4}
  cores "$n" | tr ',' ' ' | awk -v n="$n" '
    { for (i = 1; i <= NF && got < n; i++) { out = out (got ? "," : "") $i; got++ } }
    got >= n { exit }
    END { print out }
  '
}

# take n: hold whole cores with n logical CPUs (all of them on a machine with fewer) that no other
# run holds, the lowest first, on file descriptors 4 to 9 of this shell; sets taken to their list.
take() {
  n=$1
  if ! command -v flock > /dev/null 2>&1; then
    echo "check:ui:test: no flock, so the step takes the lowest CPUs, whether another UI check runs on them or not" >&2
    taken=$(cpus "$n")
    return 0
  fi
  locks=${UX_CPU_LOCKS:-${XDG_RUNTIME_DIR:-${TMPDIR:-/tmp}}/ux-cpus}
  mkdir -p "$locks" || return 1
  all=$(cores "$n")
  total=$(printf '%s\n' "$all" | tr ',' ' ' | wc -w)
  [ "$total" -ge "$n" ] || n=$total
  start=$(date +%s)
  said=
  while :; do
    exec 3> "$locks/select"
    flock 3
    fd=4
    got=0
    taken=
    for core in $all; do
      [ "$got" -lt "$n" ] || break
      [ "$fd" -le 9 ] || { echo "check:ui:test: more than 6 cores for $n CPUs" >&2; return 1; }
      eval "exec $fd> \"\$locks/core-\${core%%,*}\""
      if flock -n "$fd"; then
        for c in $(printf '%s\n' "$core" | tr ',' ' '); do
          [ "$got" -lt "$n" ] || break
          taken=$taken${taken:+,}$c
          got=$((got + 1))
        done
        fd=$((fd + 1))
      else
        eval "exec $fd>&-"
      fi
    done
    flock -u 3
    exec 3>&-
    [ "$got" -lt "$n" ] || break
    while [ "$fd" -gt 4 ]; do
      fd=$((fd - 1))
      eval "exec $fd>&-"
    done
    if [ -z "$said" ]; then
      echo "check:ui:test: waiting for $n CPUs that no other UI check holds (locks in $locks)" >&2
      said=1
    fi
    sleep 1
  done
  [ -z "$said" ] || echo "check:ui:test: waited $(($(date +%s) - start)) s for free CPUs" >&2
}

# run command...: the command with the step's bounds and work count (header).
run() {
  out=${UX_OUT:-.out/check}
  case $out in /*) ;; *) out=$here/$out ;; esac
  work=$out/work
  rm -rf "$work"
  mkdir -p "$work" || return 1
  budget=${UX_STEP_BUDGET_S:-120}
  hang=${UX_HANG_S:-480}
  perf=${UX_PERF:-perf}
  ci=
  case ${CI:-} in true | 1) ci=1 ;; esac
  counter=
  reason=
  if [ -n "$ci" ]; then
    reason='in CI the wall time bounds the step'
  elif ! command -v "$perf" > /dev/null 2>&1; then
    reason='no perf on this host'
  elif "$perf" stat -e instructions:u -x, -o "$work/probe.csv" -- true > /dev/null 2>&1 &&
    grep -q '^[0-9][0-9]*,' "$work/probe.csv" 2> /dev/null; then
    counter=1
  else
    reason='perf refused to count the instructions of this user (perf_event_paranoid, or no hardware counter)'
  fi
  rm -f "$work/probe.csv"
  echo "check:ui:test: load average $(cut -d' ' -f1-3 /proc/loadavg 2> /dev/null) at the start"
  start=$(date +%s%N)
  status=0
  if [ -n "$counter" ]; then
    "$perf" stat -e instructions:u -x, -o "$work/perf.csv" -- timeout -k 15 "$hang" "$@" || status=$?
  else
    timeout -k 15 "$hang" "$@" || status=$?
  fi
  wall=$(awk -v a="$start" -v b="$(date +%s%N)" 'BEGIN { printf "%.1f", (b - a) / 1e9 }')
  echo "check:ui:test: load average $(cut -d' ' -f1-3 /proc/loadavg 2> /dev/null) at the end"
  if [ "$status" = 124 ] || [ "$status" = 137 ]; then
    echo "check:ui:test: ended by the hang guard after $hang s of wall time (UX_HANG_S)" >&2
  fi
  instructions=null
  if [ -n "$counter" ]; then
    n=$(awk -F, '!/^#/ && NF > 2 { print $1; exit }' "$work/perf.csv" 2> /dev/null)
    case $n in
      '' | *[!0-9]*) reason="perf counted nothing (${n:-no count})" ;;
      *) instructions=$n ;;
    esac
  fi
  if [ "$instructions" = null ]; then
    echo "check:ui:test: instructions not counted: $reason"
    json_reason="\"$reason\""
  else
    echo "check:ui:test: $instructions instructions retired"
    json_reason=null
  fi
  if [ -n "$ci" ]; then
    if awk -v w="$wall" -v b="$budget" 'BEGIN { exit !(w > b) }'; then
      echo "check:ui:test: wall time $wall s, over its budget of $budget s in CI" >&2
      [ "$status" != 0 ] || status=1
    else
      echo "check:ui:test: wall time $wall s, within its budget of $budget s in CI"
    fi
  else
    echo "check:ui:test: wall time $wall s (no bound here: the work count and the hang guard bound the step, CI fails it past $budget s)"
  fi
  printf '{"instructions": %s, "reason": %s, "wall_s": %s, "ci": %s}\n' "$instructions" "$json_reason" "$wall" "$([ -n "$ci" ] && echo true || echo false)" > "$work/work.json"
  return "$status"
}

case ${1:-} in
  --run)
    shift
    [ "$#" -ge 1 ] || { echo "usage: test-step.sh --run <command...>" >&2; exit 2; }
    cd "$here" || exit 1
    run "$@"
    exit "$?"
    ;;
  --cpus)
    cpus "${2:-4}"
    exit 0
    ;;
  --take)
    [ "$#" -ge 2 ] || { echo "usage: test-step.sh --take <n> [command...]" >&2; exit 2; }
    take "$2" || exit 1
    shift 2
    printf '%s\n' "$taken"
    UX_CPUS=$taken
    export UX_CPUS
    [ "$#" -eq 0 ] || exec "$@"
    exit 0
    ;;
esac

cd "$here" || exit 1
if command -v taskset > /dev/null 2>&1; then
  take 4 || exit 1
  echo "check:ui:test: 4 workers on CPUs $taken"
  set -- taskset -c "$taken"
else
  echo "check:ui:test: no taskset, so the step runs on every CPU of this machine, unlike the runner's 4" >&2
  set --
fi
CHECK_STEPS=${CHECK_STEPS:-../target/check-steps.txt}
export CHECK_STEPS
run sh ../scripts/step-time.sh check:ui:test "$@" npx playwright test --workers=4
s=$?
for fd in 4 5 6 7 8 9; do
  eval "exec $fd>&-"
done
node cli.ts slowest
node cli.ts work
exit "$s"
