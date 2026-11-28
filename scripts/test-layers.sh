#!/bin/sh
# Run scripts/check-layers.sh on blocks/, which must carry no violation, then on each fixture
# under scripts/fixtures/layers/: `valid` must pass, every other directory is broken for the rule
# it is named after and must fail with a line that starts with that rule.
set -eu

root="$(cd "$(dirname "$0")/.." && pwd)"
check="$root/scripts/check-layers.sh"
fixtures="$root/scripts/fixtures/layers"
out="$root/target/test-layers"
mkdir -p "$out"
failed=0

sh "$check" "$root/blocks"

expect_fail() {
  name="$1"
  shift
  if sh "$check" "$@" > "$out/$name.txt" 2>&1; then
    echo "test-layers: $name passed, but must fail" >&2
    failed=1
  elif ! grep -q "^$name:" "$out/$name.txt"; then
    echo "test-layers: $name failed without a \`$name:\` line:" >&2
    cat "$out/$name.txt" >&2
    failed=1
  else
    echo "test-layers: $name fails as it must: $(grep -m 1 "^$name:" "$out/$name.txt")"
  fi
}

sh "$check" "$fixtures/valid" > "$out/valid.txt" 2>&1 || {
  echo "test-layers: valid fixture failed:" >&2
  cat "$out/valid.txt" >&2
  failed=1
}
for d in "$fixtures"/*/; do
  rule="$(basename "$d")"
  [ "$rule" = valid ] && continue
  expect_fail "$rule" "$d"
done

[ "$failed" = 0 ] || exit 1
echo "test-layers: blocks pass; every fixture answers as it must"
