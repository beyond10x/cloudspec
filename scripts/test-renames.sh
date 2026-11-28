#!/bin/sh
# Run scripts/check-renames.sh on docs/renames/, which must pass, then on
# scripts/fixtures/renames/broken.json, which must fail for each of its three faults: not sorted by
# old, an old name that still exists, a new name that does not exist.
set -eu

root="$(cd "$(dirname "$0")/.." && pwd)"
check="$root/scripts/check-renames.sh"
out="$root/target/test-renames"
mkdir -p "$out"

sh "$check"

if sh "$check" "$root/scripts/fixtures/renames/broken.json" > "$out/broken.txt" 2>&1; then
  echo "test-renames: broken.json passed, but must fail" >&2
  exit 1
fi
for fault in "not sorted by old" "old name still exists" "new name does not exist"; do
  grep -q "$fault" "$out/broken.txt" || {
    echo "test-renames: broken.json failed without \"$fault\":" >&2
    cat "$out/broken.txt" >&2
    exit 1
  }
done
echo "test-renames: the rename lists hold; broken.json fails for each of its faults"
