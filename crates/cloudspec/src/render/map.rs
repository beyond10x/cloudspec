//! A `cloudspec-architecture/1` document, with its coverage report, a check result and a binding
//! when given, as agenticspec's render model (`agenticspec_render::page::Page`). This is the only
//! module that knows cloudspec terms; the page is drawn from the model alone.
//!
//! - `scope` parts are regions, nested by `in`; a scope with `per` is one copy per instance of
//!   that part. A part whose `in` names a scope sits in that region.
//! - Every other part is a node of a group: `workload`, `stream`, `need` (a part whose block is a
//!   contract of layer 1, or that has `engines` or `floor`), `resource`, `actor`, `edge`
//!   (layer 7 endpoints), `other`. The node's badges are its `kind`, `replicas`, `external` and
//!   `border` (a part on the `border`); its other properties (block, role, package, scale, served
//!   ports, contract, engines, floor, ...) are rows of the panel `Parts`.
//! - A workload's ports (`docs/layers.md` § 5) are the entries of `ports` that are mappings with
//!   `direction`; a number or `{port, bind}` there is a served network port.
//! - A required `use` or `usage` port that no link leaves from (`from_port`) is `unresolved`.
//! - Links collapse by `from`, `to` and `carries` into one edge with a count. An end names the
//!   port (`node.port`) when every collapsed link names the same declared port there.
//! - The binding's `sessions` (`[{part, port, transport}]`) set each session port's `via` to its
//!   transport.
//! - A check result (`cloudspec check --json`: one object or an array of them, each with
//!   `violations` `{rule, gate, message, subject}`) marks the part its `subject` names, or the
//!   port when the violation names one in `port`; a link subject `from->to:carries` marks `from`.
//!   Without a check result the renderer marks each unresolved port as `use_unresolved`; with
//!   one, only the check's refusals are drawn.
//! - The coverage report's entries are listed by the part they produced (`to: parts.<name>...`).
//! - The panel `Links` lists every edge: the renderer draws no edge between two nodes that sit
//!   in the same outermost region.

use std::collections::BTreeMap;

use agenticspec_render::page::{
    Badge, Direction, Edge, Level, Mark, Node, Page, Panel, Port, Region, Target, FORMAT,
};
use serde_json::Value as Json;
use serde_norway::Value;

use crate::yaml::{entries, seq, str_at, text};

/// The contracts of layer 1 (`docs/layers.md` § 1): a part whose block is one of them is a need.
const CONTRACTS: [&str; 12] = [
    "artifact_store",
    "container_registry",
    "graph_store",
    "key_value_store",
    "model_endpoint",
    "pubsub",
    "queue",
    "record_store",
    "semantic_store",
    "sip_outbound_proxy",
    "sip_registrar",
    "stream",
];

/// The badges drawn on a node's card; every other property is a row of the panel `Parts`.
const ON_CARD: [&str; 4] = ["kind", "replicas", "external", "border"];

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

fn group(p: &Value) -> &'static str {
    let block = str_at(p, &["block"]).unwrap_or("");
    match block {
        "workloads" => "workload",
        "stream" => "stream",
        "resources" => "resource",
        "actors" => "actor",
        "endpoints" => "edge",
        b if CONTRACTS.contains(&b) || p.get("engines").is_some() || p.get("floor").is_some() => {
            "need"
        }
        _ => "other",
    }
}

fn badge(name: &str, value: String) -> Badge {
    Badge {
        name: name.into(),
        value,
    }
}

/// Every property of a part, in order; `ON_CARD` ones become badges, the rest panel rows.
fn properties(p: &Value, border: bool) -> Vec<Badge> {
    let mut out = Vec::new();
    let block = str_at(p, &["block"]).unwrap_or("");
    let field = |k: &str| p.get(k).map(short).filter(|s| !s.is_empty());
    out.push(badge("block", block.into()));
    if let Some(k) = field("kind") {
        out.push(badge("kind", k));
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
        }
        "need" | "stream" => {
            out.push(badge("contract", block.into()));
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

/// The region tree below `parent`, in document order.
fn regions(scopes: &[(&str, &Value)], parent: Option<&str>) -> Vec<Region> {
    let names: Vec<&str> = scopes.iter().map(|(n, _)| *n).collect();
    scopes
        .iter()
        .filter(|(_, p)| str_at(p, &["in"]).filter(|i| names.contains(i)) == parent)
        .map(|(n, p)| Region {
            id: (*n).into(),
            label: (*n).into(),
            r#in: parent.map(Into::into),
            per: str_at(p, &["per"]).map(Into::into),
            regions: regions(scopes, Some(n)),
        })
        .collect()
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

pub fn page(arch: &Value, inputs: &Inputs) -> Page {
    let all = entries(arch.get("parts"));
    let border: Vec<String> = seq(arch.get("border")).iter().filter_map(text).collect();
    let scopes: Vec<(&str, &Value)> = all
        .iter()
        .copied()
        .filter(|(_, p)| str_at(p, &["block"]) == Some("scope"))
        .collect();
    let parts: Vec<(&str, &Value)> = all
        .iter()
        .copied()
        .filter(|(_, p)| str_at(p, &["block"]) != Some("scope"))
        .collect();
    let is_scope = |n: &str| scopes.iter().any(|(s, _)| *s == n);
    let links = seq(arch.get("links"));

    let mut nodes = Vec::new();
    let mut part_rows: Vec<Vec<String>> = Vec::new();
    for (n, p) in &parts {
        let props = properties(p, border.iter().any(|b| b == n));
        for b in props.iter().filter(|b| !ON_CARD.contains(&b.name.as_str())) {
            part_rows.push(vec![(*n).into(), b.name.clone(), b.value.clone()]);
        }
        nodes.push(Node {
            id: (*n).into(),
            label: (*n).into(),
            group: group(p).into(),
            badges: props
                .into_iter()
                .filter(|b| ON_CARD.contains(&b.name.as_str()))
                .collect(),
            region: str_at(p, &["in"]).filter(|i| is_scope(i)).map(Into::into),
        });
    }

    let wports = ports(&parts);
    let transport = transports(inputs.binding);
    let unresolved = |w: &WPort| {
        w.direction == "out"
            && (w.kind == "use" || w.kind == "usage")
            && w.required
            && !links.iter().any(|l| {
                str_at(l, &["from"]) == Some(&w.node) && str_at(l, &["from_port"]) == Some(&w.name)
            })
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
    let edges: Vec<Edge> = collapsed
        .into_iter()
        .map(|e| Edge {
            from: end(&e.from, e.from_port),
            to: end(&e.to, e.to_port),
            label: e.label,
            count: (e.count > 1).then_some(e.count),
        })
        .collect();

    let mut marks = Vec::new();
    let mut refusals: Vec<Vec<String>> = Vec::new();
    match inputs.check {
        Some(check) => {
            let files: Vec<&Json> = match check {
                Json::Array(xs) => xs.iter().collect(),
                other => vec![other],
            };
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
                marks.push(Mark {
                    target: Target {
                        node: node.into(),
                        port: port.clone(),
                    },
                    name: js(v, "rule").into(),
                    level: Level::Refusal,
                    detail: Some(js(v, "message").to_string()).filter(|d| !d.is_empty()),
                });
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
    if !part_rows.is_empty() {
        panels.push(Panel {
            title: "Parts".into(),
            columns: ["part", "property", "value"].map(String::from).to_vec(),
            rows: part_rows,
        });
    }
    if !edges.is_empty() {
        panels.push(Panel {
            title: "Links".into(),
            columns: ["from", "to", "carries", "links"]
                .map(String::from)
                .to_vec(),
            rows: edges
                .iter()
                .map(|e| {
                    vec![
                        e.from.clone(),
                        e.to.clone(),
                        e.label.clone(),
                        e.count.unwrap_or(1).to_string(),
                    ]
                })
                .collect(),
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
        });
    }
    if !refusals.is_empty() {
        panels.push(Panel {
            title: "Refusals".into(),
            columns: ["part", "port", "rule", "message", "from"]
                .map(String::from)
                .to_vec(),
            rows: refusals,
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
                    js(e, "note").into(),
                ]);
            }
        }
        panels.push(Panel {
            title: "Coverage".into(),
            columns: ["part", "step", "object", "status", "to", "rule", "note"]
                .map(String::from)
                .to_vec(),
            rows,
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
        regions: regions(&scopes, None),
        nodes,
        ports: model_ports,
        edges,
        marks,
        panels,
    }
}
