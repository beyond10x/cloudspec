#!/bin/sh
# The design names the runtime abstractly (AGENTS.md § Documents). Fail when the name of the
# runtime product the design notes once named appears in a tracked or untracked, not ignored file
# of the git tree at $1 (default: this repository), in its content or in its path, outside
# .engineering/evidence/ (evidence is a record and is never rewritten). The working tree is read,
# never the index: a path removed from the working tree is not listed. The name is assembled
# below so that this script does not hold it.
set -eu

root="${1:-$(cd "$(dirname "$0")/.." && pwd)}"
name="sub""strate"
cd "$root"

found=0
hits=$(git grep --untracked -I -n -i -F -e "$name" -- . ':(exclude).engineering/evidence/' || true)
if [ -n "$hits" ]; then
  printf '%s\n' "$hits"
  found=1
fi
# the paths of the working tree: tracked and untracked, not ignored, and not removed from it
paths=$(git -c core.quotePath=false ls-files --cached --others --exclude-standard |
  grep -v '^\.engineering/evidence/' | grep -i -F -e "$name" |
  while IFS= read -r p; do
    if [ -e "$p" ] || [ -L "$p" ]; then printf '%s\n' "$p"; fi
  done || true)
if [ -n "$paths" ]; then
  printf '%s\n' "$paths" | sed 's/^/path: /'
  found=1
fi
if [ "$found" = 1 ]; then
  echo "check-names: the runtime is named abstractly; the lines and paths above name a product" >&2
  exit 1
fi
echo "check-names: no runtime product named outside .engineering/evidence/"
