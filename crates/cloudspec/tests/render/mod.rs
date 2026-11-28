//! `cloudspec render html` on the hand-written fixture of `fixtures/render/`: the page model
//! equals the golden JSON, the page is the same bytes on every run and loads nothing from the
//! network, refusals and collapsed links are drawn, and the vendored page assets match their
//! lock.

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{cloudspec, fixtures, fx, ok, scratch};

const ARCH: &str = "render/shop.yaml";
const MODEL_OPEN: &str = "<script id=\"render-model\" type=\"application/json\">";

/// Render the fixture with the given extra inputs; the page and its model file.
fn render(name: &str, full: bool) -> (String, Value) {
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
    (
        std::fs::read_to_string(&page).unwrap(),
        serde_json::from_slice(&std::fs::read(&model).unwrap()).unwrap(),
    )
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
    assert!(svg.contains("<g class=\"port out refused\" data-port=\"orders\">"));
    assert!(svg.contains("<tspan class=\"rule\"> use_unresolved</tspan>"));
    assert!(svg.contains("<path class=\"unresolved\""));
    assert!(svg.contains("<rect class=\"refusal-ring\""));
    assert!(svg.contains("<tspan class=\"rule\">✕ public_channel_off_edge</tspan>"));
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
    assert!(marks(&model, "transport").is_empty());
    assert!(split(&page)
        .1
        .contains("<tspan class=\"rule\"> use_unresolved</tspan>"));
}

#[test]
fn parallel_links_of_one_contract_are_one_edge_with_a_count() {
    let (page, model) = render("render-count", true);
    let edges: Vec<&Value> = model["edges"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["from"] == "agent" && e["to"] == "stt-engine")
        .collect();
    assert_eq!(edges.len(), 1);
    assert_eq!(edges[0]["label"], "speech_to_text/1");
    assert_eq!(edges[0]["count"], 2);
    let others = model["edges"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["count"] != 1)
        .count();
    assert_eq!(others, 1, "no other edge is collapsed");
    let (_, svg) = split(&page);
    assert!(svg.contains("data-from=\"agent\" data-to=\"stt-engine\" data-count=\"2\""));
    assert!(svg.contains("text-anchor=\"middle\">×2</text></g></g>"));
}

#[test]
fn the_page_shows_regions_parts_ports_transports_and_coverage() {
    let (page, model) = render("render-shows", true);
    let ids = |v: &Value| v["id"].as_str().unwrap().to_string();
    let top = &model["regions"][0];
    assert_eq!(ids(top), "operator");
    assert_eq!(ids(&top["regions"][0]), "tenant-a");
    assert_eq!(top["regions"][0]["regions"][0]["per"], "agent");
    let transports: Vec<(String, String)> = marks(&model, "transport")
        .iter()
        .map(|m| {
            (
                m["target"]["port"].as_str().unwrap().into(),
                m["detail"].as_str().unwrap().into(),
            )
        })
        .collect();
    assert_eq!(
        transports,
        [
            ("call".into(), "sip + rtp".into()),
            ("audio".into(), "media_bridge".into())
        ]
    );
    let kinds: std::collections::BTreeSet<&str> = model["ports"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p["node"] == "api")
        .map(|p| p["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds.len(), 6, "api has ports of six kinds: {kinds:?}");
    for m in marks(&model, "transport") {
        assert_eq!(m["level"], "info");
    }
    let orders = model["ports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["node"] == "api" && p["name"] == "orders")
        .unwrap();
    assert_eq!(orders["contract"], "orders/1");
    let panels: Vec<&str> = model["panels"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["title"].as_str().unwrap())
        .collect();
    assert_eq!(panels, ["Ports", "Refusals", "Coverage"]);
    let (_, html) = split(&page);
    for s in [
        "data-region=\"sandbox\"",
        "<g class=\"node f-collab on-border\" data-part=\"public\">",
        "<tspan class=\"via\"> via sip + rtp</tspan>",
        "<span class=\"status out\"><span class=\"dot\"></span>refused</span>",
        "<span class=\"status ok\"><span class=\"dot\"></span>mapped_with_loss</span>",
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

fn script() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../scripts/check-render-assets.sh")
}

fn assets() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/agenticspec-render")
}

fn run_check(dir: &Path) -> Option<i32> {
    std::process::Command::new("sh")
        .arg(script())
        .arg(dir)
        .output()
        .unwrap()
        .status
        .code()
}

#[test]
fn the_vendored_assets_match_their_lock_and_a_changed_byte_is_refused() {
    assert_eq!(run_check(&assets()), Some(0));
    let dir = scratch("render-assets");
    for f in ["LOCK", "page.css", "page.js"] {
        std::fs::copy(assets().join(f), dir.join(f)).unwrap();
    }
    assert_eq!(run_check(&dir), Some(0));
    let mut js = std::fs::read(dir.join("page.js")).unwrap();
    js[0] ^= 1;
    std::fs::write(dir.join("page.js"), js).unwrap();
    assert_eq!(run_check(&dir), Some(1));
}
