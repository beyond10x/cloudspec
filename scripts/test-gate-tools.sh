#!/bin/sh
# Prove the two tools of the gate itself on copies of /bin/sh under target/test-gate-tools:
# scripts/step-time.sh prints and records a step's wall time, around a command or between --start
# and --end, keeps the command's exit status and refuses an --end of another step than started;
# scripts/check-debuginfo.sh passes a binary without a .debug_* section and refuses one with a
# section .debug_info added (objcopy) and a file that is no ELF binary, given by path or named as
# the executable of a cargo build message (--from). No build.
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

echo "test-gate-tools: step-time.sh prints and records each step's time, keeps its status and refuses a wrong --end; check-debuginfo.sh refuses a .debug_* section and a non-ELF file"
