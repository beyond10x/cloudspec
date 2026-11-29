#!/bin/sh
# Prove scripts/check-links.sh on each case under scripts/fixtures/links/, then run it on this
# repository, which must pass. A case is a directory: tree/ is copied to a git tree under
# target/test-links/<case> and added to its index; expect holds one line per expectation:
#
#   status <n>     the exit status the check must end with
#   args <words>   arguments passed before the tree (optional)
#   has <text>     a line of the output contains <text> (fixed string)
#   lacks <text>   no line of the output contains <text>
#
# Every case runs and is reported; the script fails when one case or the repository fails.
set -eu

root="$(cd "$(dirname "$0")/.." && pwd)"
check="$root/scripts/check-links.sh"
fixtures="$root/scripts/fixtures/links"
out="$root/target/test-links"
rm -rf "$out"
mkdir -p "$out"
failed=0
cases=0

for d in "$fixtures"/*/; do
  name=$(basename "$d")
  cases=$((cases + 1))
  tree="$out/$name"
  cp -R "$d/tree" "$tree"
  git -C "$tree" init -q
  git -C "$tree" add -A
  args=$(sed -n 's/^args //p' "$d/expect")
  want=$(sed -n 's/^status //p' "$d/expect")
  status=0
  # shellcheck disable=SC2086 # args holds words
  sh "$check" $args "$tree" > "$tree.out" 2>&1 || status=$?
  bad=""
  [ "$status" = "$want" ] || bad="exit $status, want $want"
  while IFS= read -r line; do
    case "$line" in
      "has "*)
        text=${line#has }
        grep -q -F -e "$text" "$tree.out" || bad="${bad:+$bad; }no line has [$text]" ;;
      "lacks "*)
        text=${line#lacks }
        if grep -q -F -e "$text" "$tree.out"; then bad="${bad:+$bad; }a line has [$text]"; fi ;;
    esac
  done < "$d/expect"
  if [ -n "$bad" ]; then
    echo "test-links: FAIL $name: $bad"
    sed 's/^/  | /' "$tree.out"
    failed=1
  else
    echo "test-links: ok   $name (exit $status)"
  fi
done

sh "$check" || failed=1

if [ "$failed" = 0 ]; then
  echo "test-links: $cases cases answered as expected, and this repository has no broken link"
fi
exit "$failed"
