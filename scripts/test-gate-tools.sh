#!/bin/sh
# Prove the two tools of the gate itself on copies of /bin/sh under target/test-gate-tools:
# scripts/step-time.sh prints and records a step's wall time, around a command or between --start
# and --end, keeps the command's exit status and refuses an --end of another step than started;
# scripts/check-debuginfo.sh passes a binary without a .debug_* section and refuses one with a
# section .debug_info added (objcopy) and a file that is no ELF binary, given by path or named as
# the executable of a cargo build message (--from); ux/test-step.sh --take takes disjoint sets of 4
# CPUs for two runs at once, frees the cores of a killed run, takes all 4 of a 4-CPU machine and waits
# while none are free (a fake sysfs, stubs of npx and node). No build.
set -eu

root="$(cd "$(dirname "$0")/.." && pwd)"
out="$root/target/test-gate-tools"
rm -rf "$out"
mkdir -p "$out"

fail() {
  echo "test-gate-tools: $*" >&2
  exit 1
}

# step-time.sh: a passing and a failing step, each printed and recorded with its time.
CHECK_STEPS="$out/steps.txt" sh "$root/scripts/step-time.sh" ok true > "$out/ok.txt" ||
  fail "step-time.sh failed a passing step"
status=0
CHECK_STEPS="$out/steps.txt" sh "$root/scripts/step-time.sh" bad sh -c 'exit 3' > "$out/bad.txt" ||
  status=$?
[ "$status" = 3 ] || fail "step-time.sh exited $status for a step that exited 3"
grep -Eq '^step ok: [0-9]+\.[0-9] s$' "$out/ok.txt" || fail "no time line for a passing step: $(cat "$out/ok.txt")"
grep -Eq '^step bad: [0-9]+\.[0-9] s \(exit 3\)$' "$out/bad.txt" ||
  fail "no time line with the status for a failing step: $(cat "$out/bad.txt")"

# --start and --end around a step, as the gate's own steps are timed: one line for the step, and an
# end that names another step than the one started is refused.
CHECK_STEPS="$out/steps.txt" sh "$root/scripts/step-time.sh" --start between > "$out/start.txt" ||
  fail "step-time.sh --start failed: $(cat "$out/start.txt")"
[ ! -s "$out/start.txt" ] || fail "step-time.sh --start printed: $(cat "$out/start.txt")"
CHECK_STEPS="$out/steps.txt" sh "$root/scripts/step-time.sh" --end between > "$out/end.txt" ||
  fail "step-time.sh --end failed: $(cat "$out/end.txt")"
grep -Eq '^step between: [0-9]+\.[0-9] s$' "$out/end.txt" || fail "no time line at --end: $(cat "$out/end.txt")"
CHECK_STEPS="$out/steps.txt" sh "$root/scripts/step-time.sh" --start one > /dev/null
if CHECK_STEPS="$out/steps.txt" sh "$root/scripts/step-time.sh" --end other > "$out/other.txt" 2>&1; then
  fail "step-time.sh --end other passed after --start one"
fi
grep -q 'the step started is one' "$out/other.txt" || fail "a wrong --end failed without naming the step: $(cat "$out/other.txt")"

[ "$(cat "$out/ok.txt" "$out/bad.txt" "$out/end.txt")" = "$(cat "$out/steps.txt")" ] ||
  fail "target list differs from the printed lines: $(cat "$out/steps.txt")"

# check-debuginfo.sh: a binary without debug sections passes, one with a .debug_info section and a
# file that is no ELF binary fail.
cp -L /bin/sh "$out/plain"
objcopy --strip-debug "$out/plain"
printf 'debug\n' > "$out/payload"
objcopy --add-section .debug_info="$out/payload" "$out/plain" "$out/debug"
printf 'not a binary\n' > "$out/text"

sh "$root/scripts/check-debuginfo.sh" "$out/plain" > "$out/plain.txt" 2>&1 ||
  fail "check-debuginfo.sh refused a binary without debug sections: $(cat "$out/plain.txt")"
if sh "$root/scripts/check-debuginfo.sh" "$out/debug" > "$out/debug.txt" 2>&1; then
  fail "check-debuginfo.sh passed a binary with a .debug_info section"
fi
grep -q 'has debug information: .debug_info' "$out/debug.txt" ||
  fail "check-debuginfo.sh failed without naming .debug_info: $(cat "$out/debug.txt")"
if sh "$root/scripts/check-debuginfo.sh" "$out/text" > "$out/text.txt" 2>&1; then
  fail "check-debuginfo.sh passed a file that is no ELF binary"
fi

# --from reads the executables of a cargo build's JSON messages: it checks each one, skips an
# artifact without an executable and refuses a build that reported no executable at all.
artifact() {
  printf '{"reason":"compiler-artifact","target":{"name":"%s"},"executable":%s,"fresh":true}\n' "$1" "$2"
}
{
  artifact lib null
  artifact plain "\"$out/plain\""
  printf '{"reason":"build-finished","success":true}\n'
} > "$out/plain.json"
{
  cat "$out/plain.json"
  artifact debug "\"$out/debug\""
} > "$out/debug.json"
artifact lib null > "$out/none.json"

sh "$root/scripts/check-debuginfo.sh" --from "$out/plain.json" > "$out/from-plain.txt" 2>&1 ||
  fail "check-debuginfo.sh --from refused a build without debug sections: $(cat "$out/from-plain.txt")"
grep -q '^check-debuginfo: 1 binaries, no .debug_\* section$' "$out/from-plain.txt" ||
  fail "check-debuginfo.sh --from did not check exactly the one executable: $(cat "$out/from-plain.txt")"
if sh "$root/scripts/check-debuginfo.sh" --from "$out/debug.json" > "$out/from-debug.txt" 2>&1; then
  fail "check-debuginfo.sh --from passed a build with a .debug_info section"
fi
grep -q "$out/debug has debug information: .debug_info" "$out/from-debug.txt" ||
  fail "check-debuginfo.sh --from failed without naming the binary: $(cat "$out/from-debug.txt")"
if sh "$root/scripts/check-debuginfo.sh" --from "$out/none.json" > "$out/from-none.txt" 2>&1; then
  fail "check-debuginfo.sh --from passed a build that reported no executable"
fi

# ux/test-step.sh --take: the CPUs of the UI check's test step, on a fake /sys/devices/system/cpu
# (UX_CPU_SYSFS) with the lock files in a directory of this test (UX_CPU_LOCKS). Stubs of npx and
# node come first on PATH, so the real step never runs here.
mkdir -p "$out/bin"
for tool in npx node; do
  printf '#!/bin/sh\necho "%s must not run in this test" >&2\nexit 97\n' "$tool" > "$out/bin/$tool"
  chmod +x "$out/bin/$tool"
done
sysfs() {
  dir="$out/cpu-sysfs/$1"
  shift
  i=0
  for s in "$@"; do
    mkdir -p "$dir/cpu$i/topology"
    printf '%s\n' "$s" > "$dir/cpu$i/topology/thread_siblings_list"
    i=$((i + 1))
  done
}
sysfs smt-8 0,4 1,5 2,6 3,7 0,4 1,5 2,6 3,7
sysfs range-4 0-1 0-1 2-3 2-3
# take <sysfs> <command>...: take a set of 4 CPUs and run the command while holding it.
take() {
  t=$1
  shift
  PATH="$out/bin:$PATH" UX_CPU_SYSFS="$out/cpu-sysfs/$t" UX_CPU_LOCKS="$out/cpu-locks-$t" sh "$root/ux/test-step.sh" --take 4 "$@"
}
holders=
trap 'for p in $holders; do kill -9 "$p" 2> /dev/null || true; done' EXIT
# hold <sysfs> <file>: take a set in the background and hold it until killed (--take execs the
# command, so $! is the holder); its list goes to file.
hold() {
  PATH="$out/bin:$PATH" UX_CPU_SYSFS="$out/cpu-sysfs/$1" UX_CPU_LOCKS="$out/cpu-locks-$1" \
    sh "$root/ux/test-step.sh" --take 4 sleep 30 > "$2" 2> "$2.err" &
  held=$!
  holders="$holders $held"
  i=0
  until [ -s "$2" ]; do
    i=$((i + 1))
    [ "$i" -le 100 ] || fail "test-step.sh --take printed no CPUs within 10 s while it holds them"
    sleep 0.1
  done
}

# Two sets taken at once are disjoint: the second run gets the next two cores, not the first.
hold smt-8 "$out/take-a.txt"
a=$held
take smt-8 true > "$out/take-b.txt" 2> "$out/take-b.err" || fail "test-step.sh --take failed beside a running take"
[ "$(cat "$out/take-a.txt")" = 0,4,1,5 ] || fail "the first take is not the lowest two cores: $(cat "$out/take-a.txt")"
[ "$(cat "$out/take-b.txt")" = 2,6,3,7 ] ||
  fail "a take beside one that holds 0,4,1,5 got $(cat "$out/take-b.txt"), not the free cores 2,6,3,7"

# A lock left by a dead process is free again: the holder is killed, its lock files stay on disk.
kill -9 "$a"
wait "$a" 2> /dev/null || true
[ -e "$out/cpu-locks-smt-8/core-0" ] || fail "no lock file core-0 left in $out/cpu-locks-smt-8"
take smt-8 true > "$out/take-c.txt" 2> "$out/take-c.err" || fail "test-step.sh --take failed after its holder died"
[ "$(cat "$out/take-c.txt")" = 0,4,1,5 ] ||
  fail "the cores of a killed holder were not free again: got $(cat "$out/take-c.txt")"

# On 4 CPUs a take gets all 4; a second one waits, says so, and gets them when the first ends.
hold range-4 "$out/take-d.txt"
d=$held
[ "$(cat "$out/take-d.txt")" = 0,1,2,3 ] || fail "a take on 4 CPUs got $(cat "$out/take-d.txt"), not all 4"
PATH="$out/bin:$PATH" UX_CPU_SYSFS="$out/cpu-sysfs/range-4" UX_CPU_LOCKS="$out/cpu-locks-range-4" \
  sh "$root/ux/test-step.sh" --take 4 true > "$out/take-e.txt" 2> "$out/take-e.err" &
e=$!
holders="$holders $e"
i=0
until grep -q 'waiting' "$out/take-e.err"; do
  i=$((i + 1))
  [ "$i" -le 100 ] || fail "a take with no free CPUs did not say it waits: $(cat "$out/take-e.err")"
  sleep 0.1
done
[ ! -s "$out/take-e.txt" ] || fail "a take got CPUs while all 4 were held: $(cat "$out/take-e.txt")"
kill -9 "$d"
wait "$d" 2> /dev/null || true
wait "$e" || fail "a waiting take failed after the holder ended: $(cat "$out/take-e.err")"
[ "$(cat "$out/take-e.txt")" = 0,1,2,3 ] || fail "a waiting take got $(cat "$out/take-e.txt"), not all 4"
grep -Eq '^check:ui:test: waited [0-9]+ s for free CPUs' "$out/take-e.err" ||
  fail "a take that waited did not print the wait: $(cat "$out/take-e.err")"

echo "test-gate-tools: step-time.sh prints and records each step's time, keeps its status and refuses a wrong --end; check-debuginfo.sh refuses a .debug_* section and a non-ELF file; ux/test-step.sh takes disjoint CPU sets, frees a dead holder's and waits when none is free"
