#!/bin/sh
# Fail on a broken relative link in a Markdown file of the git tree at the last argument (default:
# this repository). Every tracked or untracked, not ignored *.md file is read, except the cases of
# scripts/fixtures/links/, which hold broken links on purpose (scripts/test-links.sh runs them).
#
#   [text](path)  [text](path#anchor)  ![alt](path)  [text](#anchor)  [label]: path
#
# path is resolved against the directory of the file (a leading / against the root of the tree)
# and must be a file or directory of the tree. An anchor on a *.md target must be the id of one of
# its headings, slugged as GitHub and Docusaurus (github-slugger) slug them: the text of the
# heading without its markup, lowercased, every character that is not a letter, digit, space, - or
# _ dropped, each space a hyphen; a repeated slug gets -1, -2. An explicit id {#id} at the end of a
# heading is its id. The id of an HTML anchor <a id="..."> (double quotes) in a paragraph or a
# table row is an anchor too. An anchor on another file (a line of source, #L3) is not checked.
# Not links: text in fenced code blocks, in inline code, in an HTML comment inside one paragraph
# and in YAML front matter. Not read: setext headings, other HTML ids and indented code blocks. A
# link with a scheme (https:, mailto:) and an autolink <https://...> are counted and never
# fetched; --list-external prints each of them.
#
# A broken link in a file under .engineering/evidence/ is reported and does not fail: evidence is
# a record and is never rewritten (the exemption of scripts/check-names.sh). The files are listed.
#
# Usage: scripts/check-links.sh [--list-external] [root]
set -eu

list_external=0
if [ "${1:-}" = --list-external ]; then
  list_external=1
  shift
fi
root="${1:-$(cd "$(dirname "$0")/.." && pwd)}"
cd "$root"

{
  git -c core.quotePath=false ls-files --cached --others --exclude-standard
  echo "//deleted"
  git -c core.quotePath=false ls-files --deleted
} | LC_ALL=C awk -v list_external="$list_external" '
BEGIN { for (i = 1; i < 256; i++) ord[sprintf("%c", i)] = i }
$0 == "//deleted" { deleted = 1; next }
deleted { gone[$0] = 1; next }
{ paths[++np] = $0 }

function dirname(p,   k) {
  k = match(p, /\/[^\/]*$/)
  return k ? substr(p, 1, k - 1) : ""
}

function norm(p,   n, a, i, k, st, out) {
  n = split(p, a, "/")
  k = 0
  for (i = 1; i <= n; i++) {
    if (a[i] == "" || a[i] == ".") continue
    if (a[i] == "..") { if (k == 0) return "\001"; k--; continue }
    st[++k] = a[i]
  }
  out = ""
  for (i = 1; i <= k; i++) out = (i == 1) ? st[i] : out "/" st[i]
  return out
}

function hexval(c) { return index("0123456789abcdef", tolower(c)) - 1 }

function pdecode(p,   out) {
  out = ""
  while (match(p, /%[0-9A-Fa-f][0-9A-Fa-f]/)) {
    out = out substr(p, 1, RSTART - 1) sprintf("%c", hexval(substr(p, RSTART + 1, 1)) * 16 + hexval(substr(p, RSTART + 2, 1)))
    p = substr(p, RSTART + 3)
  }
  return out p
}

function blank(s) { gsub(/[^\n]/, " ", s); return s }

# The paragraph with every inline code span and every backslash escape turned into spaces; the
# newlines stay, so a position still maps to its line.
function nocode(p,   q, c, n, s, used, closed) {
  q = ""
  while (match(p, /[`\\]/)) {
    q = q substr(p, 1, RSTART - 1)
    c = substr(p, RSTART, 1)
    p = substr(p, RSTART + 1)
    if (c == "\\") {
      if (p == "" || substr(p, 1, 1) == "\n") q = q " "
      else { q = q "  "; p = substr(p, 2) }
      continue
    }
    match(p, /^`*/)
    n = 1 + RLENGTH
    p = substr(p, RLENGTH + 1)
    s = p
    used = 0
    closed = 0
    while (match(s, /`+/)) {
      if (RLENGTH == n) {
        q = q blank(sprintf("%" n "s", "") substr(p, 1, used + RSTART - 1) sprintf("%" n "s", ""))
        p = substr(p, used + RSTART + RLENGTH)
        closed = 1
        break
      }
      used += RSTART + RLENGTH - 1
      s = substr(s, RSTART + RLENGTH)
    }
    if (!closed) q = q sprintf("%" n "s", "")
  }
  return q p
}

# The text with each HTML comment of the paragraph turned into spaces (an unclosed one to its end).
function nocomment(p,   q, k, e) {
  q = ""
  while ((k = index(p, "<!--")) > 0) {
    q = q substr(p, 1, k - 1)
    p = substr(p, k)
    e = index(substr(p, 5), "-->")
    if (!e) { q = q blank(p); p = ""; break }
    q = q blank(substr(p, 1, e + 6))
    p = substr(p, e + 7)
  }
  return q p
}

function addlink(f, line, dest) {
  nl++
  lf[nl] = f
  ll[nl] = line
  ld[nl] = dest
}

function scanpara(f, p, start,   q, s, base, k, pos, j, depth, c, found, r, e, dest, m, L, t) {
  q = nocomment(nocode(p))
  s = q
  base = 0
  while ((k = index(s, "](")) > 0) {
    pos = base + k
    s = substr(s, k + 2)
    base += k + 1
    depth = 0
    found = 0
    for (j = pos - 1; j >= 1; j--) {
      c = substr(q, j, 1)
      if (c == "]") depth++
      else if (c == "[") { if (depth == 0) { found = j; break }; depth-- }
    }
    if (!found) continue
    r = substr(q, pos + 2)
    match(r, /^[ \t\n]*/)
    r = substr(r, RLENGTH + 1)
    dest = ""
    if (substr(r, 1, 1) == "<") {
      e = index(r, ">")
      if (e) dest = substr(r, 2, e - 2)
    } else {
      depth = 0
      L = length(r)
      for (m = 1; m <= L; m++) {
        c = substr(r, m, 1)
        if (c == " " || c == "\t" || c == "\n") break
        if (c == "(") depth++
        else if (c == ")") { if (depth == 0) break; depth-- }
      }
      dest = substr(r, 1, m - 1)
    }
    if (dest == "") continue
    t = substr(q, 1, pos)
    addlink(f, start + gsub(/\n/, "", t), dest)
  }
  s = q
  base = 0
  while (match(s, /<[A-Za-z][A-Za-z0-9.+-]*:[^ \t\n<>]*>/)) {
    t = substr(q, 1, base + RSTART)
    addlink(f, start + gsub(/\n/, "", t), substr(s, RSTART + 1, RLENGTH - 2))
    base += RSTART + RLENGTH - 1
    s = substr(s, RSTART + RLENGTH)
  }
}

# Heading text without its markup: a link or image is its text, an HTML tag is dropped, an
# underscore that is not inside a word or inside code is emphasis and dropped, code keeps its text.
function plain(t,   out, seg, inner, n, i, c, prev, next_, s) {
  out = ""
  while (t != "") {
    if (match(t, /`+/)) { seg = substr(t, 1, RSTART - 1); n = RLENGTH; t = substr(t, RSTART + RLENGTH) }
    else { seg = t; n = 0; t = "" }
    while (match(seg, /!?\[[^]]*\]\([^)]*\)/)) {
      inner = substr(seg, RSTART, RLENGTH)
      sub(/^!?\[/, "", inner)
      sub(/\]\(.*$/, "", inner)
      seg = substr(seg, 1, RSTART - 1) inner substr(seg, RSTART + RLENGTH)
    }
    gsub(/<[^>]*>/, "", seg)
    if (index(seg, "_")) {
      s = ""
      for (i = 1; i <= length(seg); i++) {
        c = substr(seg, i, 1)
        if (c == "_") {
          prev = substr(seg, i - 1, 1)
          next_ = substr(seg, i + 1, 1)
          if (prev !~ /^[A-Za-z0-9_]$/ || next_ !~ /^[A-Za-z0-9_]$/) continue
        }
        s = s c
      }
      seg = s
    }
    out = out seg
    if (n == 0) break
    # inline code: up to the closing run of the same length, kept as it is
    s = t
    i = 0
    while (match(s, /`+/)) {
      if (RLENGTH == n) { out = out substr(t, 1, i + RSTART - 1); t = substr(t, i + RSTART + RLENGTH); n = -1; break }
      i += RSTART + RLENGTH - 1
      s = substr(s, RSTART + RLENGTH)
    }
    if (n != -1) { out = out t; t = "" }
  }
  return out
}

function slug(t,   out, L, i, c, o, c2, o2) {
  t = tolower(t)
  out = ""
  L = length(t)
  i = 1
  while (i <= L) {
    c = substr(t, i, 1)
    o = ord[c]
    if (o < 128) { if (c ~ /[a-z0-9_ -]/) out = out c; i++; continue }
    c2 = substr(t, i + 1, 1)
    o2 = ord[c2]
    if (o == 194) {
      # U+0080-U+00BF: keep the letters and digits (U+00AA, B2, B3, B5, B9, BA, BC-BE), drop the rest
      if (o2 == 170 || o2 == 178 || o2 == 179 || o2 == 181 || o2 == 185 || o2 == 186 || (o2 >= 188 && o2 <= 190)) out = out c c2
      i += 2
      continue
    }
    if (o == 195) {
      # U+00C0-U+00FF: letters, lowercased; drop U+00D7 and U+00F7 (multiplication, division)
      if (o2 != 151 && o2 != 183) {
        if (o2 >= 128 && o2 <= 158) c2 = sprintf("%c", o2 + 32)
        out = out c c2
      }
      i += 2
      continue
    }
    # U+2000-U+2FFF (dashes, quotes, arrows, symbols), U+3000-U+303F, emoji: dropped
    if (o == 226) { i += 3; continue }
    if (o == 227 && o2 == 128) { i += 3; continue }
    if (o == 240 && o2 == 159) { i += 4; continue }
    out = out c
    i++
  }
  gsub(/ /, "-", out)
  return out
}

function heading(f, text,   id, s, r) {
  sub(/[ \t]+#+[ \t]*$/, "", text)
  if (text ~ /^#+[ \t]*$/) text = ""
  sub(/^[ \t]+/, "", text)
  sub(/[ \t]+$/, "", text)
  if (match(text, /\{#[^}]+\}$/)) {
    id = substr(text, RSTART + 2, RLENGTH - 3)
    anchor[f SUBSEP id] = 1
    return
  }
  s = slug(plain(text))
  r = s
  while ((f SUBSEP r) in occ) {
    occ[f SUBSEP s]++
    r = s "-" occ[f SUBSEP s]
  }
  occ[f SUBSEP r] = 0
  anchor[f SUBSEP r] = 1
}

function fenceopen(line,   t, c, k, rest) {
  t = line
  sub(/^[ \t]*/, "", t)
  c = substr(t, 1, 1)
  if (c != "`" && c != "~") return 0
  if (c == "`") match(t, /^`+/); else match(t, /^~+/)
  k = RLENGTH
  if (k < 3) return 0
  rest = substr(t, k + 1)
  if (c == "`" && index(rest, "`")) return 0
  fch = c
  flen = k
  return 1
}

function fenceclose(line,   t) {
  t = line
  sub(/^[ \t]*/, "", t)
  if (substr(t, 1, 1) != fch) return 0
  if (fch == "`") match(t, /^`+/); else match(t, /^~+/)
  if (RLENGTH < flen) return 0
  return substr(t, RLENGTH + 1) ~ /^[ \t]*$/
}

# Every id of an HTML anchor <a id="..."> in the paragraph, outside inline code and comments, is an
# anchor of the file.
function htmlids(f, p,   q, t, v) {
  q = nocomment(nocode(p))
  while (match(q, /<a[ \t\n][^>]*id="[^"]*"/)) {
    t = substr(q, RSTART, RLENGTH)
    q = substr(q, RSTART + RLENGTH)
    match(t, /id="[^"]*"$/)
    v = substr(t, RSTART + 4, RLENGTH - 5)
    if (v != "") anchor[f SUBSEP v] = 1
  }
}

function flush(f, report) {
  if (para != "") htmlids(f, para)
  if (para != "" && report) scanpara(f, para, pstart)
  para = ""
}

function parse(f, report,   line, n, front, fence, t, k, d) {
  n = 0
  front = 0
  fence = 0
  para = ""
  while ((getline line < f) > 0) {
    n++
    sub(/\r$/, "", line)
    if (n == 1 && line == "---") { front = 1; continue }
    if (front) { if (line == "---" || line == "...") front = 0; continue }
    if (fence) { if (fenceclose(line)) fence = 0; continue }
    if (fenceopen(line)) { flush(f, report); fence = 1; continue }
    if (line ~ /^[ \t]*$/) { flush(f, report); continue }
    match(line, /^ */)
    if (RLENGTH <= 3) {
      t = substr(line, RLENGTH + 1)
      if (match(t, /^#+/) && RLENGTH <= 6 && (RLENGTH == length(t) || substr(t, RLENGTH + 1, 1) ~ /[ \t]/)) {
        flush(f, report)
        heading(f, substr(t, RLENGTH + 1))
        if (report) scanpara(f, line, n)
        continue
      }
      if (t ~ /^\[[^]]+\]:[ \t]*[^ \t]/) {
        if (report) {
          d = t
          sub(/^\[[^]]+\]:[ \t]*/, "", d)
          sub(/[ \t].*$/, "", d)
          if (d ~ /^<.*>$/) d = substr(d, 2, length(d) - 2)
          addlink(f, n, d)
        }
        continue
      }
    }
    if (para == "") { para = line; pstart = n }
    else para = para "\n" line
  }
  flush(f, report)
  close(f)
}

END {
  exists[""] = 1
  for (i = 1; i <= np; i++) {
    p = paths[i]
    if (p in gone) continue
    exists[p] = 1
    d = p
    while ((d = dirname(d)) != "" && !(d in exists)) exists[d] = 1
    if (p ~ /\.md$/) md[++nm] = p
  }
  files = 0
  for (i = 1; i <= nm; i++) {
    report = (md[i] !~ /^scripts\/fixtures\/links\//)
    files += report
    parse(md[i], report)
  }
  rel = 0
  ext = 0
  broken = 0
  ne = 0
  for (i = 1; i <= nl; i++) {
    f = lf[i]
    dest = ld[i]
    if (dest ~ /^[A-Za-z][A-Za-z0-9.+-]*:/) {
      ext++
      if (list_external) print "external: " f ":" ll[i] ": " dest
      continue
    }
    rel++
    h = index(dest, "#")
    if (h) { path = substr(dest, 1, h - 1); anc = substr(dest, h + 1) }
    else { path = dest; anc = "" }
    q = index(path, "?")
    if (q) path = substr(path, 1, q - 1)
    path = pdecode(path)
    if (path == "") target = f
    else if (substr(path, 1, 1) == "/") target = norm(substr(path, 2))
    else target = norm(dirname(f) "/" path)
    why = ""
    if (!(target in exists)) why = "missing file"
    else if (anc != "" && target ~ /\.md$/ && !((target SUBSEP anc) in anchor)) why = "missing anchor"
    if (why == "") continue
    msg = f ":" ll[i] ": " why ": " dest
    if (f ~ /^\.engineering\/evidence\//) {
      print "evidence, not failing: " msg
      if (!(f in evidence)) { evidence[f] = 1; ev[++ne] = f }
    } else {
      print msg
      broken++
    }
  }
  if (ne) {
    print "check-links: immutable files under .engineering/evidence/ with broken links (reported, not failing): " ne
    for (i = 1; i <= ne; i++) print "  " ev[i]
  }
  printf "check-links: %d relative links in %d files, %d broken", rel, files, broken
  if (ext) printf "; %d external links not fetched%s", ext, list_external ? "" : " (--list-external lists them)"
  printf "\n"
  exit broken ? 1 : 0
}
'
