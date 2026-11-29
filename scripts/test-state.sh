#!/bin/sh
# Run scripts/check-state.sh on blocks/ against the state baseline, which must pass; then on the
# mini system scripts/fixtures/state/before/ against two later revisions of it, each before/ with
# its pools block replaced: after-ok/ (an Optional field added, a field widened to Optional and
# an invariant removed) must pass, and after-broken/ (a required field added, an invariant added,
# a field removed, an Optional field made required) must fail for each of its four faults and for
# nothing else.
set -eu

root="$(cd "$(dirname "$0")/.." && pwd)"
check="$root/scripts/check-state.sh"
fixtures="$root/scripts/fixtures/state"
out="$root/target/test-state"
rm -rf "$out"
mkdir -p "$out"

sh "$check"

for case in after-ok after-broken; do
  cp -R "$fixtures/before" "$out/$case"
  cp "$fixtures/$case/2-pools/pools.yaml" "$out/$case/2-pools/pools.yaml"
done

sh "$check" --from "$fixtures/before" --to "$out/after-ok" > "$out/after-ok.txt" 2>&1 || {
  echo "test-state: after-ok failed, but must pass:" >&2
  cat "$out/after-ok.txt" >&2
  exit 1
}

if sh "$check" --from "$fixtures/before" --to "$out/after-broken" > "$out/after-broken.txt" 2>&1; then
  echo "test-state: after-broken passed, but must fail" >&2
  exit 1
fi
for fault in "entity/demo.pools.Pool/field-added/owner: the field is required" \
  "entity/demo.pools.Pool/invariants-changed: invariant added" \
  "entity/demo.pools.Pool/field-removed/lease:" \
  "entity/demo.pools.Pool/field-type-changed/label: Optional<String> became String"; do
  grep -qF "$fault" "$out/after-broken.txt" || {
    echo "test-state: after-broken failed without \"$fault\":" >&2
    cat "$out/after-broken.txt" >&2
    exit 1
  }
done
refused="$(grep -c '^  entity/\|^  type/' "$out/after-broken.txt" || true)"
[ "$refused" -eq 4 ] || {
  echo "test-state: after-broken refused $refused changes, not its 4 faults:" >&2
  cat "$out/after-broken.txt" >&2
  exit 1
}
echo "test-state: blocks/ reads the baseline's rows; after-ok passes and after-broken fails for each of its faults"
