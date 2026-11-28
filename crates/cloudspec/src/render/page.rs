//! One self-contained HTML page for a page model: the stylesheet, the script and the SVG inline,
//! the model embedded as JSON, nothing loaded from the network. The output is a function of the
//! model only.
//!
//! The page shell follows agenticspec's `crates/agenticspec-render/src/lib.rs` at commit 1696df9
//! (Apache-2.0): the header with its facts and theme switch, the graph card with its legend, the
//! side panel of part details the vendored script drives, the tables. Changed: it reads the
//! neutral page model instead of an agenticspec architecture, lists ports, marks and panels, and
//! adds the few styles of regions, ports and refusals (`EXTRA`) after the vendored stylesheet.

use std::fmt::Write as _;

use super::graph::{self, esc, is_refusal, look, px, GROUPS};
use super::model::{Node, Page, Panel};

const CSS: &str = include_str!("../../assets/agenticspec-render/page.css");
const JS: &str = include_str!("../../assets/agenticspec-render/page.js");

/// Styles for what agenticspec's page has no class for: regions, ports, refusal marks, counted
/// edges. Built on the vendored stylesheet's colour variables.
const EXTRA: &str = ".region > .region-bg { fill: var(--c); fill-opacity: 0.045; stroke: var(--c); stroke-opacity: 0.55; stroke-width: 1.2; }
.region.per > .region-bg { stroke-dasharray: 6 4; }
.region-name { font-size: 12px; font-weight: 600; }
.region-sub { font-size: 11px; fill: var(--muted); }
.port-dot { fill: var(--c); stroke: var(--surface); stroke-width: 1.5; }
.port.refused .port-dot, .unresolved-end { fill: var(--critical); }
.unresolved, .refusal-ring { fill: none; stroke: var(--critical); stroke-width: 1.4; stroke-dasharray: 3 3; }
.via { fill: var(--accent-text); }
.rule { fill: var(--bad-text); font-weight: 600; }
.edge.multi { stroke-width: 2; }
.swatch.region-sample { width: 16px; background: transparent; border: 1.2px solid var(--s2); border-radius: 4px; }
.swatch.refusal-sample { width: 16px; background: transparent; border: 1.5px dashed var(--critical); border-radius: 4px; }
.refused-text { color: var(--bad-text); }
";

/// The page for this model.
pub fn render(page: &Page) -> String {
    let g = graph::render(page);
    let mut h = String::with_capacity(96 * 1024);
    let _ = write!(
        h,
        "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<meta name=\"color-scheme\" content=\"light dark\">\n<title>{} — architecture</title>\n<style>\n{CSS}{EXTRA}</style>\n</head>\n<body>\n",
        esc(&page.title)
    );
    header(&mut h, page);
    h.push_str("<main>\n<section class=\"top-grid\" aria-label=\"Architecture\">\n<div class=\"card graph-card\"><div class=\"card-head\"><h2>Parts and links</h2><span class=\"hint\">Select a part for its properties, ports and marks</span></div><div class=\"card-body\">");
    legend(&mut h, page);
    let _ = write!(
        h,
        "<div class=\"graph-wrap\" style=\"--graph-w:{}px\">{}</div>",
        px(g.width),
        g.svg
    );
    h.push_str("<ul class=\"sr-only\" aria-label=\"Links\">");
    for e in &page.edges {
        let count = if e.count > 1 {
            format!(" ({} links)", e.count)
        } else {
            String::new()
        };
        let _ = write!(
            h,
            "<li>{} sends {} to {}{}</li>",
            esc(&e.from),
            esc(&e.label),
            esc(&e.to),
            count
        );
    }
    h.push_str("</ul></div></div>\n<aside class=\"side\">");
    details(&mut h, page);
    h.push_str("</aside>\n</section>\n");
    for p in &page.panels {
        panel(&mut h, p);
    }
    h.push_str("</main>\n");
    let _ = writeln!(
        h,
        "<footer>{} · page assets of agenticspec-render, self-contained, no network</footer>",
        esc(&page.format)
    );
    let json = serde_json::to_string(page)
        .unwrap_or_else(|_| "{}".into())
        .replace('<', "\\u003c");
    let _ = write!(
        h,
        "<script id=\"render-model\" type=\"application/json\">{json}</script>\n<script>\n{JS}</script>\n</body>\n</html>\n"
    );
    h
}

fn refusals(page: &Page) -> usize {
    page.marks.iter().filter(|m| is_refusal(m)).count()
}

fn header(h: &mut String, page: &Page) {
    let _ = write!(
        h,
        "<header class=\"top\"><div class=\"title\"><div class=\"eyebrow\">Architecture</div><h1>{}</h1>",
        esc(&page.title)
    );
    if !page.summary.is_empty() {
        let _ = write!(h, "<p class=\"summary\">{}</p>", esc(&page.summary));
    }
    let links: u32 = page.edges.iter().map(|e| e.count).sum();
    let mut facts = vec![
        format!("{} parts", page.nodes.len()),
        format!("{links} links"),
        format!("{} ports", page.ports.len()),
    ];
    let border: Vec<&str> = page
        .nodes
        .iter()
        .filter(|n| n.badges.iter().any(|b| b.name == "border"))
        .map(|n| n.id.as_str())
        .collect();
    if !border.is_empty() {
        facts.push(format!("border: {}", border.join(", ")));
    }
    let r = refusals(page);
    if r > 0 {
        facts.push(format!("{r} refusals"));
    }
    h.push_str("<ul class=\"facts\">");
    for f in facts {
        let _ = write!(h, "<li>{}</li>", esc(&f));
    }
    h.push_str("</ul></div><div class=\"segmented\" role=\"group\" aria-label=\"Theme\"><button type=\"button\" data-theme-choice=\"system\" aria-pressed=\"true\">System</button><button type=\"button\" data-theme-choice=\"light\" aria-pressed=\"false\">Light</button><button type=\"button\" data-theme-choice=\"dark\" aria-pressed=\"false\">Dark</button></div></header>\n");
}

fn legend(h: &mut String, page: &Page) {
    h.push_str("<ul class=\"legend\" aria-label=\"Legend\">");
    for g in GROUPS {
        if page.nodes.iter().any(|n| n.group == g) {
            let _ = write!(
                h,
                "<li><span class=\"swatch f-{}\"></span>{g}</li>",
                look(g).0
            );
        }
    }
    if !page.regions.is_empty() {
        h.push_str("<li><span class=\"swatch region-sample\"></span>region (dashed: one per instance)</li>");
    }
    if page
        .nodes
        .iter()
        .any(|n| n.badges.iter().any(|b| b.name == "border"))
    {
        h.push_str("<li><span class=\"swatch border-sample\"></span>border: faces outside</li>");
    }
    if refusals(page) > 0 {
        h.push_str("<li><span class=\"swatch refusal-sample\"></span>refused</li>");
    }
    h.push_str("</ul>");
}

fn details(h: &mut String, page: &Page) {
    h.push_str("<div class=\"card details\"><div class=\"card-head\"><h2>Part</h2><span class=\"hint\" id=\"pin-hint\">hover or select</span></div><div class=\"card-body\" aria-live=\"polite\">");
    h.push_str("<section class=\"detail\" data-detail=\"\"><p class=\"muted\">Point at a part, or move to it with Tab and press Enter, to see its properties, ports, marks and links.</p><dl class=\"kv\">");
    let mut groups: Vec<&str> = page.nodes.iter().map(|n| n.group.as_str()).collect();
    groups.sort_unstable();
    groups.dedup();
    let _ = write!(h, "<dt>groups</dt><dd>{}</dd>", esc(&groups.join(", ")));
    let mut regions = Vec::new();
    let mut stack: Vec<&super::model::Region> = page.regions.iter().collect();
    while let Some(r) = stack.pop() {
        regions.push(r.id.as_str());
        stack.extend(r.regions.iter().rev());
    }
    if !regions.is_empty() {
        let _ = write!(h, "<dt>regions</dt><dd>{}</dd>", esc(&regions.join(", ")));
    }
    h.push_str("</dl></section>");
    for n in &page.nodes {
        detail(h, page, n);
    }
    h.push_str("</div></div>");
}

fn detail(h: &mut String, page: &Page, n: &Node) {
    let _ = write!(
        h,
        "<section class=\"detail\" data-detail=\"{}\" hidden><div class=\"detail-head\"><span class=\"swatch f-{}\"></span><h3>{}</h3></div><p class=\"muted\">{}</p><dl class=\"kv\">",
        esc(&n.id),
        look(&n.group).0,
        esc(&n.label),
        esc(&n.group)
    );
    if let Some(r) = &n.region {
        let _ = write!(h, "<dt>region</dt><dd>{}</dd>", esc(r));
    }
    for b in &n.badges {
        let _ = write!(
            h,
            "<dt>{}</dt><dd>{}</dd>",
            esc(&b.name.replace('_', " ")),
            esc(&b.value)
        );
    }
    h.push_str("</dl>");
    let marks: Vec<_> = page
        .marks
        .iter()
        .filter(|m| m.target.node == n.id)
        .collect();
    if marks.iter().any(|m| is_refusal(m)) {
        h.push_str("<h4>Refusals</h4><ul class=\"links\">");
        for m in marks.iter().filter(|m| is_refusal(m)) {
            let on = m
                .target
                .port
                .as_ref()
                .map(|p| format!(" <span class=\"muted\">port {}</span>", esc(p)))
                .unwrap_or_default();
            let _ = write!(
                h,
                "<li><span class=\"refused-text\">{}</span>{on} <span class=\"muted\">{}</span></li>",
                esc(&m.name),
                esc(&m.detail)
            );
        }
        h.push_str("</ul>");
    }
    let edges: Vec<_> = page
        .edges
        .iter()
        .filter(|e| e.from == n.id || e.to == n.id)
        .collect();
    if !edges.is_empty() {
        h.push_str("<h4>Links</h4><ul class=\"links\">");
        for e in edges {
            let count = if e.count > 1 {
                format!(" <span class=\"muted\">×{}</span>", e.count)
            } else {
                String::new()
            };
            let _ = write!(
                h,
                "<li>{} <span class=\"muted\">→</span> {} <span class=\"carries\">{}</span>{count}</li>",
                esc(&e.from),
                esc(&e.to),
                esc(&e.label)
            );
        }
        h.push_str("</ul>");
    }
    for p in page
        .panels
        .iter()
        .filter(|p| p.columns.first().map(String::as_str) == Some("part"))
    {
        let rows: Vec<&Vec<String>> = p.rows.iter().filter(|r| r.first() == Some(&n.id)).collect();
        if rows.is_empty() {
            continue;
        }
        let _ = write!(
            h,
            "<h4>{}</h4><div class=\"table-wrap\"><table class=\"data mini\"><thead><tr>",
            esc(&p.title)
        );
        for c in &p.columns[1..] {
            let _ = write!(h, "<th>{}</th>", esc(c));
        }
        h.push_str("</tr></thead><tbody>");
        for r in rows {
            h.push_str("<tr>");
            for (c, v) in p.columns.iter().zip(r).skip(1) {
                cell(h, c, v);
            }
            h.push_str("</tr>");
        }
        h.push_str("</tbody></table></div>");
    }
    h.push_str("</section>");
}

fn cell(h: &mut String, column: &str, v: &str) {
    let status = match (column, v) {
        ("status", "mapped") => Some("good"),
        ("status", "mapped_with_loss") => Some("ok"),
        ("status", "refused") => Some("out"),
        _ => None,
    };
    match status {
        Some(s) => {
            let _ = write!(
                h,
                "<td><span class=\"status {s}\"><span class=\"dot\"></span>{}</span></td>",
                esc(v)
            );
        }
        None => {
            let _ = write!(h, "<td>{}</td>", esc(v));
        }
    }
}

fn panel(h: &mut String, p: &Panel) {
    let _ = write!(
        h,
        "<section class=\"card section-gap\" aria-label=\"{t}\"><div class=\"card-head\"><h2>{t}</h2><span class=\"hint\">{} rows</span></div><div class=\"table-wrap\"><table class=\"data\"><thead><tr>",
        p.rows.len(),
        t = esc(&p.title)
    );
    for c in &p.columns {
        let _ = write!(h, "<th>{}</th>", esc(c));
    }
    h.push_str("</tr></thead><tbody>");
    for r in &p.rows {
        h.push_str("<tr>");
        for (c, v) in p.columns.iter().zip(r) {
            cell(h, c, v);
        }
        h.push_str("</tr>");
    }
    h.push_str("</tbody></table></div></section>\n");
}
