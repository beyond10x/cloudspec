//! A `cloudspec-architecture/1` document, with its coverage report, a check result and a binding
//! when given, as the neutral page model. This is the only module that knows cloudspec terms;
//! the page is drawn from the model alone.
//!
//! - `scope` parts are regions, nested by `in`; a scope with `per` is one copy per instance of
//!   that part.
//! - Every other part is a node: `workloads` (kind, role, package, replicas, scale), `stream`,
//!   a need (a part whose block is a contract of layer 1, or that has `engines` or `floor`),
//!   `resources`, `actors`, `endpoints` (layer 7); a part on the `border` gets the badge
//!   `border`.
//! - A workload's ports (`docs/layers.md` § 5) are the entries of `ports` that are mappings with
//!   `direction`; a number or `{port, bind}` there is a served network port.
//! - Links collapse by `from`, `to` and `carries` into one edge with a count.
//! - The binding's `sessions` (`[{part, port, transport}]`) mark each session port with its
//!   transport, a mark of level `info`; every other mark is a `refusal`.
//! - A check result (`cloudspec check --json`: one object or an array of them, each with
//!   `violations` `{rule, gate, message, subject}`) marks the part its `subject` names, or the
//!   port when the violation names one in `port`; a link subject `from->to:carries` marks `from`.
//!   Without a check result the renderer marks each required `use` or `usage` port that no link
//!   leaves from as `use_unresolved`; with one, only the check's refusals are drawn.
//! - The coverage report's entries are listed by the part they produced (`to: parts.<name>...`).

use std::collections::BTreeMap;

use serde_json::Value as Json;
use serde_norway::Value;

use super::{Badge, Edge, Level, Mark, Node, Page, Panel, Port, Region, Target, FORMAT};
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

fn badges(p: &Value, border: bool) -> Vec<Badge> {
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
                        let port = x.get("port").and_then(text)?;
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
            in_: parent.map(Into::into),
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

    let nodes: Vec<Node> = parts
        .iter()
        .map(|(n, p)| Node {
            id: (*n).into(),
            label: (*n).into(),
            group: group(p).into(),
            badges: badges(p, border.iter().any(|b| b == n)),
            region: str_at(p, &["in"]).filter(|i| is_scope(i)).map(Into::into),
        })
        .collect();
    let wports = ports(&parts);
    let model_ports: Vec<Port> = wports
        .iter()
        .map(|w| Port {
            node: w.node.clone(),
            name: w.name.clone(),
            kind: w.kind.clone(),
            direction: w.direction.clone(),
            contract: (!w.contract.is_empty()).then(|| w.contract.clone()),
        })
        .collect();

    let mut edges: Vec<Edge> = Vec::new();
    for l in links {
        let (Some(from), Some(to)) = (str_at(l, &["from"]), str_at(l, &["to"])) else {
            continue;
        };
        let label = l.get("carries").map(short).unwrap_or_default();
        match edges
            .iter_mut()
            .find(|e| e.from == from && e.to == to && e.label == label)
        {
            Some(e) => e.count += 1,
            None => edges.push(Edge {
                from: from.into(),
                to: to.into(),
                label,
                count: 1,
            }),
        }
    }

    let mut marks = Vec::new();
    let mut refusals: Vec<Vec<String>> = Vec::new();
    let transport = transports(inputs.binding);
    for w in &wports {
        if let Some(t) = transport.get(&(w.node.clone(), w.name.clone())) {
            marks.push(Mark {
                target: Target {
                    node: w.node.clone(),
                    port: Some(w.name.clone()),
                },
                name: "transport".into(),
                level: Level::Info,
                detail: t.clone(),
            });
        }
    }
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
                    detail: js(v, "message").into(),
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
            for w in wports.iter().filter(|w| {
                w.direction == "out" && (w.kind == "use" || w.kind == "usage") && w.required
            }) {
                let linked = links.iter().any(|l| {
                    str_at(l, &["from"]) == Some(&w.node)
                        && str_at(l, &["from_port"]) == Some(&w.name)
                });
                if linked {
                    continue;
                }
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
                    detail: detail.clone(),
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
        summary: str_at(arch, &["summary"]).unwrap_or("").into(),
        regions: regions(&scopes, None),
        nodes,
        ports: model_ports,
        edges,
        marks,
        panels,
    }
}
