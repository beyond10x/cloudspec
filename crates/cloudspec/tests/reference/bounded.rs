//! `cloudspec reference` over the real `blocks/`, `contracts/` and `format.json`: no page of the
//! reference holds more than [`BOUND`] elements, the index links every page and every anchor it
//! names, and a synthetic extra domain adds pages without changing the largest one.
//!
//! The compiled `blocks/` is made once per digest of its files under the target directory
//! (`ess specify compile`, run in `blocks/` so that its `ess-inputs.yaml` names the release).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::{ok, scratch};

/// The most elements one generated page may hold (`cloudspec reference`, `PAGE_BOUND`).
const BOUND: usize = 4000;

fn repository() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Every `.yaml` file of a directory tree, by path relative to it, in path order.
fn yaml_files(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut dirs = vec![root.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|x| x == "yaml") {
                out.push(path.strip_prefix(root).unwrap().to_path_buf());
            }
        }
    }
    out.sort();
    out
}

/// The compiled `blocks/`, made once per digest of its files: a later test run with the same files
/// reads the file the first one wrote.
fn blocks_ir() -> PathBuf {
    let blocks = repository().join("blocks");
    let mut digest = Sha256::new();
    for rel in yaml_files(&blocks) {
        digest.update(rel.to_string_lossy().as_bytes());
        digest.update([0]);
        digest.update(std::fs::read(blocks.join(&rel)).unwrap());
        digest.update([0]);
    }
    let hex: String = digest
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("blocks-ir");
    let path = dir.join(format!("{hex}.json"));
    if path.exists() {
        return path;
    }
    std::fs::create_dir_all(&dir).unwrap();
    let run = std::process::Command::new("ess")
        .args(["specify", "compile", "--path", ".", "--format", "json"])
        .current_dir(&blocks)
        .output()
        .unwrap_or_else(|e| {
            panic!("ess, the release blocks/ess-inputs.yaml names, compiles blocks/: {e}")
        });
    assert!(
        run.status.success(),
        "ess specify compile in blocks/ failed:\n{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let part = dir.join(format!("{hex}.{}.part", std::process::id()));
    std::fs::write(&part, &run.stdout).unwrap();
    std::fs::rename(&part, &path).unwrap();
    path
}

/// The pages of a run over a compiled IR and a blocks directory, with the real contracts and
/// format table, by file name with their text.
fn reference(ir: &Path, blocks: &Path, out: &Path) -> BTreeMap<String, String> {
    let root = repository();
    let s = |p: &Path| p.to_string_lossy().into_owned();
    ok(&[
        "reference",
        "--ir",
        &s(ir),
        "--blocks",
        &s(blocks),
        "--contracts",
        &s(&root.join("contracts")),
        "--format",
        &s(&root.join("crates/cloudspec/format/format.json")),
        "--out",
        &s(out),
    ]);
    std::fs::read_dir(out)
        .unwrap()
        .map(|e| e.unwrap().path())
        .map(|p| {
            (
                p.file_name().unwrap().to_string_lossy().into_owned(),
                std::fs::read_to_string(&p).unwrap(),
            )
        })
        .collect()
}

/// The body of a page, after its front matter.
fn body(page: &str) -> &str {
    page.strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---\n"))
        .map_or(page, |(_, body)| body)
}

/// The elements the site renders for the body of a generated page: a heading with its anchor link
/// (2), a paragraph (1), a table with its wrapper, head, body and the hidden note the theme puts
/// beside it (5), each row (1) and each cell (1); inside a heading, a paragraph or a cell each code
/// span (1) and each link (1), and in a cell each break point the site puts into a name (a `<wbr>`,
/// `website/src/rehype-table-breaks.ts`).
fn elements(page: &str) -> usize {
    let mut n = 0;
    for block in body(page)
        .split("\n\n")
        .map(str::trim)
        .filter(|b| !b.is_empty())
    {
        if let Some(heading) = block.strip_prefix('#') {
            n += 2 + inline(heading.trim_start_matches('#').trim(), false);
        } else if block.starts_with('|') {
            n += 5;
            for (i, line) in block.lines().enumerate() {
                if i == 1 {
                    continue;
                }
                n += 1;
                for cell in cells(line) {
                    n += 1 + inline(&cell, true);
                }
            }
        } else {
            n += 1 + inline(block, false);
        }
    }
    n
}

/// The cells of a table row; `\|` is a `|` inside a cell.
fn cells(line: &str) -> Vec<String> {
    let inner = line.trim().trim_start_matches('|');
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    let mut out = vec![String::new()];
    let mut chars = inner.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'|') => {
                out.last_mut().unwrap().push_str("\\|");
                chars.next();
            }
            '|' => out.push(String::new()),
            _ => out.last_mut().unwrap().push(c),
        }
    }
    out
}

/// The elements inside one heading, paragraph or cell: code spans, links and, in a cell, the break
/// points of its text nodes.
fn inline(text: &str, cell: bool) -> usize {
    let chars: Vec<char> = text.chars().collect();
    let mut n = 0;
    let mut plain = String::new();
    let flush = |plain: &mut String, n: &mut usize| {
        if cell {
            *n += breaks(&unescape(plain));
        }
        plain.clear();
    };
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '`' => {
                let run = chars[i..].iter().take_while(|c| **c == '`').count();
                let start = i + run;
                let mut j = start;
                let mut end = None;
                while j < chars.len() {
                    if chars[j] == '`' {
                        let k = chars[j..].iter().take_while(|c| **c == '`').count();
                        if k == run {
                            end = Some(j);
                            break;
                        }
                        j += k;
                    } else {
                        j += 1;
                    }
                }
                let Some(end) = end else {
                    plain.extend(&chars[i..start]);
                    i = start;
                    continue;
                };
                flush(&mut plain, &mut n);
                let code: String = chars[start..end].iter().collect();
                let code = if run > 1 {
                    code.trim().to_owned()
                } else {
                    code
                };
                n += 1;
                if cell {
                    n += breaks(&code.replace("\\|", "|"));
                }
                i = end + run;
            }
            '[' => {
                let rest: String = chars[i..].iter().collect();
                match rest
                    .find("](")
                    .and_then(|m| rest[m..].find(')').map(|e| (m, m + e)))
                {
                    Some((mid, close)) => {
                        flush(&mut plain, &mut n);
                        n += 1 + inline(&rest[1..mid], cell);
                        i += rest[..=close].chars().count();
                    }
                    None => {
                        plain.push('[');
                        i += 1;
                    }
                }
            }
            c => {
                plain.push(c);
                i += 1;
            }
        }
    }
    flush(&mut plain, &mut n);
    n
}

fn unescape(s: &str) -> String {
    s.replace("\\|", "|")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
}

/// The break points of a text node in a cell: per word, before an inner run of dots, after a run of
/// `_`, `/`, `:` or `-`, between a lower-case letter or digit and an upper-case letter, and every 8
/// characters of a run of 16 or more hex digits (`breakPoints` of rehype-table-breaks.ts).
fn breaks(text: &str) -> usize {
    text.split_whitespace().map(word_breaks).sum()
}

fn word_breaks(word: &str) -> usize {
    let c: Vec<char> = word.chars().collect();
    let word_char = |x: char| x.is_ascii_alphanumeric() || x == '_';
    let mut at = BTreeSet::new();
    let mut i = 0;
    while i < c.len() {
        if c[i] == '.' {
            let s = i;
            while i < c.len() && c[i] == '.' {
                i += 1;
            }
            if i < c.len() && word_char(c[i]) {
                at.insert(s);
            }
        } else if matches!(c[i], '_' | '/' | ':' | '-') {
            while i < c.len() && matches!(c[i], '_' | '/' | ':' | '-') {
                i += 1;
            }
            at.insert(i);
        } else {
            i += 1;
        }
    }
    for k in 0..c.len().saturating_sub(1) {
        if (c[k].is_ascii_lowercase() || c[k].is_ascii_digit()) && c[k + 1].is_ascii_uppercase() {
            at.insert(k + 1);
        }
    }
    let hex = |x: char| x.is_ascii_digit() || ('a'..='f').contains(&x);
    let mut k = 0;
    while k < c.len() {
        if hex(c[k]) {
            let s = k;
            while k < c.len() && hex(c[k]) {
                k += 1;
            }
            if k - s >= 16 {
                for off in (8..k - s).step_by(8) {
                    at.insert(s + off);
                }
            }
        } else {
            k += 1;
        }
    }
    at.into_iter().filter(|&p| p > 0 && p < c.len()).count()
}

/// The anchors of a page's headings, as the site makes them: lower case, letters, digits, spaces,
/// `-` and `_` kept, each space a hyphen.
fn anchors(page: &str) -> BTreeSet<String> {
    body(page)
        .lines()
        .filter_map(|l| l.strip_prefix('#'))
        .map(|h| {
            h.trim_start_matches('#')
                .trim()
                .to_lowercase()
                .chars()
                .filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-' || *c == '_')
                .map(|c| if c == ' ' { '-' } else { c })
                .collect()
        })
        .collect()
}

/// The element count of each page, by file name.
fn sizes(pages: &BTreeMap<String, String>) -> BTreeMap<String, usize> {
    pages
        .iter()
        .map(|(name, text)| (name.clone(), elements(text)))
        .collect()
}

/// What breaks the bound or the links of a run: each page over the bound, each page the index does
/// not link, each link of the index to a page or anchor that does not exist.
fn faults(pages: &BTreeMap<String, String>) -> Vec<String> {
    let mut out = Vec::new();
    for (name, n) in sizes(pages) {
        if n > BOUND {
            out.push(format!(
                "{name} holds {n} elements, over the bound of {BOUND}"
            ));
        }
    }
    let index = &pages["index.md"];
    for name in pages.keys().filter(|n| *n != "index.md") {
        if !index.contains(&format!("]({name})")) {
            out.push(format!("index.md does not link {name}"));
        }
    }
    for (pos, _) in index.match_indices("](") {
        let target = &index[pos + 2..];
        let target = &target[..target.find(')').unwrap()];
        let (file, anchor) = target.split_once('#').unwrap_or((target, ""));
        match pages.get(file) {
            None => out.push(format!("index.md links {target}, which is no page")),
            Some(page) if !anchor.is_empty() && !anchors(page).contains(anchor) => out.push(
                format!("index.md links {target}, which is no heading of {file}"),
            ),
            Some(_) => {}
        }
    }
    out
}

/// A copy of the numbered directories of `blocks/` (their `.yaml` files) with one more file, so
/// that the reference finds a domain the real files do not declare.
fn blocks_with(dir: &Path, extra: (&str, &str)) -> PathBuf {
    let from = repository().join("blocks");
    let to = dir.join("blocks");
    for rel in yaml_files(&from) {
        let numbered = rel
            .components()
            .next()
            .and_then(|c| c.as_os_str().to_str())
            .and_then(|d| d.split_once('-'))
            .is_some_and(|(n, _)| n.parse::<u32>().is_ok());
        if numbered && rel.components().count() == 2 {
            std::fs::create_dir_all(to.join(rel.parent().unwrap())).unwrap();
            std::fs::copy(from.join(&rel), to.join(&rel)).unwrap();
        }
    }
    std::fs::write(to.join(extra.0), extra.1).unwrap();
    to
}

#[test]
fn no_page_of_the_reference_exceeds_the_bound_and_an_extra_domain_leaves_the_largest_page_as_it_is()
{
    let dir = scratch("bounded");
    let ir_path = blocks_ir();
    let before = reference(&ir_path, &repository().join("blocks"), &dir.join("before"));
    let before_sizes = sizes(&before);
    let (largest, most) = before_sizes
        .iter()
        .max_by_key(|(name, n)| (**n, std::cmp::Reverse((*name).clone())))
        .map(|(name, n)| (name.clone(), *n))
        .unwrap();
    let mut problems: Vec<String> = faults(&before)
        .into_iter()
        .map(|f| format!("blocks/: {f}"))
        .collect();

    // A domain as large as Workloads, without its kinds and actors, in the layer of the largest
    // pages: the Workloads entry of the compiled blocks under another name.
    let mut ir: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&ir_path).unwrap()).unwrap();
    let mut extra = ir["domains"]["cloud.workloads"].clone();
    assert!(
        extra.is_object(),
        "the compiled blocks/ has cloud.workloads"
    );
    extra["name"] = "cloud.zz_synthetic".into();
    extra["naming"]["display"] = "Synthetic".into();
    ir["domains"]["cloud.zz_synthetic"] = extra;
    let extra_ir = dir.join("extra-ir.json");
    std::fs::write(&extra_ir, ir.to_string()).unwrap();
    let blocks = blocks_with(
        &dir,
        (
            "5-workloads/zz-synthetic.yaml",
            "domain: cloud.zz_synthetic\n",
        ),
    );
    let after = reference(&extra_ir, &blocks, &dir.join("after"));
    let after_sizes = sizes(&after);
    problems.extend(
        faults(&after)
            .into_iter()
            .map(|f| format!("with a synthetic domain: {f}")),
    );
    match after_sizes.get(&largest) {
        Some(&n) if n == most => {}
        Some(&n) => problems.push(format!(
            "the largest page {largest} held {most} elements and holds {n} with a synthetic domain"
        )),
        None => problems.push(format!(
            "the largest page {largest} is gone with a synthetic domain"
        )),
    }
    if after.len() <= before.len() {
        problems.push(format!(
            "a synthetic domain as large as Workloads adds no page ({} pages before, {} after)",
            before.len(),
            after.len()
        ));
    }
    let shown = |s: &BTreeMap<String, usize>| {
        s.iter()
            .map(|(name, n)| format!("{n:>6}  {name}"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    println!(
        "pages of blocks/:\n{}\n\npages with the synthetic domain:\n{}",
        shown(&before_sizes),
        shown(&after_sizes)
    );
    assert!(
        problems.is_empty(),
        "{}\n\npages of blocks/:\n{}\n\npages with the synthetic domain:\n{}",
        problems.join("\n"),
        shown(&before_sizes),
        shown(&after_sizes)
    );
}
