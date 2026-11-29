#!/bin/sh
# Build the documentation site into website/build, as task site and the job site of
# .github/workflows/pages.yml do: first make the pages and files the site does not read in place,
# then build it with Docusaurus. A broken link or anchor fails the build.
#
#   website/generated/blocks/      the building-block reference, one page per layer (a layer over
#                                  PAGE_BOUND elements takes more) and an index:
#                                  cloudspec reference over the compiled blocks/ (ess specify
#                                  compile), contracts/ and crates/cloudspec/format/format.json
#   website/generated/static/architectures/<name>.html
#                                  every architectures/<name>.yaml that passes cloudspec check
#                                  (with <name>.binding.yaml where one lies beside it), drawn by
#                                  cloudspec render html --embeddable with the same binding: shown
#                                  in a frame, a drawing drops its inner scroll panes and posts its
#                                  height, which website/src/drawing-frames.ts gives the frame
#   website/generated/architectures.md
#                                  the gallery: a line of links to every drawing, then one entry
#                                  per drawn architecture, its name, its summary, the drawing
#                                  embedded at the full width and height of the page and its source
#
# website/generated/ is ignored and made anew on every run; target/site/ holds the compiled
# blocks and the page models. Needs cargo, ess (the release of blocks/ess-inputs.yaml), jq and
# npm. The build fails when a file of website/build holds a machine path (/home/ or /Users/).
#
# Usage: scripts/site.sh [--no-build]   --no-build makes the generated files only.
set -eu
LC_ALL=C
export LC_ALL
build=true
case ${1:-} in
  "") ;;
  --no-build) build=false ;;
  *) echo "usage: scripts/site.sh [--no-build]" >&2; exit 2 ;;
esac
cd "$(dirname "$0")/.."

repository=https://github.com/beyond10x/cloudspec/blob/main/
base=$(sed -n "s/^ *baseUrl: '\([^']*\)',.*/\1/p" website/docusaurus.config.ts)
[ -n "$base" ] || { echo "site: no baseUrl in website/docusaurus.config.ts" >&2; exit 1; }
gen=website/generated
work=target/site
rm -rf "$gen" "$work"
mkdir -p "$gen/blocks" "$gen/static/architectures" "$work/models"

cargo build -q -p cloudspec
bin=target/debug/cloudspec

ess specify compile --path blocks --format json > "$work/blocks-ir.json"
"$bin" reference --ir "$work/blocks-ir.json" --blocks blocks --contracts contracts \
  --format crates/cloudspec/format/format.json --out "$gen/blocks" --source-base "$repository"

page=$gen/architectures.md
: > "$page.body"
drawn=0
index=""
for f in architectures/*.yaml; do
  case $f in *.binding.yaml | *.contract.yaml | *.load.yaml) continue ;; esac
  name=$(basename "$f" .yaml)
  binding=architectures/$name.binding.yaml
  set --
  if [ -f "$binding" ]; then set -- --binding "$binding"; fi
  if ! "$bin" check "$@" "$f" > "$work/$name.check.txt" 2>&1; then
    echo "site: $f does not pass the check and is not drawn"
    continue
  fi
  "$bin" render html --from "$f" "$@" --embeddable --out "$gen/static/architectures/$name.html" \
    --model "$work/models/$name.json"
  title=$(jq -r '.title' "$work/models/$name.json")
  named=""
  if [ "$title" != "$name" ]; then named=" (architecture \`$title\`)"; fi
  line=$(jq -r '.summary | gsub("<"; "&lt;") | gsub(">"; "&gt;")' "$work/models/$name.json")
  source="[\`$f\`]($repository$f)"
  if [ -f "$binding" ]; then source="$source with [\`$binding\`]($repository$binding)"; fi
  {
    printf '## %s\n\n%s\n\n' "$name" "$line"
    printf '<iframe src="%sarchitectures/%s" title="%s, drawn by cloudspec render html" loading="lazy" scrolling="no" style="display: block; width: 100%%; height: 640px; border: 0;"></iframe>\n\n' "$base" "$name" "$name"
    printf '%s%s · [the drawing alone](pathname:///architectures/%s)\n\n' "$source" "$named" "$name"
  } >> "$page.body"
  index="$index${index:+ · }[$name](#$name)"
  drawn=$((drawn + 1))
done
[ "$drawn" -gt 0 ] || { echo "site: no architecture of architectures/ was drawn" >&2; exit 1; }
{
  printf '%s\n' '---' 'title: "Architectures"' 'sidebar_label: "Architectures"' 'slug: "/architectures"' \
    'lede: "Every hand-written architecture of architectures/ that passes the check, drawn layer by layer by cloudspec render html."' \
    'hide_table_of_contents: true' '---' ''
  printf '# Architectures\n\n'
  printf 'The %s drawings come from [`architectures/`](%sarchitectures), each with its `<name>.binding.yaml` where one lies beside it, and are drawn again each time the site is built. Each drawing takes the width of the page and shows whole; select a node to follow its edges, and open the drawing alone to zoom and move it. The bands are the layers of the stack, or the tiers of an architecture that declares them. The architectures of `architectures/broken/`, each refused by one rule of the check, are not drawn.\n\n' "$drawn" "$repository"
  printf 'Go to a drawing: %s.\n\n' "$index"
  cat "$page.body"
} > "$page"
rm -f "$page.body"
echo "site: $(ls "$gen/blocks" | wc -l | tr -d ' ') pages of building blocks, $drawn architectures drawn"

if [ "$build" = false ]; then
  exit 0
fi
(cd website && npm ci && npm run build)

# The built site holds no path of the machine that built it (a home directory, an absolute path a
# plugin option or a static directory carried into the bundle). The forge runs this same script.
out=website/build
for page in index.html docs/blocks.html docs/architectures.html; do
  [ -f "$out/$page" ] || { echo "site: $out/$page was not built" >&2; exit 1; }
done
if grep -rIl -e '/home/' -e '/Users/' "$out"; then
  echo "site: $out holds a machine path" >&2
  exit 1
fi
