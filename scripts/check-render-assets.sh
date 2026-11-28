#!/bin/sh
# The page assets vendored from agenticspec stay byte for byte what LOCK names: every line
# "<sha256>  <file>" of LOCK must match its file, and every file beside LOCK must be listed.
# Usage: scripts/check-render-assets.sh [dir], default crates/cloudspec/assets/agenticspec-render.
# Exits 0 when the directory matches its lock, 1 otherwise.
dir=${1:-$(dirname "$0")/../crates/cloudspec/assets/agenticspec-render}
lock="$dir/LOCK"
[ -f "$lock" ] || { echo "check-render-assets: $lock absent"; exit 1; }
fail=0
listed=0
while read -r sum file rest; do
  case "$sum" in
    *[!0-9a-f]* | "") continue ;;
  esac
  [ "${#sum}" = 64 ] || continue
  listed=$((listed + 1))
  if [ ! -f "$dir/$file" ]; then
    echo "check-render-assets: $file named in LOCK is absent"
    fail=1
    continue
  fi
  got=$(sha256sum "$dir/$file" | cut -d ' ' -f 1)
  if [ "$got" != "$sum" ]; then
    echo "check-render-assets: $file differs from LOCK (lock $sum, file $got)"
    fail=1
  fi
done < "$lock"
for path in "$dir"/*; do
  name=$(basename "$path")
  [ "$name" = LOCK ] && continue
  if ! grep -q "^[0-9a-f]\{64\}  $name\$" "$lock"; then
    echo "check-render-assets: $name is not listed in LOCK"
    fail=1
  fi
done
[ "$listed" -gt 0 ] || { echo "check-render-assets: LOCK lists no file"; fail=1; }
[ "$fail" = 0 ] && echo "render assets match LOCK ($listed files)"
exit "$fail"
