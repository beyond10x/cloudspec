//! `cloudspec reference`: the building-block reference of the documentation site, one Markdown
//! page per layer and an index, generated so that it never disagrees with `blocks/`. No page holds
//! more than [`PAGE_BOUND`] elements (as the site renders its Markdown, [`elements`]): a layer
//! that would is written as several pages, its entries packed in order, an entry larger than one
//! page split between its blocks (a table between its rows), each later page repeating the
//! headings it continues. The first page keeps the layer's file and route; page `k` is
//! `<N>-<layer>-<k>.md`.
//!
//! The inputs are the compiled blocks (`ess specify compile --format json`), the blocks directory
//! itself (the layer of a domain is the number of the directory its file lies in,
//! `blocks/<N>-<layer>/<block>.yaml`), the contract documents of layer 1 (`contracts/<pack>/`)
//! and the format table (`format/format.json`, its `kinds` and `blocks`). Each block gets one
//! entry: its domain and file, its summary, the kinds an architecture names it by with the fields
//! of each, its entities with fields and types, lifecycle states and moves, its commands with the
//! actors that may run them and their outcomes, its events, its types and its views. Each contract
//! gets every field its document declares: its format, operations, refusals, guarantees and KPIs,
//! and the probes, the trusted caller, the event delivery and the durable state it states, if any.
//! A kind whose block is neither a domain of the IR nor a contract, and a domain whose file
//! lies in no numbered directory, are refused by name: the reference then does not exist rather
//! than miss a block.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::process::ExitCode;

use serde_json::Value as Json;
use serde_norway::Value as Yaml;

const USAGE: &str = "usage: cloudspec reference --ir <blocks-ir.json> --blocks <dir> --contracts <dir> --format <format.json> --out <dir> [--source-base <url>] [--page-bound <elements>]";

/// The most elements one page of the reference holds, as [`elements`] counts them. The time the UI
/// check of the site takes for a page grows with its elements (axe reads each node, and the layout
/// checks walk them), so a page that kept growing with `blocks/` made the check slower with each
/// block; bounded, a new block adds a page instead.
pub const PAGE_BOUND: usize = 4000;

/// One page: a layer by its number, the name of its directory and what it holds.
struct Layer {
    number: u32,
    /// `5-workloads`; `1-contracts` for the contracts when no directory has the number.
    dir: String,
    /// `(domain, file)`, the file relative to the blocks directory, in file order.
    domains: Vec<(String, String)>,
    contracts: Vec<Contract>,
}

/// A contract document of a pack, as the reference shows it.
struct Contract {
    name: String,
    pack: String,
    version: String,
    /// The document's `format`.
    format: String,
    summary: String,
    /// `[{name, summary, refusals, events}]`, or the ESS domain that declares the operations.
    operations: Vec<(String, String, Vec<String>, Vec<String>)>,
    domain: Option<String>,
    /// The top-level `refusals`, in the document's order.
    refusals: Vec<String>,
    guarantees: Vec<(String, Vec<String>)>,
    kpis: Vec<[String; 4]>,
    /// `(check, path)`, in the document's order.
    probes: Vec<(String, String)>,
    trusted_caller: Option<TrustedCaller>,
    /// The event delivery, `(field, what)` in the document's order, `what` as Markdown.
    events: Vec<(String, String)>,
    /// The durable state, `(field, what)` in the document's order.
    state: Vec<(String, String)>,
}

/// The `trusted_caller` of a contract document, as its form states it.
struct TrustedCaller {
    required: Vec<String>,
    optional: Vec<String>,
    form: String,
    secret: String,
    status: String,
    refusal: String,
    proxy: String,
}

/// The kinds of one block of the format table: the kind names and the table's entry.
struct Kinds<'a> {
    names: Vec<&'a str>,
    entry: &'a Json,
}

pub fn cmd(args: &[String]) -> Result<ExitCode, String> {
    let need = |name: &str| crate::flag(args, name).ok_or(format!("{USAGE} (missing {name})"));
    let (ir_path, blocks, contracts_dir, format_path, out) = (
        need("--ir")?,
        need("--blocks")?,
        need("--contracts")?,
        need("--format")?,
        need("--out")?,
    );
    let base = crate::flag(args, "--source-base");
    let bound = match crate::flag(args, "--page-bound") {
        Some(b) => b
            .parse::<usize>()
            .map_err(|_| format!("{USAGE} (--page-bound takes a number of elements, not {b})"))?,
        None => PAGE_BOUND,
    };
    let ir = crate::read_json(&ir_path)?;
    let format = crate::read_json(&format_path)?;
    let mut refusals = Vec::new();
    let mut layers = layers(Path::new(&blocks))?;
    let contracts = contracts(Path::new(&contracts_dir), &mut refusals)?;
    let system = ir["system"].as_str().unwrap_or_default().to_owned();
    let mut seen = BTreeMap::new();
    for layer in &layers {
        for (domain, _) in &layer.domains {
            seen.insert(domain.clone(), layer.number);
        }
    }
    if let Some(domains) = ir["domains"].as_object() {
        for name in domains.keys() {
            if !seen.contains_key(name) {
                refusals.push(format!(
                    "domain {name} has no file in a numbered directory of {blocks}"
                ));
            }
        }
    }
    for layer in &mut layers {
        layer
            .domains
            .retain(|(d, _)| ir["domains"].get(d.as_str()).is_some());
    }
    if !contracts.is_empty() {
        match layers.iter_mut().find(|l| l.number == 1) {
            Some(l) => l.contracts = contracts,
            None => {
                layers.push(Layer {
                    number: 1,
                    dir: "1-contracts".into(),
                    domains: Vec::new(),
                    contracts,
                });
                layers.sort_by_key(|l| l.number);
            }
        }
    }
    layers.retain(|l| !l.domains.is_empty() || !l.contracts.is_empty());
    let homes = homes(&format, &ir, &layers, &mut refusals);
    if !refusals.is_empty() {
        for r in &refusals {
            eprintln!("cloudspec reference: {r}");
        }
        return Ok(ExitCode::from(1));
    }
    let out = Path::new(&out);
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let actors = actors(&ir);
    let page = Page {
        ir: &ir,
        system: &system,
        base: base.as_deref(),
        actors: &actors,
        own: None,
    };
    let write = |name: &str, text: String| {
        let path = out.join(name);
        std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))
    };
    let sheets: Vec<Vec<Sheet>> = layers
        .iter()
        .map(|layer| page.sheets(layer, &homes, bound))
        .collect();
    write("index.md", index(&layers, &sheets, &homes))?;
    let mut position = 0;
    for (layer, sheets) in layers.iter().zip(&sheets) {
        for (k, sheet) in sheets.iter().enumerate() {
            position += 1;
            let text = page.render(layer, sheet, position, (k + 1, sheets.len()));
            write(&sheet.file, text)?;
        }
    }
    Ok(ExitCode::SUCCESS)
}

/// One page of a layer: its file and route, its title, the entries it holds and its Markdown blocks
/// (the title heading first).
struct Sheet {
    /// `5-workloads.md`, `5-workloads-2.md`.
    file: String,
    title: String,
    held: Vec<Held>,
    blocks: Vec<String>,
}

/// An entry as a page holds it: its home (`<domain>` or `contract:<name>`), its label in links (a
/// contract in code), the anchor of its heading, and which part of it the page holds when it
/// spans pages (`(k, n)`).
struct Held {
    home: String,
    label: String,
    anchor: String,
    part: Option<(usize, usize)>,
}

/// A contract or a block of a layer, rendered: its home, label, anchor and Markdown.
struct Entry {
    home: String,
    label: String,
    anchor: String,
    text: String,
}

/// A page being packed: its blocks, its elements, and the entries it holds by index.
struct Packed {
    blocks: Vec<String>,
    weight: usize,
    held: Vec<usize>,
}

impl Packed {
    /// A page that holds only its head: the blocks every page of the layer starts with.
    fn new(head: &[String]) -> Self {
        Packed {
            weight: head.iter().map(|b| elements(b)).sum(),
            blocks: head.to_vec(),
            held: Vec::new(),
        }
    }

    fn add(&mut self, entry: usize, block: String, weight: usize) {
        if self.held.last() != Some(&entry) {
            self.held.push(entry);
        }
        self.blocks.push(block);
        self.weight += weight;
    }
}

/// The blocks of a rendered entry: its headings, paragraphs and tables, without the blank lines
/// between them.
fn blocks(text: &str) -> Vec<String> {
    text.split("\n\n")
        .map(|b| b.trim_matches('\n'))
        .filter(|b| !b.is_empty())
        .map(str::to_owned)
        .collect()
}

/// The paragraph that opens page `k` of a layer of `n` pages: a link to every entry of the layer,
/// on the page that holds its heading (`homes`, its file and page index), in the layer's order.
fn guide(entries: &[Entry], homes: &[(&str, usize)], n: usize, k: usize) -> String {
    let links: Vec<String> = entries
        .iter()
        .zip(homes)
        .map(|(e, &(file, page))| match page == k {
            true => format!("[{}](#{})", e.label, e.anchor),
            false => format!("[{}]({file}#{})", e.label, e.anchor),
        })
        .collect();
    format!("The {n} pages of this layer hold {}.", links.join(", "))
}

/// The level of a heading block (`## x` is 2), or none for another block.
fn level(block: &str) -> Option<usize> {
    let n = block.chars().take_while(|c| *c == '#').count();
    (n > 0 && block[n..].starts_with(' ')).then_some(n)
}

/// The entries of a layer packed in order into pages of at most `bound` elements, each page filled
/// before the next starts, so a layer takes as few pages as its size needs. An entry that does not
/// fit on the rest of a page is split between its blocks, a heading kept with the block after it
/// and a table split between its rows, and each later page repeats the headings it continues (the
/// entry's, its section's, its entity's). Each page starts with the blocks of `head`, which count
/// against its bound.
fn pack(entries: &[Entry], bound: usize, head: &[String]) -> Vec<Packed> {
    let mut pages = vec![Packed::new(head)];
    for (i, entry) in entries.iter().enumerate() {
        let parts = blocks(&entry.text);
        let weights: Vec<usize> = parts.iter().map(|b| elements(b)).collect();
        let total: usize = weights.iter().sum();
        let page = pages.last_mut().unwrap();
        if page.weight + total <= bound {
            for (b, w) in parts.into_iter().zip(weights) {
                page.add(i, b, w);
            }
            continue;
        }
        split(&mut pages, i, &parts, bound, head);
    }
    pages
}

/// An entry larger than a page, split over pages from the last one on ([`pack`]).
fn split(pages: &mut Vec<Packed>, entry: usize, parts: &[String], bound: usize, head: &[String]) {
    // The open headings, outermost first, as (level, block).
    let mut open: Vec<(usize, String)> = Vec::new();
    let mut groups: Vec<Vec<String>> = Vec::new();
    let mut heads: Vec<String> = Vec::new();
    for b in parts {
        heads.push(b.clone());
        if level(b).is_none() {
            groups.push(std::mem::take(&mut heads));
        }
    }
    if !heads.is_empty() {
        groups.push(heads);
    }
    // A new page that continues the entry, with the headings it continues.
    let turn = |pages: &mut Vec<Packed>, repeat: &[(usize, String)]| {
        let mut page = Packed::new(head);
        for (_, h) in repeat {
            page.add(entry, h.clone(), elements(h));
        }
        pages.push(page);
    };
    // A page holds more of the entry than the headings it repeats.
    let fresh = |page: &Packed, repeat: usize| page.blocks.len() <= head.len() + repeat;
    for group in groups {
        let first = level(&group[0]);
        let outer: Vec<(usize, String)> = open
            .iter()
            .filter(|(l, _)| first.is_none_or(|f| *l < f))
            .cloned()
            .collect();
        let mut inner = outer.clone();
        for h in group.iter().filter(|b| level(b).is_some()) {
            let l = level(h).unwrap_or(0);
            inner.retain(|(x, _)| *x < l);
            inner.push((l, h.clone()));
        }
        let weight: usize = group.iter().map(|b| elements(b)).sum();
        let last = group.last().unwrap();
        // What of the group must stand on one page: all of it, or for a table its headings, its
        // header and its first row, the rest of its rows going on on the pages after.
        let least = match last.lines().collect::<Vec<_>>().as_slice() {
            [head, rule, first, _, ..] if last.starts_with('|') => {
                let heads: usize = group[..group.len() - 1].iter().map(|b| elements(b)).sum();
                heads + elements(&format!("{head}\n{rule}\n{first}"))
            }
            _ => weight,
        };
        if pages.last().unwrap().weight + least > bound
            && !fresh(pages.last().unwrap(), outer.len())
        {
            turn(pages, &outer);
        }
        if pages.last().unwrap().weight + weight <= bound || !last.starts_with('|') {
            for b in &group {
                pages.last_mut().unwrap().add(entry, b.clone(), elements(b));
            }
        } else {
            // A table longer than the rest of the page: its rows go on, under its header, on the
            // pages after it.
            for b in &group[..group.len() - 1] {
                pages.last_mut().unwrap().add(entry, b.clone(), elements(b));
            }
            let lines: Vec<&str> = last.lines().collect();
            let head = format!("{}\n{}", lines[0], lines.get(1).unwrap_or(&""));
            let base = elements(&head);
            let mut rows: Vec<&str> = Vec::new();
            let mut weight = base;
            for row in &lines[2..] {
                let w = elements(&format!("{head}\n{row}")) - base;
                if pages.last().unwrap().weight + weight + w > bound && !rows.is_empty() {
                    let table = format!("{head}\n{}", rows.join("\n"));
                    pages.last_mut().unwrap().add(entry, table, weight);
                    turn(pages, &inner);
                    rows.clear();
                    weight = base;
                }
                rows.push(row);
                weight += w;
            }
            let table = format!("{head}\n{}", rows.join("\n"));
            pages.last_mut().unwrap().add(entry, table, weight);
        }
        open = inner;
    }
}

/// The elements the site renders for a page's Markdown: a heading with its anchor link (2), a
/// paragraph (1), a table with its wrapper, head, body and the hidden note the docs theme puts
/// beside it (5), each row (1) and each cell (1); inside a heading, a paragraph or a cell each code
/// span (1) and each link (1), and in a cell each break point the site puts into a name (a `<wbr>`,
/// `website/src/rehype-table-breaks.ts`). Front matter counts nothing.
pub fn elements(markdown: &str) -> usize {
    let body = markdown
        .strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---\n"))
        .map_or(markdown, |(_, body)| body);
    let mut n = 0;
    for block in body.split("\n\n").map(str::trim).filter(|b| !b.is_empty()) {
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
                if let Some(cell) = out.last_mut() {
                    cell.push_str("\\|");
                }
                chars.next();
            }
            '|' => out.push(String::new()),
            _ => {
                if let Some(cell) = out.last_mut() {
                    cell.push(c);
                }
            }
        }
    }
    out
}

/// The elements inside one heading, paragraph or cell: its code spans and links and, in a cell,
/// the break points of its text.
fn inline(text: &str, cell: bool) -> usize {
    let chars: Vec<char> = text.chars().collect();
    let mut n = 0;
    let mut plain = String::new();
    let flush = |plain: &mut String, n: &mut usize| {
        if cell {
            let s = plain
                .replace("\\|", "|")
                .replace("&lt;", "<")
                .replace("&gt;", ">");
            *n += s.split_whitespace().map(breaks).sum::<usize>();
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
                    n += code
                        .replace("\\|", "|")
                        .split_whitespace()
                        .map(breaks)
                        .sum::<usize>();
                }
                i = end + run;
            }
            '[' => {
                let rest: String = chars[i..].iter().collect();
                let link = rest
                    .find("](")
                    .and_then(|m| rest[m..].find(')').map(|e| (m, m + e)));
                match link {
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

/// The break points the site puts into a word of a table cell: before an inner run of dots, after
/// a run of `_`, `/`, `:` or `-`, between a lower-case letter or digit and an upper-case letter,
/// and every 8 characters of a run of 16 or more hex digits (`breakPoints` of
/// `website/src/rehype-table-breaks.ts`).
fn breaks(word: &str) -> usize {
    let c: Vec<char> = word.chars().collect();
    let word_char = |x: char| x.is_ascii_alphanumeric() || x == '_';
    let mut at = std::collections::BTreeSet::new();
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
    for k in 1..c.len() {
        if (c[k - 1].is_ascii_lowercase() || c[k - 1].is_ascii_digit()) && c[k].is_ascii_uppercase()
        {
            at.insert(k);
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
            for off in (8..k - s).step_by(8).filter(|_| k - s >= 16) {
                at.insert(s + off);
            }
        } else {
            k += 1;
        }
    }
    at.into_iter().filter(|&p| p > 0 && p < c.len()).count()
}

/// The numbered directories of the blocks directory, in layer order, each with its domains.
fn layers(blocks: &Path) -> Result<Vec<Layer>, String> {
    let read = |p: &Path| std::fs::read_dir(p).map_err(|e| format!("{}: {e}", p.display()));
    let mut out = Vec::new();
    for entry in read(blocks)? {
        let path = entry.map_err(|e| e.to_string())?.path();
        let dir = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        let number = dir.split_once('-').and_then(|(n, _)| n.parse::<u32>().ok());
        let (Some(number), true) = (number, path.is_dir()) else {
            continue;
        };
        let mut files: Vec<_> = read(&path)?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "yaml"))
            .collect();
        files.sort();
        let mut domains = Vec::new();
        for file in files {
            let text =
                std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
            if let Some(d) = text.lines().find_map(|l| l.strip_prefix("domain: ")) {
                let name = file
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or_default();
                domains.push((d.trim().to_owned(), format!("{dir}/{name}")));
            }
        }
        out.push(Layer {
            number,
            dir: dir.to_owned(),
            domains,
            contracts: Vec::new(),
        });
    }
    out.sort_by_key(|l| l.number);
    Ok(out)
}

/// The contract documents of every pack, in pack and file order; a document that fails its form
/// is refused with its faults.
fn contracts(dir: &Path, refusals: &mut Vec<String>) -> Result<Vec<Contract>, String> {
    let mut files = Vec::new();
    let packs = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for pack in packs.filter_map(|e| e.ok().map(|e| e.path())) {
        if !pack.is_dir() {
            continue;
        }
        let docs = std::fs::read_dir(&pack).map_err(|e| format!("{}: {e}", pack.display()))?;
        for doc in docs.filter_map(|e| e.ok().map(|e| e.path())) {
            if doc.extension().is_some_and(|x| x == "yaml") {
                files.push(doc);
            }
        }
    }
    files.sort();
    let mut out = Vec::new();
    for file in files {
        let shown = file.display().to_string();
        let text = std::fs::read_to_string(&file).map_err(|e| format!("{shown}: {e}"))?;
        let doc: Yaml = match serde_norway::from_str(&text) {
            Ok(d) => d,
            Err(e) => {
                refusals.push(format!("{shown}: {e}"));
                continue;
            }
        };
        if let Err(faults) = crate::contracts::form(&doc) {
            for f in faults {
                refusals.push(format!("{shown}: {}: {}", f.field, f.why));
            }
            continue;
        }
        let s = |v: &Yaml, k: &str| crate::yaml::str_at(v, &[k]).unwrap_or_default().to_owned();
        let names = |v: Option<&Yaml>| -> Vec<String> {
            crate::yaml::seq(v)
                .iter()
                .filter_map(|x| x.as_str().map(str::to_owned))
                .collect()
        };
        let ops = doc.get("operations");
        let domain = ops
            .filter(|o| o.is_mapping())
            .map(|o| format!("{}.{}", s(o, "system"), s(o, "domain")));
        let operations = crate::yaml::seq(ops)
            .iter()
            .map(|o| {
                (
                    s(o, "name"),
                    s(o, "summary"),
                    names(o.get("refusals")),
                    names(o.get("events")),
                )
            })
            .collect();
        let guarantees = crate::yaml::entries(doc.get("guarantees"))
            .into_iter()
            .map(|(k, v)| (k.to_owned(), names(Some(v))))
            .collect();
        let kpis = crate::yaml::seq(doc.get("kpis"))
            .iter()
            .map(|k| ["id", "event", "measure", "unit"].map(|f| s(k, f)))
            .collect();
        let probes = crate::yaml::entries(doc.get("probes"))
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v.as_str().unwrap_or_default().to_owned()))
            .collect();
        let trusted_caller = doc.get("trusted_caller").map(|t| {
            let caller = t.get("caller").unwrap_or(&Yaml::Null);
            let refusal = t.get("refusal").unwrap_or(&Yaml::Null);
            TrustedCaller {
                required: names(caller.get("required")),
                optional: names(caller.get("optional")),
                form: s(caller, "form"),
                secret: s(t, "secret"),
                status: refusal
                    .get("status")
                    .and_then(crate::yaml::text)
                    .unwrap_or_default(),
                refusal: s(refusal, "summary"),
                proxy: s(t, "proxy"),
            }
        });
        let events = crate::yaml::entries(doc.get("events"))
            .into_iter()
            .map(|(k, v)| {
                let what = match k {
                    "body" => format!(
                        "members {}. {}",
                        codes(names(v.get("members"))),
                        self::text(&s(v, "form"))
                    ),
                    _ => self::text(v.as_str().unwrap_or_default()),
                };
                (k.to_owned(), what)
            })
            .collect();
        let state = crate::yaml::entries(doc.get("state"))
            .into_iter()
            .map(|(k, v)| (k.to_owned(), self::text(v.as_str().unwrap_or_default())))
            .collect();
        out.push(Contract {
            name: s(&doc, "contract"),
            pack: file
                .parent()
                .and_then(|p| p.file_name())
                .and_then(|n| n.to_str())
                .unwrap_or_default()
                .to_owned(),
            version: doc
                .get("version")
                .and_then(crate::yaml::text)
                .unwrap_or_default(),
            format: s(&doc, "format"),
            summary: s(&doc, "summary"),
            operations,
            domain,
            refusals: names(doc.get("refusals")),
            guarantees,
            kpis,
            probes,
            trusted_caller,
            events,
            state,
        });
    }
    Ok(out)
}

/// Where each block of the format table is documented: a domain of the IR (its `from`) or a
/// contract of the same name. A kind of a block with no home is refused.
fn homes<'a>(
    format: &'a Json,
    ir: &Json,
    layers: &[Layer],
    refusals: &mut Vec<String>,
) -> BTreeMap<String, Vec<Kinds<'a>>> {
    let mut by_block: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    if let Some(kinds) = format["kinds"].as_object() {
        for (kind, block) in kinds {
            by_block
                .entry(block.as_str().unwrap_or_default())
                .or_default()
                .push(kind);
        }
    }
    let contract = |name: &str| {
        layers
            .iter()
            .flat_map(|l| &l.contracts)
            .any(|c| c.name == name)
    };
    let mut out: BTreeMap<String, Vec<Kinds>> = BTreeMap::new();
    for (block, names) in by_block {
        let entry = &format["blocks"][block];
        let from = entry["from"].as_str();
        let domain = from.map(|f| f.splitn(3, '.').take(2).collect::<Vec<_>>().join("."));
        let home = match domain {
            Some(d) if ir["domains"].get(d.as_str()).is_some() => d,
            Some(d) => {
                refusals.push(format!(
                    "kind {} of block {block} is declared by {}, whose domain {d} the IR lacks",
                    names.join(", "),
                    from.unwrap_or_default()
                ));
                continue;
            }
            None if contract(block) => format!("contract:{block}"),
            None => {
                refusals.push(format!(
                    "kind {} of block {block} names neither a domain of the IR (from) nor a contract",
                    names.join(", ")
                ));
                continue;
            }
        };
        out.entry(home).or_default().push(Kinds { names, entry });
    }
    out
}

/// The actors that may run each command, by display name.
fn actors(ir: &Json) -> BTreeMap<String, Vec<String>> {
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    if let Some(actors) = ir["actors"].as_object() {
        for actor in actors.values() {
            let shown = display(actor);
            for c in actor["may"].as_array().into_iter().flatten() {
                if let Some(c) = c.as_str() {
                    out.entry(c.to_owned()).or_default().push(shown.clone());
                }
            }
        }
    }
    out
}

/// The display name of an item, else the last segment of its name.
fn display(item: &Json) -> String {
    item["naming"]["display"]
        .as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| last(item["name"].as_str().unwrap_or_default()).to_owned())
}

fn last(name: &str) -> &str {
    name.rsplit('.').next().unwrap_or(name)
}

/// The title of a layer: its number and its directory's name, `5. Workloads`.
fn title(layer: &Layer) -> String {
    let name = layer.dir.split_once('-').map_or("", |(_, n)| n);
    let mut words = name.replace('-', " ");
    if let Some(first) = words.get(0..1) {
        words = first.to_uppercase() + &words[1..];
    }
    format!("{}. {words}", layer.number)
}

/// Prose in a table cell or a paragraph: one line, `|` escaped, `<` and `>` as entities.
fn text(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace('|', "\\|")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Code in a table cell: a code span, `|` escaped.
fn code(s: &str) -> String {
    let s = s.replace('|', "\\|");
    if s.contains('`') {
        format!("`` {s} ``")
    } else {
        format!("`{s}`")
    }
}

fn codes<I: IntoIterator<Item = S>, S: AsRef<str>>(items: I) -> String {
    items
        .into_iter()
        .map(|s| code(s.as_ref()))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The anchor GitHub and Docusaurus give a heading: lower case, letters, digits, spaces, `-` and
/// `_` kept, each space a hyphen.
fn anchor(heading: &str) -> String {
    heading
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-' || *c == '_')
        .map(|c| if c == ' ' { '-' } else { c })
        .collect()
}

fn front(
    title: &str,
    slug: &str,
    position: usize,
    lede: &str,
    source: Option<(&str, String)>,
) -> String {
    let q = |s: &str| serde_json::to_string(s).unwrap_or_default();
    let mut out = format!(
        "---\ntitle: {}\nsidebar_label: {}\nsidebar_position: {position}\nslug: {}\nlede: {}\n",
        q(title),
        q(title),
        q(slug),
        q(lede)
    );
    if let Some((shown, url)) = source {
        let _ = writeln!(out, "source: {}", q(shown));
        if !url.is_empty() {
            let _ = writeln!(out, "source_url: {}", q(&url));
        }
    }
    out.push_str("---\n\n");
    out
}
/// The heading of a domain's entry, its display name, and the anchor the page gives it.
fn heading(ir: &Json, domain: &str) -> (String, String) {
    let h = display(&ir["domains"][domain]);
    let a = anchor(&h);
    (h, a)
}

/// The link to each block's entry, on the page that holds its heading, and its layer, by home
/// (`<domain>` or `contract:<name>`).
fn places(layers: &[Layer], sheets: &[Vec<Sheet>]) -> BTreeMap<String, (String, u32)> {
    let mut out = BTreeMap::new();
    for (layer, sheets) in layers.iter().zip(sheets) {
        for s in sheets {
            for h in s.held.iter().filter(|h| h.part.is_none_or(|(i, _)| i == 1)) {
                let link = format!("[{}]({}#{})", h.label, s.file, h.anchor);
                out.insert(h.home.clone(), (link, layer.number));
            }
        }
    }
    out
}

fn index(layers: &[Layer], sheets: &[Vec<Sheet>], homes: &BTreeMap<String, Vec<Kinds>>) -> String {
    let mut out = front(
        "Building blocks",
        "/blocks",
        0,
        "Every block of blocks/ and every contract of contracts/, one page per layer and more for a large one, generated from the compiled blocks.",
        None,
    );
    out.push_str("# Building blocks\n\n");
    out.push_str(
        "Each block with the kinds a part of an architecture names it by, its entities with their \
         fields and lifecycles, its commands with the actors that may run them and their outcomes, its events, types and views; each \
         contract with every field of its document: its operations, refusals, guarantees and KPIs, \
         and the probes, trusted caller, event delivery and durable state it states. `task site` writes them with \
         `cloudspec reference` from the output of `ess specify compile`, the contract documents \
         and `crates/cloudspec/format/format.json`, so they never disagree with `blocks/`.\n\n",
    );
    let places = places(layers, sheets);
    out.push_str("| layer | blocks |\n|---|---|\n");
    for (layer, sheets) in layers.iter().zip(sheets) {
        let mut items: Vec<&str> = Vec::new();
        for c in &layer.contracts {
            items.push(&places[&format!("contract:{}", c.name)].0);
        }
        for (domain, _) in &layer.domains {
            items.push(&places[domain].0);
        }
        // Each link names its page by its title, apart from the format page of the layer.
        let pages: Vec<String> = sheets
            .iter()
            .map(|s| format!("[{}]({})", s.title, s.file))
            .collect();
        let _ = writeln!(out, "| {} | {} |", pages.join(", "), items.join(", "));
    }
    out.push_str("\n## Kinds\n\nThe block of each kind a part of an architecture names.\n\n");
    out.push_str("| kind | block |\n|---|---|\n");
    let mut kinds: Vec<(&str, &str)> = Vec::new();
    for (home, list) in homes {
        for k in list {
            for name in &k.names {
                kinds.push((name, home));
            }
        }
    }
    kinds.sort();
    for (kind, home) in kinds {
        let (link, number) = &places[home];
        let _ = writeln!(out, "| {} | {link}, layer {number} |", code(kind));
    }
    out
}

#[derive(Clone, Copy)]
struct Page<'a> {
    ir: &'a Json,
    system: &'a str,
    base: Option<&'a str>,
    actors: &'a BTreeMap<String, Vec<String>>,
    /// The domain of the block whose entry is being written, which its heading names.
    own: Option<&'a str>,
}

impl Page<'_> {
    /// A name without the system's prefix, and inside the entry of its own block without the
    /// block's domain either: `cloud.scope.Scope` is `scope.Scope`, and `Scope` in the entry of
    /// `cloud.scope`. The entry names its domain above its tables, so repeating it before each
    /// name of the block only adds text and a break point (an element) to each cell.
    fn short<'n>(&self, name: &'n str) -> &'n str {
        if let Some(own) = self
            .own
            .and_then(|d| name.strip_prefix(d))
            .and_then(|n| n.strip_prefix('.'))
        {
            return own;
        }
        self.named(name)
    }

    /// A name without the system's prefix only: `cloud.scope.Scope` is `scope.Scope`. Headings
    /// keep it, so their anchors do not change.
    fn named<'n>(&self, name: &'n str) -> &'n str {
        name.strip_prefix(self.system)
            .and_then(|n| n.strip_prefix('.'))
            .unwrap_or(name)
    }

    /// A type reference as one code span.
    fn ty(&self, t: &Json) -> String {
        code(&self.ty_text(t))
    }

    fn ty_text(&self, t: &Json) -> String {
        let name = t["name"].as_str().unwrap_or_default();
        match t["kind"].as_str() {
            Some("primitive") => name.to_owned(),
            Some("declared") => self.short(name).to_owned(),
            Some("optional") => format!("{}?", self.ty_text(&t["of"])),
            Some("list") => format!("[{}]", self.ty_text(&t["of"])),
            Some("map") => format!(
                "{{{}: {}}}",
                t["key"].as_str().unwrap_or("string"),
                self.ty_text(&t["value"])
            ),
            _ => "?".into(),
        }
    }

    /// A name and its type as one code span, `name: type`: one element of the page where two
    /// would double what a reader's browser lays out and a checker reads.
    fn pair(&self, name: &str, t: &Json) -> String {
        code(&format!("{name}: {}", self.ty_text(t)))
    }

    /// Fields as `name: type`, joined.
    fn fields(&self, fields: &Json) -> String {
        fields
            .as_array()
            .into_iter()
            .flatten()
            .map(|f| self.pair(f["name"].as_str().unwrap_or_default(), &f["type_ref"]))
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn link(&self, path: &str) -> String {
        match self.base {
            Some(b) => format!("[`{path}`]({b}{path})"),
            None => code(path),
        }
    }

    /// The entries of a layer, its contracts first, then its blocks in file order, each rendered.
    fn entries(&self, layer: &Layer, homes: &BTreeMap<String, Vec<Kinds>>) -> Vec<Entry> {
        let mut out = Vec::new();
        for c in &layer.contracts {
            let mut text = String::new();
            self.contract(&mut text, c, homes.get(&format!("contract:{}", c.name)));
            out.push(Entry {
                home: format!("contract:{}", c.name),
                label: format!("`{}`", c.name),
                anchor: anchor(&c.name),
                text,
            });
        }
        for (domain, file) in &layer.domains {
            let mut text = String::new();
            let own = Page {
                own: Some(domain),
                ..*self
            };
            own.block(&mut text, domain, file, homes.get(domain));
            let (h, a) = heading(self.ir, domain);
            out.push(Entry {
                home: domain.clone(),
                label: h.clone(),
                anchor: a,
                text,
            });
        }
        out
    }

    /// The pages of a layer, each of at most `bound` elements ([`pack`]): the first keeps the
    /// layer's file and title, page `k` is `<dir>-<k>.md`, titled `<title>, part <k>`. Each page
    /// of a layer with more than one starts with a paragraph that links every entry of the layer
    /// on the page that holds its heading ([`guide`]), so a reader on any page goes to any block
    /// in one click; its elements count against the bound.
    fn sheets(
        &self,
        layer: &Layer,
        homes: &BTreeMap<String, Vec<Kinds>>,
        bound: usize,
    ) -> Vec<Sheet> {
        // The page is told apart from the format page of its layer, which carries the layer's name.
        let t = format!("{} blocks", title(layer));
        let heading = format!("# {t}");
        let entries = self.entries(layer, homes);
        let mut packed = pack(&entries, bound, std::slice::from_ref(&heading));
        if packed.len() > 1 {
            // The links of the guide count the same elements whatever page they name.
            let any = vec![("", 0); entries.len()];
            let head = [heading.clone(), guide(&entries, &any, packed.len(), 0)];
            packed = pack(&entries, bound, &head);
        }
        let n = packed.len();
        let files: Vec<String> = (0..n)
            .map(|k| match k {
                0 => format!("{}.md", layer.dir),
                _ => format!("{}-{}.md", layer.dir, k + 1),
            })
            .collect();
        // How many pages each entry spans, and the page that holds its heading (its first).
        let mut spans = vec![0usize; entries.len()];
        let mut first = vec![0usize; entries.len()];
        for (k, p) in packed.iter().enumerate() {
            for &i in &p.held {
                if spans[i] == 0 {
                    first[i] = k;
                }
                spans[i] += 1;
            }
        }
        let homes: Vec<(&str, usize)> = first.iter().map(|&k| (files[k].as_str(), k)).collect();
        let mut seen = vec![0usize; entries.len()];
        packed
            .into_iter()
            .enumerate()
            .map(|(k, p)| {
                let title = match k {
                    0 => t.clone(),
                    _ => format!("{t}, part {}", k + 1),
                };
                let held = p
                    .held
                    .iter()
                    .map(|&i| {
                        seen[i] += 1;
                        let e = &entries[i];
                        Held {
                            home: e.home.clone(),
                            label: e.label.clone(),
                            anchor: e.anchor.clone(),
                            part: (spans[i] > 1).then_some((seen[i], spans[i])),
                        }
                    })
                    .collect();
                let mut blocks = p.blocks;
                blocks[0] = format!("# {title}");
                if n > 1 {
                    blocks[1] = guide(&entries, &homes, n, k);
                }
                Sheet {
                    file: files[k].clone(),
                    title,
                    held,
                    blocks,
                }
            })
            .collect()
    }

    /// The Markdown of one page of a layer: its front matter, then its blocks. The lede of a later
    /// page says which part of the layer it is.
    fn render(
        &self,
        layer: &Layer,
        sheet: &Sheet,
        position: usize,
        part: (usize, usize),
    ) -> String {
        let source = if layer.domains.is_empty() {
            "contracts".to_owned()
        } else {
            format!("blocks/{}", layer.dir)
        };
        let url = self
            .base
            .map(|b| format!("{b}{source}"))
            .unwrap_or_default();
        let shown = format!("{source}/");
        let what = match (layer.contracts.is_empty(), layer.domains.is_empty()) {
            (false, true) => "The contracts of the packs of contracts/",
            (false, false) => "The contracts of the packs of contracts/ and the blocks",
            _ => "The blocks",
        };
        // The lede says once what the page holds and where it comes from; no paragraph repeats it.
        let (k, n) = part;
        let lede = if k == 1 {
            format!(
                "{what} of layer {}, generated from {shown} by cloudspec reference; the layer and \
                 what it may depend on are in the stack of the architecture format.",
                layer.number
            )
        } else {
            format!(
                "Part {k} of {n} of the reference of layer {}, generated from {shown} by \
                 cloudspec reference.",
                layer.number
            )
        };
        let slug = match k {
            1 => format!("/blocks/{}", layer.dir),
            _ => format!("/blocks/{}-{k}", layer.dir),
        };
        let mut out = front(&sheet.title, &slug, position, &lede, Some((&shown, url)));
        for b in &sheet.blocks {
            out.push_str(b);
            out.push_str("\n\n");
        }
        out
    }

    fn contract(&self, out: &mut String, c: &Contract, kinds: Option<&Vec<Kinds>>) {
        let _ = writeln!(out, "## `{}`\n", c.name);
        let _ = writeln!(
            out,
            "Pack `{}`, version {}, written as {} in {}.\n\n{}\n",
            c.pack,
            c.version,
            code(&c.format),
            self.link(&format!("contracts/{}/{}.yaml", c.pack, c.name)),
            text(&c.summary)
        );
        self.kinds(out, kinds, None);
        out.push_str("### Operations\n\n");
        match &c.domain {
            Some(d) => {
                let _ = writeln!(
                    out,
                    "The commands, events and views of the ESS domain {} of the hosting \
                     repository.\n",
                    code(d)
                );
            }
            None => {
                out.push_str("| operation | what | refusals | events |\n|---|---|---|---|\n");
                for (name, summary, refusals, events) in &c.operations {
                    let _ = writeln!(
                        out,
                        "| {} | {} | {} | {} |",
                        code(name),
                        text(summary),
                        codes(refusals),
                        codes(events)
                    );
                }
                out.push('\n');
            }
        }
        if !c.refusals.is_empty() {
            let _ = writeln!(
                out,
                "### Refusals\n\nThe refusals a player answers by name: {}.\n",
                codes(&c.refusals)
            );
        }
        if !c.guarantees.is_empty() {
            out.push_str("### Guarantees\n\n| setting | values, weakest first |\n|---|---|\n");
            for (k, v) in &c.guarantees {
                let _ = writeln!(out, "| {} | {} |", code(k), codes(v));
            }
            out.push('\n');
        }
        if !c.kpis.is_empty() {
            out.push_str("### KPIs\n\n| KPI | event | measure | unit |\n|---|---|---|---|\n");
            for [id, event, measure, unit] in &c.kpis {
                let _ = writeln!(
                    out,
                    "| {} | {} | {} | {} |",
                    code(id),
                    code(event),
                    text(measure),
                    text(unit)
                );
            }
            out.push('\n');
        }
        if !c.probes.is_empty() {
            out.push_str(
                "### Probes\n\nA player answers each check on its path without a caller.\n\n\
                 | check | path |\n|---|---|\n",
            );
            for (check, path) in &c.probes {
                let _ = writeln!(out, "| {} | {} |", code(check), code(path));
            }
            out.push('\n');
        }
        if let Some(t) = &c.trusted_caller {
            out.push_str(
                "### Trusted caller\n\nA player accepts every other call only from a trusted \
                 caller, by this protocol; the binding names the caller header and the secret \
                 header.\n\n| field | what |\n|---|---|\n",
            );
            let mut members = format!("required {}", codes(&t.required));
            if !t.optional.is_empty() {
                let _ = write!(members, "; optional {}", codes(&t.optional));
            }
            let _ = writeln!(out, "| `caller` | {members}. {} |", text(&t.form));
            let _ = writeln!(out, "| `secret` | {} |", text(&t.secret));
            let _ = writeln!(
                out,
                "| `refusal` | status {}: {} |",
                t.status,
                text(&t.refusal)
            );
            let _ = writeln!(out, "| `proxy` | {} |", text(&t.proxy));
            out.push('\n');
        }
        if !c.events.is_empty() {
            out.push_str(
                "### Events\n\nA player delivers the events it publishes by this protocol; the \
                 binding names the consumers and the events.\n\n| field | what |\n|---|---|\n",
            );
            for (field, what) in &c.events {
                let _ = writeln!(out, "| {} | {what} |", code(field));
            }
            out.push('\n');
        }
        if !c.state.is_empty() {
            out.push_str(
                "### State\n\nA player keeps durable state by this protocol; the binding names \
                 the state directory.\n\n| field | what |\n|---|---|\n",
            );
            for (field, what) in &c.state {
                let _ = writeln!(out, "| {} | {what} |", code(field));
            }
            out.push('\n');
        }
    }

    /// The kinds an architecture names a block by, and the fields of each. A field declared in
    /// `domain`, which the entry names above the table, is named without it.
    fn kinds(&self, out: &mut String, kinds: Option<&Vec<Kinds>>, domain: Option<&str>) {
        let Some(kinds) = kinds.filter(|k| !k.is_empty()) else {
            return;
        };
        out.push_str("### Kinds\n\nA part of an architecture names this block with `kind:`.\n\n");
        out.push_str("| kind | what |\n|---|---|\n");
        for k in kinds {
            for name in &k.names {
                let note = k.entry["kinds"][name]["note"]
                    .as_str()
                    .or_else(|| k.entry["note"].as_str())
                    .unwrap_or_default();
                let _ = writeln!(out, "| {} | {} |", code(name), text(note));
            }
        }
        out.push('\n');
        // (field, from, note) -> kinds, in field order.
        let mut rows: Vec<((String, String, String), Vec<String>)> = Vec::new();
        let mut add = |field: &str, f: &Json, kind: &str| {
            let from = f["from"]
                .as_str()
                .map(|from| {
                    let own = domain
                        .and_then(|d| from.strip_prefix(d))
                        .and_then(|rest| rest.strip_prefix('.'));
                    code(own.unwrap_or(from))
                })
                .unwrap_or_else(|| "not in blocks/".into());
            let mut note = String::new();
            if let Some(values) = f["values"].as_array().filter(|v| !v.is_empty()) {
                let vs: Vec<&str> = values.iter().filter_map(Json::as_str).collect();
                note = format!("values {}", codes(&vs));
            }
            if let Some(n) = f["note"].as_str() {
                if !note.is_empty() {
                    note.push_str("; ");
                }
                note.push_str(&text(n));
            }
            let key = (field.to_owned(), from, note);
            match rows.iter_mut().find(|(k, _)| *k == key) {
                Some((_, ks)) => ks.push(kind.to_owned()),
                None => rows.push((key, vec![kind.to_owned()])),
            }
        };
        for k in kinds {
            for name in &k.names {
                for source in [&k.entry["fields"], &k.entry["kinds"][name]["fields"]] {
                    if let Some(fields) = source.as_object() {
                        for (field, f) in fields {
                            add(field, f, name);
                        }
                    }
                }
            }
        }
        if rows.is_empty() {
            return;
        }
        rows.sort_by(|a, b| a.0 .0.cmp(&b.0 .0));
        out.push_str("| field | kinds | declared by | what |\n|---|---|---|---|\n");
        for ((field, from, note), ks) in rows {
            let _ = writeln!(
                out,
                "| {} | {} | {from} | {note} |",
                code(&field),
                codes(&ks)
            );
        }
        out.push('\n');
    }

    fn block(&self, out: &mut String, domain: &str, file: &str, kinds: Option<&Vec<Kinds>>) {
        let ir = self.ir;
        let d = &ir["domains"][domain];
        let (h, _) = heading(ir, domain);
        let _ = writeln!(out, "## {h}\n");
        let _ = writeln!(
            out,
            "{} in {}.\n",
            code(domain),
            self.link(&format!("blocks/{file}"))
        );
        if let Some(s) = d["naming"]["summary"].as_str() {
            let _ = writeln!(out, "{}\n", text(s));
        }
        self.kinds(out, kinds, Some(domain));
        let list = |key: &str| -> Vec<&str> {
            d[key]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Json::as_str)
                .collect()
        };
        let actors: Vec<&Json> = ir["actors"]
            .as_object()
            .into_iter()
            .flat_map(|a| a.values())
            .filter(|a| a["domain"] == domain)
            .collect();
        if !actors.is_empty() {
            out.push_str("### Actors\n\n| actor | wire name | may run and read |\n|---|---|---|\n");
            for a in actors {
                let may: Vec<&str> = [&a["may"], &a["may_read"]]
                    .into_iter()
                    .filter_map(Json::as_array)
                    .flatten()
                    .filter_map(Json::as_str)
                    .map(last)
                    .collect();
                let _ = writeln!(
                    out,
                    "| {} | {} | {} |",
                    text(&display(a)),
                    a["naming"]["wire"].as_str().map(code).unwrap_or_default(),
                    codes(&may)
                );
            }
            out.push('\n');
        }
        let entities = list("entities");
        let mut states = Vec::new();
        if !entities.is_empty() {
            out.push_str("### Entities\n\n");
            for name in &entities {
                let e = &ir["entities"][*name];
                if let Some(s) = e["state_type"].as_str() {
                    states.push(s);
                }
                self.entity(out, name, e);
            }
        }
        let commands = list("commands");
        if !commands.is_empty() {
            out.push_str("### Commands\n\n| command | name | actors | input | outcomes |\n|---|---|---|---|---|\n");
            for name in commands {
                let c = &ir["commands"][name];
                let outcomes: Vec<String> = c["outcomes"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|o| {
                        let n = code(o["name"].as_str().unwrap_or_default());
                        if let Some(err) = o["error"].as_str() {
                            return format!("{n}: refused, {}", code(self.short(err)));
                        }
                        let emits: Vec<&str> = o["emits"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(Json::as_str)
                            .map(|e| self.short(e))
                            .collect();
                        if emits.is_empty() {
                            n
                        } else {
                            format!("{n}: emits {}", codes(&emits))
                        }
                    })
                    .collect();
                let actors = self
                    .actors
                    .get(name)
                    .map(|a| text(&a.join(", ")))
                    .unwrap_or_default();
                let _ = writeln!(
                    out,
                    "| {} | {} | {actors} | {} | {} |",
                    code(last(name)),
                    c["naming"]["display"]
                        .as_str()
                        .map(text)
                        .unwrap_or_default(),
                    self.fields(&c["input"]),
                    outcomes.join("; ")
                );
            }
            out.push('\n');
        }
        let events = list("events");
        if !events.is_empty() {
            out.push_str("### Events\n\n| event | fields |\n|---|---|\n");
            for name in events {
                let _ = writeln!(
                    out,
                    "| {} | {} |",
                    code(last(name)),
                    self.fields(&ir["events"][name]["fields"])
                );
            }
            out.push('\n');
        }
        let types: Vec<&str> = list("types")
            .into_iter()
            .filter(|t| !states.contains(t))
            .collect();
        if !types.is_empty() {
            out.push_str("### Types\n\n| type | definition |\n|---|---|\n");
            for name in types {
                let _ = writeln!(
                    out,
                    "| {} | {} |",
                    code(self.short(name)),
                    self.body(&ir["types"][name]["body"])
                );
            }
            out.push('\n');
        }
        let views = list("views");
        if !views.is_empty() {
            out.push_str("### Views\n\n| view | what |\n|---|---|\n");
            for name in views {
                let s = ir["views"][name]["naming"]["summary"]
                    .as_str()
                    .map(text)
                    .unwrap_or_default();
                let _ = writeln!(out, "| {} | {s} |", code(last(name)));
            }
            out.push('\n');
        }
    }

    fn entity(&self, out: &mut String, name: &str, e: &Json) {
        let _ = writeln!(out, "#### {}\n", code(self.named(name)));
        if let Some(s) = e["naming"]["summary"].as_str() {
            let _ = writeln!(out, "{}\n", text(s));
        }
        // The fields as `name: type`, one code span each, as a command's input and an event's fields
        // are written: one element a field, where a table row of two cells takes about eight.
        let id = &e["identity"];
        let mut fields: Vec<String> = Vec::new();
        if let Some(n) = id["name"].as_str() {
            fields.push(format!("{} (identity)", self.pair(n, &id["type_ref"])));
        }
        for f in e["fields"].as_array().into_iter().flatten() {
            fields.push(self.pair(f["name"].as_str().unwrap_or_default(), &f["type_ref"]));
        }
        if !fields.is_empty() {
            let _ = writeln!(out, "Fields: {}.\n", fields.join(", "));
        }
        let relations: Vec<String> = e["relations"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|r| {
                format!(
                    "{} {} {} ({}, via {})",
                    code(r["name"].as_str().unwrap_or_default()),
                    r["kind"].as_str().unwrap_or_default(),
                    code(self.short(r["target"].as_str().unwrap_or_default())),
                    r["cardinality"].as_str().unwrap_or_default(),
                    code(r["via"].as_str().unwrap_or_default())
                )
            })
            .collect();
        if !relations.is_empty() {
            let _ = writeln!(out, "Relations: {}.\n", relations.join("; "));
        }
        let lc = &e["lifecycle"];
        let Some(states) = lc["states"].as_array() else {
            return;
        };
        let terminal: Vec<&str> = lc["terminal"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Json::as_str)
            .collect();
        out.push_str("| state | what |\n|---|---|\n");
        for s in states.iter().filter_map(Json::as_str) {
            let mut cell = code(s);
            if lc["initial"] == s {
                cell.push_str(" (initial)");
            }
            if terminal.contains(&s) {
                cell.push_str(" (terminal)");
            }
            let what = lc["naming"][s]["summary"]
                .as_str()
                .map(text)
                .unwrap_or_default();
            let _ = writeln!(out, "| {cell} | {what} |");
        }
        out.push('\n');
        let moves = lc["transitions"]
            .as_array()
            .into_iter()
            .flatten()
            .collect::<Vec<_>>();
        if !moves.is_empty() {
            let moves: Vec<String> = moves
                .into_iter()
                .map(|m| {
                    let from: Vec<&str> = m["from"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Json::as_str)
                        .collect();
                    format!(
                        "{} from {} to {}",
                        code(m["name"].as_str().unwrap_or_default()),
                        codes(&from),
                        code(m["to"].as_str().unwrap_or_default())
                    )
                })
                .collect();
            let _ = writeln!(out, "Moves: {}.\n", moves.join("; "));
        }
    }

    /// The definition of a declared type.
    fn body(&self, b: &Json) -> String {
        match b["kind"].as_str() {
            Some("enum") => {
                let vs: Vec<&str> = b["variants"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Json::as_str)
                    .collect();
                format!("enum: {}", codes(&vs))
            }
            Some("struct") => format!("struct: {}", self.fields(&b["fields"])),
            Some("newtype") => format!("newtype of {}", self.ty(&b["of"])),
            Some("union") => {
                let vs: Vec<String> = b["variants"]
                    .as_object()
                    .into_iter()
                    .flatten()
                    .map(|(k, v)| self.pair(k, v))
                    .collect();
                format!(
                    "union on {}: {}",
                    code(b["tag"].as_str().unwrap_or("kind")),
                    vs.join(", ")
                )
            }
            _ => String::new(),
        }
    }
}
