#!/bin/sh
# Vendor blocks/ at HEAD as system `demo` into target/test-vendor, add a system.yaml and an
# ess-inputs.yaml of the consumer, and validate the result with ess. Then `--check` must pass, and
# must fail once one byte of an output file is changed, once an output file is missing, and once
# an unlisted file is added.
set -eu
LC_ALL=C
export LC_ALL

root="$(cd "$(dirname "$0")/.." && pwd)"
vendor="$root/scripts/vendor.sh"
out="$root/target/test-vendor/demo"
log="$root/target/test-vendor/log"
rm -rf "$root/target/test-vendor"
mkdir -p "$out" "$log"

sh "$vendor" demo "$out"

if grep -rqE '(^|[^A-Za-z0-9_.])cloud\.[a-z_]+\.' "$out" --include='*.yaml'; then
  echo "test-vendor: a cloud.<domain> name is left in the output:" >&2
  grep -rnE '(^|[^A-Za-z0-9_.])cloud\.[a-z_]+\.' "$out" --include='*.yaml' | head -n 5 >&2
  exit 1
fi

files="$(sed -n 's/^output [0-9a-f]* //p' "$out/cloud.lock")"
{
  echo "format: ess/37"
  echo "system: demo"
  echo "version: v1"
  echo
  echo "summary: >-"
  echo "  A consumer that vendors the cloud blocks under its own name."
  echo
  echo "domains:"
  for f in $files; do
    sed -n 's/^domain: *//p' "$out/$f" | head -n 1 | sed 's/^/  - /'
  done
} > "$out/system.yaml"
{
  echo "format: ess-inputs/2"
  echo "requires: ess 0.99.2"
  echo "specification:"
  echo "  - system.yaml"
  for f in $files; do echo "  - $f"; done
  echo "scenarios: []"
} > "$out/ess-inputs.yaml"

ess specify validate --path "$out" --strict-requires > "$log/validate.txt" 2>&1 || {
  cat "$log/validate.txt" >&2
  echo "test-vendor: the vendored system demo does not validate" >&2
  exit 1
}
tail -n 1 "$log/validate.txt"

sh "$vendor" --check "$out"

failed=0
expect_fail() {
  key="$1"
  name="$2"
  if sh "$vendor" --check "$out" > "$log/$key.txt" 2>&1; then
    echo "test-vendor: --check passed after $name, but must fail" >&2
    failed=1
  elif ! grep -q "^vendor: " "$log/$key.txt"; then
    echo "test-vendor: --check failed after $name without a \`vendor:\` line:" >&2
    cat "$log/$key.txt" >&2
    failed=1
  else
    echo "test-vendor: --check fails after $name: $(grep -m 1 '^vendor: ' "$log/$key.txt")"
  fi
}

target="$(printf '%s\n' "$files" | grep -m 1 'shared\.yaml$')"
cp "$out/$target" "$log/saved.yaml"

# one byte changed: `domain:` becomes `Domain:`
sed 's/^domain:/Domain:/' "$log/saved.yaml" > "$out/$target"
cmp -s "$log/saved.yaml" "$out/$target" && { echo "test-vendor: the corruption changed nothing" >&2; exit 1; }
expect_fail corrupt "one byte of $target changed"
cp "$log/saved.yaml" "$out/$target"

rm "$out/$target"
expect_fail missing "$target removed"
cp "$log/saved.yaml" "$out/$target"

cp "$log/saved.yaml" "$out/extra.yaml"
expect_fail extra "an unlisted file added"
rm "$out/extra.yaml"

# the same byte changed and its digest written into the lock: only a fresh run catches it
cp "$out/cloud.lock" "$log/saved.lock"
sed 's/^domain:/Domain:/' "$log/saved.yaml" > "$out/$target"
digest="$(sha256sum "$out/$target" | cut -d' ' -f1)"
sed "s|^output [0-9a-f]* $target\$|output $digest $target|" "$log/saved.lock" > "$out/cloud.lock"
expect_fail relocked "one byte of $target changed and the lock rewritten to match"
cp "$log/saved.yaml" "$out/$target"
cp "$log/saved.lock" "$out/cloud.lock"

sh "$vendor" --check "$out" > /dev/null

[ "$failed" = 0 ] || exit 1
echo "test-vendor: demo validates, --check passes on the output and fails on each change"
