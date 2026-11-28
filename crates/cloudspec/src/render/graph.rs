//! The page model as an SVG graph, laid out deterministically.
//!
//! Ported from agenticspec, `crates/agenticspec-render/src/graph.rs` and `src/fmt.rs` at commit
//! 1696df9 (Apache-2.0, the license of this repository). Kept: the card (icon tile, name,
//! subtitle, count badge, border mark and tag, property rows), the edge label pill, the edge
//! path with its arrow markers, the spreading of edge ends along a card side, the isotonic
//! placement (`pava`) of the labels of one row, the text width estimates and the colour
//! families, so the page reads like agenticspec's. Changed: rows come from the links (a node
//! sits one row below the nodes that link to it) instead of block layers; regions are drawn
//! as nested boxes, each a band of columns, holding their nodes and sub-regions; a card lists
//! its ports and the marks on them; parallel edges are one edge with a count; channel cards and
//! marked places are gone.

use std::fmt::Write as _;

use super::model::{Edge, Mark, Node, Page, Region};

const MARGIN: f64 = 18.0;
const PAD: f64 = 12.0;
const ICON: f64 = 30.0;
const HEAD: f64 = 52.0;
const PROP: f64 = 17.0;
const MIN_W: f64 = 168.0;
const PILL_H: f64 = 20.0;
const NODE_GAP: f64 = 40.0;
const COL_GAP: f64 = 36.0;
const RPAD: f64 = 14.0;
const RHEAD: f64 = 30.0;
const RFOOT: f64 = 12.0;
const LABEL_ROW: f64 = 60.0;
const STUB: f64 = 22.0;

/// Text for an HTML text node or a quoted attribute.
pub fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

/// Estimated width in pixels of `s` in the page's sans-serif face.
pub fn text_w(s: &str, size: f64, bold: bool) -> f64 {
    let em: f64 = s
        .chars()
        .map(|c| match c {
            'i' | 'j' | 'l' | '.' | ',' | '\'' | ':' | ';' | '|' | '!' | ' ' | 'I' => 0.30,
            'f' | 't' | 'r' | '(' | ')' | '[' | ']' | '-' => 0.40,
            'm' | 'w' | 'M' | 'W' | '…' | '—' => 0.88,
            '_' => 0.55,
            'A'..='Z' => 0.70,
            '0'..='9' => 0.60,
            _ => 0.58,
        })
        .sum();
    em * size * if bold { 1.07 } else { 1.0 }
}

fn mono_w(s: &str, size: f64) -> f64 {
    s.chars().count() as f64 * 0.62 * size
}

/// A coordinate with at most one decimal.
pub fn px(n: f64) -> String {
    let r = (n * 10.0).round() / 10.0;
    if r.fract() == 0.0 {
        format!("{}", r as i64)
    } else {
        format!("{r:.1}")
    }
}

/// Colour family (a class of the vendored stylesheet), icon and legend text of a node group.
pub fn look(group: &str) -> (&'static str, &'static str) {
    match group {
        "actor" => ("principal", "M7 6.6a2.4 2.4 0 1 0 0-4.8 2.4 2.4 0 0 0 0 4.8zM2.4 12.6c0-2.6 2-4.2 4.6-4.2s4.6 1.6 4.6 4.2"),
        "edge" => ("collab", "M2 2.5v9M5 7h7M9 4l3 3-3 3"),
        "workload" => ("agent", "M4 2.5v9l7.5-4.5z"),
        "stream" => ("intel", "M2 3.8l1.4 1.4L6 2.6M2 9l1.4 1.4L6 7.8M8 4.2h4.5M8 9.4h4.5"),
        "need" => ("capability", "M9.6 1.8a3 3 0 0 0-3.4 4.1L2 10.1 3.9 12l4.2-4.2a3 3 0 0 0 4.1-3.4L10.4 6.2 8.6 5.4 7.8 3.6z"),
        "resource" => ("resource", "M2 2.5h10v2.5H2zM2 6.25h10v2.5H2zM2 10h10v2H2z"),
        "region" => ("place", "M1.5 3.5h4l1.5 1.5h5.5v6.5h-11z"),
        _ => ("other", "M7 12A5 5 0 1 0 7 2a5 5 0 0 0 0 10z"),
    }
}

/// Groups in legend order.
pub const GROUPS: [&str; 7] = [
    "actor", "edge", "workload", "stream", "need", "resource", "other",
];

/// Isotonic regression (pool adjacent violators): the closest non-decreasing sequence.
fn pava(target: &[f64], weight: &[f64]) -> Vec<f64> {
    let mut blocks: Vec<(f64, f64, usize)> = Vec::new();
    for (i, &t) in target.iter().enumerate() {
        blocks.push((t * weight[i], weight[i], 1));
        while blocks.len() > 1 {
            let n = blocks.len();
            let (s1, w1, c1) = blocks[n - 2];
            let (s2, w2, c2) = blocks[n - 1];
            if s1 / w1 > s2 / w2 {
                blocks.truncate(n - 2);
                blocks.push((s1 + s2, w1 + w2, c1 + c2));
            } else {
                break;
            }
        }
    }
    let mut out = Vec::with_capacity(target.len());
    for (s, w, c) in blocks {
        out.extend(std::iter::repeat_n(s / w, c));
    }
    out
}

struct PortRow {
    name: String,
    text_k: String,
    out: bool,
    via: Option<String>,
    refused: Vec<(String, String)>,
}

impl PortRow {
    fn width(&self) -> f64 {
        let mut w =
            10.0 + text_w(&self.text_k, 11.5, false) + 6.0 + text_w(&self.name, 11.5, false);
        if let Some(v) = &self.via {
            w += text_w(&format!(" via {v}"), 11.5, false);
        }
        for (r, _) in &self.refused {
            w += text_w(&format!(" {r}"), 11.5, false);
        }
        w
    }
}

struct Card {
    node: usize,
    w: f64,
    h: f64,
    sub: String,
    count: Option<String>,
    border: bool,
    props: Vec<(String, String)>,
    ports: Vec<PortRow>,
    refusals: Vec<(String, String)>,
    x: f64,
    y: f64,
}

fn badge_w(count: &str) -> f64 {
    mono_w(&format!("×{count}"), 11.0) + 12.0
}

fn tag_w() -> f64 {
    text_w("border", 10.5, false) + 14.0
}

/// A refusal is every mark but `transport`.
pub fn is_refusal(m: &Mark) -> bool {
    m.name != "transport"
}

impl Card {
    fn new(page: &Page, node: usize) -> Self {
        let n = &page.nodes[node];
        let badge = |k: &str| {
            n.badges
                .iter()
                .find(|b| b.name == k)
                .map(|b| b.value.clone())
        };
        let border = badge("border").is_some();
        let count = badge("replicas");
        let sub = match badge("kind") {
            Some(k) => format!("{} · {k}", n.group),
            None => n.group.clone(),
        };
        let props: Vec<(String, String)> = n
            .badges
            .iter()
            .filter(|b| !["kind", "replicas", "border", "block"].contains(&b.name.as_str()))
            .map(|b| (b.name.replace('_', " "), b.value.clone()))
            .collect();
        let marks_on = |port: Option<&str>| -> Vec<&Mark> {
            page.marks
                .iter()
                .filter(|m| m.target.node == n.id && m.target.port.as_deref() == port)
                .collect()
        };
        let ports: Vec<PortRow> = page
            .ports
            .iter()
            .filter(|p| p.node == n.id)
            .map(|p| {
                let ms = marks_on(Some(&p.name));
                PortRow {
                    name: p.name.clone(),
                    text_k: format!("{} {}", p.direction, p.kind),
                    out: p.direction == "out",
                    via: ms.iter().find(|m| !is_refusal(m)).map(|m| m.detail.clone()),
                    refused: ms
                        .iter()
                        .filter(|m| is_refusal(m))
                        .map(|m| (m.name.clone(), m.detail.clone()))
                        .collect(),
                }
            })
            .collect();
        let refusals: Vec<(String, String)> = marks_on(None)
            .iter()
            .filter(|m| is_refusal(m))
            .map(|m| (m.name.clone(), m.detail.clone()))
            .collect();
        let name_w = text_w(&n.label, 13.5, true);
        let bw = count.as_ref().map(|c| badge_w(c) + 8.0).unwrap_or(0.0);
        let tag = if border { tag_w() + 8.0 } else { 0.0 };
        let mut inner = ICON + 10.0 + (name_w + bw).max(text_w(&sub, 11.5, false) + tag);
        for (k, v) in &props {
            inner = inner.max(text_w(k, 11.5, false) + 6.0 + text_w(v, 11.5, false));
        }
        for p in &ports {
            inner = inner.max(p.width());
        }
        for (r, _) in &refusals {
            inner = inner.max(text_w(&format!("✕ {r}"), 11.5, false));
        }
        let w = (inner + 2.0 * PAD).max(MIN_W).ceil();
        let rows = props.len() + ports.len() + refusals.len();
        let h = if rows == 0 {
            HEAD
        } else {
            HEAD + rows as f64 * PROP + 6.0
        };
        Card {
            node,
            w,
            h,
            sub,
            count,
            border,
            props,
            ports,
            refusals,
            x: 0.0,
            y: 0.0,
        }
    }

    fn aria(&self, n: &Node) -> String {
        let mut s = format!("{}, {}", n.label, self.sub);
        if let Some(c) = &self.count {
            s.push_str(&format!(", replicas {c}"));
        }
        if self.border {
            s.push_str(", on the border");
        }
        if !self.ports.is_empty() {
            s.push_str(&format!(", {} ports", self.ports.len()));
        }
        let refused =
            self.refusals.len() + self.ports.iter().map(|p| p.refused.len()).sum::<usize>();
        if refused > 0 {
            s.push_str(&format!(", {refused} refusals"));
        }
        s
    }
}

/// A region's box: its band of columns and the rows its nodes occupy.
struct RBox {
    id: String,
    label: String,
    per: Option<String>,
    depth: usize,
    x: f64,
    w: f64,
    rows: Option<(usize, usize)>,
}

struct Layout<'a> {
    page: &'a Page,
    cards: Vec<Card>,
    row: Vec<usize>,
    rows_n: usize,
    boxes: Vec<RBox>,
}

impl Layout<'_> {
    fn own(&self, region: Option<&str>) -> Vec<usize> {
        let known = |r: &str| self.boxes.iter().any(|b| b.id == r);
        (0..self.cards.len())
            .filter(|&c| {
                let r = self.page.nodes[self.cards[c].node].region.as_deref();
                match region {
                    Some(id) => r == Some(id),
                    None => r.is_none_or(|r| !known(r)),
                }
            })
            .collect()
    }

    fn own_width(&self, own: &[usize]) -> f64 {
        (0..self.rows_n)
            .map(|r| {
                let cs: Vec<f64> = own
                    .iter()
                    .filter(|&&c| self.row[c] == r)
                    .map(|&c| self.cards[c].w)
                    .collect();
                cs.iter().sum::<f64>() + NODE_GAP * cs.len().saturating_sub(1) as f64
            })
            .fold(0.0, f64::max)
    }

    fn measure(&mut self, region: Option<&Region>, children: &[Region], depth: usize) -> f64 {
        let own = self.own(region.map(|r| r.id.as_str()));
        let own_w = self.own_width(&own);
        let mut cols: Vec<f64> = Vec::new();
        if own_w > 0.0 {
            cols.push(own_w);
        }
        for c in children {
            let w = self.measure(Some(c), &c.regions, depth + 1);
            cols.push(w);
        }
        let inner = cols.iter().sum::<f64>() + COL_GAP * cols.len().saturating_sub(1) as f64;
        match region {
            None => inner,
            Some(r) => {
                let head = 34.0
                    + text_w(&r.label, 12.0, true)
                    + 8.0
                    + text_w(&region_sub(r), 11.0, false)
                    + RPAD;
                let w = (inner + 2.0 * RPAD).max(head).ceil();
                self.boxes.push(RBox {
                    id: r.id.clone(),
                    label: r.label.clone(),
                    per: r.per.clone(),
                    depth,
                    x: 0.0,
                    w,
                    rows: None,
                });
                w
            }
        }
    }

    /// Place the nodes of `region` and its sub-regions in the band from `x0`; returns the rows
    /// used.
    fn place(
        &mut self,
        region: Option<&Region>,
        children: &[Region],
        x0: f64,
    ) -> Option<(usize, usize)> {
        let mut cx = x0 + if region.is_some() { RPAD } else { 0.0 };
        let own = self.own(region.map(|r| r.id.as_str()));
        let own_w = self.own_width(&own);
        let mut span: Option<(usize, usize)> = None;
        let add = |span: &mut Option<(usize, usize)>, r: (usize, usize)| {
            *span = Some(match *span {
                None => r,
                Some((a, b)) => (a.min(r.0), b.max(r.1)),
            });
        };
        if own_w > 0.0 {
            for r in 0..self.rows_n {
                let cs: Vec<usize> = own.iter().copied().filter(|&c| self.row[c] == r).collect();
                if cs.is_empty() {
                    continue;
                }
                add(&mut span, (r, r));
                let total = cs.iter().map(|&c| self.cards[c].w).sum::<f64>()
                    + NODE_GAP * (cs.len() - 1) as f64;
                let mut x = cx + (own_w - total) / 2.0;
                for c in cs {
                    self.cards[c].x = x.round();
                    x += self.cards[c].w + NODE_GAP;
                }
            }
            cx += own_w + COL_GAP;
        }
        for c in children {
            let w = self
                .boxes
                .iter()
                .find(|b| b.id == c.id)
                .map(|b| b.w)
                .unwrap_or(0.0);
            if let Some(r) = self.place(Some(c), &c.regions, cx) {
                add(&mut span, r);
            }
            cx += w + COL_GAP;
        }
        if let Some(r) = region {
            if let Some(b) = self.boxes.iter_mut().find(|b| b.id == r.id) {
                b.x = x0;
                b.rows = span;
            }
        }
        span
    }
}

fn region_sub(r: &Region) -> String {
    match &r.per {
        Some(p) => format!("region · one per {p}"),
        None => "region".into(),
    }
}

/// Rows from the edges: a node sits below every node that links to it; a node that only links
/// out sits right above the highest node it links to.
fn ranks(page: &Page) -> Vec<usize> {
    let n = page.nodes.len();
    let idx = |id: &str| page.nodes.iter().position(|x| x.id == id);
    let pairs: Vec<(usize, usize)> = page
        .edges
        .iter()
        .filter_map(|e| Some((idx(&e.from)?, idx(&e.to)?)))
        .filter(|(a, b)| a != b)
        .collect();
    let cap = n.saturating_sub(1);
    let mut rank = vec![0usize; n];
    for _ in 0..n {
        let mut moved = false;
        for &(a, b) in &pairs {
            let want = (rank[a] + 1).min(cap);
            if rank[b] < want {
                rank[b] = want;
                moved = true;
            }
        }
        if !moved {
            break;
        }
    }
    for _ in 0..n {
        let mut moved = false;
        for i in 0..n {
            if pairs.iter().any(|&(_, b)| b == i) {
                continue;
            }
            let lowest = pairs
                .iter()
                .filter(|&&(a, _)| a == i)
                .map(|&(_, b)| rank[b])
                .min();
            if let Some(m) = lowest {
                if m > 0 && rank[i] < m - 1 {
                    rank[i] = m - 1;
                    moved = true;
                }
            }
        }
        if !moved {
            break;
        }
    }
    let mut used: Vec<usize> = rank.clone();
    used.sort_unstable();
    used.dedup();
    rank.iter()
        .map(|r| used.iter().position(|u| u == r).unwrap_or(0))
        .collect()
}

pub struct Graph {
    pub svg: String,
    pub width: f64,
}

pub fn render(page: &Page) -> Graph {
    let cards: Vec<Card> = (0..page.nodes.len()).map(|i| Card::new(page, i)).collect();
    let row = ranks(page);
    let rows_n = row.iter().copied().max().map(|m| m + 1).unwrap_or(1);
    let mut lay = Layout {
        page,
        cards,
        row,
        rows_n,
        boxes: Vec::new(),
    };
    lay.measure(None, &page.regions, 0);
    lay.place(None, &page.regions, MARGIN);
    let Layout {
        mut cards,
        row,
        boxes,
        ..
    } = lay;

    // Vertical placement: a head zone above a row where a region starts, a foot zone below one
    // where a region ends, a label row between two rows.
    let depth = boxes.iter().map(|b| b.depth).max().unwrap_or(0) as f64;
    let mut row_top = vec![0.0; rows_n];
    let mut row_h = vec![0.0; rows_n];
    let mut label_y = vec![0.0; rows_n];
    let mut y = MARGIN;
    for r in 0..rows_n {
        if boxes.iter().any(|b| b.rows.map(|s| s.0) == Some(r)) {
            y += depth * RHEAD;
        }
        row_top[r] = y;
        row_h[r] = (0..cards.len())
            .filter(|&c| row[c] == r)
            .map(|c| cards[c].h)
            .fold(0.0, f64::max);
        y += row_h[r];
        if boxes.iter().any(|b| b.rows.map(|s| s.1) == Some(r)) {
            y += depth * RFOOT;
        }
        if r + 1 < rows_n {
            label_y[r] = y + LABEL_ROW / 2.0;
            y += LABEL_ROW;
        }
    }
    let height = (y + MARGIN).ceil().max(80.0);
    for (c, card) in cards.iter_mut().enumerate() {
        card.y = row_top[row[c]] + (row_h[row[c]] - card.h) / 2.0;
    }
    let card_of = |id: &str| cards.iter().position(|c| page.nodes[c.node].id == id);
    let cx = |c: usize| cards[c].x + cards[c].w / 2.0;

    // Labels across rows, in the label row under the upper end, placed without overlap.
    struct Across {
        edge: usize,
        upper: usize,
        lower: usize,
        lr: usize,
        x: f64,
        w: f64,
    }
    let mut across: Vec<Across> = Vec::new();
    let mut within: Vec<(usize, usize, usize)> = Vec::new();
    for (ei, e) in page.edges.iter().enumerate() {
        let (Some(a), Some(b)) = (card_of(&e.from), card_of(&e.to)) else {
            continue;
        };
        if a == b {
            continue;
        }
        if row[a] == row[b] {
            within.push((ei, a, b));
            continue;
        }
        let (upper, lower) = if row[a] < row[b] { (a, b) } else { (b, a) };
        across.push(Across {
            edge: ei,
            upper,
            lower,
            lr: row[upper],
            x: (cx(upper) + cx(lower)) / 2.0,
            w: pill_w(e),
        });
    }
    for lr in 0..rows_n {
        let mut members: Vec<usize> = (0..across.len()).filter(|&i| across[i].lr == lr).collect();
        members.sort_by(|&i, &j| across[i].x.total_cmp(&across[j].x).then(i.cmp(&j)));
        let mut offs = vec![0.0; members.len()];
        for k in 1..members.len() {
            offs[k] = offs[k - 1] + (across[members[k - 1]].w + across[members[k]].w) / 2.0 + 10.0;
        }
        let target: Vec<f64> = members
            .iter()
            .zip(&offs)
            .map(|(&i, o)| across[i].x - o)
            .collect();
        let placed = pava(&target, &vec![1.0; members.len()]);
        for (k, &i) in members.iter().enumerate() {
            across[i].x = (placed[k] + offs[k]).round();
        }
    }
    let width = cards
        .iter()
        .map(|c| c.x + c.w + STUB + 8.0)
        .chain(boxes.iter().map(|b| b.x + b.w))
        .chain(across.iter().map(|a| a.x + a.w / 2.0))
        .fold(0.0, f64::max)
        .ceil()
        + MARGIN;

    // Edge ends spread along a card side in the order of where they go.
    let mut ends: Vec<(usize, bool, usize, f64)> = Vec::new(); // card, bottom side, across, toward x
    for (i, a) in across.iter().enumerate() {
        ends.push((a.upper, true, i, a.x));
        ends.push((a.lower, false, i, a.x));
    }
    let mut end_x: Vec<(usize, bool, f64)> = Vec::new();
    for (ci, card) in cards.iter().enumerate() {
        for side in [true, false] {
            let mut es: Vec<&(usize, bool, usize, f64)> =
                ends.iter().filter(|e| e.0 == ci && e.1 == side).collect();
            es.sort_by(|a, b| a.3.total_cmp(&b.3).then(a.2.cmp(&b.2)));
            let m = es.len();
            let span = if m > 1 {
                (card.w - 40.0).min(26.0 * (m as f64 - 1.0))
            } else {
                0.0
            };
            for (j, e) in es.iter().enumerate() {
                let x = if m > 1 {
                    cx(ci) - span / 2.0 + span * j as f64 / (m as f64 - 1.0)
                } else {
                    cx(ci)
                };
                end_x.push((e.2, side, x));
            }
        }
    }

    let mut svg = String::new();
    let _ = write!(
        svg,
        "<svg class=\"graph\" viewBox=\"0 0 {w} {h}\" width=\"{w}\" height=\"{h}\" role=\"group\" aria-labelledby=\"graph-title graph-desc\">",
        w = px(width),
        h = px(height)
    );
    let _ = write!(
        svg,
        "<title id=\"graph-title\">Architecture {}</title><desc id=\"graph-desc\">{} parts in {} regions, rows following the links, {} links as arrows labelled by what they carry. The list of links follows the graph as text.</desc>",
        esc(&page.title),
        page.nodes.len(),
        boxes.len(),
        page.edges.len()
    );
    svg.push_str("<defs><marker id=\"arrow\" viewBox=\"0 0 10 10\" refX=\"9\" refY=\"5\" markerWidth=\"7\" markerHeight=\"7\" orient=\"auto-start-reverse\"><path d=\"M0 0L10 5L0 10z\" class=\"arrowhead\"/></marker><marker id=\"arrow-hot\" viewBox=\"0 0 10 10\" refX=\"9\" refY=\"5\" markerWidth=\"7\" markerHeight=\"7\" orient=\"auto-start-reverse\"><path d=\"M0 0L10 5L0 10z\" class=\"arrowhead hot\"/></marker></defs>");

    // Regions, outermost first.
    svg.push_str("<g class=\"regions\">");
    let mut order: Vec<&RBox> = boxes.iter().collect();
    order.sort_by_key(|b| b.depth);
    for b in order {
        let (r0, r1) = b.rows.unwrap_or((0, 0));
        let k = depth - b.depth as f64 + 1.0;
        let top = row_top[r0] - k * RHEAD;
        let bottom = row_top[r1] + row_h[r1] + k * RFOOT;
        let (fam, icon) = look("region");
        let _ = write!(
            svg,
            "<g class=\"region f-{fam}{}\" data-region=\"{}\"><title>{}</title><rect class=\"region-bg\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"14\"/>",
            if b.per.is_some() { " per" } else { "" },
            esc(&b.id),
            esc(&format!("{}, {}", b.label, region_sub_of(b))),
            px(b.x),
            px(top),
            px(b.w),
            px(bottom - top)
        );
        icon_tile(&mut svg, icon, b.x + 10.0, top + 6.0, 18.0);
        let _ = write!(
            svg,
            "<text class=\"region-name\" x=\"{}\" y=\"{}\">{}</text><text class=\"region-sub\" x=\"{}\" y=\"{}\">{}</text></g>",
            px(b.x + 34.0),
            px(top + 19.0),
            esc(&b.label),
            px(b.x + 34.0 + text_w(&b.label, 12.0, true) + 8.0),
            px(top + 19.0),
            esc(&region_sub_of(b))
        );
    }
    svg.push_str("</g>");

    // Edges across rows.
    svg.push_str("<g class=\"edges\">");
    for (i, a) in across.iter().enumerate() {
        let e = &page.edges[a.edge];
        let ux = end_x
            .iter()
            .find(|p| p.0 == i && p.1)
            .map(|p| p.2)
            .unwrap_or(cx(a.upper));
        let lx = end_x
            .iter()
            .find(|p| p.0 == i && !p.1)
            .map(|p| p.2)
            .unwrap_or(cx(a.lower));
        let ly = label_y[a.lr];
        let mut pts = [
            (ux, cards[a.upper].y + cards[a.upper].h),
            (a.x, ly - PILL_H / 2.0),
            (a.x, ly + PILL_H / 2.0),
            (lx, cards[a.lower].y - 1.0),
        ];
        if card_of(&e.from) != Some(a.upper) {
            pts[0].1 += 1.0;
            pts.reverse();
        }
        let mut d = format!("M{} {}", px(pts[0].0), px(pts[0].1));
        for w in pts.windows(2) {
            let ((x1, y1), (x2, y2)) = (w[0], w[1]);
            if (x1 - x2).abs() < 0.5 {
                let _ = write!(d, "L{} {}", px(x2), px(y2));
            } else {
                let ym = (y1 + y2) / 2.0;
                let _ = write!(
                    d,
                    "C{} {} {} {} {} {}",
                    px(x1),
                    px(ym),
                    px(x2),
                    px(ym),
                    px(x2),
                    px(y2)
                );
            }
        }
        edge_path(&mut svg, &d, e);
    }
    // Edges within a row: a straight line between neighbours, else an arc above.
    let mut row_labels: Vec<(f64, f64, usize)> = Vec::new();
    for (k, &(ei, a, b)) in within.iter().enumerate() {
        let e = &page.edges[ei];
        let (l, r) = if cards[a].x <= cards[b].x {
            (a, b)
        } else {
            (b, a)
        };
        let between = (0..cards.len())
            .any(|c| row[c] == row[l] && cards[c].x > cards[l].x && cards[c].x < cards[r].x);
        let from_left = l == a;
        if !between {
            let y = cards[l].y + cards[l].h.min(cards[r].h) / 2.0;
            let x1 = cards[l].x + cards[l].w + 1.0;
            let x2 = cards[r].x - 1.0;
            let (sx, ex) = if from_left { (x1, x2) } else { (x2, x1) };
            edge_path(
                &mut svg,
                &format!("M{} {}L{} {}", px(sx), px(y), px(ex), px(y)),
                e,
            );
            row_labels.push(((x1 + x2) / 2.0, y, ei));
        } else {
            let top = cards[l].y.min(cards[r].y);
            let lift = 46.0 + 22.0 * k as f64;
            let (sx, ex) = if from_left {
                (cx(l), cx(r))
            } else {
                (cx(r), cx(l))
            };
            let d = format!(
                "M{} {}C{} {} {} {} {} {}",
                px(sx),
                px(top),
                px(sx),
                px(top - lift),
                px(ex),
                px(top - lift),
                px(ex),
                px(top - 1.0)
            );
            edge_path(&mut svg, &d, e);
            row_labels.push(((cx(l) + cx(r)) / 2.0, top - lift * 0.75, ei));
        }
    }
    svg.push_str("</g>");

    svg.push_str("<g class=\"labels\">");
    for a in &across {
        pill(&mut svg, a.x, label_y[a.lr], &page.edges[a.edge]);
    }
    for &(x, y, ei) in &row_labels {
        pill(&mut svg, x, y, &page.edges[ei]);
    }
    svg.push_str("</g>");

    svg.push_str("<g class=\"nodes\">");
    for card in &cards {
        draw_card(&mut svg, page, card);
    }
    svg.push_str("</g></svg>");
    Graph { svg, width }
}

fn region_sub_of(b: &RBox) -> String {
    match &b.per {
        Some(p) => format!("region · one per {p}"),
        None => "region".into(),
    }
}

fn pill_w(e: &Edge) -> f64 {
    let base = text_w(&e.label, 11.5, false) + 18.0;
    if e.count > 1 {
        base + badge_w(&e.count.to_string()) + 2.0
    } else {
        base
    }
}

fn edge_path(svg: &mut String, d: &str, e: &Edge) {
    let count = if e.count > 1 {
        format!(" ×{}", e.count)
    } else {
        String::new()
    };
    let _ = write!(
        svg,
        "<path class=\"edge{}\" d=\"{d}\" data-from=\"{}\" data-to=\"{}\" data-count=\"{}\"><title>{} → {}: {}{}</title></path>",
        if e.count > 1 { " multi" } else { "" },
        esc(&e.from),
        esc(&e.to),
        e.count,
        esc(&e.from),
        esc(&e.to),
        esc(&e.label),
        count
    );
}

fn pill(svg: &mut String, cx: f64, cy: f64, e: &Edge) {
    let w = pill_w(e);
    let (x, y) = (cx - w / 2.0, cy - PILL_H / 2.0);
    let tw = text_w(&e.label, 11.5, false) + 18.0;
    let _ = write!(
        svg,
        "<g class=\"pill\"><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{PILL_H}\" rx=\"10\"/><text x=\"{}\" y=\"{}\" text-anchor=\"middle\">{}</text>",
        px(x),
        px(y),
        px(w),
        px(x + tw / 2.0),
        px(cy + 4.0),
        esc(&e.label)
    );
    if e.count > 1 {
        let c = e.count.to_string();
        let bw = badge_w(&c);
        let bx = x + w - bw - 2.0;
        let _ = write!(
            svg,
            "<g class=\"badge count\"><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"16\" rx=\"8\"/><text x=\"{}\" y=\"{}\" text-anchor=\"middle\">×{c}</text></g>",
            px(bx),
            px(y + 2.0),
            px(bw),
            px(bx + bw / 2.0),
            px(cy + 4.0)
        );
    }
    svg.push_str("</g>");
}

fn icon_tile(svg: &mut String, icon: &str, x: f64, y: f64, size: f64) {
    let scale = size / 30.0;
    let _ = write!(
        svg,
        "<rect class=\"icon-bg\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\"/><path class=\"icon\" transform=\"translate({} {}) scale({})\" d=\"{}\"/>",
        px(x),
        px(y),
        px(size),
        px(size),
        px(7.0 * scale),
        px(x + 8.0 * scale),
        px(y + 8.0 * scale),
        (scale * 100.0).round() / 100.0,
        icon
    );
}

fn draw_card(svg: &mut String, page: &Page, card: &Card) {
    let n = &page.nodes[card.node];
    let (fam, icon) = look(&n.group);
    let (x, y) = (card.x, card.y);
    let refused = !card.refusals.is_empty() || card.ports.iter().any(|p| !p.refused.is_empty());
    let _ = write!(
        svg,
        "<g class=\"node f-{fam}{}{}\" data-part=\"{}\">",
        if card.border { " on-border" } else { "" },
        if refused { " has-refusal" } else { "" },
        esc(&n.id),
    );
    if card.border {
        let _ = write!(
            svg,
            "<rect class=\"border-mark\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"14\"/>",
            px(x - 5.0),
            px(y - 5.0),
            px(card.w + 10.0),
            px(card.h + 10.0)
        );
    }
    if !card.refusals.is_empty() {
        let g = if card.border { 9.0 } else { 5.0 };
        let _ = write!(
            svg,
            "<rect class=\"refusal-ring\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"14\"/>",
            px(x - g),
            px(y - g),
            px(card.w + 2.0 * g),
            px(card.h + 2.0 * g)
        );
    }
    let _ = write!(
        svg,
        "<rect class=\"card-bg\" tabindex=\"0\" role=\"button\" aria-pressed=\"false\" aria-label=\"{}\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"10\"/>",
        esc(&card.aria(n)),
        px(x),
        px(y),
        px(card.w),
        px(card.h)
    );
    icon_tile(svg, icon, x + PAD, y + PAD, ICON);
    let tx = x + PAD + ICON + 10.0;
    let _ = write!(
        svg,
        "<text class=\"name\" x=\"{}\" y=\"{}\">{}</text><text class=\"sub\" x=\"{}\" y=\"{}\">{}</text>",
        px(tx),
        px(y + PAD + 12.0),
        esc(&n.label),
        px(tx),
        px(y + PAD + 27.0),
        esc(&card.sub)
    );
    if let Some(c) = &card.count {
        let bw = badge_w(c);
        let bx = x + card.w - PAD - bw;
        let _ = write!(
            svg,
            "<g class=\"badge\"><title>replicas {}</title><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"18\" rx=\"9\"/><text x=\"{}\" y=\"{}\" text-anchor=\"middle\">×{}</text></g>",
            esc(c),
            px(bx),
            px(y + PAD - 1.0),
            px(bw),
            px(bx + bw / 2.0),
            px(y + PAD + 12.0),
            esc(c)
        );
    }
    if card.border {
        let tw = tag_w();
        let bx = x + card.w - PAD - tw;
        let _ = write!(
            svg,
            "<g class=\"tag\"><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"16\" rx=\"8\"/><text x=\"{}\" y=\"{}\" text-anchor=\"middle\">border</text></g>",
            px(bx),
            px(y + PAD + 16.0),
            px(tw),
            px(bx + tw / 2.0),
            px(y + PAD + 27.5)
        );
    }
    let mut cy = y + HEAD;
    for (k, v) in &card.props {
        let _ = write!(
            svg,
            "<text class=\"prop\" x=\"{}\" y=\"{}\"><tspan class=\"prop-k\">{}</tspan> {}</text>",
            px(x + PAD),
            px(cy + 12.0),
            esc(k),
            esc(v)
        );
        cy += PROP;
    }
    for p in &card.ports {
        let ry = cy + 8.0;
        let dot_x = if p.out { x + card.w } else { x };
        let bad = !p.refused.is_empty();
        let _ = write!(
            svg,
            "<g class=\"port{}{}\" data-port=\"{}\">",
            if p.out { " out" } else { " in" },
            if bad { " refused" } else { "" },
            esc(&p.name)
        );
        if bad && p.out {
            let _ = write!(
                svg,
                "<path class=\"unresolved\" d=\"M{} {}H{}\"/><circle class=\"unresolved-end\" cx=\"{}\" cy=\"{}\" r=\"4\"/>",
                px(dot_x),
                px(ry),
                px(dot_x + STUB),
                px(dot_x + STUB + 4.0),
                px(ry)
            );
        }
        let _ = write!(
            svg,
            "<circle class=\"port-dot\" cx=\"{}\" cy=\"{}\" r=\"3.5\"/><text class=\"prop\" x=\"{}\" y=\"{}\">",
            px(dot_x),
            px(ry),
            px(x + PAD),
            px(cy + 12.0)
        );
        let mut title = format!("{} {}", p.text_k, p.name);
        if let Some(v) = &p.via {
            title.push_str(&format!(", transport {v}"));
        }
        for (r, d) in &p.refused {
            title.push_str(&format!(", refused {r}: {d}"));
        }
        let _ = write!(
            svg,
            "<title>{}</title><tspan class=\"prop-k\">{}</tspan> {}",
            esc(&title),
            esc(&p.text_k),
            esc(&p.name)
        );
        if let Some(v) = &p.via {
            let _ = write!(svg, "<tspan class=\"via\"> via {}</tspan>", esc(v));
        }
        for (r, _) in &p.refused {
            let _ = write!(svg, "<tspan class=\"rule\"> {}</tspan>", esc(r));
        }
        svg.push_str("</text></g>");
        cy += PROP;
    }
    for (r, d) in &card.refusals {
        let _ = write!(
            svg,
            "<text class=\"prop refusal\" x=\"{}\" y=\"{}\"><title>{}</title><tspan class=\"rule\">✕ {}</tspan></text>",
            px(x + PAD),
            px(cy + 12.0),
            esc(d),
            esc(r)
        );
        cy += PROP;
    }
    svg.push_str("</g>");
}
