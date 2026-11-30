//! `cloudspec render html` on the hand-written fixture of `fixtures/render/`: the page model
//! equals the golden JSON and is a valid `agenticspec-render-model/1` document by the renderer
//! crate's own type, the page is the same bytes on every run and loads nothing from the network,
//! refusals, unresolved ports, transports, regions and collapsed links are drawn, top-level groups
//! are collapsed regions and a wide band wraps into rows.

use agenticspec_render::page::{Page, WRAP_WIDTH};
use serde_json::Value;
use std::path::PathBuf;

use super::{cloudspec, fixtures, fx, ok, scratch};

mod embed;
mod references;

const ARCH: &str = "render/shop.yaml";
const MODEL_OPEN: &str = "<script id=\"agenticspec-data\" type=\"application/json\">";

/// Render the fixture with the given extra inputs; the page, its model file parsed, and the
/// model file's bytes.
fn render_raw(name: &str, full: bool) -> (String, Value, String) {
    let dir = scratch(name);
    let page = dir.join("page.html");
    let model = dir.join("model.json");
    let (cov, check, binding) = (
        fx("render/shop.coverage.json"),
        fx("render/shop.check.json"),
        fx("render/shop.binding.yaml"),
    );
    let mut args = vec![
        "render".to_string(),
        "html".into(),
        "--from".into(),
        fx(ARCH),
        "--out".into(),
        page.to_string_lossy().into_owned(),
        "--model".into(),
        model.to_string_lossy().into_owned(),
    ];
    if full {
        for (k, v) in [
            ("--coverage", cov),
            ("--check", check),
            ("--binding", binding),
        ] {
            args.push(k.into());
            args.push(v);
        }
    }
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    ok(&args);
    let text = std::fs::read_to_string(&model).unwrap();
    (
        std::fs::read_to_string(&page).unwrap(),
        serde_json::from_str(&text).unwrap(),
        text,
    )
}

fn render(name: &str, full: bool) -> (String, Value) {
    let (page, model, _) = render_raw(name, full);
    (page, model)
}

/// The model embedded in a page, and the page with that script element removed.
fn split(page: &str) -> (Value, String) {
    let start = page.find(MODEL_OPEN).expect("the page embeds its model");
    let body = start + MODEL_OPEN.len();
    let end = body + page[body..].find("</script>").unwrap();
    let model = serde_json::from_str(&page[body..end]).unwrap();
    let rest = format!("{}{}", &page[..start], &page[end + "</script>".len()..]);
    (model, rest)
}

fn golden(name: &str) -> Value {
    let p = fixtures().join("render/golden").join(name);
    serde_json::from_slice(&std::fs::read(&p).unwrap()).unwrap()
}

#[test]
fn the_page_model_matches_the_golden_json() {
    for (name, full, file) in [
        ("render-golden-full", true, "shop.model.json"),
        ("render-golden-bare", false, "shop.bare.model.json"),
    ] {
        let (page, model) = render(name, full);
        assert_eq!(
            model,
            golden(file),
            "{file}: run `task fixtures` and review the diff"
        );
        let (embedded, _) = split(&page);
        assert_eq!(
            embedded, model,
            "{file}: the embedded model is the one written"
        );
    }
}

#[test]
fn the_model_file_round_trips_through_the_renderer_crate_type() {
    for (name, full) in [("render-type-full", true), ("render-type-bare", false)] {
        let (_, _, text) = render_raw(name, full);
        let page: Page = serde_json::from_str(&text)
            .expect("--model output is an agenticspec-render-model/1 page");
        assert_eq!(page.format, agenticspec_render::page::FORMAT);
        let mut again = serde_json::to_string_pretty(&page).unwrap();
        again.push('\n');
        assert!(again == text, "{name}: the round trip changed the model");
    }
}

#[test]
fn the_same_inputs_give_the_same_bytes() {
    let (a, _) = render("render-twice-a", true);
    let (b, _) = render("render-twice-b", true);
    assert!(a == b, "two runs gave different pages");
}

#[test]
fn the_page_holds_no_url_outside_the_embedded_model() {
    let (page, _) = render("render-no-url", true);
    let (_, rest) = split(&page);
    for scheme in ["http://", "https://"] {
        assert!(
            !rest.contains(scheme),
            "{scheme} outside the embedded model"
        );
    }
    for loader in ["<link ", " src=", "@import", "fetch(", "XMLHttpRequest"] {
        assert!(!rest.contains(loader), "{loader} in the page");
    }
}

fn marks<'a>(model: &'a Value, name: &str) -> Vec<&'a Value> {
    model["marks"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["name"] == name)
        .collect()
}

fn port<'a>(model: &'a Value, node: &str, name: &str) -> &'a Value {
    model["ports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["node"] == node && p["name"] == name)
        .unwrap_or_else(|| panic!("no port {node}.{name}"))
}

#[test]
fn a_refusal_of_the_check_result_is_drawn_on_its_port_and_its_part() {
    let (page, model) = render("render-refusal", true);
    let unresolved = marks(&model, "use_unresolved");
    assert_eq!(unresolved.len(), 1);
    assert_eq!(unresolved[0]["target"]["node"], "api");
    assert_eq!(unresolved[0]["target"]["port"], "orders");
    assert!(unresolved[0]["detail"]
        .as_str()
        .unwrap()
        .contains("orders/1"));
    let off_edge = marks(&model, "public_channel_off_edge");
    assert_eq!(off_edge.len(), 1);
    assert_eq!(off_edge[0]["target"], serde_json::json!({"node": "api"}));
    for m in unresolved.iter().chain(&off_edge) {
        assert_eq!(m["level"], "refusal");
    }
    let (_, svg) = split(&page);
    for s in [
        "<g class=\"port refused unresolved\" data-port=\"api.orders\">",
        "<tspan class=\"rule\">use_unresolved</tspan>",
        "<path class=\"unresolved-end\"",
        "refused\" style=\"--c:#2f6fb0\" data-part=\"api\"><rect class=\"refusal-ring\"",
        "<g class=\"chip refusal\"><title>public_channel_off_edge: ",
    ] {
        assert!(svg.contains(s), "the page lacks {s}");
    }
}

#[test]
fn without_a_check_result_no_port_of_the_example_is_unresolved() {
    let (page, model) = render("render-bare", false);
    assert!(
        marks(&model, "use_unresolved").is_empty(),
        "orders and stt_backup are optional, assist and stt are linked"
    );
    assert!(marks(&model, "public_channel_off_edge").is_empty());
    assert!(port(&model, "agent", "call").get("via").is_none());
    assert!(!split(&page)
        .1
        .contains("<tspan class=\"rule\">use_unresolved</tspan>"));
}

#[test]
fn an_unlinked_required_use_port_is_refused_by_the_check_before_a_page_is_drawn() {
    // The example with orders required: the check refuses it (use_unresolved) and render draws
    // no page; the renderer never sees the port.
    let text = std::fs::read_to_string(fx(ARCH)).unwrap();
    let optional = "contract: orders/1, required: false}";
    assert!(text.contains(optional));
    let dir = scratch("render-required-unlinked");
    let from = dir.join("shop.yaml");
    std::fs::write(
        &from,
        text.replacen(optional, "contract: orders/1, required: true}", 1),
    )
    .unwrap();
    let page = dir.join("page.html");
    let run = cloudspec(&[
        "render",
        "html",
        "--from",
        from.to_str().unwrap(),
        "--out",
        page.to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(1));
    assert!(!page.exists());
    let printed: Value = serde_json::from_slice(&run.stdout).unwrap();
    let v = printed[0]["violations"].as_array().unwrap();
    assert_eq!(v.len(), 1, "{printed:#}");
    assert_eq!(v[0]["rule"], "use_unresolved");
    assert_eq!(v[0]["subject"], "api");
    assert_eq!(v[0]["port"], "orders");
    assert!(v[0]["message"].as_str().unwrap().contains("orders/1"));
}

#[test]
fn an_unresolved_port_and_a_transport_via_are_in_the_model() {
    let (_, model) = render("render-port-fields", true);
    assert_eq!(port(&model, "api", "orders")["unresolved"], true);
    let flagged: Vec<String> = model["ports"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p["unresolved"] == true)
        .map(|p| {
            format!(
                "{}.{}",
                p["node"].as_str().unwrap(),
                p["name"].as_str().unwrap()
            )
        })
        .collect();
    assert_eq!(flagged, ["api.orders"], "linked and optional ports resolve");
    assert_eq!(port(&model, "agent", "call")["via"], "sip + rtp");
    assert_eq!(port(&model, "stt-engine", "audio")["via"], "media_bridge");
    let vias = model["ports"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p.get("via").is_some())
        .count();
    assert_eq!(vias, 2, "only the binding's session ports carry a via");
}

/// The four numbers of an SVG `data-box` or rect: x, y, width, height.
fn rect(s: &str) -> [f64; 4] {
    let v: Vec<f64> = s.split(' ').map(|x| x.parse().unwrap()).collect();
    [v[0], v[1], v[2], v[3]]
}

fn attr<'a>(tag: &'a str, name: &str) -> &'a str {
    let open = format!("{name}=\"");
    let start = tag.find(&open).unwrap() + open.len();
    &tag[start..start + tag[start..].find('"').unwrap()]
}

#[test]
fn a_node_sits_inside_its_scope_region() {
    let (page, model) = render("render-region", true);
    let node = |id: &str| {
        model["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|n| n["id"] == id)
            .unwrap()
            .clone()
    };
    assert_eq!(node("agent")["region"], "sandbox");
    assert_eq!(node("api")["region"], "tenant-a");
    assert_eq!(node("customer")["region"], "layer-13");
    let sandbox = &band(&model, "layer-5")["regions"][0]["regions"][0]["regions"][0];
    assert_eq!(sandbox["id"], "sandbox");
    assert_eq!(sandbox["in"], "tenant-a");

    let (_, svg) = split(&page);
    let frame_at = svg
        .find("data-region=\"sandbox\"><rect class=\"region-bg\"")
        .expect("the sandbox region is drawn");
    let frame_tag = &svg[frame_at..frame_at + svg[frame_at..].find("/>").unwrap()];
    let [fx_, fy, fw, fh] = rect(&format!(
        "{} {} {} {}",
        attr(frame_tag, "x"),
        attr(frame_tag, "y"),
        attr(frame_tag, "width"),
        attr(frame_tag, "height")
    ));
    let card_at = svg.find("data-part=\"agent\">").expect("the agent card");
    let card = &svg[card_at..card_at + svg[card_at..].find("/>").unwrap()];
    let [x, y, w, h] = rect(attr(card, "data-box"));
    assert!(
        x >= fx_ && y >= fy && x + w <= fx_ + fw && y + h <= fy + fh,
        "the agent card ({x} {y} {w} {h}) lies inside the sandbox frame ({fx_} {fy} {fw} {fh})"
    );
}

#[test]
fn parallel_links_of_one_contract_are_one_edge_with_a_count() {
    let (page, model) = render("render-count", true);
    let edges: Vec<&Value> = model["edges"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["from"] == "agent" && e["to"] == "stt-engine.audio")
        .collect();
    assert_eq!(edges.len(), 1, "two links from different ports to one port");
    assert_eq!(edges[0]["label"], "speech_to_text/1");
    assert_eq!(edges[0]["count"], 2);
    let others = model["edges"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e.get("count").is_some())
        .count();
    assert_eq!(others, 1, "no other edge is collapsed");
    let (_, svg) = split(&page);
    let at = svg
        .find("data-from=\"agent\" data-to=\"stt-engine.audio\"")
        .expect("the collapsed edge is drawn");
    let tag = &svg[at..at + svg[at..].find('>').unwrap()];
    assert!(
        tag.contains("marker-end:url(#arrow-2)"),
        "a count of 2 draws the heavier stroke: {tag}"
    );
}

#[test]
fn each_group_has_its_colour_and_icon_and_properties_go_to_details() {
    let (page, model) = render("render-groups", true);
    let groups = model["groups"].as_array().unwrap();
    let names: Vec<&str> = groups.iter().map(|g| g["name"].as_str().unwrap()).collect();
    assert_eq!(
        names,
        ["workload", "stream", "need", "actor", "edge", "binding"],
        "one entry per group on the page, in a fixed order"
    );
    for g in groups {
        assert!(g["colour"].is_string() && g["icon"].is_string(), "{g}");
    }
    let api = model["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["id"] == "api")
        .unwrap();
    for b in api["badges"].as_array().unwrap() {
        let card =
            ["kind", "replicas", "external", "border"].contains(&b["name"].as_str().unwrap());
        assert_eq!(b.get("on").is_none(), card, "{b}");
    }
    let (_, html) = split(&page);
    assert!(html.contains("aria-label=\"Details\""));
    assert!(html.contains("<th scope=\"row\">api</th><td>role</td><td>gateway</td>"));
}

#[test]
fn the_page_shows_regions_parts_ports_transports_and_coverage() {
    let (page, model) = render("render-shows", true);
    let ids = |v: &Value| v["id"].as_str().unwrap().to_string();
    let top = &band(&model, "layer-5")["regions"][0];
    assert_eq!(ids(top), "operator");
    assert_eq!(ids(&top["regions"][0]), "tenant-a");
    assert_eq!(top["regions"][0]["regions"][0]["per"], "agent");
    let kinds: std::collections::BTreeSet<&str> = model["ports"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p["node"] == "api")
        .map(|p| p["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds.len(), 6, "api has ports of six kinds: {kinds:?}");
    assert_eq!(port(&model, "api", "orders")["contract"], "orders/1");
    let panels: Vec<&str> = model["panels"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["title"].as_str().unwrap())
        .collect();
    assert_eq!(
        panels,
        [
            "Links",
            "Ports",
            "Refusals",
            "Coverage by layer",
            "Coverage"
        ]
    );
    let (_, html) = split(&page);
    for s in [
        "data-region=\"sandbox\"",
        "<text class=\"region-sub\"",
        ">per agent</text>",
        "data-part=\"public\"",
        "aria-label=\"public, edge, kind endpoint, visibility public, border faces outside\"",
        "<tspan class=\"via\">sip + rtp</tspan>",
        "<th scope=\"row\">agent</th><td>package</td><td title=\"agent digest sha256:4444444444444444444444444444444444444444444444444444444444444444, runtime image registry.example/agent-runtime@sha256:5555555555555555555555555555555555555555555555555555555555555555\"",
        "<td>mapped_with_loss</td>",
    ] {
        assert!(html.contains(s), "the page lacks {s}");
    }
}

#[test]
fn a_bundle_is_translated_in_memory_and_its_coverage_listed() {
    let dir = scratch("render-bundle");
    let page = dir.join("page.html");
    let model = dir.join("model.json");
    ok(&[
        "render",
        "html",
        "--from",
        &fx("agenticspec/neutral/neutral.bundle.yaml"),
        "--out",
        page.to_str().unwrap(),
        "--model",
        model.to_str().unwrap(),
    ]);
    let m: Value = serde_json::from_slice(&std::fs::read(&model).unwrap()).unwrap();
    let cov = m["panels"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["title"] == "Coverage")
        .expect("the translation's coverage is listed");
    assert!(cov["rows"]
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r[1] == "translate agenticspec"));
}

#[test]
fn render_without_out_is_a_usage_error() {
    let out = cloudspec(&["render", "html", "--from", &fx(ARCH)]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("missing --out"));
}

/// The top-level region (band) with this id.
fn band<'a>(model: &'a Value, id: &str) -> &'a Value {
    model["regions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["id"] == id)
        .unwrap_or_else(|| panic!("no band {id}"))
}

/// Render one architecture with the given extra arguments; the page and its model.
fn render_file(name: &str, arch: &str, extra: &[&str]) -> (String, Value) {
    let dir = scratch(name);
    let page = dir.join("page.html");
    let model = dir.join("model.json");
    let mut args = vec![
        "render",
        "html",
        "--from",
        arch,
        "--out",
        page.to_str().unwrap(),
        "--model",
        model.to_str().unwrap(),
    ];
    args.extend_from_slice(extra);
    ok(&args);
    (
        std::fs::read_to_string(&page).unwrap(),
        serde_json::from_slice(&std::fs::read(&model).unwrap()).unwrap(),
    )
}

fn badge<'a>(node: &'a Value, name: &str) -> &'a Value {
    &node["badges"]
        .as_array()
        .unwrap()
        .iter()
        .find(|b| b["name"] == name)
        .unwrap_or_else(|| panic!("{} has no badge {name}", node["id"]))["value"]
}

#[test]
fn each_node_sits_in_the_band_of_its_layer_in_layer_order() {
    let binding = fx("render/layers.binding.yaml");
    let (_, model) = render_file(
        "render-layers",
        &fx("render/layers.yaml"),
        &["--binding", &binding],
    );
    let bands: Vec<&str> = model["regions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        bands,
        [
            "layer-1",
            "layer-4",
            "layer-5",
            "layer-6",
            "layer-7",
            "layer-8",
            "layer-10",
            "layer-13",
            "layer-none"
        ],
        "one band per layer present, in layer order; the scope nests in the workload band"
    );
    assert_eq!(band(&model, "layer-8")["label"], "service instances");
    assert_eq!(band(&model, "layer-8")["in"], "layer 8");
    assert_eq!(band(&model, "layer-none")["label"], "other blocks");
    assert_eq!(band(&model, "layer-none")["in"], "no layer");
    let shop = &band(&model, "layer-5")["regions"][0];
    assert_eq!(
        shop["id"], "shop",
        "the scope region nests in the workload band"
    );
    assert_eq!(
        shop["in"], "workloads",
        "a top-level scope is headed by its band"
    );
    for (node, region, layer) in [
        ("orders", "layer-1", "1 contracts"),
        ("data", "layer-4", "4 resources"),
        ("api", "shop", "5 workloads"),
        ("login", "layer-6", "6 platform"),
        ("public", "layer-7", "7 edge"),
        ("db", "layer-8", "8 service instances"),
        ("binding:local", "layer-10", "10 binding"),
        ("customer", "layer-13", "13 actors"),
        ("model", "layer-none", "outside the layers"),
    ] {
        let n = model["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|n| n["id"] == node)
            .unwrap_or_else(|| panic!("no node {node}"));
        assert_eq!(n["region"], region, "{node}");
        assert_eq!(badge(n, "layer"), layer, "{node}");
    }
    let orders = model["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["id"] == "orders")
        .unwrap();
    assert_eq!(badge(orders, "scope"), "shop", "a need in a scope names it");
    assert!(
        model["edges"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["from"] == "api" && e["to"] == "db"),
        "a link crosses bands"
    );
}

#[test]
fn a_node_pool_sits_in_the_infrastructure_band_of_layer_2() {
    let (_, model) = render_file(
        "render-node-pools",
        &fx("architectures/node-pools.yaml"),
        &[],
    );
    let bands: Vec<&str> = model["regions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        bands,
        ["layer-2", "layer-5", "layer-13"],
        "the node pools in a band of their own, before the workloads"
    );
    assert_eq!(band(&model, "layer-2")["label"], "infrastructure");
    assert_eq!(band(&model, "layer-2")["in"], "layer 2");
    for pool in ["general", "arm", "fixed"] {
        let n = model["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|n| n["id"] == pool)
            .unwrap_or_else(|| panic!("no node {pool}"));
        assert_eq!(n["region"], "layer-2", "{pool}");
        assert_eq!(badge(n, "layer"), "2 infrastructure", "{pool}");
    }
}

#[test]
fn without_a_binding_there_is_no_binding_band() {
    let (_, model) = render_file("render-layers-bare", &fx("render/layers.yaml"), &[]);
    assert!(model["regions"]
        .as_array()
        .unwrap()
        .iter()
        .all(|r| r["id"] != "layer-10"));
}

#[test]
fn the_layer_table_names_the_blocks_directory_of_each_block() {
    let root = fixtures().join("..");
    let src = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/render/layers.rs"),
    )
    .unwrap();
    let mut checked = 0;
    for line in src.lines() {
        let Some(rest) = line.trim().strip_prefix("(\"") else {
            continue;
        };
        let Some((_, path)) = rest.split_once("\", \"") else {
            continue;
        };
        let Some(path) = path.strip_suffix("\"),") else {
            continue;
        };
        let dir = path.split('/').next().unwrap();
        if root.join("blocks").join(dir).is_dir() {
            assert!(
                root.join("blocks").join(path).is_file(),
                "blocks/{path} of the layer table does not exist"
            );
            checked += 1;
        }
    }
    assert!(
        checked >= 14,
        "the table names the blocks of blocks/ ({checked})"
    );
}

#[test]
fn coverage_by_layer_totals_the_entries_of_each_layer() {
    let (_, model) = render("render-by-layer", true);
    let panel = model["panels"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["title"] == "Coverage by layer")
        .expect("the panel Coverage by layer");
    let rows = panel["rows"].as_array().unwrap();
    let workloads = rows
        .iter()
        .find(|r| r[0] == "5 workloads")
        .expect("a row for layer 5");
    assert_eq!(workloads[1], "4", "api, agent, stt-engine and worker");
    let total: usize = rows
        .iter()
        .flat_map(|r| r.as_array().unwrap()[2..].iter())
        .map(|c| c.as_str().unwrap().parse::<usize>().unwrap())
        .sum();
    let entries: usize = model["panels"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["title"] == "Coverage")
        .unwrap()["rows"]
        .as_array()
        .unwrap()
        .len();
    assert_eq!(total, entries, "every coverage entry is counted once");
}

/// `story:coverage-not-expressed`: an entry the source holds and the architecture does not
/// express yet is counted apart, in a last column, never as refused.
#[test]
fn coverage_by_layer_counts_what_is_not_expressed_apart() {
    let (_, model) = render("render-not-expressed", true);
    let panel = model["panels"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["title"] == "Coverage by layer")
        .expect("the panel Coverage by layer");
    let columns: Vec<&str> = panel["columns"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c.as_str().unwrap())
        .collect();
    assert_eq!(
        columns,
        [
            "layer",
            "parts",
            "mapped",
            "mapped_with_loss",
            "refused",
            "not_expressed"
        ]
    );
    let none = panel["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r[0] == "no part")
        .expect("the row of entries that produced no part");
    assert_eq!(none[5], "1", "services.mail: {none}");
    assert_eq!(none[4], "0", "not counted as refused: {none}");
}

/// The panel "Coverage": each row by its column name, keyed by the entry's object.
fn coverage_rows(model: &Value) -> Vec<std::collections::BTreeMap<String, String>> {
    let panel = model["panels"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["title"] == "Coverage")
        .expect("the panel Coverage");
    let columns: Vec<String> = panel["columns"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c.as_str().unwrap().to_owned())
        .collect();
    panel["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            columns
                .iter()
                .cloned()
                .zip(
                    r.as_array()
                        .unwrap()
                        .iter()
                        .map(|c| c.as_str().unwrap().to_owned()),
                )
                .collect()
        })
        .collect()
}

/// `story:agent-coverage-follow-ups`: the row of a `not_expressed` entry in the panel "Coverage"
/// shows its `reason` and, when the entry has one, its `gap`; other rows leave both empty.
#[test]
fn the_coverage_row_of_an_entry_not_expressed_shows_its_reason_and_its_gap() {
    const REASON: &str = "the architecture has no construct for an outbound mail relay yet";
    let (_, model) = render("render-not-expressed-row", true);
    let rows = coverage_rows(&model);
    let row = |object: &str| {
        rows.iter()
            .find(|r| r.get("object").map(String::as_str) == Some(object))
            .unwrap_or_else(|| panic!("a row for {object}: {rows:?}"))
            .clone()
    };
    let mail = row("services.mail");
    assert_eq!(mail["status"], "not_expressed", "{mail:?}");
    assert_eq!(
        mail.get("reason").map(String::as_str),
        Some(REASON),
        "{mail:?}"
    );
    assert_eq!(mail.get("gap").map(String::as_str), Some("G7"), "{mail:?}");
    let api = row("services.api");
    assert_eq!(
        (api["reason"].as_str(), api["gap"].as_str()),
        ("", ""),
        "{api:?}"
    );

    // An entry with a reason and no gap: the reason shown, the gap cell empty.
    let dir = scratch("render-not-expressed-no-gap");
    let cov = dir.join("coverage.json");
    let text = std::fs::read_to_string(fx("render/shop.coverage.json")).unwrap();
    let without = text.replace("          \"gap\": \"G7\",\n", "");
    assert_ne!(without, text, "the fixture's entry names a gap");
    std::fs::write(&cov, without).unwrap();
    let (_, model) = render_file(
        "render-not-expressed-no-gap-out",
        &fx(ARCH),
        &["--coverage", cov.to_str().unwrap()],
    );
    let rows = coverage_rows(&model);
    let mail = rows
        .iter()
        .find(|r| r["object"] == "services.mail")
        .expect("the row of services.mail");
    assert_eq!(
        (mail["reason"].as_str(), mail["gap"].as_str()),
        (REASON, ""),
        "{mail:?}"
    );
}

#[test]
fn links_inside_one_scope_are_drawn_as_edges() {
    let (page, model) = render_file("render-one-scope", &fx("render/one-scope.yaml"), &[]);
    assert_eq!(model["edges"].as_array().unwrap().len(), 3);
    let (_, svg) = split(&page);
    assert_eq!(svg.matches("<path class=\"edge").count(), 3);
    for (from, to) in [("web", "api"), ("api", "cache"), ("web", "cache")] {
        assert!(
            svg.contains(&format!("data-from=\"{from}\" data-to=\"{to}\"")),
            "the edge {from} -> {to} is drawn"
        );
    }

    // Every node in the one scope: the renderer still draws each link inside the region.
    let dir = scratch("render-whole-region");
    let arch = dir.join("whole.yaml");
    let text = std::fs::read_to_string(fx("render/one-scope.yaml"))
        .unwrap()
        .replace("    kind: key_value_store\n", "    kind: service\n    replicas: 1\n    image: registry.example/cache@sha256:3333333333333333333333333333333333333333333333333333333333333333\n")
        .replace("carries: key_value_store.put}", "carries: http, protocol: http}")
        .replace("carries: key_value_store.get}", "carries: tcp, protocol: tcp}");
    std::fs::write(&arch, text).unwrap();
    let (page, model) = render_file("render-whole-region-out", arch.to_str().unwrap(), &[]);
    assert!(model["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .all(|n| n["region"] == "shop"));
    assert_eq!(split(&page).1.matches("<path class=\"edge").count(), 3);
}

#[test]
fn no_edge_end_names_a_missing_port_or_a_region() {
    let dir = scratch("render-edge-ends");
    let arch = dir.join("ends.yaml");
    let text = std::fs::read_to_string(fx("render/one-scope.yaml"))
        .unwrap()
        .replace(
            "carries: http, protocol: http}",
            "carries: http, protocol: http, to_port: nowhere}\n- {from: web, to: shop, carries: tcp, protocol: tcp}",
        );
    std::fs::write(&arch, text).unwrap();
    let (page, model) = render_file("render-edge-ends-out", arch.to_str().unwrap(), &[]);
    let ends: Vec<(&str, &str)> = model["edges"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| (e["from"].as_str().unwrap(), e["to"].as_str().unwrap()))
        .collect();
    assert_eq!(
        ends,
        [("web", "api"), ("api", "cache"), ("web", "cache")],
        "a port the node lacks is not named; a link to a scope is no edge"
    );
    let undrawn = model["panels"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["title"] == "Links not drawn")
        .expect("the link to the scope is listed");
    assert_eq!(undrawn["rows"][0][1], "shop");
    assert!(undrawn["rows"][0][4].as_str().unwrap().contains("scope"));
    assert_eq!(split(&page).1.matches("<path class=\"edge").count(), 3);
}

const MANY: &str = "render/many.yaml";
const SHARED: &str = "Same on every card of a group";

fn nodes(model: &Value) -> &Vec<Value> {
    model["nodes"].as_array().unwrap()
}

fn node<'a>(model: &'a Value, id: &str) -> &'a Value {
    nodes(model)
        .iter()
        .find(|n| n["id"] == id)
        .unwrap_or_else(|| panic!("no node {id}"))
}

/// The `name value` of each badge a node shows on its card.
fn on_card(node: &Value) -> Vec<String> {
    node["badges"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|b| b.get("on").is_none())
        .map(|b| {
            format!(
                "{} {}",
                b["name"].as_str().unwrap(),
                b["value"].as_str().unwrap()
            )
        })
        .collect()
}

fn panel<'a>(model: &'a Value, title: &str) -> Option<&'a Value> {
    model["panels"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["title"] == title)
}

#[test]
fn a_badge_the_same_on_every_card_of_a_group_is_named_once_not_on_each_card() {
    let (page, model) = render_file("render-many", &fx(MANY), &[]);
    let shop: Vec<&Value> = nodes(&model)
        .iter()
        .filter(|n| n["region"] == "shop")
        .collect();
    assert!(shop.len() >= 20, "{} nodes in the one scope", shop.len());
    let mut groups: std::collections::BTreeMap<&str, Vec<&Value>> = Default::default();
    for n in nodes(&model) {
        groups
            .entry(n["group"].as_str().unwrap())
            .or_default()
            .push(n);
    }
    for (group, members) in &groups {
        if members.len() < 2 {
            continue;
        }
        for b in on_card(members[0]) {
            assert!(
                !members.iter().all(|m| on_card(m).contains(&b)),
                "`{b}` is drawn on every card of group {group}"
            );
        }
    }
    for (id, shown) in [
        ("search", "replicas 3"),
        ("web", "replicas 1"),
        ("web", "serves 8080"),
        ("api", "serves 8081"),
        ("sessions", "provides graph_store on graph"),
        ("users", "needs record_store"),
        ("cache", "contract key_value_store"),
        ("jobs", "contract queue"),
        ("files", "contract artifact_store"),
    ] {
        assert!(
            on_card(node(&model, id)).contains(&shown.to_string()),
            "{id} shows `{shown}` on its card: {:?}",
            on_card(node(&model, id))
        );
    }
    let shared = panel(&model, SHARED).expect("the values common to a group are named");
    assert_eq!(
        shared["columns"],
        serde_json::json!(["group", "badge", "value", "cards"])
    );
    assert_eq!(
        shared["rows"],
        serde_json::json!([["workload", "kind", "service", "20"]]),
        "named once, with the number of cards it holds for"
    );
    let (_, html) = split(&page);
    let svg = &html[html.find("<svg").unwrap()..html.find("</svg>").unwrap()];
    assert!(
        svg.contains("data-part=\"stock\""),
        "the graph holds the cards"
    );
    assert!(!svg.contains("kind service"), "no card says kind service");
}

#[test]
fn badges_on_the_panel_keep_every_value() {
    let (page, model) = render_file("render-many-panel", &fx(MANY), &[]);
    for n in nodes(&model) {
        let on_panel: Vec<&str> = n["badges"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|b| b["on"] == "panel")
            .map(|b| b["name"].as_str().unwrap())
            .collect();
        for name in ["block", "layer"] {
            assert!(on_panel.contains(&name), "{} keeps {name}", n["id"]);
        }
    }
    let package = nodes(&model)
        .iter()
        .filter(|n| n["group"] == "workload")
        .filter(|n| badge(n, "block") == "workloads")
        .count();
    assert_eq!(
        package, 20,
        "the same block on every workload stays on the panel"
    );
    let (_, html) = split(&page);
    assert!(html.contains("<th scope=\"row\">web</th><td>block</td><td>workloads</td>"));
    assert!(html.contains("<th scope=\"row\">stock</th><td>block</td><td>workloads</td>"));
}

/// Every page model the render fixtures give, by name, and one with a link to its scope, a port
/// its node lacks and a part named like a band.
fn every_page() -> Vec<(String, Value)> {
    let binding = fx("render/layers.binding.yaml");
    let mut out = vec![
        ("shop full".to_string(), render("render-every-full", true).1),
        (
            "shop bare".to_string(),
            render("render-every-bare", false).1,
        ),
        (
            "layers".to_string(),
            render_file(
                "render-every-layers",
                &fx("render/layers.yaml"),
                &["--binding", &binding],
            )
            .1,
        ),
        (
            "one-scope".to_string(),
            render_file("render-every-one", &fx("render/one-scope.yaml"), &[]).1,
        ),
        (
            "many".to_string(),
            render_file("render-every-many", &fx(MANY), &[]).1,
        ),
        (
            "groups".to_string(),
            render_file("render-every-groups", &groups_arch(), &[]).1,
        ),
    ];
    let dir = scratch("render-every-odd");
    let arch = dir.join("odd.yaml");
    let text = std::fs::read_to_string(fx("render/one-scope.yaml"))
        .unwrap()
        .replace("  cache:\n", "  layer-1:\n")
        .replace("to: cache,", "to: layer-1,")
        .replace(
            "carries: http, protocol: http}",
            "carries: http, protocol: http, to_port: nowhere}\n- {from: web, to: shop, carries: tcp, protocol: tcp}",
        );
    std::fs::write(&arch, text).unwrap();
    out.push((
        "odd".to_string(),
        render_file("render-every-odd-out", arch.to_str().unwrap(), &[]).1,
    ));
    out
}

#[test]
fn no_edge_end_is_other_than_a_node_or_a_declared_port() {
    for (name, model) in every_page() {
        let ids: Vec<&str> = nodes(&model)
            .iter()
            .map(|n| n["id"].as_str().unwrap())
            .collect();
        let ports: Vec<(&str, &str)> = model["ports"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| (p["node"].as_str().unwrap(), p["name"].as_str().unwrap()))
            .collect();
        for e in model["edges"].as_array().unwrap() {
            for end in [e["from"].as_str().unwrap(), e["to"].as_str().unwrap()] {
                let known = ids.contains(&end)
                    || end
                        .split_once('.')
                        .is_some_and(|(n, p)| ids.contains(&n) && ports.contains(&(n, p)));
                assert!(
                    known,
                    "{name}: edge end {end} is no node and no declared port"
                );
            }
        }
    }
    let (_, model) = render_file("render-many-undrawn", &fx(MANY), &[]);
    let undrawn = panel(&model, "Links not drawn").expect("the link to the scope is listed");
    assert_eq!(
        undrawn["rows"],
        serde_json::json!([[
            "admin",
            "shop",
            "http",
            "1",
            "shop is a scope, drawn as a region"
        ]])
    );
}

/// The renderer drops a port whose node is no node, and is to refuse it in `Page::check`: every
/// port of every page names a node of that page.
#[test]
fn every_port_names_a_node_of_its_page() {
    let mut seen = 0;
    for (name, model) in every_page() {
        let ids: Vec<&str> = nodes(&model)
            .iter()
            .map(|n| n["id"].as_str().unwrap())
            .collect();
        let ports = model["ports"].as_array().unwrap();
        for p in ports {
            let node = p["node"].as_str().unwrap();
            assert!(
                ids.contains(&node),
                "{name}: port {} names {node}, no node of the page",
                p["name"]
            );
            seen += 1;
        }
    }
    assert!(seen > 0, "the pages declare ports");
}

#[test]
fn every_render_fixture_page_passes_the_renderer_check() {
    for (name, model) in every_page() {
        let page: Page = serde_json::from_value(model)
            .unwrap_or_else(|e| panic!("{name}: the renderer refuses the page: {e}"));
        assert_eq!(page.check(), Ok(()), "{name}");
    }
}

/// Each `data-band` of the page's SVG, in document order, with its box.
fn band_boxes(svg: &str) -> Vec<(String, [f64; 4])> {
    let mut out = Vec::new();
    let mut rest = svg;
    while let Some(at) = rest.find("data-band=\"") {
        let tag = &rest[at..at + rest[at..].find("/>").unwrap()];
        out.push((
            attr(tag, "data-band").to_string(),
            rect(attr(tag, "data-band-box")),
        ));
        rest = &rest[at + tag.len()..];
    }
    out
}

#[test]
fn the_bands_stack_top_to_bottom_in_layer_order() {
    let binding = fx("render/layers.binding.yaml");
    let (page, model) = render_file(
        "render-bands",
        &fx("render/layers.yaml"),
        &["--binding", &binding],
    );
    assert_eq!(
        model["layout"], "bands",
        "the page asks for one band per layer"
    );
    let order: Vec<&str> = model["regions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_str().unwrap())
        .collect();
    let (_, html) = split(&page);
    let drawn = band_boxes(&html);
    let ids: Vec<&str> = drawn.iter().map(|(id, _)| id.as_str()).collect();
    assert_eq!(ids, order, "each band drawn, in the order of the model");
    for pair in drawn.windows(2) {
        let ([_, y0, _, h0], [_, y1, ..]) = (pair[0].1, pair[1].1);
        assert!(
            y0 + h0 <= y1,
            "band {} ends above band {} begins",
            pair[0].0,
            pair[1].0
        );
    }
    // Each card lies inside the band of its layer.
    let band_of = |region: &str| -> String {
        fn holds(r: &Value, id: &str) -> bool {
            r["id"] == id
                || r["regions"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .any(|c| holds(c, id))
        }
        model["regions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|b| holds(b, region))
            .unwrap()["id"]
            .as_str()
            .unwrap()
            .into()
    };
    for n in nodes(&model) {
        let id = n["id"].as_str().unwrap();
        let band = band_of(n["region"].as_str().unwrap());
        let [bx, by, bw, bh] = drawn.iter().find(|(b, _)| *b == band).unwrap().1;
        let at = html
            .find(&format!("data-part=\"{id}\">"))
            .unwrap_or_else(|| panic!("the card of {id}"));
        let card = &html[at..at + html[at..].find("/>").unwrap()];
        let [x, y, w, h] = rect(attr(card, "data-box"));
        assert!(
            x >= bx && y >= by && x + w <= bx + bw && y + h <= by + bh,
            "{id} ({x} {y} {w} {h}) lies inside band {band} ({bx} {by} {bw} {bh})"
        );
    }
}

#[test]
fn a_band_of_many_workloads_wraps_into_rows_and_opens_readable() {
    // 24 service workloads in no scope, so all of them are cards of one band (layer 5); one
    // actor reaches the first, so the page has two bands.
    let mut text = String::from(
        "format: cloudspec-architecture/2\narchitecture: wide\nsummary: A neutral band of 24 services.\nparts:\n  customer:\n    kind: human\n",
    );
    for i in 0..24 {
        text.push_str(&format!(
            "  w{i:02}:\n    kind: service\n    replicas: 1\n    image: registry.example/w{i:02}@sha256:{}\n",
            format!("{:02}", i + 1).repeat(32)
        ));
    }
    text.push_str("links:\n- {from: customer, to: w00, carries: http, protocol: http}\n");
    let dir = scratch("render-wide-arch");
    let arch = dir.join("wide.yaml");
    std::fs::write(&arch, text).unwrap();
    let (page, model) = render_file("render-wide", arch.to_str().unwrap(), &[]);
    let ids: Vec<String> = (0..24).map(|i| format!("w{i:02}")).collect();
    for id in &ids {
        assert_eq!(node(&model, id)["region"], "layer-5", "{id}");
    }

    let (_, html) = split(&page);
    let start = html.find("<svg class=\"graph\"").expect("the graph");
    let svg = &html[start..start + html[start..].find("</svg>").unwrap()];
    let mut rows: Vec<(f64, Vec<[f64; 4]>)> = Vec::new();
    for id in &ids {
        let at = svg
            .find(&format!("data-part=\"{id}\">"))
            .unwrap_or_else(|| panic!("the card of {id}"));
        let card = &svg[at..at + svg[at..].find("/>").unwrap()];
        let b = rect(attr(card, "data-box"));
        match rows.iter_mut().find(|(y, _)| (y - b[1]).abs() < 1.0) {
            Some((_, r)) => r.push(b),
            None => rows.push((b[1], vec![b])),
        }
    }
    assert!(rows.len() >= 2, "24 cards in {} row(s)", rows.len());
    for (y, r) in &rows {
        let left = r.iter().map(|b| b[0]).fold(f64::INFINITY, f64::min);
        let right = r
            .iter()
            .map(|b| b[0] + b[2])
            .fold(f64::NEG_INFINITY, f64::max);
        assert!(
            right - left <= WRAP_WIDTH,
            "the row at y {y} spans {} px, over the wrap width {WRAP_WIDTH}",
            right - left
        );
    }
    let (_, [_, _, bw, _]) = band_boxes(&html)
        .into_iter()
        .find(|(id, _)| id == "layer-5")
        .expect("the band of the workloads");
    assert!(
        bw <= WRAP_WIDTH + 2.0 * 18.0,
        "the band is {bw} px wide, over the wrap width {WRAP_WIDTH} and its margins"
    );
    // The zoom the page opens at (`data-initial="fit"`) in the renderer's reference view: 1200 px
    // wide, 638 px high.
    let view: Vec<f64> = attr(svg, "viewBox")
        .split(' ')
        .map(|x| x.parse().unwrap())
        .collect();
    let fit = (1200.0 / view[2]).min(638.0 / view[3]).min(1.0);
    assert!(
        fit >= 0.45,
        "the page is {} x {} px and opens at {fit:.2}",
        view[2],
        view[3]
    );
}

#[test]
fn the_links_panel_lists_every_link_below_the_graph() {
    for (name, arch) in [
        ("render-links-many", fx(MANY)),
        ("render-links-shop", fx(ARCH)),
    ] {
        let (page, model) = render_file(name, &arch, &[]);
        let doc: serde_norway::Value =
            serde_norway::from_slice(&std::fs::read(&arch).unwrap()).unwrap();
        let links = doc["links"].as_sequence().unwrap();
        let p = panel(&model, "Links").unwrap_or_else(|| panic!("{name}: no panel Links"));
        assert_eq!(p["place"], "below", "{name}");
        assert_eq!(
            p["columns"],
            serde_json::json!(["from", "to", "protocol", "carries", "drawn"]),
            "{name}"
        );
        let rows = p["rows"].as_array().unwrap();
        assert_eq!(rows.len(), links.len(), "{name}: one row per link");
        for (row, l) in rows.iter().zip(links) {
            let field = |k: &str| l.get(k).and_then(|v| v.as_str()).unwrap_or("");
            assert_eq!(row[0], field("from"), "{name}");
            assert_eq!(row[1], field("to"), "{name}");
            assert_eq!(row[2], field("protocol"), "{name}");
        }
        let undrawn: usize = panel(&model, "Links not drawn")
            .map(|u| {
                u["rows"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|r| r[3].as_str().unwrap().parse::<usize>().unwrap())
                    .sum()
            })
            .unwrap_or(0);
        assert_eq!(
            rows.iter().filter(|r| r[4] == "no").count(),
            undrawn,
            "{name}: a link not drawn says so"
        );
        assert_eq!(
            rows.iter().filter(|r| r[4] == "yes").count(),
            links.len() - undrawn,
            "{name}"
        );
        let (_, html) = split(&page);
        let side = html.find("<aside class=\"side\">").map_or("", |at| {
            &html[at..at + html[at..].find("</aside>").unwrap()]
        });
        assert!(!side.contains("<h2>Links</h2>"), "{name}");
        assert!(html.contains("aria-label=\"Links\">"), "{name}");
    }
    let (_, model) = render_file("render-links-many-undrawn", &fx(MANY), &[]);
    assert!(
        panel(&model, "Links not drawn").is_some(),
        "Links not drawn stays"
    );
}

#[test]
fn the_lists_of_parts_ports_links_and_coverage_sit_below_the_graph() {
    let (page, model) = render("render-below", true);
    let place = |title: &str| {
        panel(&model, title)
            .unwrap_or_else(|| panic!("no panel {title}"))
            .get("place")
            .cloned()
    };
    for title in ["Ports", "Refusals", "Coverage"] {
        assert_eq!(place(title), Some(Value::from("below")), "{title}");
    }
    assert_eq!(
        place("Coverage by layer"),
        None,
        "a summary stays beside the graph"
    );
    let (_, html) = split(&page);
    let side_at = html.find("<aside class=\"side\">").expect("a side column");
    let side = &html[side_at..side_at + html[side_at..].find("</aside>").unwrap()];
    let after = &html[side_at + side.len()..];
    for title in ["Ports", "Refusals", "Coverage"] {
        let head = format!("<h2>{title}</h2>");
        assert!(!side.contains(&head), "{title} is not in the side column");
        assert!(
            after.contains(&format!(
                "aria-label=\"{title}\"><div class=\"card\"><div class=\"card-head\">{head}"
            )),
            "{title} is a section under the graph"
        );
    }
    assert!(side.contains("<h2>Coverage by layer</h2>"));

    let (_, model) = render_file("render-below-undrawn", &fx(MANY), &[]);
    assert_eq!(
        panel(&model, "Links not drawn").unwrap()["place"],
        "below",
        "the links not drawn sit below the graph"
    );
}

#[test]
fn a_region_heads_its_nodes_without_naming_itself_and_shares_no_id_with_a_node() {
    fn walk<'a>(r: &'a Value, out: &mut Vec<&'a Value>) {
        out.push(r);
        for inner in r["regions"].as_array().into_iter().flatten() {
            walk(inner, out);
        }
    }
    for (name, model) in every_page() {
        let mut regions = Vec::new();
        for r in model["regions"].as_array().unwrap() {
            walk(r, &mut regions);
        }
        let mut ids: Vec<&str> = regions.iter().map(|r| r["id"].as_str().unwrap()).collect();
        for r in &regions {
            let (id, label) = (&r["id"], &r["label"]);
            assert!(
                r.get("per").is_some() || r.get("in").is_some(),
                "{name}: region {id} has neither per nor in, so the renderer heads it `in {label}`"
            );
            if let Some(i) = r.get("in") {
                assert!(
                    i != id && i != label,
                    "{name}: region {id} names itself as its region"
                );
            }
        }
        for n in nodes(&model) {
            let id = n["id"].as_str().unwrap();
            assert!(
                !ids.contains(&id),
                "{name}: node {id} shares its id with a region"
            );
            let region = n["region"].as_str().unwrap();
            assert!(
                ids.contains(&region),
                "{name}: node {id} sits in no region of the page"
            );
        }
        let all = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), all, "{name}: two regions share an id");
    }
}

/// The hand-written architecture of 40 parts in 6 groups.
fn groups_arch() -> String {
    fixtures()
        .join("../architectures/groups.yaml")
        .to_string_lossy()
        .into_owned()
}

/// A region by its id, anywhere in the region tree, with the ids of the regions that hold it,
/// outermost first.
fn region_at<'a>(model: &'a Value, id: &str) -> (&'a Value, Vec<String>) {
    fn find<'a>(rs: &'a Value, id: &str, path: &mut Vec<String>) -> Option<&'a Value> {
        for r in rs.as_array().into_iter().flatten() {
            if r["id"] == id {
                return Some(r);
            }
            path.push(r["id"].as_str().unwrap().into());
            if let Some(x) = find(&r["regions"], id, path) {
                return Some(x);
            }
            path.pop();
        }
        None
    }
    let mut path = Vec::new();
    let r = find(&model["regions"], id, &mut path).unwrap_or_else(|| panic!("no region {id}"));
    (r, path)
}

#[test]
fn each_group_is_a_region_nested_where_it_sits() {
    let (_, model) = render_file("render-groups", &groups_arch(), &[]);
    for (id, holders, inside) in [
        ("shop", vec!["layer-5"], "workloads"),
        ("storefront", vec!["layer-5", "shop"], "shop"),
        (
            "catalog",
            vec!["layer-5", "shop", "storefront"],
            "storefront",
        ),
        ("checkout", vec!["layer-5", "shop"], "shop"),
        ("accounts", vec!["layer-5", "shop"], "shop"),
        ("operations", vec!["layer-5"], "workloads"),
        ("back-office", vec!["layer-5", "operations"], "operations"),
        (
            "reporting",
            vec!["layer-5", "operations", "back-office"],
            "back-office",
        ),
    ] {
        let (r, path) = region_at(&model, id);
        assert_eq!(path, holders, "{id}");
        assert_eq!(r["label"], id);
        assert_eq!(r["in"], inside, "{id}");
    }
    for (n, region) in [
        ("edge-proxy", "shop"),
        ("web", "storefront"),
        ("recommendations", "catalog"),
        ("orders", "checkout"),
        ("users", "accounts"),
        ("admin", "back-office"),
        ("reports", "reporting"),
        ("orders-data", "layer-4"),
        ("customer", "layer-13"),
    ] {
        assert_eq!(node(&model, n)["region"], region, "{n}");
    }
    let ids: Vec<&str> = nodes(&model)
        .iter()
        .map(|n| n["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        ids.len(),
        32,
        "40 parts, less 6 groups and 2 scopes: {ids:?}"
    );
    let volume = node(&model, "orders-data");
    assert_eq!(badge(volume, "scope"), "shop");
    assert_eq!(badge(volume, "group"), "checkout");
}

/// The value of `collapsed` of a region of the model: absent is false.
fn collapsed(model: &Value, id: &str) -> bool {
    let (r, _) = region_at(model, id);
    match r.get("collapsed") {
        None => false,
        Some(v) => v
            .as_bool()
            .unwrap_or_else(|| panic!("{id}: collapsed is {v}")),
    }
}

#[test]
fn each_top_level_group_is_collapsed_and_a_group_with_no_node_is_not() {
    let (page, model) = render_file("render-groups-collapsed", &groups_arch(), &[]);
    for (id, want) in [
        ("storefront", true),
        ("checkout", true),
        ("accounts", true),
        ("operations", true),
        ("catalog", false),
        ("reporting", false),
        ("shop", false),
        ("back-office", false),
        ("layer-5", false),
    ] {
        assert_eq!(collapsed(&model, id), want, "{id}");
    }
    let checked: Page =
        serde_json::from_value(model.clone()).expect("the renderer reads the model");
    assert_eq!(checked.check(), Ok(()));
    for (group, n) in [
        ("storefront", 9),
        ("checkout", 5),
        ("accounts", 6),
        ("operations", 6),
    ] {
        assert!(
            page.contains(&format!("Open region {group}, {n} nodes")),
            "the served page draws {group} as one card of {n} nodes"
        );
    }

    // A top-level group with no part, and one whose only part (a volume) sits in the band of its
    // layer: neither holds a node, so neither is collapsed (the renderer refuses a collapsed
    // region that holds no node, region_collapsed_empty).
    let dir = scratch("render-groups-empty-arch");
    let arch = dir.join("arch.yaml");
    let text = std::fs::read_to_string(groups_arch()).unwrap();
    let text = text
        .replacen(
            "  operations:\n    kind: group\n",
            "  idle:\n    kind: group\n    summary: Nothing yet\n  vault:\n    kind: group\n    summary: Kept data\n    in: shop\n  operations:\n    kind: group\n",
            1,
        )
        .replacen("    in: checkout\n    per: orders\n", "    in: vault\n    per: orders\n", 1);
    assert!(text.contains("  idle:\n") && text.contains("    in: vault\n"));
    std::fs::write(&arch, text).unwrap();
    let (_, model) = render_file("render-groups-empty", arch.to_str().unwrap(), &[]);
    assert!(
        !collapsed(&model, "idle"),
        "a group with no part is not collapsed"
    );
    assert!(
        !collapsed(&model, "vault"),
        "a group whose parts sit in other bands is not collapsed"
    );
    assert!(collapsed(&model, "checkout"));
    let checked: Page = serde_json::from_value(model).expect("the renderer reads the model");
    assert_eq!(checked.check(), Ok(()));
}

#[test]
fn the_groups_panel_names_each_group_its_place_and_its_parts() {
    let (_, model) = render_file("render-groups-panel", &groups_arch(), &[]);
    let p = panel(&model, "Groups").expect("a panel of the groups");
    assert_eq!(
        p["columns"],
        serde_json::json!(["group", "in", "top-level", "parts", "summary"])
    );
    assert_eq!(
        p["rows"],
        serde_json::json!([
            ["storefront", "shop", "yes", "9", "What a customer browses"],
            [
                "catalog",
                "storefront",
                "no",
                "5",
                "The products and what customers say about them"
            ],
            ["checkout", "shop", "yes", "6", "Carts, orders and payments"],
            ["accounts", "shop", "yes", "6", "Users, sign-in and mail"],
            ["operations", "", "yes", "7", "What the operators run"],
            [
                "reporting",
                "back-office",
                "no",
                "3",
                "Reports, audit and metrics"
            ]
        ])
    );
    assert_eq!(p["place"], "below");
}

#[test]
fn links_between_groups_are_counted_by_their_top_level_groups() {
    let (_, model) = render_file("render-groups-links", &groups_arch(), &[]);
    let p = panel(&model, "Links between groups").expect("a panel of the summed links");
    assert_eq!(p["columns"], serde_json::json!(["from", "to", "links"]));
    assert_eq!(
        p["rows"],
        serde_json::json!([
            ["accounts", "mail-relay", "2"],
            ["checkout", "accounts", "2"],
            ["checkout", "payment-provider", "1"],
            ["edge-proxy", "storefront", "1"],
            ["operations", "accounts", "2"],
            ["operations", "checkout", "2"],
            ["operations", "storefront", "1"],
            ["operator", "operations", "1"],
            ["storefront", "accounts", "3"],
            ["storefront", "checkout", "1"]
        ])
    );
    assert!(
        p.get("place").is_none(),
        "a summary sits beside the graph, the renderer's default place"
    );
    let (_, bare) = render_file("render-groups-none", &fx("render/one-scope.yaml"), &[]);
    assert!(panel(&bare, "Links between groups").is_none());
    assert!(panel(&bare, "Groups").is_none());
}
