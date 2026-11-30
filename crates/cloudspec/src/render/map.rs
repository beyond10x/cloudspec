//! A `cloudspec-architecture/2` document, with its coverage report, a check result and a binding
//! when given, as agenticspec's render model (`agenticspec_render::page::Page`). This is the only
//! module that knows cloudspec terms; the page is drawn from the model alone.
//!
//! - The top-level regions are bands, one per layer present, in layer order (`layers`), and the
//!   page asks for `layout: bands`, so the renderer stacks them top to bottom in that order: each
//!   node sits in the band of its block's layer: 1 for a contract of a pack, else from one table
//!   (`layers::BLOCKS`); a part whose block is in no layer sits in a last band, "outside the
//!   layers". The badge `layer` (`on: panel`) names each node's layer. A region's `in` is the
//!   text of its heading only; the renderer finds a band by the region tree, not by `in`.
//! - The panel "Links" lists every link as written (from, to, protocol, carries, and whether its
//!   edge is drawn). The panels that list one row per item ("Links", "Links not drawn", "Ports",
//!   "Refusals", "Warnings", "Blast radius", "Coverage") are `place: below`, across the page under
//!   the graph; the summaries ("Same on every card of a group", "Coverage by layer") stay beside
//!   it.
//! - `scope` parts are regions, nested by `in`, inside the band of the workloads (layer 5), or of
//!   layer 3 when no workload is drawn; a scope with `per` is one copy per instance of that part.
//!   A workload whose `in` names a scope sits in that region; a part of another layer sits in
//!   its own band and names the scope in a badge `scope`.
//! - `group` parts (layer 9, no runtime meaning) are regions too, nested with the scopes by `in`:
//!   a group in a scope inside that scope's region, a scope in a group inside the group's, a
//!   group at the top in the band that holds the scopes. A workload whose `in` names a group sits
//!   in that region; a part of another layer stays in its band and names its scope and its nearest
//!   group in the badges `scope` and `group`. A group with no group above it is top-level and
//!   `collapsed`: drawn as one card with its node count, opened in place, its edges merged per
//!   pair of visible ends. A top-level group that holds no node (no workload at any depth: a part
//!   of another layer sits in its band) is not collapsed; the renderer refuses that as
//!   `region_collapsed_empty`. The panel "Groups" lists each group with its place, whether it is
//!   top-level, its number of parts and its summary; the panel "Links between groups" sums the
//!   links as the collapsed page draws them, by top-level group (`group_links`).
//! - With `tiers` (`docs/layers/composition.md` § Tiers), the bands are the tiers instead, one per
//!   declared tier, top first, then "no tier" for the nodes of none (`super::tiers`): a node sits
//!   in the band of its tier and names it in a badge `tier` (`on: panel`), and the scopes and
//!   groups nest inside each band that holds a workload in them, a region of a container in a
//!   further band named `<container>@<band id>`. The panel "Tiers" lists each tier with its
//!   summary and number of parts.
//! - With a binding, one node of group `binding` in the band of layer 10: its name, the runtime
//!   of each role, the image_build provider, the target's registry or images.
//! - Every other part is a node of a group: `workload`, `stream`, `need` (a part whose block is a
//!   contract of a pack, `contracts/<pack>/`, or that has `engines` or `floor`), `resource`,
//!   `actor`, `edge` (layer 7 endpoints), `other`. Each group has a fixed colour and icon
//!   (`GROUPS`, the page's `groups`). The node's badges on its card are what tells parts apart
//!   (`ON_CARD`): its `kind` (on a block with kinds), `variant`, `visibility`, `replicas`, served
//!   ports (`serves`), `provides`, the contracts of its `needs`, the `contract` of a need,
//!   `external` and `border` (a part on the `border`); its other properties (block, role, package,
//!   scale, engines, floor, ...) are badges `on: panel`, rows of the renderer's table "Details",
//!   every value kept.
//! - A card badge whose value is the same on every card of a group of two or more nodes is dropped
//!   from those cards and named once, with the number of cards, in the panel "Same on every card
//!   of a group". The renderer's legend lists group names only, and a group's name is also the
//!   subtitle of each of its cards, so the value cannot go into the legend without being drawn on
//!   every card again.
//! - Every region has `in` or `per`: the renderer heads a region with neither `in <its label>`,
//!   which printed a band's label twice. A band is labelled with its layer's name and is `in`
//!   `layer <n>` (`no layer` for the last band, labelled `other blocks`); a top-level scope is `in`
//!   its band, a nested one in its parent. A band's id is `layer-<n>`, with `-2`, `-3`, ... after it
//!   when a part has that name, so no node shares an id with a region.
//! - A workload's ports (`docs/layers.md` § 5) are the entries of `ports` that are mappings with
//!   `direction`; a number or `{port, bind}` there is a served network port.
//! - A required `use` or `usage` port that no link leaves from (`from_port`) is `unresolved`;
//!   with a check result, a port the check refused by `use_unresolved` (its `subject` and
//!   `port`) is, and no other.
//! - Links collapse by `from`, `to` and `carries` into one edge with a count; the renderer draws
//!   it heavier. An end names the port (`node.port`) when every collapsed link names the same
//!   declared port there, so no end names a port its node lacks. A link with an end that is no
//!   node (a scope, or a name of no part) is no edge: the renderer refuses such an end
//!   (`edge_end_unknown`, `Page::check`), so it is a row of the panel "Links not drawn" and no
//!   page is refused.
//! - The binding's `sessions` (`[{part, port, transport}]`) set each session port's `via` to its
//!   transport.
//! - A check result (`cloudspec check --json`: one object or an array of them, each with
//!   `violations` `{rule, gate, message, subject}`) marks what its `subject` names
//!   ([`mark_target`]): a part drawn as a node on its card, or on its port when the violation
//!   names in `port` one the node declares; a scope or a group on its region; a link
//!   `from->to:carries` on `from`, else `to`, by the same rule. A subject that names no node and
//!   no region (the architecture, a journey, a contract, a name of no part) goes on the page's
//!   first node, so no mark targets a missing node (`mark_target_unknown`, `Page::check`); the
//!   panel "Refusals" names the subject as written (a link by its `from`). Without a check result the renderer marks each unresolved port as `use_unresolved`; with
//!   one, only the check's refusals are drawn. Its `warnings` (a `single_point_of_failure` of a
//!   part on a journey) mark the part at level `info` and are rows of the panel "Warnings"; its
//!   `resilience.blast_radius` is the panel "Blast radius", one row per part with the journeys
//!   that fail when it fails, or `none`.
//! - The coverage report's entries are listed by the part they produced (`to: parts.<name>...`),
//!   a `not_expressed` entry with its `reason` and its `gap` when it has one (panel "Coverage"),
//!   and totalled per layer of that part by status (panel "Coverage by layer").

use std::collections::BTreeMap;

use agenticspec_render::page::{
    Badge, Colour, Direction, Edge, Group, Icon, Layout, Level, Mark, Node, On, Page, Panel, Place,
    Port, Region, Target, FORMAT,
};
use serde_json::Value as Json;
use serde_norway::Value;

use super::layers;
use crate::arch::format::block_of;
use crate::arch::groups;
use crate::yaml::{entries, seq, str_at, text};

/// The badges drawn on a node's card, what tells the parts of a group apart; every other property
/// is a badge `on: panel`. `contract` is on the card for a need only.
const ON_CARD: [&str; 9] = [
    "kind",
    "variant",
    "visibility",
    "replicas",
    "serves",
    "provides",
    "needs",
    "external",
    "border",
];

/// The title of the panel that names a card badge the same on every card of its group.
const SHARED: &str = "Same on every card of a group";

/// Each node group's colour and icon, in the order the page lists them.
const GROUPS: [(&str, &str, &str); 8] = [
    ("workload", "#2f6fb0", "chip"),
    ("stream", "#7a4fb8", "stack"),
    ("need", "#b8731f", "lock"),
    ("resource", "#3d8a4f", "folder"),
    ("actor", "#5f6670", "person"),
    ("edge", "#b23a48", "gateway"),
    ("binding", "#2f8a86", "wrench"),
    ("other", "#808890", "circle"),
];

/// The `groups` of the page: the look of each group a node of the page is in.
fn looks(nodes: &[Node]) -> Vec<Group> {
    GROUPS
        .iter()
        .filter(|(g, ..)| nodes.iter().any(|n| n.group == *g))
        .map(|(g, c, i)| Group {
            name: (*g).into(),
            colour: Colour::new(*c).ok(),
            icon: Icon::new(*i).ok(),
        })
        .collect()
}

pub struct Inputs<'a> {
    pub coverage: Option<&'a Json>,
    pub check: Option<&'a Json>,
    pub binding: Option<&'a Value>,
}

/// One value as short text: a scalar as it is, `{value, vary}` as `value [vary]`, a list joined
/// by commas, a mapping as `key value` pairs.
fn short(v: &Value) -> String {
    if let Some(t) = text(v) {
        return t;
    }
    match v {
        Value::Sequence(xs) => xs.iter().map(short).collect::<Vec<_>>().join(", "),
        Value::Mapping(_) => {
            if let Some(val) = v.get("value") {
                return match v.get("vary") {
                    Some(vary) => format!("{} [vary {}]", short(val), short(vary)),
                    None => short(val),
                };
            }
            entries(Some(v))
                .into_iter()
                .map(|(k, x)| format!("{k} {}", short(x)))
                .collect::<Vec<_>>()
                .join(", ")
        }
        _ => String::new(),
    }
}

/// The block of a part, worked out from its kind; an external part whose kind is no kind of the
/// format (the block of its source) by that kind.
fn block(p: &Value) -> &str {
    block_of(p).or_else(|| str_at(p, &["kind"])).unwrap_or("")
}

fn group(p: &Value) -> &'static str {
    let block = block(p);
    match block {
        "workloads" => "workload",
        "stream" => "stream",
        "resources" => "resource",
        "actors" => "actor",
        "endpoints" => "edge",
        b if crate::contracts::packs().contains_key(b)
            || p.get("engines").is_some()
            || p.get("floor").is_some() =>
        {
            "need"
        }
        _ => "other",
    }
}

fn badge(name: &str, value: String) -> Badge {
    let on = if ON_CARD.contains(&name) {
        On::Card
    } else {
        On::Panel
    };
    Badge {
        name: name.into(),
        value,
        on,
    }
}

/// Every property of a part, in order; `ON_CARD` ones on the card, the rest on the panel.
fn properties(p: &Value, border: bool) -> Vec<Badge> {
    let mut out = Vec::new();
    let block = block(p);
    let field = |k: &str| p.get(k).map(short).filter(|s| !s.is_empty());
    out.push(badge("block", block.into()));
    // A kind that is its block's own name tells no part of the block apart; the variant of an
    // external part tells what its source called it.
    if let Some(k) = field("kind").filter(|k| k != block) {
        out.push(badge("kind", k));
    }
    for k in ["variant", "visibility"] {
        if let Some(v) = field(k) {
            out.push(badge(k, v));
        }
    }
    match group(p) {
        "workload" => {
            for k in ["role", "package"] {
                if let Some(v) = field(k) {
                    out.push(badge(k, v));
                }
            }
            if p.get("package").is_none() {
                if let Some(img) = str_at(p, &["image"]) {
                    out.push(badge(
                        "package",
                        img.split('@').next().unwrap_or(img).into(),
                    ));
                }
            }
            for k in ["replicas", "scale"] {
                if let Some(v) = field(k) {
                    out.push(badge(k, v));
                }
            }
            let served: Vec<String> = seq(p.get("ports"))
                .iter()
                .filter(|x| x.get("direction").is_none())
                .filter_map(|x| {
                    text(x).or_else(|| {
                        if let Some(k) = crate::arch::socket(x) {
                            return Some(format!("{k} {}", str_at(x, &[k]).unwrap_or("")));
                        }
                        let port = x.get("port").or(x.get("tcp")).and_then(text)?;
                        Some(match str_at(x, &["bind"]) {
                            Some(b) => format!("{port} {b}"),
                            None => port,
                        })
                    })
                })
                .collect();
            if !served.is_empty() {
                out.push(badge("serves", served.join(", ")));
            }
            let provides: Vec<String> = seq(p.get("provides"))
                .iter()
                .filter_map(|x| {
                    let c = str_at(x, &["contract"])?;
                    Some(match str_at(x, &["port"]) {
                        Some(port) => format!("{c} on {port}"),
                        None => c.into(),
                    })
                })
                .collect();
            if !provides.is_empty() {
                out.push(badge("provides", provides.join(", ")));
            }
            let needs: Vec<&str> = seq(p.get("needs"))
                .iter()
                .filter_map(|x| str_at(x, &["contract"]))
                .collect();
            if !needs.is_empty() {
                out.push(badge("needs", needs.join(", ")));
            }
        }
        g @ ("need" | "stream") => {
            out.push(Badge {
                name: "contract".into(),
                value: block.into(),
                on: if g == "need" { On::Card } else { On::Panel },
            });
            for k in ["required", "refused"] {
                let v = seq(p.get("engines").and_then(|e| e.get(k)));
                if !v.is_empty() {
                    let names: Vec<String> = v.iter().filter_map(text).collect();
                    out.push(badge(&format!("engines {k}"), names.join(", ")));
                }
            }
            for k in ["floor", "retention"] {
                if let Some(v) = field(k) {
                    out.push(badge(k, v));
                }
            }
        }
        _ => {
            for k in ["protocol", "access", "size", "sharing"] {
                if let Some(v) = field(k) {
                    out.push(badge(k, v));
                }
            }
        }
    }
    if let Some(v) = field("per") {
        out.push(badge("per", v));
    }
    if p.get("external").and_then(Value::as_bool) == Some(true) {
        out.push(badge("external", "never deployed".into()));
    }
    if border {
        out.push(badge("border", "faces outside".into()));
    }
    out
}

/// One region of the page. `collapsed`: whether the renderer draws it closed by default, as one
/// card that opens in place, its edges merged per pair of visible ends with their count; true for
/// each top-level group until [`open_empty`] clears it on a group that holds no node.
pub(super) fn region(
    id: &str,
    label: &str,
    inside: String,
    per: Option<String>,
    regions: Vec<Region>,
    collapsed: bool,
) -> Region {
    Region {
        id: id.into(),
        label: label.into(),
        r#in: Some(inside),
        per,
        collapsed,
        regions,
    }
}

/// Clears `collapsed` on each region that holds no node, in it or in a region inside it: the
/// renderer refuses such a region as `region_collapsed_empty` (a card that opens onto nothing).
/// A group whose parts all sit in the bands of their own layers holds no node. Returns the
/// number of nodes inside `rs`.
fn open_empty(rs: &mut [Region], nodes: &[Node]) -> usize {
    let mut total = 0;
    for r in rs {
        let own = nodes
            .iter()
            .filter(|n| n.region.as_deref() == Some(r.id.as_str()))
            .count();
        let inside = own + open_empty(&mut r.regions, nodes);
        if inside == 0 {
            r.collapsed = false;
        }
        total += inside;
    }
    total
}

/// The region tree of the containers (scopes and groups) below `parent`, in document order. A
/// top-level container is `in` its band (`band`, the band's label), so no region is headed by its
/// own label; a group with no group above it is collapsed ([`region`], [`open_empty`]).
fn regions(
    containers: &[(&str, &Value)],
    all: &[(&str, &Value)],
    parent: Option<&str>,
    band: &str,
) -> Vec<Region> {
    let names: Vec<&str> = containers.iter().map(|(n, _)| *n).collect();
    containers
        .iter()
        .filter(|(_, p)| str_at(p, &["in"]).filter(|i| names.contains(i)) == parent)
        .map(|(n, p)| {
            let top = groups::is_group(p) && groups::groups_of(all, n).is_empty();
            region(
                n,
                n,
                parent.unwrap_or(band).into(),
                str_at(p, &["per"]).map(Into::into),
                regions(containers, all, Some(n), band),
                top,
            )
        })
        .collect()
}

/// The panel "Groups": each group in document order with the part it sits in, whether it is
/// top-level (no group above it: drawn collapsed when it holds a node), the number of the
/// other parts inside it at any depth and its summary.
fn groups_panel(all: &[(&str, &Value)]) -> Option<Panel> {
    let rows: Vec<Vec<String>> = all
        .iter()
        .filter(|(_, p)| groups::is_group(p))
        .map(|(g, p)| {
            let inside = all
                .iter()
                .filter(|(n, x)| !groups::is_group(x) && groups::groups_of(all, n).contains(g))
                .count();
            let top = groups::groups_of(all, g).is_empty();
            vec![
                (*g).into(),
                str_at(p, &["in"]).unwrap_or("").into(),
                if top { "yes" } else { "no" }.into(),
                inside.to_string(),
                str_at(p, &["summary"]).unwrap_or("").into(),
            ]
        })
        .collect();
    (!rows.is_empty()).then(|| Panel {
        title: "Groups".into(),
        columns: ["group", "in", "top-level", "parts", "summary"]
            .map(String::from)
            .to_vec(),
        rows,
        place: Place::Below,
    })
}

/// The panel "Links between groups": the links summed as the page draws them with every top-level
/// group collapsed. Each end is the top-level group the part sits in, or the part when it sits in
/// no group; a link inside one top-level group, between two parts in no group, or with an end that
/// is a scope or no part is not counted. Rows sorted by from and to.
fn group_links(all: &[(&str, &Value)], links: &[Value]) -> Option<Panel> {
    if !all.iter().any(|(_, p)| groups::is_group(p)) {
        return None;
    }
    let end = |x: &str| -> Option<(String, bool)> {
        let (n, p) = all.iter().find(|(n, _)| *n == x)?;
        if block_of(p) == Some("scope") {
            return None;
        }
        let top = groups::groups_of(all, n).last().copied();
        Some(match top {
            Some(g) => (g.into(), true),
            None => ((*n).into(), groups::is_group(p)),
        })
    };
    let mut sums: BTreeMap<(String, String), u64> = BTreeMap::new();
    for l in links {
        let (Some(from), Some(to)) = (str_at(l, &["from"]), str_at(l, &["to"])) else {
            continue;
        };
        let (Some((a, ga)), Some((b, gb))) = (end(from), end(to)) else {
            continue;
        };
        if a != b && (ga || gb) {
            *sums.entry((a, b)).or_default() += 1;
        }
    }
    Some(Panel {
        title: "Links between groups".into(),
        columns: ["from", "to", "links"].map(String::from).to_vec(),
        rows: sums
            .into_iter()
            .map(|((a, b), n)| vec![a, b, n.to_string()])
            .collect(),
        place: Place::Side,
    })
}

/// Drops from the cards each badge whose value is the same on every card of a group of two or
/// more nodes; the rows of the panel [`SHARED`]: group, badge, value and the number of cards.
fn shared(nodes: &mut [Node]) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    for (g, ..) in GROUPS {
        let members: Vec<usize> = (0..nodes.len()).filter(|&i| nodes[i].group == g).collect();
        let Some(&first) = members.first() else {
            continue;
        };
        if members.len() < 2 {
            continue;
        }
        let common: Vec<(String, String)> = nodes[first]
            .badges
            .iter()
            .filter(|b| b.on == On::Card)
            .filter(|b| {
                members.iter().all(|&i| {
                    nodes[i]
                        .badges
                        .iter()
                        .any(|x| x.on == On::Card && x.name == b.name && x.value == b.value)
                })
            })
            .map(|b| (b.name.clone(), b.value.clone()))
            .collect();
        for (name, value) in common {
            for &i in &members {
                nodes[i]
                    .badges
                    .retain(|x| !(x.on == On::Card && x.name == name));
            }
            rows.push(vec![g.into(), name, value, members.len().to_string()]);
        }
    }
    rows
}

/// An id for the band of `layer` that no node and no scope has: `layer-<n>`, else with `-2`,
/// `-3`, ... after it.
fn free_id(layer: Option<u32>, taken: &[&str]) -> String {
    let base = layers::band_id(layer);
    let mut id = base.clone();
    let mut i = 2;
    while taken.contains(&id.as_str()) {
        id = format!("{base}-{i}");
        i += 1;
    }
    id
}

struct WPort {
    node: String,
    name: String,
    direction: String,
    kind: String,
    contract: String,
    required: bool,
}

fn ports(parts: &[(&str, &Value)]) -> Vec<WPort> {
    let mut out = Vec::new();
    for (n, p) in parts {
        for x in seq(p.get("ports")) {
            let Some(direction) = str_at(x, &["direction"]) else {
                continue;
            };
            out.push(WPort {
                node: (*n).into(),
                name: str_at(x, &["name"]).unwrap_or("").into(),
                direction: direction.into(),
                kind: str_at(x, &["kind"]).unwrap_or("").into(),
                contract: x.get("contract").map(short).unwrap_or_default(),
                required: x.get("required").and_then(Value::as_bool) != Some(false),
            });
        }
    }
    out
}

fn transports(binding: Option<&Value>) -> BTreeMap<(String, String), String> {
    let mut out = BTreeMap::new();
    for s in seq(binding.and_then(|b| b.get("sessions"))) {
        let (Some(part), Some(port)) = (str_at(s, &["part"]), str_at(s, &["port"])) else {
            continue;
        };
        let t = match s.get("transport") {
            Some(Value::Sequence(xs)) => xs.iter().filter_map(text).collect::<Vec<_>>().join(" + "),
            Some(v) => short(v),
            None => continue,
        };
        out.insert((part.into(), port.into()), t);
    }
    out
}

fn js<'a>(v: &'a Json, k: &str) -> &'a str {
    v.get(k).and_then(Json::as_str).unwrap_or("")
}

/// The part a coverage `to` names: `parts.<name>...`, or the `from` of `links[<i>]...`.
fn produced(to: &str, links: &[Value]) -> String {
    if let Some(rest) = to.strip_prefix("parts.") {
        return rest.split('.').next().unwrap_or("").into();
    }
    if let Some(rest) = to.strip_prefix("links[") {
        if let Some(i) = rest.split(']').next().and_then(|i| i.parse::<usize>().ok()) {
            if let Some(f) = links.get(i).and_then(|l| str_at(l, &["from"])) {
                return f.into();
            }
        }
    }
    String::new()
}

fn direction(d: &str) -> Direction {
    match d {
        "in" => Direction::In,
        "out" => Direction::Out,
        _ => Direction::Both,
    }
}

/// One collapsed edge while links are read: the port each end names while every link agrees.
struct Collapsed {
    from: String,
    to: String,
    label: String,
    count: u64,
    from_port: Option<Option<String>>,
    to_port: Option<Option<String>>,
}

/// `Some(Some(p))` while every link named `p`, `Some(None)` once two disagree or one named none.
fn agree(seen: &mut Option<Option<String>>, port: Option<&str>) {
    *seen = match seen.take() {
        None => Some(port.map(String::from)),
        Some(prev) if prev.as_deref() == port => Some(prev),
        Some(_) => Some(None),
    };
}

/// The node of a binding, in the band of layer 10: its name, and on the panel the runtime of each
/// role, the image_build provider, the target's registry or images and the number of sessions.
fn binding_node(b: &Value, band: String) -> Node {
    let name = str_at(b, &["binding"]).unwrap_or("binding");
    let mut badges = vec![badge("layer", layers::band_label(Some(layers::BINDING)))];
    for (role, r) in entries(b.get("roles")) {
        if let Some(img) = str_at(r, &["image"]) {
            badges.push(badge(&format!("role {role}"), img.into()));
        }
    }
    if let Some(p) = str_at(b, &["image_build", "provider"]) {
        badges.push(badge("image_build", p.into()));
    }
    for k in ["registry", "images"] {
        if let Some(v) = str_at(b, &["target", k]) {
            badges.push(badge(&format!("target {k}"), v.into()));
        }
    }
    let sessions = seq(b.get("sessions")).len();
    if sessions > 0 {
        badges.push(badge("sessions", sessions.to_string()));
    }
    Node {
        id: format!("binding:{name}"),
        label: name.into(),
        group: "binding".into(),
        badges,
        region: Some(band),
    }
}

/// The id of every region in `rs`, at any depth.
fn region_ids(rs: &[Region], out: &mut Vec<String>) {
    for r in rs {
        out.push(r.id.clone());
        region_ids(&r.regions, out);
    }
}

/// Where a mark of a check result goes (the rule of `docs/layers.md` § Rendering by layer): the
/// names a subject gives are the part, or a link's `from` then its `to`. A name that is a node
/// takes the mark, on `port` when the node declares that port; a name that is a region (a scope,
/// a group) takes it on the region. With `port`, the first name that declares it wins. A subject
/// that names neither goes on the page's first node, else its first region; a page with neither
/// has no target, and the mark is only a row of its panel.
fn mark_target(
    subject: &str,
    port: Option<&str>,
    nodes: &[Node],
    ports: &[Port],
    regions: &[String],
) -> Option<Target> {
    let names: Vec<&str> = match subject.split_once("->") {
        Some((from, rest)) => vec![from, rest.split_once(':').map_or(rest, |(to, _)| to)],
        None => vec![subject],
    };
    let is_node = |x: &str| nodes.iter().any(|n| n.id == x);
    let declares = |x: &str, p: &str| ports.iter().any(|q| q.node == x && q.name == p);
    let on = |node: &str, port: Option<&str>| Target {
        node: node.into(),
        port: port.map(String::from),
    };
    if let Some(p) = port {
        if let Some(x) = names.iter().find(|x| is_node(x) && declares(x, p)) {
            return Some(on(x, Some(p)));
        }
    }
    names
        .iter()
        .find(|x| is_node(x) || regions.iter().any(|r| r == *x))
        .map(|x| on(x, None))
        .or_else(|| nodes.first().map(|n| on(&n.id, None)))
        .or_else(|| regions.first().map(|r| on(r, None)))
}

/// The panel "Coverage by layer": per layer, in layer order, its parts and the coverage entries
/// of the parts they produced by status (`not_expressed` last, so the earlier columns keep their
/// place); a last row for the entries that produced no part.
fn by_layer(layer_by_node: &BTreeMap<String, Option<u32>>, rows: &[Vec<String>]) -> Panel {
    const STATUSES: [&str; 4] = ["mapped", "mapped_with_loss", "refused", "not_expressed"];
    let mut layers: Vec<Option<u32>> = layer_by_node.values().copied().collect();
    layers.sort_by_key(|l| l.unwrap_or(u32::MAX));
    layers.dedup();
    let count = |of: &dyn Fn(&str) -> bool, status: &str| {
        rows.iter()
            .filter(|r| of(&r[0]) && r[3] == status)
            .count()
            .to_string()
    };
    let mut out: Vec<Vec<String>> = layers
        .iter()
        .map(|&l| {
            let of = |p: &str| layer_by_node.get(p) == Some(&l);
            let parts = layer_by_node.values().filter(|x| **x == l).count();
            let mut row = vec![layers::band_label(l), parts.to_string()];
            row.extend(STATUSES.iter().map(|s| count(&of, s)));
            row
        })
        .collect();
    let none = |p: &str| !layer_by_node.contains_key(p);
    if rows.iter().any(|r| none(&r[0])) {
        let mut row = vec!["no part".to_string(), String::new()];
        row.extend(STATUSES.iter().map(|s| count(&none, s)));
        out.push(row);
    }
    Panel {
        title: "Coverage by layer".into(),
        columns: [
            "layer",
            "parts",
            "mapped",
            "mapped_with_loss",
            "refused",
            "not_expressed",
        ]
        .map(String::from)
        .to_vec(),
        rows: out,
        place: Place::Side,
    }
}

pub fn page(arch: &Value, inputs: &Inputs) -> Page {
    // A link to a group that provides a contract is drawn to the port it reaches; the group's
    // card, when collapsed, merges it into one edge to the group.
    let arch = &groups::reached(arch);
    let all = entries(arch.get("parts"));
    let border: Vec<String> = seq(arch.get("border")).iter().filter_map(text).collect();
    let scopes: Vec<(&str, &Value)> = all
        .iter()
        .copied()
        .filter(|(_, p)| block_of(p) == Some("scope"))
        .collect();
    // Scopes and groups are regions, never nodes.
    let containers: Vec<(&str, &Value)> = all
        .iter()
        .copied()
        .filter(|(_, p)| block_of(p) == Some("scope") || groups::is_group(p))
        .collect();
    let parts: Vec<(&str, &Value)> = all
        .iter()
        .copied()
        .filter(|(_, p)| block_of(p) != Some("scope") && !groups::is_group(p))
        .collect();
    let is_scope = |n: &str| scopes.iter().any(|(s, _)| *s == n);
    let is_container = |n: &str| containers.iter().any(|(s, _)| *s == n);
    let is_group = |n: &str| all.iter().any(|(s, p)| *s == n && groups::is_group(p));
    let links = seq(arch.get("links"));

    let layer_of = |p: &Value| layers::of(block(p));
    let workloads = parts
        .iter()
        .any(|(_, p)| layer_of(p) == Some(layers::WORKLOADS));
    let scope_layer = if workloads {
        layers::WORKLOADS
    } else {
        layers::SCOPE
    };
    let mut present: Vec<Option<u32>> = parts.iter().map(|(_, p)| layer_of(p)).collect();
    if !containers.is_empty() {
        present.push(Some(scope_layer));
    }
    if inputs.binding.is_some() {
        present.push(Some(layers::BINDING));
    }
    present.sort_by_key(|l| l.unwrap_or(u32::MAX));
    present.dedup();
    let binding_id = inputs
        .binding
        .map(|b| format!("binding:{}", str_at(b, &["binding"]).unwrap_or("binding")));
    let taken: Vec<&str> = all
        .iter()
        .map(|(n, _)| *n)
        .chain(binding_id.as_deref())
        .collect();
    let band_ids: BTreeMap<Option<u32>, String> =
        present.iter().map(|&l| (l, free_id(l, &taken))).collect();
    let band_of = |l: Option<u32>| band_ids[&l].clone();
    // With tiers, the bands are the tiers instead of the layers.
    let held: Vec<(&str, &str)> = parts
        .iter()
        .filter(|(_, p)| layer_of(p) == Some(layers::WORKLOADS))
        .filter_map(|(n, p)| {
            str_at(p, &["in"])
                .filter(|i| is_container(i))
                .map(|h| (*n, h))
        })
        .collect();
    let tiered = super::tiers::Bands::of(
        arch,
        &all,
        &parts,
        &containers,
        &held,
        inputs.binding.is_some(),
        &taken,
    );
    let band_of_part = |n: &str, l: Option<u32>| match &tiered {
        Some(t) => t.band_of(n),
        None => band_of(l),
    };

    let mut nodes = Vec::new();
    for (n, p) in &parts {
        let layer = layer_of(p);
        let mut badges = properties(p, border.iter().any(|b| b == n));
        badges.insert(1, badge("layer", layers::band_label(layer)));
        let holder = str_at(p, &["in"]).filter(|i| is_container(i));
        let region = match holder {
            Some(s) if layer == Some(layers::WORKLOADS) => match &tiered {
                Some(t) => t.region_of(n, s),
                None => s.to_string(),
            },
            Some(_) => {
                // A part of another layer stays in its band and names the scope and the group it
                // sits in: the first container above it that is no group, and the nearest group.
                let inner = groups::groups_of(&all, n);
                let scope = groups::chain(&all, n)
                    .unwrap_or_default()
                    .into_iter()
                    .skip(1)
                    .find(|c| !is_group(c))
                    .filter(|c| is_scope(c));
                let mut at = 2;
                if let Some(s) = scope {
                    badges.insert(at, badge("scope", s.into()));
                    at += 1;
                }
                if let Some(g) = inner.first() {
                    badges.insert(at, badge("group", (*g).into()));
                }
                band_of_part(n, layer)
            }
            None => band_of_part(n, layer),
        };
        if let Some(tier) = tiered.as_ref().and_then(|t| t.tier(n)) {
            badges.insert(2, badge("tier", tier.into()));
        }
        nodes.push(Node {
            id: (*n).into(),
            label: (*n).into(),
            group: group(p).into(),
            badges,
            region: Some(region),
        });
    }
    if let Some(b) = inputs.binding {
        let band = match &tiered {
            Some(t) => t.untiered(),
            None => band_of(Some(layers::BINDING)),
        };
        nodes.push(binding_node(b, band));
    }
    let common = shared(&mut nodes);
    let layer_by_node: BTreeMap<String, Option<u32>> = parts
        .iter()
        .map(|(n, p)| ((*n).to_string(), layer_of(p)))
        .chain(
            scopes
                .iter()
                .map(|(n, _)| ((*n).to_string(), Some(layers::SCOPE))),
        )
        .collect();
    let mut bands: Vec<Region> = match &tiered {
        Some(t) => t.regions(&containers, &all),
        None => present
            .iter()
            .map(|&l| {
                region(
                    &band_of(l),
                    &layers::band_name(l),
                    layers::band_in(l),
                    None,
                    if l == Some(scope_layer) {
                        regions(&containers, &all, None, &layers::band_name(l))
                    } else {
                        Vec::new()
                    },
                    false,
                )
            })
            .collect(),
    };
    open_empty(&mut bands, &nodes);
    let mut region_list = Vec::new();
    region_ids(&bands, &mut region_list);

    let wports = ports(&parts);
    let transport = transports(inputs.binding);
    // With a check result, a port is unresolved when the check refused it by `use_unresolved`.
    let refused: Option<Vec<(String, String)>> = inputs.check.map(|check| {
        let files: Vec<&Json> = match check {
            Json::Array(xs) => xs.iter().collect(),
            other => vec![other],
        };
        files
            .iter()
            .flat_map(|f| {
                f.get("violations")
                    .and_then(Json::as_array)
                    .into_iter()
                    .flatten()
            })
            .filter(|v| js(v, "rule") == "use_unresolved")
            .map(|v| (js(v, "subject").to_owned(), js(v, "port").to_owned()))
            .collect()
    });
    let unresolved = |w: &WPort| match &refused {
        Some(r) => r.iter().any(|(n, p)| *n == w.node && *p == w.name),
        None => {
            w.direction == "out"
                && (w.kind == "use" || w.kind == "usage")
                && w.required
                && !links.iter().any(|l| {
                    str_at(l, &["from"]) == Some(&w.node)
                        && str_at(l, &["from_port"]) == Some(&w.name)
                })
        }
    };
    let model_ports: Vec<Port> = wports
        .iter()
        .map(|w| Port {
            node: w.node.clone(),
            name: w.name.clone(),
            kind: w.kind.clone(),
            direction: direction(&w.direction),
            contract: (!w.contract.is_empty()).then(|| w.contract.clone()),
            via: transport.get(&(w.node.clone(), w.name.clone())).cloned(),
            unresolved: unresolved(w),
        })
        .collect();
    let declared = |node: &str, port: &str| wports.iter().any(|w| w.node == node && w.name == port);

    let mut collapsed: Vec<Collapsed> = Vec::new();
    for l in links {
        let (Some(from), Some(to)) = (str_at(l, &["from"]), str_at(l, &["to"])) else {
            continue;
        };
        let label = l.get("carries").map(short).unwrap_or_default();
        let i = match collapsed
            .iter()
            .position(|e| e.from == from && e.to == to && e.label == label)
        {
            Some(i) => i,
            None => {
                collapsed.push(Collapsed {
                    from: from.into(),
                    to: to.into(),
                    label,
                    count: 0,
                    from_port: None,
                    to_port: None,
                });
                collapsed.len() - 1
            }
        };
        let e = &mut collapsed[i];
        e.count += 1;
        agree(&mut e.from_port, str_at(l, &["from_port"]));
        agree(&mut e.to_port, str_at(l, &["to_port"]));
    }
    let end = |node: &str, port: Option<Option<String>>| match port.flatten() {
        Some(p) if declared(node, &p) => format!("{node}.{p}"),
        _ => node.to_string(),
    };
    // The renderer refuses an edge whose end is no node (a scope, a band, a name of nothing) as
    // `edge_end_unknown`: such a link is listed in the panel "Links not drawn" instead, never an
    // edge.
    let is_node = |x: &str| nodes.iter().any(|n| n.id == x);
    let why = |x: &str| {
        if is_scope(x) {
            format!("{x} is a scope, drawn as a region")
        } else if is_group(x) {
            format!("{x} is a group, drawn as a region")
        } else {
            format!("{x} is no part")
        }
    };
    let mut edges: Vec<Edge> = Vec::new();
    let mut undrawn: Vec<Vec<String>> = Vec::new();
    for e in collapsed {
        let bad: Vec<String> = [&e.from, &e.to]
            .into_iter()
            .filter(|x| !is_node(x))
            .map(|x| why(x))
            .collect();
        if bad.is_empty() {
            edges.push(Edge {
                from: end(&e.from, e.from_port),
                to: end(&e.to, e.to_port),
                label: e.label,
                count: (e.count > 1).then_some(e.count),
            });
        } else {
            undrawn.push(vec![
                e.from,
                e.to,
                e.label,
                e.count.to_string(),
                bad.join("; "),
            ]);
        }
    }
    // Every link as it is written, one row each, whether its edge is drawn or not: with many
    // edges the table is the readable form of the links.
    let link_rows: Vec<Vec<String>> = links
        .iter()
        .filter_map(|l| {
            let (from, to) = (str_at(l, &["from"])?, str_at(l, &["to"])?);
            Some(vec![
                from.into(),
                to.into(),
                str_at(l, &["protocol"]).unwrap_or("").into(),
                l.get("carries").map(short).unwrap_or_default(),
                if is_node(from) && is_node(to) {
                    "yes"
                } else {
                    "no"
                }
                .into(),
            ])
        })
        .collect();

    let mut marks = Vec::new();
    let mut refusals: Vec<Vec<String>> = Vec::new();
    let mut warnings: Vec<Vec<String>> = Vec::new();
    let mut radius: Vec<Vec<String>> = Vec::new();
    match inputs.check {
        Some(check) => {
            let files: Vec<&Json> = match check {
                Json::Array(xs) => xs.iter().collect(),
                other => vec![other],
            };
            for w in files.iter().flat_map(|f| {
                f.get("warnings")
                    .and_then(Json::as_array)
                    .into_iter()
                    .flatten()
            }) {
                let node = js(w, "subject");
                if let Some(target) = mark_target(node, None, &nodes, &model_ports, &region_list) {
                    marks.push(Mark {
                        target,
                        name: js(w, "rule").into(),
                        level: Level::Info,
                        detail: Some(js(w, "message").to_string()).filter(|d| !d.is_empty()),
                    });
                }
                warnings.push(vec![
                    node.into(),
                    js(w, "journey").into(),
                    js(w, "rule").into(),
                    js(w, "reason").into(),
                    js(w, "message").into(),
                ]);
            }
            for f in &files {
                for (part, js) in f
                    .pointer("/resilience/blast_radius")
                    .and_then(Json::as_object)
                    .into_iter()
                    .flatten()
                {
                    let names: Vec<&str> = js
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Json::as_str)
                        .collect();
                    let cell = if names.is_empty() {
                        "none".to_owned()
                    } else {
                        names.join(", ")
                    };
                    radius.push(vec![part.clone(), cell]);
                }
            }
            for v in files.iter().flat_map(|f| {
                f.get("violations")
                    .and_then(Json::as_array)
                    .into_iter()
                    .flatten()
            }) {
                let subject = js(v, "subject");
                let node = match subject.split_once("->") {
                    Some((from, _)) => from,
                    None => subject,
                };
                let port = v.get("port").and_then(Json::as_str).map(String::from);
                if let Some(target) =
                    mark_target(subject, port.as_deref(), &nodes, &model_ports, &region_list)
                {
                    marks.push(Mark {
                        target,
                        name: js(v, "rule").into(),
                        level: Level::Refusal,
                        detail: Some(js(v, "message").to_string()).filter(|d| !d.is_empty()),
                    });
                }
                refusals.push(vec![
                    node.into(),
                    port.unwrap_or_default(),
                    js(v, "rule").into(),
                    js(v, "message").into(),
                    "check result".into(),
                ]);
            }
        }
        None => {
            for w in wports.iter().filter(|w| unresolved(w)) {
                let detail = format!(
                    "{}: required {} port {} on {} has no link to a provider (drawn by the renderer: no check result given)",
                    w.node, w.kind, w.name, w.contract
                );
                marks.push(Mark {
                    target: Target {
                        node: w.node.clone(),
                        port: Some(w.name.clone()),
                    },
                    name: "use_unresolved".into(),
                    level: Level::Refusal,
                    detail: Some(detail.clone()),
                });
                refusals.push(vec![
                    w.node.clone(),
                    w.name.clone(),
                    "use_unresolved".into(),
                    detail,
                    "renderer".into(),
                ]);
            }
        }
    }

    let mut panels = Vec::new();
    if !common.is_empty() {
        panels.push(Panel {
            title: SHARED.into(),
            columns: ["group", "badge", "value", "cards"]
                .map(String::from)
                .to_vec(),
            rows: common,
            place: Place::Side,
        });
    }
    panels.extend(group_links(&all, links));
    panels.extend(groups_panel(&all));
    panels.extend(tiered.as_ref().map(|t| t.panel(arch, &parts)));
    if !link_rows.is_empty() {
        panels.push(Panel {
            title: "Links".into(),
            columns: ["from", "to", "protocol", "carries", "drawn"]
                .map(String::from)
                .to_vec(),
            rows: link_rows,
            place: Place::Below,
        });
    }
    if !undrawn.is_empty() {
        panels.push(Panel {
            title: "Links not drawn".into(),
            columns: ["from", "to", "carries", "links", "why"]
                .map(String::from)
                .to_vec(),
            rows: undrawn,
            place: Place::Below,
        });
    }
    if !wports.is_empty() {
        panels.push(Panel {
            title: "Ports".into(),
            columns: [
                "part",
                "port",
                "direction",
                "kind",
                "contract",
                "required",
                "transport",
            ]
            .map(String::from)
            .to_vec(),
            rows: wports
                .iter()
                .map(|w| {
                    vec![
                        w.node.clone(),
                        w.name.clone(),
                        w.direction.clone(),
                        w.kind.clone(),
                        w.contract.clone(),
                        w.required.to_string(),
                        transport
                            .get(&(w.node.clone(), w.name.clone()))
                            .cloned()
                            .unwrap_or_default(),
                    ]
                })
                .collect(),
            place: Place::Below,
        });
    }
    if !refusals.is_empty() {
        panels.push(Panel {
            title: "Refusals".into(),
            columns: ["part", "port", "rule", "message", "from"]
                .map(String::from)
                .to_vec(),
            rows: refusals,
            place: Place::Below,
        });
    }
    if !warnings.is_empty() {
        panels.push(Panel {
            title: "Warnings".into(),
            columns: ["part", "journey", "rule", "reason", "message"]
                .map(String::from)
                .to_vec(),
            rows: warnings,
            place: Place::Below,
        });
    }
    if !radius.is_empty() {
        panels.push(Panel {
            title: "Blast radius".into(),
            columns: ["part", "journeys that fail with it"]
                .map(String::from)
                .to_vec(),
            rows: radius,
            place: Place::Below,
        });
    }
    if let Some(cov) = inputs.coverage {
        let mut rows = Vec::new();
        for step in cov
            .get("steps")
            .and_then(Json::as_array)
            .into_iter()
            .flatten()
        {
            for e in step
                .get("entries")
                .and_then(Json::as_array)
                .into_iter()
                .flatten()
            {
                rows.push(vec![
                    produced(js(e, "to"), links),
                    js(step, "step").into(),
                    js(e, "object").into(),
                    js(e, "status").into(),
                    js(e, "to").into(),
                    js(e, "rule").into(),
                    js(e, "reason").into(),
                    js(e, "gap").into(),
                    js(e, "note").into(),
                ]);
            }
        }
        panels.push(by_layer(&layer_by_node, &rows));
        panels.push(Panel {
            title: "Coverage".into(),
            columns: [
                "part", "step", "object", "status", "to", "rule", "reason", "gap", "note",
            ]
            .map(String::from)
            .to_vec(),
            rows,
            place: Place::Below,
        });
    }

    Page {
        format: FORMAT.into(),
        title: str_at(arch, &["architecture"])
            .unwrap_or("architecture")
            .into(),
        summary: str_at(arch, &["summary"])
            .filter(|s| !s.is_empty())
            .map(Into::into),
        regions: bands,
        groups: looks(&nodes),
        nodes,
        ports: model_ports,
        edges,
        marks,
        panels,
        layout: Layout::Bands,
    }
}
