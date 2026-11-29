#!/bin/sh
# Run scripts/check-layers.sh on blocks/, which must carry no violation, then on each fixture
# under scripts/fixtures/layers/: `valid` must pass; `warning.<case>` must pass and print a line
# that starts with `warning:`; every other directory, `<rule>` or `<rule>.<case>`, is broken for
# that rule and must fail with a line that starts with the rule.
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
  rule="$2"
  shift 2
  if sh "$check" "$@" > "$out/$name.txt" 2>&1; then
    echo "test-layers: $name passed, but must fail" >&2
    failed=1
  elif ! grep -q "^$rule:" "$out/$name.txt"; then
    echo "test-layers: $name failed without a \`$rule:\` line:" >&2
    cat "$out/$name.txt" >&2
    failed=1
  else
    echo "test-layers: $name fails as it must: $(grep -m 1 "^$rule:" "$out/$name.txt")"
  fi
}

expect_warning() {
  name="$1"
  shift
  if ! sh "$check" "$@" > "$out/$name.txt" 2>&1; then
    echo "test-layers: $name failed, but must pass with a warning:" >&2
    cat "$out/$name.txt" >&2
    failed=1
  elif ! grep -q "^warning:" "$out/$name.txt"; then
    echo "test-layers: $name passed without a \`warning:\` line:" >&2
    cat "$out/$name.txt" >&2
    failed=1
  else
    echo "test-layers: $name warns as it must: $(grep -m 1 "^warning:" "$out/$name.txt")"
  fi
}

sh "$check" "$fixtures/valid" > "$out/valid.txt" 2>&1 || {
  echo "test-layers: valid fixture failed:" >&2
  cat "$out/valid.txt" >&2
  failed=1
}
if grep -q "^warning:" "$out/valid.txt"; then
  echo "test-layers: valid fixture warns:" >&2
  cat "$out/valid.txt" >&2
  failed=1
fi
for d in "$fixtures"/*/; do
  name="$(basename "$d")"
  rule="${name%%.*}"
  case "$rule" in
    valid) continue ;;
    warning) expect_warning "$name" "$d" ;;
    *) expect_fail "$name" "$rule" "$d" ;;
  esac
done

[ "$failed" = 0 ] || exit 1
echo "test-layers: blocks pass; every fixture answers as it must"
