#!/bin/sh
# Run scripts/check-renames.sh on docs/renames/, which must pass, then on
# scripts/fixtures/renames/broken.json, which must fail for each of its three faults: not sorted by
# old, an old name that still exists, a new name that does not exist; and on
# scripts/fixtures/renames/fields.json, which must fail for the same two faults of a field.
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

# A member of an item: fields.json renames a field that still exists to one that does not, and a
# field that does not exist to one that does; it fails for the first entry alone, on each side.
if sh "$check" "$root/scripts/fixtures/renames/fields.json" > "$out/fields.txt" 2>&1; then
  echo "test-renames: fields.json passed, but must fail" >&2
  exit 1
fi
for fault in "old name still exists: cloud.scope.Scope.name" \
  "new name does not exist: cloud.scope.Scope.title"; do
  grep -q "$fault" "$out/fields.txt" || {
    echo "test-renames: fields.json failed without \"$fault\":" >&2
    cat "$out/fields.txt" >&2
    exit 1
  }
done
if grep -q "cloud.scope.Scope.nowhere\|cloud.scope.Scope.placement" "$out/fields.txt"; then
  echo "test-renames: fields.json refused its valid entry:" >&2
  cat "$out/fields.txt" >&2
  exit 1
fi
echo "test-renames: the rename lists hold; broken.json and fields.json fail for each of their faults"
