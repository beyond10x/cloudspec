//! `cloudspec reference`: the building-block reference of the documentation site, one Markdown
//! page per layer and an index, generated so that it never disagrees with `blocks/`.
//!
//! The inputs are the compiled blocks (`ess specify compile --format json`), the blocks directory
//! itself (the layer of a domain is the number of the directory its file lies in,
//! `blocks/<N>-<layer>/<block>.yaml`), the contract documents of layer 1 (`contracts/<pack>/`)
//! and the format table (`format/format.json`, its `kinds` and `blocks`). Each block gets one
//! entry: its domain and file, its summary, the kinds an architecture names it by with the fields
//! of each, its entities with fields and types, lifecycle states and moves, its commands with the
//! actors that may run them and their outcomes, its events, its types and its views. Each contract
//! gets its operations, guarantees and KPIs. A kind whose block is neither a domain of the IR nor
//! a contract, and a domain whose file lies in no numbered directory, are refused by name: the
//! reference then does not exist rather than miss a block.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::process::ExitCode;

use serde_json::Value as Json;
use serde_norway::Value as Yaml;

const USAGE: &str = "usage: cloudspec reference --ir <blocks-ir.json> --blocks <dir> --contracts <dir> --format <format.json> --out <dir> [--source-base <url>]";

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
    summary: String,
    /// `[{name, summary, refusals, events}]`, or the ESS domain that declares the operations.
    operations: Vec<(String, String, Vec<String>, Vec<String>)>,
    domain: Option<String>,
    guarantees: Vec<(String, Vec<String>)>,
    kpis: Vec<[String; 4]>,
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
    let page = Page {
        ir: &ir,
        system: &system,
        base: base.as_deref(),
        actors: actors(&ir),
    };
    let write = |name: &str, text: String| {
        let path = out.join(name);
        std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))
    };
    write("index.md", index(&layers, &homes, &ir))?;
    for (i, layer) in layers.iter().enumerate() {
        write(
            &format!("{}.md", layer.dir),
            page.layer(layer, i + 1, &homes),
        )?;
    }
    Ok(ExitCode::SUCCESS)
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
            summary: s(&doc, "summary"),
            operations,
            domain,
            guarantees,
            kpis,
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

/// The page and anchor of each block's entry, by home (`<domain>` or `contract:<name>`).
fn places(layers: &[Layer], ir: &Json) -> BTreeMap<String, (String, String, u32)> {
    let mut out = BTreeMap::new();
    for layer in layers {
        let page = format!("{}.md", layer.dir);
        for c in &layer.contracts {
            out.insert(
                format!("contract:{}", c.name),
                (
                    page.clone(),
                    format!("[`{}`]({page}#{})", c.name, anchor(&c.name)),
                    layer.number,
                ),
            );
        }
        for (domain, _) in &layer.domains {
            let (h, a) = heading(ir, domain);
            out.insert(
                domain.clone(),
                (page.clone(), format!("[{h}]({page}#{a})"), layer.number),
            );
        }
    }
    out
}

fn index(layers: &[Layer], homes: &BTreeMap<String, Vec<Kinds>>, ir: &Json) -> String {
    let mut out = front(
        "Building blocks",
        "/blocks",
        0,
        "Every block of blocks/ and every contract of contracts/, one page per layer, generated from the compiled blocks.",
        None,
    );
    out.push_str("# Building blocks\n\n");
    out.push_str(
        "Each block with the kinds a part of an architecture names it by, its entities with their \
         fields and lifecycles, its commands with the actors that may run them and their outcomes, its events, types and views; each \
         contract with its operations, guarantees and KPIs. `task site` writes them with \
         `cloudspec reference` from the output of `ess specify compile`, the contract documents \
         and `crates/cloudspec/format/format.json`, so they never disagree with `blocks/`.\n\n",
    );
    let places = places(layers, ir);
    out.push_str("| layer | blocks |\n|---|---|\n");
    for layer in layers {
        let page = format!("{}.md", layer.dir);
        let mut items: Vec<&str> = Vec::new();
        for c in &layer.contracts {
            items.push(&places[&format!("contract:{}", c.name)].1);
        }
        for (domain, _) in &layer.domains {
            items.push(&places[domain].1);
        }
        // The link names the page by its title, apart from the format page of the layer.
        let _ = writeln!(
            out,
            "| [{} blocks]({page}) | {} |",
            title(layer),
            items.join(", ")
        );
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
        let (_, link, number) = &places[home];
        let _ = writeln!(out, "| {} | {link}, layer {number} |", code(kind));
    }
    out
}

struct Page<'a> {
    ir: &'a Json,
    system: &'a str,
    base: Option<&'a str>,
    actors: BTreeMap<String, Vec<String>>,
}

impl Page<'_> {
    /// A name without the system's prefix: `cloud.scope.Scope` is `scope.Scope`.
    fn short<'n>(&self, name: &'n str) -> &'n str {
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

    fn layer(
        &self,
        layer: &Layer,
        position: usize,
        homes: &BTreeMap<String, Vec<Kinds>>,
    ) -> String {
        // The page is told apart from the format page of its layer, which carries the layer's name.
        let t = format!("{} blocks", title(layer));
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
        let mut out = front(
            &t,
            &format!("/blocks/{}", layer.dir),
            position,
            &format!(
                "{what} of layer {}, generated from {shown} by cloudspec reference; the layer and \
                 what it may depend on are in the stack of the architecture format.",
                layer.number
            ),
            Some((&shown, url)),
        );
        let _ = writeln!(out, "# {t}\n");
        for c in &layer.contracts {
            self.contract(&mut out, c, homes.get(&format!("contract:{}", c.name)));
        }
        for (domain, file) in &layer.domains {
            self.block(&mut out, domain, file, homes.get(domain));
        }
        out
    }

    fn contract(&self, out: &mut String, c: &Contract, kinds: Option<&Vec<Kinds>>) {
        let _ = writeln!(out, "## `{}`\n", c.name);
        let _ = writeln!(
            out,
            "Pack `{}`, version {}, {}.\n\n{}\n",
            c.pack,
            c.version,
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
        let _ = writeln!(out, "#### {}\n", code(self.short(name)));
        if let Some(s) = e["naming"]["summary"].as_str() {
            let _ = writeln!(out, "{}\n", text(s));
        }
        out.push_str("| field | type |\n|---|---|\n");
        let id = &e["identity"];
        if let Some(n) = id["name"].as_str() {
            let _ = writeln!(
                out,
                "| {} (identity) | {} |",
                code(n),
                self.ty(&id["type_ref"])
            );
        }
        for f in e["fields"].as_array().into_iter().flatten() {
            let _ = writeln!(
                out,
                "| {} | {} |",
                code(f["name"].as_str().unwrap_or_default()),
                self.ty(&f["type_ref"])
            );
        }
        out.push('\n');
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
            out.push_str("| move | from | to |\n|---|---|---|\n");
            for m in moves {
                let from: Vec<&str> = m["from"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Json::as_str)
                    .collect();
                let _ = writeln!(
                    out,
                    "| {} | {} | {} |",
                    code(m["name"].as_str().unwrap_or_default()),
                    codes(&from),
                    code(m["to"].as_str().unwrap_or_default())
                );
            }
            out.push('\n');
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
