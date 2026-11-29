#!/bin/sh
# Fail when a command of an ESS system declares an outcome no request can reach because another
# outcome of the same command always answers the same case first:
#   dead-pair  an outcome refuses when the subject's own row is absent (`when_related` with
#              `via: input.<field>` and `exists: false`, where `<field>` is the identity the
#              command updates, moves or deletes the row by), and the command also declares an
#              `unknown_instance` outcome. A runtime answers an identity no row carries with the
#              `unknown_instance` outcome before it reads any guard, so the `exists: false` one
#              never answers, wherever it stands in the list.
# The fix is to drop the `exists: false` outcome and keep `unknown_instance`; a guard that reads
# the subject's row (another formation, another scope) reads it as the subject (`when_subject`) or
# as a row set by its identity, not through `via`, which would ask for the dead outcome again.
#
# Read from `ess specify compile` output: an outcome's condition `related` with `via.from` input,
# `test` absent and the entity of a `subject` of the command whose instance is that supplied field.
# Scenarios are not read. Each line names the command, the dead outcome and the outcome that
# answers first.
#
# Usage: scripts/check-outcomes.sh [DIR]   (default: blocks; DIR holds ess-inputs.yaml)
set -eu
LC_ALL=C
export LC_ALL

root="$(cd "$(dirname "$0")/.." && pwd)"
dir="${1:-$root/blocks}"
dir="$(cd "$dir" && pwd)"
shown="${dir#"$root"/}"
[ -f "$dir/ess-inputs.yaml" ] || { echo "check-outcomes: $dir/ess-inputs.yaml not found" >&2; exit 2; }

tag="$(printf '%s' "$dir" | cksum | cut -d' ' -f1)"
work="$root/target/check-outcomes/$tag"
mkdir -p "$work"

ess specify compile --path "$dir" --format json > "$work/ir.json" 2> "$work/compile.err" || {
  cat "$work/compile.err" >&2
  jq -r '.problems[]?' "$work/ir.json" >&2 2> /dev/null || cat "$work/ir.json" >&2
  echo "check-outcomes: ess specify compile refused $shown" >&2
  exit 2
}

jq -r '
  (.commands // {}) | to_entries[] | .key as $command | (.value.outcomes // []) as $outcomes
  | [$outcomes[] | select(.condition.kind == "unknown_instance") | .name] as $unknown
  | select($unknown | length > 0)
  | [$outcomes[] | (.subject // empty) | select(.instance.from == "supplied")
      | {entity, field: .instance.field.name}] as $subjects
  | $outcomes[]
  | select(.condition.kind == "related" and .condition.via.from == "input"
      and .condition.test == "absent")
  | . as $dead
  | select(any($subjects[]; .field == $dead.condition.via.field
      and .entity == $dead.condition.entity))
  | "dead-pair: \($command): outcome \($dead.name) (when_related via input.\($dead.condition.via.field), exists: false) never answers: \($unknown[0]) (unknown_instance) answers a \($dead.condition.entity) no row carries first"
' "$work/ir.json" | sort > "$work/dead.txt"

if [ -s "$work/dead.txt" ]; then
  cat "$work/dead.txt"
  echo "check-outcomes: dead outcomes in $shown: $(wc -l < "$work/dead.txt" | tr -d ' ')"
  exit 1
fi
echo "check-outcomes: no dead outcome in $shown"
