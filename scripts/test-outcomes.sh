#!/bin/sh
# Run scripts/check-outcomes.sh on blocks/, which must carry no dead outcome, then on the two
# fixtures under scripts/fixtures/outcomes/: `live` must pass (an unknown_instance outcome beside
# an exists false outcome on another row, and on a created row); `dead` must fail with one
# `dead-pair:` line for each of its two commands, the dead outcome once after the unknown_instance
# one and once ahead of it, and no other line.
set -eu

root="$(cd "$(dirname "$0")/.." && pwd)"
check="$root/scripts/check-outcomes.sh"
fixtures="$root/scripts/fixtures/outcomes"
out="$root/target/test-outcomes"
mkdir -p "$out"
failed=0

sh "$check" "$root/blocks"

if ! sh "$check" "$fixtures/live" > "$out/live.txt" 2>&1; then
  echo "test-outcomes: live fixture failed, but must pass:" >&2
  cat "$out/live.txt" >&2
  failed=1
else
  echo "test-outcomes: live passes as it must"
fi

if sh "$check" "$fixtures/dead" > "$out/dead.txt" 2>&1; then
  echo "test-outcomes: dead fixture passed, but must fail" >&2
  failed=1
else
  for line in \
    "dead-pair: fixture.things.RemoveThing: outcome no-such-thing " \
    "dead-pair: fixture.things.RenameThing: outcome missing-thing "; do
    if grep -qF "$line" "$out/dead.txt"; then
      echo "test-outcomes: dead fails as it must: $line"
    else
      echo "test-outcomes: dead failed without \"$line\":" >&2
      cat "$out/dead.txt" >&2
      failed=1
    fi
  done
  n="$(grep -c '^dead-pair:' "$out/dead.txt" || true)"
  if [ "$n" != 2 ]; then
    echo "test-outcomes: dead names $n dead outcomes, not 2:" >&2
    cat "$out/dead.txt" >&2
    failed=1
  fi
fi

exit "$failed"
