#!/bin/sh
# Run scripts/check-names.sh on this repository, which must pass, then prove both sides on a git
# tree under target/test-names: a file under .engineering/evidence/ that holds the name passes; a
# line elsewhere that holds it (in any case) fails, and so does a path that holds it; a name that
# only the index holds (a path removed or a line rewritten in the working tree) passes.
set -eu

root="$(cd "$(dirname "$0")/.." && pwd)"
check="$root/scripts/check-names.sh"
name="Sub""strate"
tree="$root/target/test-names"

sh "$check"

rm -rf "$tree"
mkdir -p "$tree/.engineering/evidence/story" "$tree/docs"
git -C "$tree" init -q
printf 'recorded: %s\n' "$name" > "$tree/.engineering/evidence/story/record.md"
printf 'a runtime serves the node layer\n' > "$tree/docs/notes.md"
sh "$check" "$tree" > "$tree.out" 2>&1 || {
  echo "test-names: a tree with the name only under .engineering/evidence/ failed:" >&2
  cat "$tree.out" >&2
  exit 1
}

printf 'served by %s\n' "$name" >> "$tree/docs/notes.md"
if sh "$check" "$tree" > "$tree.out" 2>&1; then
  echo "test-names: a line naming the product passed, but must fail" >&2
  exit 1
fi
grep -q '^docs/notes.md:2:' "$tree.out" || {
  echo "test-names: the failure does not name docs/notes.md:2:" >&2
  cat "$tree.out" >&2
  exit 1
}

printf 'a runtime serves the node layer\n' > "$tree/docs/notes.md"
printf 'x\n' > "$tree/docs/$(printf '%s' "$name" | tr 'A-Z' 'a-z').md"
if sh "$check" "$tree" > "$tree.out" 2>&1; then
  echo "test-names: a path naming the product passed, but must fail" >&2
  exit 1
fi
grep -q '^path: docs/' "$tree.out" || {
  echo "test-names: the failure does not name the path:" >&2
  cat "$tree.out" >&2
  exit 1
}

# the working tree is checked, not the index: a named path added to the index and then removed
# from the working tree, and a named line added to the index and then rewritten, both pass
git -C "$tree" add -A
rm "$tree/docs/$(printf '%s' "$name" | tr 'A-Z' 'a-z').md"
printf 'served by %s\n' "$name" > "$tree/docs/notes.md"
git -C "$tree" add docs/notes.md
printf 'a runtime serves the node layer\n' > "$tree/docs/notes.md"
sh "$check" "$tree" > "$tree.out" 2>&1 || {
  echo "test-names: a name only the index holds failed; the working tree is what is checked:" >&2
  cat "$tree.out" >&2
  exit 1
}
echo "test-names: the evidence exemption, a named line, a named path and a name only the index holds each answered as expected"
