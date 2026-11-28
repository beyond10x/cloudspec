//! The layer of each block a part of an architecture names, and the bands of the page: one top-level
//! region per layer present, in layer order (`docs/layers.md` § The stack).
//!
//! A contract of a pack (`contracts/<pack>/`, embedded at build time, [`crate::contracts::packs`])
//! is layer 1. Any other block's layer is the number of the `blocks/` directory that declares it:
//! one table, [`BLOCKS`], read for every node. A test compares each entry with `blocks/` where
//! that directory exists; `10-runtimes` is a layer of `docs/layers.md` without a directory yet.

/// Each block a part may name, and the file of `blocks/` that declares it (or will).
pub const BLOCKS: [(&str, &str); 17] = [
    ("node_pool", "2-infrastructure/infrastructure.yaml"),
    ("scope", "3-scope/scope.yaml"),
    ("resources", "4-resources/resources.yaml"),
    ("artifacts", "4-resources/artifacts.yaml"),
    ("workloads", "5-workloads/workloads.yaml"),
    ("claims", "5-workloads/claims.yaml"),
    ("identity", "6-platform/identity.yaml"),
    ("limits", "6-platform/limits.yaml"),
    ("observability", "6-platform/observability.yaml"),
    ("scheduling", "6-platform/scheduling.yaml"),
    ("secrets", "6-platform/secrets.yaml"),
    ("edge", "7-edge/edge.yaml"),
    ("endpoints", "7-edge/edge.yaml"),
    ("services", "8-services/services.yaml"),
    ("runtime", "10-runtimes/runtime.yaml"),
    ("binding", "10-runtimes/binding.yaml"),
    ("actors", "13-actors/actors.yaml"),
];

/// The layer of a contract of a pack.
pub const CONTRACTS: u32 = 1;

/// The layer a binding (`--binding`) is drawn in: `binding` of [`BLOCKS`].
pub const BINDING: u32 = 10;

/// The layer that holds the scope regions when no node of [`WORKLOADS`] is drawn.
pub const SCOPE: u32 = 3;

/// The layer whose band holds the scope regions.
pub const WORKLOADS: u32 = 5;

/// The label of each band, after its number.
const BANDS: [(u32, &str); 10] = [
    (1, "contracts"),
    (2, "infrastructure"),
    (3, "scope"),
    (4, "resources"),
    (5, "workloads"),
    (6, "platform"),
    (7, "edge"),
    (8, "service instances"),
    (10, "binding"),
    (13, "actors"),
];

/// The number of a `blocks/` path: the digits before the first `-`.
fn number(path: &str) -> Option<u32> {
    path.split('-').next()?.parse().ok()
}

/// The layer of a block, from [`BLOCKS`]; `None` for a block of no layer (an external part that
/// keeps its source's block).
pub fn of(block: &str) -> Option<u32> {
    if crate::contracts::packs().contains_key(block) {
        return Some(CONTRACTS);
    }
    BLOCKS
        .iter()
        .find(|(b, _)| *b == block)
        .and_then(|(_, p)| number(p))
}

/// The id of the band of a layer, `None` for the band of the parts of no layer.
pub fn band_id(layer: Option<u32>) -> String {
    match layer {
        Some(n) => format!("layer-{n}"),
        None => "layer-none".into(),
    }
}

/// The label of a band's region: the layer's name, `other blocks` for the parts of no layer. The
/// renderer heads what a region holds `in <in>` and, with neither `in` nor `per`, `in <label>`,
/// which would print the label twice; a band's `in` is [`band_in`].
pub fn band_name(layer: Option<u32>) -> String {
    match layer {
        Some(n) => match BANDS.iter().find(|(b, _)| *b == n) {
            Some((_, name)) => (*name).into(),
            None => "blocks".into(),
        },
        None => "other blocks".into(),
    }
}

/// The `in` of a band's region, its number: `layer <n>`, `no layer` for the parts of no layer.
pub fn band_in(layer: Option<u32>) -> String {
    match layer {
        Some(n) => format!("layer {n}"),
        None => "no layer".into(),
    }
}

/// The label of a layer in a badge and a panel row: its number and name.
pub fn band_label(layer: Option<u32>) -> String {
    match layer {
        Some(n) => match BANDS.iter().find(|(b, _)| *b == n) {
            Some((_, name)) => format!("{n} {name}"),
            None => format!("{n}"),
        },
        None => "outside the layers".into(),
    }
}
