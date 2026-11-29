#!/bin/sh
# Fail when an ESS system in layers, or the contract packs beside it, break the layer rule of
# AGENTS.md:
#   upward             an item of a block names a block of a higher layer;
#   upward-text        a text of a block (a summary, a display name, the cause of an external
#                      guard) names a block of a higher layer;
#   upward-shared      a value type of `<system>.shared` (layer 0) names a block above layer 0;
#   upward-conversion  a conversion of components.yaml lets a value of a higher block stand where
#                      a lower block declares its type;
#   undeclared         a name `<system>.<domain>` in the system, its texts or components.yaml whose
#                      domain the system does not declare;
#   cycle              the references inside one layer form a cycle;
#   unnumbered         a domain file sits outside a numbered layer directory (<N>-<name>/<block>.yaml);
#   contract-upward    a contract document (layer 1) names a block above layer 1, in its text or as
#                      the domain its operations are commands of;
#   contract-missing   the stack (row `contracts`) or the pack table of the contracts page lists a
#                      contract that has no document in contracts/<pack>/;
#   contract-unlisted  a contract document that the stack or the table of its pack does not list.
# A name of a higher block in a comment is printed as `warning:` and fails nothing.
#
# A reference is a name `<system>.<domain>` or `<system>.<domain>.<Name>` in any string of an item
# of a domain (entity, command, view, event, error, actor, type), of a domain's own record, or of a
# conversion, read from `ess specify compile` output. A name of `<system>.shared` counts as a
# reference to the block whose entity it identifies, directly or nested in a shared value type;
# a shared value type itself may name only shared names. A conversion sits in the layer of the
# type it converts to (a primitive is layer 0). Components and bindings (components.yaml) wire the
# blocks together and sit above the stack, so they may name any layer; their names must be
# declared. Scenarios are not read. Ported from weft's tools/check-layers.sh.
#
# Every violation fails the check; there is no list of accepted ones. A violation is fixed by
# refactoring the blocks in the same change (AGENTS.md, rules for the specification).
#
# Usage: scripts/check-layers.sh [--graph] [--contracts DIR] [--stack FILE] [--packs FILE] [DIR]
#   DIR          the directory with ess-inputs.yaml (default: blocks)
#   --contracts  the contract packs, one directory per pack (default: DIR/contracts, else
#                DIR/../contracts)
#   --stack      the document with the stack, heading "The stack" (default: DIR/layers.md, else
#                DIR/../docs/layers.md); without it and without contracts the contract pass is
#                skipped
#   --packs      the document with the pack table, heading "Contract documents and packs"
#                (default: DIR/layers.md, else DIR/../docs/layers/contracts.md)
#   --graph      print every edge between domains with its count before the result.
set -eu
LC_ALL=C
export LC_ALL

graph=0
dir=""
contracts=""
stack=""
packs=""
while [ $# -gt 0 ]; do
  case "$1" in
    --graph) graph=1; shift ;;
    --contracts) contracts="$2"; shift 2 ;;
    --stack) stack="$2"; shift 2 ;;
    --packs) packs="$2"; shift 2 ;;
    -*) echo "check-layers: unknown option $1" >&2; exit 2 ;;
    *) dir="$1"; shift ;;
  esac
done

root="$(cd "$(dirname "$0")/.." && pwd)"
[ -n "$dir" ] || dir="$root/blocks"
dir="$(cd "$dir" && pwd)"
[ -f "$dir/ess-inputs.yaml" ] || { echo "check-layers: $dir/ess-inputs.yaml not found" >&2; exit 2; }
if [ -z "$contracts" ]; then
  if [ -d "$dir/contracts" ]; then contracts="$dir/contracts"; else contracts="$dir/../contracts"; fi
fi
if [ -z "$stack" ]; then
  if [ -f "$dir/layers.md" ]; then stack="$dir/layers.md"; else stack="$dir/../docs/layers.md"; fi
fi
if [ -z "$packs" ]; then
  if [ -f "$dir/layers.md" ]; then packs="$dir/layers.md"; else packs="$dir/../docs/layers/contracts.md"; fi
fi

tag="$(printf '%s' "$dir" | cksum | cut -d' ' -f1)"
work="$root/target/check-layers/$tag"
mkdir -p "$work"

ess specify compile --path "$dir" --format json > "$work/ir.json" 2> "$work/compile.err" || {
  cat "$work/compile.err" >&2
  exit 2
}
sys="$(jq -r '.system' "$work/ir.json")"

bad=0

# domain -> layer and file -> layer, from the directory of each domain file in the specification
# list of ess-inputs.yaml (its scenarios are not domain files); components.yaml is above the stack.
: > "$work/layers.txt"
: > "$work/files.txt"
: > "$work/unnumbered.txt"
awk '/^[a-z]/ { in_spec = ($0 == "specification:") } in_spec && sub(/^  - /, "")' "$dir/ess-inputs.yaml" | while read -r path; do
  case "$path" in
    system.yaml) continue ;;
    components.yaml) printf '%s top\n' "$path" >> "$work/files.txt"; continue ;;
  esac
  [ -f "$dir/$path" ] || continue
  domain="$(sed -n 's/^domain: *//p' "$dir/$path" | head -n 1)"
  [ -n "$domain" ] || continue
  if printf '%s\n' "$path" | grep -Eq '^[0-9]+-[a-z0-9-]+/[a-z0-9_-]+\.yaml$'; then
    printf '%s %s\n' "$domain" "${path%%-*}" >> "$work/layers.txt"
    printf '%s %s\n' "$path" "${path%%-*}" >> "$work/files.txt"
  else
    printf 'unnumbered: %s (domain %s) is not in a numbered layer directory\n' "$path" "$domain" >> "$work/unnumbered.txt"
  fi
done
if [ -s "$work/unnumbered.txt" ]; then
  cat "$work/unnumbered.txt"
  bad=1
fi

# One line per edge, `E <from> <to> <item> <kind>`, and per name of an undeclared domain,
# `U <name> <where>`. kind: typed (any string of an item that is not a text), text (a summary, a
# display name, an external guard's cause or a conversion's reason only), shared (from a shared
# value type), conversion.
jq -r --arg sys "$sys" '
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
    def declared: dom as $d | $doms | index($d) != null;
    def names: [scan("(?<![A-Za-z0-9_.])" + $sys + "\\.[a-z][a-z0-9_]*(?:\\.[A-Za-z][A-Za-z0-9_]*)?")];
    def istext: map(select(type == "string")) | last | IN("summary", "display", "cause", "because");
    # every name in a value, each with whether it stands in a text: [{n, text}]
    def refs: . as $v | [$v | paths(strings) as $p | {n: ($v | getpath($p) | names[]), text: ($p | istext)}]
      | map(select(.n | declared));
    # the blocks a list of refs reaches: [{to, text}]
    def targets: map(. as $r
        | if ($r.n | dom | shared)
          then ([$r.n] | closure | map($owner[.] // empty) | .[] | {to: ., text: $r.text})
          else {to: ($r.n | dom), text: $r.text} end);
    def edges($from; $item; $kind):
      group_by(.to)[] | select(.[0].to != $from and (.[0].to | shared | not))
      | (if $kind != "" then $kind elif all(.text) then "text" else "typed" end) as $k
      | "E \($from) \(.[0].to) \($item) \($k)";
  (
    # items of the domains
    ( (.entities, .commands, .views, .events, .errors, .actors, .types) // {} | to_entries[] | .value as $it
      | ($it.domain // ($it.name | dom)) as $from
      | ($it | refs) as $r
      | if ($from | shared)
        then $r | map(select(.n | dom | shared | not)) | targets | edges($from; $it.name; "shared")
        else $r | targets | edges($from; $it.name; "") end ),
    # the record of each domain: its summary and display name
    ( .domains | to_entries[] | .key as $from
      | .value | del(.types, .entities, .commands, .views, .events, .errors, .actors)
      | refs | targets | edges($from; "domain/" + $from; "") ),
    # conversions: in the layer of the type converted to
    ( (.conversions // []) | to_entries[] | .key as $i | .value as $c
      | ([$c.to | .. | objects | select(.kind? == "declared") | .name] | first) as $to
      | (if $to == null then $sys + ".shared"
         elif ($to | dom | shared) then ($owner[$to] // ($sys + ".shared"))
         else ($to | dom) end) as $from
      | ($c | del(.to) | refs) | targets
      | edges($from; "conversion/\($i)/\($c.from.name // "?")->\($to // $c.to.name // "?")"; "conversion") ),
    # names of a domain the system does not declare, anywhere in the compiled system
    ( paths(strings) as $p | getpath($p) | names[] | select(declared | not)
      | "U \(.) \($p[0:2] | map(tostring) | join(" "))" )
  )
' "$work/ir.json" > "$work/refs.raw" || { echo "check-layers: jq failed on the compiled IR" >&2; exit 2; }
sort -u "$work/refs.raw" > "$work/refs.txt"
sed -n 's/^E //p' "$work/refs.txt" > "$work/edges.txt"
if grep -q '^U ' "$work/refs.txt"; then
  sed -n 's/^U \([^ ]*\) \(.*\)$/undeclared: \1 in \2 names no domain of the system/p' "$work/refs.txt"
  bad=1
fi

if [ "$graph" = 1 ]; then
  awk '{print $1" -> "$2}' "$work/edges.txt" | sort | uniq -c | sort -k2,2 -k4,4
  echo
fi

# upward references, and the edges inside one layer for the cycle check
awk -v out="$work/same-layer.txt" '
  NR == FNR { layer[$1] = $2; next }
  {
    from = $1; to = $2
    if (!(from in layer) || !(to in layer)) next
    if (layer[to] + 0 > layer[from] + 0) {
      rule = ($4 == "typed") ? "upward" : "upward-" $4
      printf "%s: %s (layer %s) -> %s (layer %s) via %s\n", rule, from, layer[from], to, layer[to], $3
      bad++
    } else if (layer[to] == layer[from]) {
      print layer[from], from, to, $3 > out
    }
  }
  END { exit bad ? 1 : 0 }
' "$work/layers.txt" "$work/edges.txt" || bad=1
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

# names in comments and in contract documents: `<file> <layer> <line> <name> <comment|text>`, one
# line per name, read by the awk below. A comment is a line whose first character that is not
# blank is `#`, or the rest of a line after ` #`.
scan_names() {
  # $1 file, $2 its layer, $3 the path printed
  awk -v sys="$sys" -v layer="$2" -v shown="$3" '
    function emit(s, kind,    rest, pre, m) {
      rest = s; pre = ""
      while (match(rest, sys "\\.[a-z][a-z0-9_]*(\\.[A-Za-z][A-Za-z0-9_]*)?")) {
        m = substr(rest, RSTART, RLENGTH)
        if (RSTART == 1 ? pre !~ /[A-Za-z0-9_.]$/ : substr(rest, RSTART - 1, 1) !~ /[A-Za-z0-9_.]/)
          print shown, layer, FNR, m, kind
        pre = substr(rest, 1, RSTART + RLENGTH - 1)
        rest = substr(rest, RSTART + RLENGTH)
      }
    }
    {
      line = $0; comment = ""
      if (line ~ /^[ \t]*#/) { comment = line; line = "" }
      else if (match(line, / #/)) { comment = substr(line, RSTART); line = substr(line, 1, RSTART - 1) }
      emit(line, "text"); emit(comment, "comment")
      # the domain an operations reference names: `system: <sys>` with `domain: <d>`
      if (line ~ "system: *" sys "([^a-z0-9_]|$)") refsys = 1
      if (match(line, /domain: *[a-z][a-z0-9_]*/)) {
        d = substr(line, RSTART, RLENGTH); sub(/domain: */, "", d); dom[++nd] = d; dline[nd] = FNR
      }
    }
    END { if (refsys) for (i = 1; i <= nd; i++) print shown, layer, dline[i], sys "." dom[i], "text" }
  ' "$1"
}

: > "$work/names.txt"
while read -r path layer; do
  scan_names "$dir/$path" "$layer" "$path" | awk '$5 == "comment"' >> "$work/names.txt"
done < "$work/files.txt"

# the contract pass
ncontracts=0
if [ -f "$stack" ] || [ -d "$contracts" ]; then
  [ -f "$stack" ] || { echo "check-layers: $contracts has contracts and $stack, the stack, is missing" >&2; exit 2; }
  [ -f "$packs" ] || { echo "check-layers: $contracts has contracts and $packs, the pack table, is missing" >&2; exit 2; }
  : > "$work/contract-files.txt"
  if [ -d "$contracts" ]; then
    contracts="$(cd "$contracts" && pwd)"
    shown_root="$(basename "$contracts")"
    for f in "$contracts"/*/*.yaml; do
      [ -f "$f" ] || continue
      pack="$(basename "$(dirname "$f")")"
      name="$(basename "$f" .yaml)"
      printf '%s %s\n' "$pack" "$name" >> "$work/contract-files.txt"
      scan_names "$f" 1 "$shown_root/$pack/$name.yaml" >> "$work/names.txt"
    done
  fi
  ncontracts="$(wc -l < "$work/contract-files.txt" | tr -d ' ')"
  # `stack <name>` for each contract of the stack row `contracts`, `pack <pack> <name>` for each
  # of the pack table; the names of the packs themselves are not contracts. The stack is read from
  # the first file, the pack table from the second (the same file in a fixture), each under its
  # heading at any level.
  awk '
    function names(cell, kind, pack,    m) {
      while (match(cell, /`[a-z][a-z0-9_]*`/)) {
        m = substr(cell, RSTART + 1, RLENGTH - 2)
        if (kind == "stack") print "stack", m; else print "pack", pack, m
        cell = substr(cell, RSTART + RLENGTH)
      }
    }
    FNR == 1 { fileno++; in_stack = 0; in_docs = 0; in_packs = 0 }
    /^#/ { t = $0; sub(/^#+ /, "", t); in_stack = (fileno == 1 && t == "The stack"); in_docs = (fileno == 2 && t == "Contract documents and packs") }
    !/^\|/ { in_packs = 0 }
    in_docs && /^\| pack \| contracts \|/ { in_packs = 1 }
    in_stack && /^\|/ { n = split($0, c, "|"); g = c[3]; gsub(/^ +| +$/, "", g); if (g == "contracts") names(c[4], "stack") }
    in_packs && /^\| `[a-z][a-z0-9_]*` \|/ { n = split($0, c, "|"); p = c[2]; gsub(/[ `]/, "", p); names(c[3], "pack", p) }
  ' "$stack" "$packs" > "$work/contract-listed.txt"
  shown_stack="$(cd "$(dirname "$stack")" && pwd)/$(basename "$stack")"
  shown_stack="${shown_stack#"$root"/}"
  shown_packs="$(cd "$(dirname "$packs")" && pwd)/$(basename "$packs")"
  shown_packs="${shown_packs#"$root"/}"
  if awk -v doc="$shown_stack" -v pdoc="$shown_packs" -v packs_dir="${shown_root:-contracts}" '
    FILENAME == ARGV[1] { file[$1 " " $2] = 1; any[$2] = 1; packs[$1] = 1; next }
    $1 == "stack" { stack[$2] = 1 }
    $1 == "pack" { table[$2 " " $3] = 1 }
    END {
      bad = 0
      for (k in stack) if (!(k in any) && !(k in packs)) { printf "contract-missing: %s is in the stack row contracts of %s and has no document\n", k, doc; bad++ }
      for (k in table) if (!(k in file)) { split(k, a, " "); printf "contract-missing: %s is in the table row %s of %s and has no document %s/%s/%s.yaml\n", a[2], a[1], pdoc, packs_dir, a[1], a[2]; bad++ }
      for (k in file) {
        split(k, a, " ")
        if (!(a[2] in stack)) { printf "contract-unlisted: %s/%s/%s.yaml is not in the stack row contracts of %s\n", packs_dir, a[1], a[2], doc; bad++ }
        if (!(k in table)) { printf "contract-unlisted: %s/%s/%s.yaml is not in the table row %s of %s\n", packs_dir, a[1], a[2], a[1], pdoc; bad++ }
      }
      exit bad ? 1 : 0
    }
  ' "$work/contract-files.txt" "$work/contract-listed.txt" > "$work/contract-list.txt"; then :; else bad=1; fi
  sort "$work/contract-list.txt"
fi

# names in comments warn; names in a contract document above layer 1, or of an undeclared domain,
# fail. The layer of components.yaml is `top`: it may name any layer.
awk '
  NR == FNR { layer[$1] = $2; next }
  {
    shown = $1; from = $2; line = $3; name = $4; kind = $5
    split(name, part, "."); d = part[1] "." part[2]
    if (!(d in layer) && d != part[1] ".shared") {
      if (kind == "comment") { printf "warning: %s:%s: a comment names %s, a domain the system does not declare\n", shown, line, name; next }
      printf "undeclared: %s in %s:%s names no domain of the system\n", name, shown, line; bad++; next
    }
    to = (d in layer) ? layer[d] : 0
    if (from == "top" || to + 0 <= from + 0) next
    if (kind == "comment") { printf "warning: %s:%s (layer %s): a comment names %s (layer %s)\n", shown, line, from, name, to; next }
    printf "contract-upward: %s (layer 1) names %s (layer %s), line %s\n", shown, name, to, line; bad++
  }
  END { exit bad ? 1 : 0 }
' "$work/layers.txt" "$work/names.txt" > "$work/names-result.txt" || bad=1
grep -v '^warning:' "$work/names-result.txt" || true
grep '^warning:' "$work/names-result.txt" || true
warnings="$(grep -c '^warning:' "$work/names-result.txt" || true)"

if [ "$bad" != 0 ]; then
  echo "layers: the layer rule is broken (see above)"
  exit 1
fi
summary="$(awk '{ n[$4]++ } END { printf "%d typed, %d text, %d shared, %d conversion", n["typed"], n["text"], n["shared"], n["conversion"] }' "$work/edges.txt")"
echo "layers: $(wc -l < "$work/edges.txt" | tr -d ' ') edge(s) ($summary) and $ncontracts contract(s); every reference points to its own or a lower layer and no layer has a cycle; $warnings warning(s) in comments"
