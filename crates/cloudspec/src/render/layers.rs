//! The layer of each block a part of an architecture names, and the bands of the page: one top-level
//! region per layer present, in layer order (`docs/layers.md` § The stack).
//!
//! The layer is the number of the `blocks/` directory that declares the block: one table,
//! [`BLOCKS`], read for every node. A test compares each entry with `blocks/` where that directory
//! exists; `1-contracts` and `10-runtimes` are layers of `docs/layers.md` without a directory yet.

/// Each block a part may name, and the file of `blocks/` that declares it (or will).
pub const BLOCKS: [(&str, &str); 28] = [
    ("artifact_store", "1-contracts/artifact_store.yaml"),
    ("container_registry", "1-contracts/container_registry.yaml"),
    ("graph_store", "1-contracts/graph_store.yaml"),
    ("key_value_store", "1-contracts/key_value_store.yaml"),
    ("model_endpoint", "1-contracts/model_endpoint.yaml"),
    ("pubsub", "1-contracts/pubsub.yaml"),
    ("queue", "1-contracts/queue.yaml"),
    ("record_store", "1-contracts/record_store.yaml"),
    ("semantic_store", "1-contracts/semantic_store.yaml"),
    ("sip_outbound_proxy", "1-contracts/sip_outbound_proxy.yaml"),
    ("sip_registrar", "1-contracts/sip_registrar.yaml"),
    ("stream", "1-contracts/stream.yaml"),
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

/// The layer a binding (`--binding`) is drawn in: `binding` of [`BLOCKS`].
pub const BINDING: u32 = 10;

/// The layer that holds the scope regions when no node of [`WORKLOADS`] is drawn.
pub const SCOPE: u32 = 3;

/// The layer whose band holds the scope regions.
pub const WORKLOADS: u32 = 5;

/// The label of each band, after its number.
const BANDS: [(u32, &str); 9] = [
    (1, "contracts"),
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

/// The label of the band of a layer: its number and name.
pub fn band_label(layer: Option<u32>) -> String {
    match layer {
        Some(n) => match BANDS.iter().find(|(b, _)| *b == n) {
            Some((_, name)) => format!("{n} {name}"),
            None => format!("{n}"),
        },
        None => "outside the layers".into(),
    }
}
