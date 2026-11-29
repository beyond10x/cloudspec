#!/bin/sh
# The format table of the architecture check: crates/cloudspec/format/table.yaml compiled against
# blocks/ into format.json, with the runtime ports of crates/cloudspec/format/ports.yaml, and
# SHA256SUMS, the digest of its sources (the table, the ports and every file under blocks/).
#
#   scripts/format.sh          compile format.json and write SHA256SUMS
#   scripts/format.sh --check  compare the sources with SHA256SUMS (no build)
#   scripts/format.sh --slow   compile into target/format/ and compare the bytes with format.json
set -eu
cd "$(dirname "$0")/.."
dir=crates/cloudspec/format
mode=${1:-write}

sources() {
  printf '%s\n' "$dir/table.yaml" "$dir/ports.yaml"
  find blocks -name '*.yaml' | LC_ALL=C sort
}

case $mode in
  --check)
    listed=$(cut -c67- "$dir/SHA256SUMS")
    if [ "$listed" != "$(sources)" ] || ! sha256sum -c --quiet "$dir/SHA256SUMS" > /dev/null 2>&1; then
      echo "check:format: blocks/, $dir/table.yaml or $dir/ports.yaml changed since $dir/format.json was compiled; run task format and review its diff"
      exit 1
    fi
    exit 0
    ;;
  write | --slow) ;;
  *)
    echo "usage: scripts/format.sh [--check | --slow]" >&2
    exit 2
    ;;
esac

mkdir -p target/format
ess specify compile --path blocks --format json > target/format/blocks-ir.json
out=$dir/format.json
if [ "$mode" = --slow ]; then
  out=target/format/format.json
fi
cargo build -q -p cloudspec
target/debug/cloudspec format --ir target/format/blocks-ir.json --table "$dir/table.yaml" --ports "$dir/ports.yaml" --out "$out"
if [ "$mode" = --slow ]; then
  if ! cmp -s "$out" "$dir/format.json"; then
    echo "slow:format: $dir/format.json differs from the table compiled against blocks/; run task format"
    exit 1
  fi
  exit 0
fi
sources | xargs sha256sum > "$dir/SHA256SUMS"
