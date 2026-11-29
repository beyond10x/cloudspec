#!/bin/sh
# The one path list of the CI. Reads changed paths, one per line, on stdin, and prints two lines
# for $GITHUB_OUTPUT:
#
#   gate=true|false  .github/workflows/gate.yml runs `task check`. False when every path is a
#                    planning, prose or docs-site file (rule "Planning-only pull requests skip the
#                    tests"): .engineering/, *.md outside scripts/ (a fixture is a test input), website/.
#   site=true|false  .github/workflows/pages.yml builds the documentation site. True when a path
#                    is a source of the site: docs/*.md, docs/layers/*.md, README.md, website/ and
#                    pages.yml itself.
#
# An empty list answers true to both. scripts/test-ci-paths.sh holds the cases of both sides.
gate=false
site=false
seen=0
while IFS= read -r path || [ -n "$path" ]; do
  [ -n "$path" ] || continue
  seen=1
  case "$path" in
    docs/layers/*/*) ;;
    docs/layers/*.md) site=true ;;
    docs/*/*) ;;
    docs/*.md | README.md | website/*) site=true ;;
  esac
  case "$path" in
    .engineering/* | website/*) ;;
    .github/workflows/pages.yml) gate=true site=true ;;
    scripts/*) gate=true ;;
    *.md) ;;
    *) gate=true ;;
  esac
done
[ "$seen" = 1 ] || { gate=true; site=true; }
echo "gate=$gate"
echo "site=$site"
