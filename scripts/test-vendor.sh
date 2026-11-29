#!/bin/sh
# Vendor blocks/ of the working tree (not HEAD: the gate tests the tree under test) as system
# `demo` into target/test-vendor, add a system.yaml of the format of blocks/system.yaml and an
# ess-inputs.yaml of the consumer, and validate the result with ess; every `wire: cloud` must read
# `wire: demo`. Then `--check` must pass, and must fail once one byte of an output file is changed,
# once an output file is missing, once an unlisted file is added, and once a changed file has its
# digest rewritten into the lock. A copy with `--exclude` must leave the excluded files out of the
# output and the lock, record the excludes in the lock, and pass `--check` without repeating them.
# A copy with `--ref HEAD`, in a scratch repository whose one commit holds blocks/ of the working
# tree, must name the commit in its lock, have the sources of the `--worktree` copy and pass
# `--check`, and `--check` must fail once one of its files is changed and the digest rewritten into
# the lock.
set -eu
LC_ALL=C
export LC_ALL

root="$(cd "$(dirname "$0")/.." && pwd)"
vendor="$root/scripts/vendor.sh"
out="$root/target/test-vendor/demo"
log="$root/target/test-vendor/log"
rm -rf "$root/target/test-vendor"
mkdir -p "$out" "$log"

sh "$vendor" --worktree demo "$out"

# the gate tests the tree under test, not the last commit: the copy is taken from the working tree
grep -qx "worktree $(git -C "$root" rev-parse HEAD)" "$out/cloud.lock" || {
  echo "test-vendor: the copy was not taken from the working tree; its lock says:" >&2
  sed -n -e '/^commit /p' -e '/^worktree /p' "$out/cloud.lock" >&2
  exit 1
}

if grep -rqE '(^|[^A-Za-z0-9_.])cloud\.[a-z_]+\.' "$out" --include='*.yaml'; then
  echo "test-vendor: a cloud.<domain> name is left in the output:" >&2
  grep -rnE '(^|[^A-Za-z0-9_.])cloud\.[a-z_]+\.' "$out" --include='*.yaml' | head -n 5 >&2
  exit 1
fi

# wire names follow the identifiers: every `wire: cloud` of the source reads `wire: demo`
if grep -rqE '^[[:space:]]*wire:[[:space:]]*cloud[[:space:]]*$' "$out" --include='*.yaml'; then
  echo "test-vendor: a \`wire: cloud\` is left in the output:" >&2
  grep -rnE '^[[:space:]]*wire:[[:space:]]*cloud[[:space:]]*$' "$out" --include='*.yaml' | head -n 5 >&2
  exit 1
fi
wire_src="$(grep -rlE '^[[:space:]]*wire:[[:space:]]*cloud[[:space:]]*$' "$root/blocks" --include='*.yaml' | wc -l | tr -d ' ')"
wire_out="$(grep -rlE '^[[:space:]]*wire:[[:space:]]*demo[[:space:]]*$' "$out" --include='*.yaml' | wc -l | tr -d ' ')"
[ "$wire_src" -gt 0 ] && [ "$wire_src" = "$wire_out" ] || {
  echo "test-vendor: $wire_src source file(s) say \`wire: cloud\`, $wire_out output file(s) say \`wire: demo\`" >&2
  exit 1
}
echo "test-vendor: $wire_out file(s) say \`wire: demo\`, none \`wire: cloud\`"

files="$(sed -n 's/^output [0-9a-f]* //p' "$out/cloud.lock")"
# the consumer's system.yaml takes the format of blocks/system.yaml, which the copy is written for
format="$(sed -n 's/^format:[[:space:]]*\([^[:space:]]*\)[[:space:]]*$/\1/p' "$root/blocks/system.yaml" | head -n 1)"
[ -n "$format" ] || { echo "test-vendor: blocks/system.yaml names no format" >&2; exit 1; }
{
  echo "format: $format"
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
  grep '^requires: ess ' "$root/blocks/ess-inputs.yaml"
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
  if sh "$vendor" --check "${3:-$out}" > "$log/$key.txt" 2>&1; then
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

# `wire: demo` turned back into `wire: cloud`, lock rewritten to match: the fresh run catches it
wired="$(grep -rlE '^  wire: demo$' "$out" --include='*.yaml' | head -n 1)"
wired="${wired#"$out"/}"
cp "$out/$wired" "$log/saved-wire.yaml"
sed 's/^  wire: demo$/  wire: cloud/' "$log/saved-wire.yaml" > "$out/$wired"
digest="$(sha256sum "$out/$wired" | cut -d' ' -f1)"
sed "s|^output [0-9a-f]* $wired\$|output $digest $wired|" "$log/saved.lock" > "$out/cloud.lock"
expect_fail rewired "\`wire: cloud\` written back into $wired and the lock rewritten to match"
cp "$log/saved-wire.yaml" "$out/$wired"
cp "$log/saved.lock" "$out/cloud.lock"

sh "$vendor" --check "$out" > /dev/null

# --exclude: excluded files are neither written nor listed, the lock records the excludes and
# --check reads them from there
ex="$root/target/test-vendor/excluded"
sh "$vendor" --worktree --exclude 13-actors/actors.yaml --exclude components.yaml demo "$ex"
for x in 13-actors/actors.yaml components.yaml; do
  if [ -e "$ex/$x" ] || grep -Eq "^(source|output) [0-9a-f]+ (blocks/)?$x\$" "$ex/cloud.lock"; then
    echo "test-vendor: excluded $x was written or listed" >&2
    failed=1
  fi
  grep -qxF "exclude $x" "$ex/cloud.lock" || { echo "test-vendor: the lock does not record exclude $x" >&2; failed=1; }
done
[ "$(grep -c '^output ' "$ex/cloud.lock")" = "$(($(grep -c '^output ' "$out/cloud.lock") - 2))" ] || {
  echo "test-vendor: the excluded copy does not list two files fewer" >&2
  failed=1
}
sh "$vendor" --check "$ex"
mkdir -p "$ex/13-actors"
cp "$out/13-actors/actors.yaml" "$ex/13-actors/actors.yaml"
expect_fail excluded-present "an excluded file added to the excluded copy" "$ex"
rm -r "$ex/13-actors"
cp "$ex/cloud.lock" "$log/saved-ex.lock"
grep -vxF 'exclude components.yaml' "$log/saved-ex.lock" > "$ex/cloud.lock"
expect_fail exclude-dropped "an exclude line removed from the lock" "$ex"
cp "$log/saved-ex.lock" "$ex/cloud.lock"
sh "$vendor" --check "$ex" > /dev/null
if sh "$vendor" --worktree --exclude 13-actors/nothing.yaml demo "$root/target/test-vendor/bad" > "$log/bad-exclude.txt" 2>&1; then
  echo "test-vendor: an exclude that names no file passed" >&2
  failed=1
else
  echo "test-vendor: an exclude that names no file is refused: $(head -n 1 "$log/bad-exclude.txt")"
fi

# commit mode: --ref takes blocks/ at a commit, the lock names it, and --check compares a fresh run
# from that commit with the whole lock. The commit is not this repository's HEAD, which may lack
# what the working tree changed: it is the one commit of a scratch repository that holds blocks/
# and scripts/vendor.sh of the working tree, made without the host's git configuration.
repo="$root/target/test-vendor/repo"
mkdir -p "$repo/scripts"
cp -R "$root/blocks" "$repo/blocks"
cp "$vendor" "$repo/scripts/vendor.sh"
sgit() {
  GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1 \
    GIT_AUTHOR_NAME=fixture GIT_AUTHOR_EMAIL=fixture@example.invalid \
    GIT_COMMITTER_NAME=fixture GIT_COMMITTER_EMAIL=fixture@example.invalid \
    GIT_AUTHOR_DATE=2026-01-01T00:00:00Z GIT_COMMITTER_DATE=2026-01-01T00:00:00Z \
    git -C "$repo" -c core.hooksPath=/dev/null -c init.defaultBranch=main "$@"
}
sgit init -q
sgit add -A
sgit update-ref refs/heads/main "$(sgit commit-tree -m tree-under-test "$(sgit write-tree)")"
vendor="$repo/scripts/vendor.sh"
cm="$root/target/test-vendor/commit"
head="$(sgit rev-parse HEAD)"
sh "$vendor" --ref HEAD demo "$cm"
grep -qx "commit $head" "$cm/cloud.lock" || { echo "test-vendor: the --ref HEAD lock does not say commit $head" >&2; failed=1; }
sh "$vendor" --check "$cm"
# the --ref copy is of the tree under test too: its sources are those of the --worktree copy
sed -n 's/^source //p' "$out/cloud.lock" > "$log/sources-worktree.txt"
sed -n 's/^source //p' "$cm/cloud.lock" > "$log/sources-commit.txt"
cmp -s "$log/sources-worktree.txt" "$log/sources-commit.txt" || {
  echo "test-vendor: the --ref copy was not taken from the tree under test; its sources differ:" >&2
  diff "$log/sources-worktree.txt" "$log/sources-commit.txt" >&2 || true
  failed=1
}
cmt="$(sed -n 's/^output [0-9a-f]* //p' "$cm/cloud.lock" | grep -m 1 'shared\.yaml$')"
cp "$cm/$cmt" "$log/saved-commit.yaml"
cp "$cm/cloud.lock" "$log/saved-commit.lock"
sed 's/^domain:/Domain:/' "$log/saved-commit.yaml" > "$cm/$cmt"
digest="$(sha256sum "$cm/$cmt" | cut -d' ' -f1)"
sed "s|^output [0-9a-f]* $cmt\$|output $digest $cmt|" "$log/saved-commit.lock" > "$cm/cloud.lock"
expect_fail commit-relocked "one byte of $cmt changed in the --ref copy and the lock rewritten to match" "$cm"
cp "$log/saved-commit.yaml" "$cm/$cmt"
cp "$log/saved-commit.lock" "$cm/cloud.lock"
sh "$vendor" --check "$cm" > /dev/null

[ "$failed" = 0 ] || exit 1
echo "test-vendor: demo validates, --check passes on the output and fails on each change, excludes hold, --ref copies hold"
