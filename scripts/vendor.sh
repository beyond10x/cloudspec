#!/bin/sh
# Vendor the cloud blocks into another ESS system (docs/boundary.md, decision D2 A).
#
#   scripts/vendor.sh [--ref COMMIT | --worktree] [--exclude PATH]... <system> <out-dir>
#       Write a copy of the domain files and components.yaml of blocks/, renamed `cloud.` to
#       `<system>.` (domain identifiers only: `cloud.<domain>` for a domain of blocks/system.yaml)
#       and `wire: cloud` to `wire: <system>`, to <out-dir>/<N>-<layer>/<block>.yaml, and
#       <out-dir>/cloud.lock with the source, the excluded paths and the SHA-256 of every source
#       and output file. The source is blocks/ at COMMIT (default HEAD), or the working tree with
#       --worktree. --exclude names a file relative to blocks/ (`13-actors/actors.yaml`,
#       `components.yaml`) that is neither written nor listed; it may be given more than once.
#   scripts/vendor.sh --check <out-dir>
#       Exit non-zero when a file of <out-dir> differs from the lock, a listed file is missing or
#       an unlisted one is there, or a fresh run from the source and with the excludes the lock
#       names differs.
#
# The consumer writes its own system.yaml and ess-inputs.yaml, in <out-dir> or above it, and lists
# the output files there; --check leaves those two files of <out-dir> alone.
set -eu
LC_ALL=C
export LC_ALL

root="$(cd "$(dirname "$0")/.." && pwd)"

die() { echo "vendor: $*" >&2; exit 2; }

sha256() {
  if command -v sha256sum > /dev/null 2>&1; then sha256sum "$1" | cut -d' ' -f1
  else shasum -a 256 "$1" | cut -d' ' -f1; fi
}

# read <source> <path>: print blocks/<path> from the source (`worktree` or a commit)
read_source() {
  if [ "$1" = worktree ]; then cat "$root/blocks/$2"
  else git -C "$root" show "$1:blocks/$2"; fi
}

# generate <source> <system> <out-dir> <lock-source-line>
generate() {
  g_src="$1"; g_sys="$2"; g_out="$3"
  mkdir -p "$g_out"
  tmp="$g_out/.vendor.$$"
  mkdir -p "$tmp"
  read_source "$g_src" system.yaml > "$tmp/system.yaml" || die "no blocks/system.yaml in $g_src"
  read_source "$g_src" ess-inputs.yaml > "$tmp/ess-inputs.yaml" || die "no blocks/ess-inputs.yaml in $g_src"
  domains="$(sed -n 's/^  - cloud\.\([a-z_][a-z0-9_]*\)$/\1/p' "$tmp/system.yaml" | paste -sd'|' -)"
  [ -n "$domains" ] || die "blocks/system.yaml lists no domain"
  files="$(sed -n 's/^  - //p' "$tmp/ess-inputs.yaml" | grep -E '^[0-9]+-[a-z0-9-]+/[a-z0-9_-]+\.yaml$|^components\.yaml$')"
  for x in $excludes; do
    printf '%s\n' "$files" | grep -qxF "$x" || die "--exclude $x names no file of blocks/ess-inputs.yaml"
  done
  if [ -n "$excludes" ]; then
    files="$(printf '%s\n' "$files" | grep -vxF "$excludes" || true)"
  fi
  {
    echo "format cloudspec-vendor/2"
    echo "$4"
    echo "system $g_sys"
    for x in $excludes; do echo "exclude $x"; done
  } > "$tmp/lock"
  for f in $files; do
    mkdir -p "$tmp/src/$(dirname "$f")" "$tmp/out/$(dirname "$f")"
    read_source "$g_src" "$f" > "$tmp/src/$f"
    if [ "$g_sys" = cloud ]; then
      cp "$tmp/src/$f" "$tmp/out/$f"
    else
      sed -E -e ':a' \
        -e "s/(^|[^A-Za-z0-9_.])cloud\\.($domains)([^A-Za-z0-9_]|\$)/\\1$g_sys.\\2\\3/g" \
        -e 'ta' \
        -e "s/^([[:space:]]*wire:[[:space:]]*)cloud([[:space:]]*(#.*)?)\$/\\1$g_sys\\2/" \
        "$tmp/src/$f" > "$tmp/out/$f"
    fi
    echo "source $(sha256 "$tmp/src/$f") blocks/$f" >> "$tmp/lock"
    echo "output $(sha256 "$tmp/out/$f") $f" >> "$tmp/lock"
  done
  for f in $files; do
    mkdir -p "$g_out/$(dirname "$f")"
    mv "$tmp/out/$f" "$g_out/$f"
  done
  mv "$tmp/lock" "$g_out/cloud.lock"
  rm -rf "$tmp"
}

if [ "${1:-}" = --check ]; then
  [ $# -eq 2 ] || die "usage: scripts/vendor.sh --check <out-dir>"
  out="$(cd "$2" && pwd)" || die "no directory $2"
  lock="$out/cloud.lock"
  [ -f "$lock" ] || die "no $lock"
  bad=0
  format="$(sed -n 's/^format //p' "$lock")"
  [ "$format" = cloudspec-vendor/2 ] || die "$lock is $format, not cloudspec-vendor/2: vendor again"
  excludes="$(sed -n 's/^exclude //p' "$lock")"
  sys="$(sed -n 's/^system //p' "$lock")"
  srcline="$(sed -n -e '/^commit /p' -e '/^worktree /p' "$lock")"
  [ -n "$sys" ] && [ -n "$srcline" ] || die "$lock names no system or source"
  # every listed output has its digest; nothing unlisted is there
  sed -n 's/^output //p' "$lock" | while read -r digest f; do
    if [ ! -f "$out/$f" ]; then echo "vendor: $f is listed in the lock and missing" >&2; echo bad
    elif [ "$(sha256 "$out/$f")" != "$digest" ]; then echo "vendor: $f differs from the lock" >&2; echo bad
    fi
  done > "$out/.check.$$"
  [ -s "$out/.check.$$" ] && bad=1
  rm -f "$out/.check.$$"
  listed="$(sed -n 's/^output [0-9a-f]* //p' "$lock" | sort)"
  present="$(cd "$out" && find . -type f -name '*.yaml' | sed 's#^\./##' | grep -vx -e system.yaml -e ess-inputs.yaml | sort)"
  extra="$(printf '%s\n' "$present" | grep -vxF -e "$listed" || true)"
  if [ -n "$extra" ]; then
    printf 'vendor: not in the lock: %s\n' $extra >&2
    bad=1
  fi
  # a fresh run from the source the lock names gives the same lock and the same bytes
  case "$srcline" in
    worktree*) src=worktree ;;
    commit*) src="${srcline#commit }" ;;
  esac
  fresh="$root/target/vendor-check/$(printf '%s' "$out" | cksum | cut -d' ' -f1)"
  rm -rf "$fresh"
  if [ "$src" = worktree ]; then
    generate worktree "$sys" "$fresh" "worktree $(git -C "$root" rev-parse HEAD)"
    sed -n -e '/^source /p' -e '/^output /p' "$fresh/cloud.lock" > "$fresh/lock.files"
    sed -n -e '/^source /p' -e '/^output /p' "$lock" > "$fresh/lock.given"
    cmp -s "$fresh/lock.files" "$fresh/lock.given" || { echo "vendor: a fresh run from the working tree differs from the lock" >&2; bad=1; }
  else
    generate "$src" "$sys" "$fresh" "$srcline"
    cmp -s "$fresh/cloud.lock" "$lock" || { echo "vendor: a fresh run from $src differs from the lock" >&2; bad=1; }
  fi
  for f in $(sed -n 's/^output [0-9a-f]* //p' "$fresh/cloud.lock"); do
    if [ -f "$out/$f" ] && ! cmp -s "$fresh/$f" "$out/$f"; then
      echo "vendor: $f differs from a fresh run" >&2
      bad=1
    fi
  done
  [ "$bad" = 0 ] || exit 1
  echo "vendor: $out matches its lock and a fresh run (system $sys, $srcline)"
  exit 0
fi

src=""
excludes=""
while [ $# -gt 0 ]; do
  case "$1" in
    --ref) [ $# -ge 2 ] || die "--ref needs a commit"; src="$(git -C "$root" rev-parse --verify "$2^{commit}")" || die "no commit $2"; shift 2 ;;
    --worktree) src=worktree; shift ;;
    --exclude)
      [ $# -ge 2 ] || die "--exclude needs a path relative to blocks/"
      printf '%s\n' "$2" | grep -Eq '^([0-9]+-[a-z0-9-]+/[a-z0-9_-]+|components)\.yaml$' || die "--exclude $2 is not <N>-<layer>/<block>.yaml or components.yaml"
      excludes="$(printf '%s\n%s\n' "$excludes" "$2" | sed '/^$/d' | sort -u)"
      shift 2 ;;
    -*) die "unknown option $1" ;;
    *) break ;;
  esac
done
[ $# -eq 2 ] || die "usage: scripts/vendor.sh [--ref COMMIT | --worktree] [--exclude PATH]... <system> <out-dir>"
sys="$1"
out="$2"
printf '%s\n' "$sys" | grep -Eq '^[a-z][a-z0-9_]*$' || die "system name $sys is not [a-z][a-z0-9_]*"
[ -n "$src" ] || src="$(git -C "$root" rev-parse --verify HEAD)"
if [ "$src" = worktree ]; then
  generate worktree "$sys" "$out" "worktree $(git -C "$root" rev-parse HEAD)"
else
  generate "$src" "$sys" "$out" "commit $src"
fi
echo "vendor: wrote $(grep -c '^output ' "$out/cloud.lock") file(s) of system $sys to $out"
