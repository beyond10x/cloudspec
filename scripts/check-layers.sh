#!/bin/sh
# Fail when an ESS system in layers breaks the layer rule of AGENTS.md:
#   upward      a block names a block of a higher layer;
#   cycle       the references inside one layer form a cycle;
#   unnumbered  a domain file sits outside a numbered layer directory (<N>-<name>/<block>.yaml).
#
# A reference is any name of another domain inside an item of a domain (entity, command, view,
# event, error, actor, type), read from `ess specify compile` output; prose (naming, summary,
# external) is not read. A name of `<system>.shared` counts as a reference to the block whose
# entity it identifies, directly or nested in a shared value type; `shared` itself is the
# identifier registry and is not checked as a source. Ported from weft's tools/check-layers.sh.
#
# Usage: scripts/check-layers.sh [--known FILE] [--graph] [DIR]
#   DIR      the directory with ess-inputs.yaml (default: blocks)
#   --known  a list of known violations, one `from to item` per line, as `--graph` prints them;
#            a listed edge is not refused, and a listed edge that no longer occurs is refused as
#            stale, so the list only shrinks.
#   --graph  print every edge between domains with its count before the result.
set -eu
LC_ALL=C
export LC_ALL

known=""
graph=0
dir=""
while [ $# -gt 0 ]; do
  case "$1" in
    --known) known="$2"; shift 2 ;;
    --graph) graph=1; shift ;;
    -*) echo "check-layers: unknown option $1" >&2; exit 2 ;;
    *) dir="$1"; shift ;;
  esac
done

root="$(cd "$(dirname "$0")/.." && pwd)"
[ -n "$dir" ] || dir="$root/blocks"
dir="$(cd "$dir" && pwd)"
[ -f "$dir/ess-inputs.yaml" ] || { echo "check-layers: $dir/ess-inputs.yaml not found" >&2; exit 2; }
if [ -n "$known" ]; then
  [ -f "$known" ] || { echo "check-layers: known list $known not found" >&2; exit 2; }
  known="$(cd "$(dirname "$known")" && pwd)/$(basename "$known")"
fi

tag="$(printf '%s' "$dir" | cksum | cut -d' ' -f1)"
work="$root/target/check-layers/$tag"
mkdir -p "$work"

ess specify compile --path "$dir" --format json > "$work/ir.json" 2> "$work/compile.err" || {
  cat "$work/compile.err" >&2
  exit 2
}

bad=0

# domain -> layer, from the directory of each domain file listed in ess-inputs.yaml
: > "$work/layers.txt"
: > "$work/unnumbered.txt"
sed -n 's/^  - //p' "$dir/ess-inputs.yaml" | while read -r path; do
  case "$path" in system.yaml|components.yaml) continue ;; esac
  [ -f "$dir/$path" ] || continue
  domain="$(sed -n 's/^domain: *//p' "$dir/$path" | head -n 1)"
  [ -n "$domain" ] || continue
  if printf '%s\n' "$path" | grep -Eq '^[0-9]+-[a-z0-9-]+/[a-z0-9_-]+\.yaml$'; then
    printf '%s %s\n' "$domain" "${path%%-*}" >> "$work/layers.txt"
  else
    printf 'unnumbered: %s (domain %s) is not in a numbered layer directory\n' "$path" "$domain" >> "$work/unnumbered.txt"
  fi
done
if [ -s "$work/unnumbered.txt" ]; then
  cat "$work/unnumbered.txt"
  bad=1
fi

jq -r '
  (.domains | keys) as $doms
  | (.entities | to_entries | map({key: .value.identity.type_ref.name, value: .value.domain})
    | map(select(.key != null)) | from_entries) as $owner
  | ((.types // {}) | to_entries
      | map({key: .key, value: [.value.body | .. | objects | select(.kind? == "declared") | .name]})
      | from_entries) as $direct
  | def closure:
      . as $s
      | ([$s[], ($s[] | ($direct[.] // [])[])] | unique) as $n
      | if ($n | length) == ($s | length) then $s else ($n | closure) end;
    def dom: split(".")[0:2] | join(".");
    def shared: endswith(".shared");
  [ (.entities, .commands, .views, .events, .errors, .actors, .types) // {} | to_entries[] | .value as $it
    | ($it.domain // ($it.name | dom)) as $from
    | select($from | shared | not)
    | [ $it | paths(strings) as $p
        | select(($p | map(tostring) | any(. == "naming" or . == "summary" or . == "external")) | not)
        | getpath($p) | scan("[a-z][a-z0-9_]*\\.[a-z_]+\\.[A-Za-z][A-Za-z0-9_]*")
        | select(dom as $d | $doms | index($d)) ] | unique
    | (map(select(dom | shared)) | closure | map($owner[.] // empty))
      + map(select((dom | shared) | not) | dom)
    | unique[] | select(. != $from and (shared | not))
    | "\($from) \(.) \($it.name)"
  ] | unique[]
' "$work/ir.json" > "$work/edges.txt" || { echo "check-layers: jq failed on the compiled IR" >&2; exit 2; }

if [ "$graph" = 1 ]; then
  awk '{print $1" -> "$2}' "$work/edges.txt" | sort | uniq -c | sort -k2,2 -k4,4
  echo
fi

# known violations: split the edges into checked and known; a known entry no edge matches is stale
if [ -n "$known" ]; then
  grep -v '^[[:space:]]*$' "$known" | sort -u > "$work/known.txt"
  comm -23 "$work/edges.txt" "$work/known.txt" > "$work/checked.txt"
  comm -13 "$work/edges.txt" "$work/known.txt" | sed 's/^/stale: known edge no longer occurs: /' > "$work/stale.txt"
  if [ -s "$work/stale.txt" ]; then
    cat "$work/stale.txt"
    bad=1
  fi
else
  cp "$work/edges.txt" "$work/checked.txt"
fi

# upward references, and the edges inside one layer for the cycle check
awk -v out="$work/same-layer.txt" '
  NR == FNR { layer[$1] = $2; next }
  {
    from = $1; to = $2
    if (!(from in layer) || !(to in layer)) next
    if (layer[to] + 0 > layer[from] + 0) {
      printf "upward: %s (layer %s) -> %s (layer %s) via %s\n", from, layer[from], to, layer[to], $3
      bad++
    } else if (layer[to] == layer[from]) {
      print layer[from], from, to, $3 > out
    }
  }
  END { exit bad ? 1 : 0 }
' "$work/layers.txt" "$work/checked.txt" || bad=1
[ -f "$work/same-layer.txt" ] || : > "$work/same-layer.txt"

# cycles: drop every domain with no outgoing or no incoming edge inside its layer until none is
# left to drop; an edge between two domains that remain lies on a cycle.
awk '
  BEGIN { n = 0 }
  { key = $2 " " $3; if (!(key in seen)) { seen[key] = 1; from[n] = $2; to[n] = $3; lay[n] = $1; n++ }
    via[key] = via[key] (via[key] == "" ? "" : ", ") $4; alive[$2] = 1; alive[$3] = 1 }
  END {
    do {
      changed = 0
      for (d in alive) {
        out = 0; in_ = 0
        for (i = 0; i < n; i++) {
          if (from[i] == d && (to[i] in alive)) out = 1
          if (to[i] == d && (from[i] in alive)) in_ = 1
        }
        if (!out || !in_) { delete alive[d]; changed = 1 }
      }
    } while (changed)
    bad = 0
    for (i = 0; i < n; i++)
      if ((from[i] in alive) && (to[i] in alive)) {
        printf "cycle: layer %s: %s -> %s via %s\n", lay[i], from[i], to[i], via[from[i] " " to[i]]
        bad++
      }
    exit bad ? 1 : 0
  }
' "$work/same-layer.txt" || bad=1

if [ "$bad" != 0 ]; then
  echo "layers: the layer rule is broken (see above)"
  exit 1
fi
listed=""
[ -z "$known" ] || listed=", except $(wc -l < "$work/known.txt" | tr -d ' ') known violation(s) listed in $(basename "$known")"
echo "layers: $(wc -l < "$work/edges.txt" | tr -d ' ') edge(s); every reference points to its own or a lower layer and no layer has a cycle$listed"
