//! The neutral page model (`agenticspec-render-model/1`): what the page draws, in no
//! architecture format's terms. Regions are a tree, nodes sit in a region, ports belong to a
//! node, edges join two nodes, marks sit on a node or a port, panels are tables.
//!
//! The field names are the ones of agenticspec's planned entry point
//! (`agenticspec_render::page::render(&Page)`), so the swap to it changes the `render` module's
//! `use` lines and nothing that builds this model.

use serde::{Deserialize, Serialize};

pub const FORMAT: &str = "agenticspec-render-model/1";

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Page {
    pub format: String,
    pub title: String,
    pub summary: String,
    pub regions: Vec<Region>,
    pub nodes: Vec<Node>,
    pub ports: Vec<Port>,
    pub edges: Vec<Edge>,
    pub marks: Vec<Mark>,
    pub panels: Vec<Panel>,
}

/// A region and the regions inside it. `in` is the region it sits in (absent at the top);
/// `per` names the node it is one copy per instance of.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Region {
    pub id: String,
    pub label: String,
    #[serde(rename = "in", default, skip_serializing_if = "Option::is_none")]
    pub in_: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub per: Option<String>,
    #[serde(default)]
    pub regions: Vec<Region>,
}

/// A node. `group` picks its colour, icon and row; the badges are its properties in order.
/// The badges `kind`, `replicas` and `border` are drawn in the card's head, the others as rows.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Node {
    pub id: String,
    pub label: String,
    pub group: String,
    pub badges: Vec<Badge>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Badge {
    pub name: String,
    pub value: String,
}

/// A port of a node: `direction` is `in` or `out`; `contract` the contract it speaks, when known.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Port {
    pub node: String,
    pub name: String,
    pub kind: String,
    pub direction: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contract: Option<String>,
}

/// An edge; `count` parallel edges with one label are one edge.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub label: String,
    pub count: u32,
}

/// A mark on a node, or on one of its ports when `target.port` is set. Its `level` decides how
/// it is drawn: `info` (a transport, for example) or `refusal`, the default.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    pub target: Target,
    pub name: String,
    #[serde(default)]
    pub level: Level,
    pub detail: String,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    Info,
    #[default]
    Refusal,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Target {
    pub node: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub port: Option<String>,
}

/// A table. A panel whose first column is `part` is also listed, row by row, beside the node
/// of that id.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Panel {
    pub title: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}
