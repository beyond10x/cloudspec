//! `cloudspec render html` on the hand-written fixture of `fixtures/render/`: the page model
//! equals the golden JSON and is a valid `agenticspec-render-model/1` document by the renderer
//! crate's own type, the page is the same bytes on every run and loads nothing from the network,
//! refusals, unresolved ports, transports, regions and collapsed links are drawn.

use agenticspec_render::page::Page;
use serde_json::Value;
use std::path::PathBuf;

use super::{cloudspec, fixtures, fx, ok, scratch};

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
fn without_a_check_result_the_renderer_marks_the_unlinked_required_use_port() {
    let (page, model) = render("render-bare", false);
    let unresolved = marks(&model, "use_unresolved");
    assert_eq!(
        unresolved.len(),
        1,
        "stt_backup is optional, assist and stt are linked"
    );
    assert_eq!(unresolved[0]["target"]["port"], "orders");
    assert!(unresolved[0]["detail"]
        .as_str()
        .unwrap()
        .contains("drawn by the renderer"));
    assert!(marks(&model, "public_channel_off_edge").is_empty());
    assert!(port(&model, "agent", "call").get("via").is_none());
    assert!(split(&page)
        .1
        .contains("<tspan class=\"rule\">use_unresolved</tspan>"));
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
        ["Ports", "Refusals", "Coverage by layer", "Coverage"]
    );
    let (_, html) = split(&page);
    for s in [
        "data-region=\"sandbox\"",
        "<text class=\"region-sub\"",
        ">per agent</text>",
        "data-part=\"public\"",
        "aria-label=\"public, edge, kind public, border faces outside\"",
        "<tspan class=\"via\">sip + rtp</tspan>",
        "<th scope=\"row\">agent</th><td>package</td><td>shop-agent</td>",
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
    assert_eq!(band(&model, "layer-8")["label"], "8 service instances");
    let shop = &band(&model, "layer-5")["regions"][0];
    assert_eq!(
        shop["id"], "shop",
        "the scope region nests in the workload band"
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
        .replace("    block: key_value_store\n", "    block: workloads\n    kind: service\n    replicas: 1\n    image: registry.example/cache@sha256:3333333333333333333333333333333333333333333333333333333333333333\n")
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
