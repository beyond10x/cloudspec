#!/bin/sh
# Check the rename lists under docs/renames/: each is a JSON array of {"old", "new"} qualified
# names, sorted by old with no old twice; no old name is an item of the compiled blocks any more,
# and every new name is one (entity, command, view, event, error, actor or type), or a member of
# one written <item>.<member>: a field or relation of an entity, a field of a struct type, an
# event or a view, an input of a command.
#
# Usage: scripts/check-renames.sh [FILE...]   (default: docs/renames/*.json)
set -eu
LC_ALL=C
export LC_ALL

root="$(cd "$(dirname "$0")/.." && pwd)"
[ $# -gt 0 ] || set -- "$root"/docs/renames/*.json
work="$root/target/check-renames"
mkdir -p "$work"

ess specify compile --path "$root/blocks" --format json > "$work/ir.json" 2> "$work/compile.err" || {
  cat "$work/compile.err" >&2
  exit 2
}
jq -r '[
  ((.entities, .commands, .views, .events, .errors, .actors, .types) // {} | keys[]),
  (.entities // {} | to_entries[] | .key as $o
    | ((.value.fields // [])[].name, (.value.relations // [])[].name) | "\($o).\(.)"),
  (.types // {} | to_entries[] | select(.value.body.kind == "struct") | .key as $o
    | (.value.body.fields // [])[].name | "\($o).\(.)"),
  ((.events, .views) // {} | to_entries[] | .key as $o | (.value.fields // [])[].name | "\($o).\(.)"),
  (.commands // {} | to_entries[] | .key as $o | (.value.input // [])[].name | "\($o).\(.)")
] | unique[]' "$work/ir.json" > "$work/names.txt"

bad=0
for f in "$@"; do
  [ -f "$f" ] || { echo "renames: $f not found" >&2; exit 2; }
  jq -e 'type == "array" and all(.[]; type == "object" and (keys == ["new", "old"])
    and (.old | type == "string") and (.new | type == "string"))' "$f" > /dev/null || {
    echo "renames: $f: not an array of {\"old\", \"new\"} strings"
    bad=1
    continue
  }
  jq -r '.[].old' "$f" > "$work/old.txt"
  if ! sort -c "$work/old.txt" 2> /dev/null; then
    echo "renames: $f: not sorted by old"
    bad=1
  fi
  dup="$(sort "$work/old.txt" | uniq -d)"
  if [ -n "$dup" ]; then
    echo "renames: $f: old named twice: $dup"
    bad=1
  fi
  for old in $(cat "$work/old.txt"); do
    if grep -qxF "$old" "$work/names.txt"; then
      echo "renames: $f: old name still exists: $old"
      bad=1
    fi
  done
  for new in $(jq -r '.[].new' "$f"); do
    if ! grep -qxF "$new" "$work/names.txt"; then
      echo "renames: $f: new name does not exist: $new"
      bad=1
    fi
  done
done

[ "$bad" = 0 ] || exit 1
echo "renames: $# list(s); every old name is gone and every new name exists in blocks/"
