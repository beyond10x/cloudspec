#!/bin/sh
# The one path list of the CI. Reads changed paths, one per line, on stdin, and prints two lines
# for $GITHUB_OUTPUT:
#
#   gate=true|false  .github/workflows/gate.yml runs `task check`. False when every path is a
#                    planning, prose or docs-site file (rule "Planning-only pull requests skip the
#                    tests"): .engineering/, *.md outside scripts/ (a fixture is a test input),
#                    website/, ux/ (the UI check of the site, which pages.yml runs).
#   site=true|false  .github/workflows/pages.yml builds the documentation site. True when a path
#                    is a source of the site or of its UI check: docs/*.md, docs/layers/*.md,
#                    README.md, website/, ux/, pages.yml itself and scripts/site.sh; and a source
#                    of what the site generates: the block reference (blocks/, contracts/,
#                    crates/cloudspec/format/format.json, crates/cloudspec/src/reference.rs) and
#                    the rendered architectures (architectures/ but broken/,
#                    crates/cloudspec/src/render/).
#
# An empty list answers true to both. scripts/test-ci-paths.sh holds the cases of both sides.
gate=false
site=false
seen=0
while IFS= read -r path || [ -n "$path" ]; do
  [ -n "$path" ] || continue
  seen=1
  case "$path" in
    docs/layers/*/* | architectures/broken/*) ;;
    docs/layers/*.md) site=true ;;
    docs/*/*) ;;
    docs/*.md | README.md | website/* | ux/* | scripts/site.sh) site=true ;;
    blocks/* | contracts/* | architectures/* | crates/cloudspec/format/format.json) site=true ;;
    crates/cloudspec/src/reference.rs | crates/cloudspec/src/render/*) site=true ;;
  esac
  case "$path" in
    .engineering/* | website/* | ux/*) ;;
    .github/workflows/pages.yml) gate=true site=true ;;
    scripts/*) gate=true ;;
    *.md) ;;
    *) gate=true ;;
  esac
done
[ "$seen" = 1 ] || { gate=true; site=true; }
echo "gate=$gate"
echo "site=$site"
