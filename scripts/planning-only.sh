#!/bin/sh
# Reads changed paths, one per line, on stdin. ~/beyond10x/AGENTS.md "Planning-only pull requests
# skip the tests": planning and prose files are .engineering/ and *.md (this repository builds no
# docs site). Exits 0 when every path is one of them, 1 otherwise; an empty list is not
# planning-only. The gate (.github/workflows/gate.yml) runs `task check` only when this exits 1.
seen=0
while IFS= read -r path; do
  [ -n "$path" ] || continue
  seen=1
  case "$path" in
    .engineering/*) ;;
    *.md) ;;
    *) echo "not planning-only: $path"; exit 1 ;;
  esac
done
[ "$seen" = 1 ] || { echo "not planning-only: no changed paths"; exit 1; }
echo "planning-only"
exit 0
