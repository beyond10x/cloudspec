#!/bin/sh
# check-debuginfo.sh --from <cargo-json> | <binary>...: fail when a binary has a .debug_* section
# (readelf -S). With --from it checks every executable a cargo build reported in its JSON messages
# (the gate's `cargo nextest run --no-run --cargo-message-format json-render-diagnostics`: the test
# binaries and the binaries they run). The gate builds without debug information
# (.cargo/config.toml, [profile.dev] debug = false), the same on every machine and on the forge.
set -eu

if [ "$#" -eq 0 ]; then
  echo "usage: check-debuginfo.sh --from <cargo-json> | <binary>..." >&2
  exit 2
fi
if [ "$1" = "--from" ]; then
  [ "$#" -eq 2 ] || { echo "usage: check-debuginfo.sh --from <cargo-json>" >&2; exit 2; }
  json=$2
  set -- $(grep '"reason":"compiler-artifact"' "$json" | grep -o '"executable":"[^"]*"' |
    sed 's/^"executable":"//; s/"$//' | sort -u)
  if [ "$#" -eq 0 ]; then
    echo "check-debuginfo: $json names no executable" >&2
    exit 1
  fi
fi

bad=0
for bin in "$@"; do
  if [ ! -f "$bin" ]; then
    echo "check-debuginfo: $bin: no such file" >&2
    bad=1
    continue
  fi
  if ! headers=$(readelf -S -W "$bin" 2>&1); then
    echo "check-debuginfo: $bin: readelf cannot read it: $headers" >&2
    bad=1
    continue
  fi
  sections=$(printf '%s\n' "$headers" | grep -o '\.debug_[A-Za-z_.]*' | sort -u | tr '\n' ' ' | sed 's/ $//' || true)
  if [ -n "$sections" ]; then
    echo "check-debuginfo: $bin has debug information: $sections" >&2
    bad=1
  fi
done
if [ "$bad" -ne 0 ]; then
  exit 1
fi
echo "check-debuginfo: $# binaries, no .debug_* section"
