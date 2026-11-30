#!/bin/sh
# Check that the entities of blocks/ read every row stored under an earlier revision of them: the
# rule of story:control-plane-state, "an added field is Optional or has a default and reads as
# absent on old rows". The earlier revision is the state baseline below, the oldest revision whose
# stored rows a runtime must still read; the check compares its blocks/ with the tree's by
# `ess verify diff --compatibility` and decides each change of an entity or a type that the diff
# does not rate compatible for history (ESS rates an added Optional field `unknown` there):
#
#   field-added          compatible when the type is Optional<...>: an old row reads it as absent
#   field-type-changed   compatible when the new type is Optional<old type>: an old value still reads
#   invariants-changed   compatible when no invariant is added or changed: none refuses an old row
#   relations-changed    compatible when no relation is removed or changed
#   transition-added, terminal-added, terminal-removed, field-order-changed, variant-added: compatible
#
# Every other change of an entity or a type that the diff does not rate compatible for history is
# refused, with its id and the reason. Moving the baseline forward is the one way to accept a
# break, in the change that moves the runtimes' stored state past it.
#
# Usage: scripts/check-state.sh [--from <blocks dir>] [--to <blocks dir>]
#   (default: blocks/ of the baseline revision, from git, against blocks/ of the tree)
set -eu
LC_ALL=C
export LC_ALL

# The state baseline: the revision of the oldest state a runtime still holds.
baseline=4495268640ea36719522735c5f6aaf9d3dd1f6b3

root="$(cd "$(dirname "$0")/.." && pwd)"
from=""
to="$root/blocks"
while [ $# -gt 0 ]; do
  case "$1" in
    --from) from="$2"; shift 2 ;;
    --to) to="$2"; shift 2 ;;
    *) echo "check-state: unknown argument $1" >&2; exit 2 ;;
  esac
done
work="$root/target/check-state"
mkdir -p "$work"

if [ -z "$from" ]; then
  git -C "$root" cat-file -e "$baseline^{commit}" 2> /dev/null || {
    echo "check-state: the baseline $baseline is not in this clone; fetch the full history" >&2
    exit 2
  }
  rm -rf "$work/baseline"
  mkdir -p "$work/baseline"
  git -C "$root" archive "$baseline" blocks | tar -x -C "$work/baseline"
  from="$work/baseline/blocks"
fi

ess verify diff --from "$from" --to "$to" --compatibility --format json > "$work/diff.json" \
  2> "$work/diff.err" || {
  cat "$work/diff.err" >&2
  jq -r '.problems[]?' "$work/diff.json" >&2 || true
  exit 2
}

jq -r '
  def optional_of($t): ($t | startswith("Optional<")) and ($t | endswith(">"));
  [ .changes[]
    | select(.change.category == "entity" or .change.category == "type")
    | select(.compatibility.history != "compatible")
    | .id as $id | .change.changed as $c
    | if $c.kind == "field-added" then
        if optional_of($c.type_ref) then empty
        else "\($id): the field is required (\($c.type_ref)); an old row has no value" end
      elif $c.kind == "field-type-changed" then
        if $c.after == "Optional<\($c.before)>" then empty
        else "\($id): \($c.before) became \($c.after); an old value may not read" end
      elif $c.kind == "invariants-changed" then
        ([$c.after[] | tostring] - [$c.before[] | tostring]) as $added
        | if ($added | length) == 0 then empty
          else "\($id): invariant added, an old row may break it: \($added | join("; "))" end
      elif $c.kind == "relations-changed" then
        ([$c.before[] | tostring] - [$c.after[] | tostring]) as $gone
        | if ($gone | length) == 0 then empty
          else "\($id): relation removed or changed: \($gone | join("; "))" end
      elif ($c.kind | IN("transition-added", "terminal-added", "terminal-removed",
                         "field-order-changed", "variant-added")) then empty
      else "\($id): \($c.kind) is \(.compatibility.history) for stored rows" end
  ] | .[]' "$work/diff.json" > "$work/refused.txt"

if [ -s "$work/refused.txt" ]; then
  echo "check-state: changes of an entity that rows stored under the baseline do not read:"
  sed 's/^/  /' "$work/refused.txt"
  exit 1
fi
count="$(jq '[.changes[] | select(.change.category == "entity" or .change.category == "type")] | length' "$work/diff.json")"
echo "check-state: every change of an entity or a type since the baseline ($count) reads old rows"
