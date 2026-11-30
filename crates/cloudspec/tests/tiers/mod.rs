//! Tiers (`tiers` of the document, `tier` of a part, layer 9): the logical order of the parts, top
//! first, with no runtime meaning (`docs/layers/composition.md` § Tiers). The hand-written
//! `architectures/tiers.yaml` declares four tiers and passes; a link up the tiers is refused at the
//! link as `tier_direction`, naming both tiers; a group's tier is the default of the parts in it and
//! a part's own tier wins; a link to a tier its tier's `reaches` does not list is `tier_reach`; with
//! `tiers_strict` a link that skips a tier of a tier without `reaches` is `tier_skip`; a link with
//! an end of no tier is the warning `tier_missing`, refused with `--strict`; a `tier` of no
//! declared tier and `tiers`, `reaches` or `tiers_strict` of another form are refused;
//! `render html` draws one band per tier in the declared order and lists what each tier reaches;
//! and `generate kubernetes`, `systemd` and `weft` give the same output with the tiers stripped.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use agenticspec_render::page::Page;
use serde_json::Value;
use serde_norway::Value as Yaml;
use sha2::{Digest, Sha256};

use super::{beside, cloudspec, ok, scratch, BESIDE};

const TIERS: &str = "tiers.yaml";
const MINIMAL: &str = "minimal.yaml";
const HOST: &str = "groups-host.yaml";

/// A hand-written architecture under `architectures/`.
fn arch(rel: &str) -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../architectures")
        .join(rel)
        .to_string_lossy()
        .into_owned()
}

/// A hand-written architecture with text replacements, each made once and each present, written
/// to a scratch directory of its own.
fn variant(src: &str, name: &str, edits: &[(&str, &str)]) -> String {
    let mut text = std::fs::read_to_string(arch(src)).unwrap();
    for (from, to) in edits {
        assert!(text.contains(from), "{src}: {from}");
        text = text.replacen(from, to, 1);
    }
    let path = scratch(name).join("arch.yaml");
    std::fs::write(&path, text).unwrap();
    path.to_string_lossy().into_owned()
}

/// `cloudspec check --json` on one file: the exit code and its report.
fn check(file: &str) -> (Option<i32>, Value) {
    check_with(&[], file)
}

/// `cloudspec check --json` with the given flags on one file: the exit code and its report.
fn check_with(flags: &[&str], file: &str) -> (Option<i32>, Value) {
    let mut args = vec!["check", "--json"];
    args.extend_from_slice(flags);
    args.push(file);
    let run = cloudspec(&args);
    let out: Value = serde_json::from_slice(&run.stdout).unwrap_or_else(|e| {
        panic!(
            "{e}: {}{}",
            String::from_utf8_lossy(&run.stdout),
            String::from_utf8_lossy(&run.stderr)
        );
    });
    (run.status.code(), out[0].clone())
}

/// The violations of a report as `(rule, subject, path of the message)`.
fn violations(r: &Value) -> Vec<(String, String, String)> {
    findings(r, "violations")
}

/// The warnings of a report as `(rule, subject, path of the message)`.
fn warnings(r: &Value) -> Vec<(String, String, String)> {
    findings(r, "warnings")
}

/// The findings of one list of a report (`violations` or `warnings`) as `(rule, subject, path of
/// the message)`.
fn findings(r: &Value, list: &str) -> Vec<(String, String, String)> {
    r[list]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| {
            let m = v["message"].as_str().unwrap();
            (
                v["rule"].as_str().unwrap().to_owned(),
                v["subject"].as_str().unwrap().to_owned(),
                m.split(':').next().unwrap().to_owned(),
            )
        })
        .collect()
}

fn one(rule: &str, subject: &str, path: &str) -> Vec<(String, String, String)> {
    vec![(rule.into(), subject.into(), path.into())]
}

#[test]
fn the_tiers_example_declares_four_tiers_and_passes() {
    let doc: Yaml = serde_norway::from_str(&std::fs::read_to_string(arch(TIERS)).unwrap()).unwrap();
    let tiers: Vec<(&str, &str)> = doc["tiers"]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|t| (t["name"].as_str().unwrap(), t["summary"].as_str().unwrap()))
        .collect();
    let names: Vec<&str> = tiers.iter().map(|(n, _)| *n).collect();
    assert_eq!(names, ["edge", "application", "domain", "data"]);
    assert!(tiers.iter().all(|(_, s)| !s.is_empty()));
    assert_eq!(doc["tiers_strict"], Yaml::Bool(true));
    let reaches: Vec<Option<Vec<&str>>> = doc["tiers"]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|t| {
            t.get("reaches").map(|r| {
                r.as_sequence()
                    .unwrap()
                    .iter()
                    .map(|x| x.as_str().unwrap())
                    .collect()
            })
        })
        .collect();
    assert_eq!(reaches, [None, Some(vec!["domain", "data"]), None, None]);
    let (code, r) = check(&arch(TIERS));
    assert_eq!(r["valid"], true, "{r:#}");
    assert_eq!(code, Some(0));
    for rule in ["tier_direction", "tier_reach", "tier_skip"] {
        assert_eq!(r["kpis"][rule], 0, "{rule}: {r:#}");
    }
    // The customer names no tier: its link is the one warning.
    assert_eq!(
        warnings(&r),
        one("tier_missing", "customer->gateway:http", "links[0]"),
        "{r:#}"
    );
}

#[test]
fn a_link_to_a_tier_its_tier_does_not_reach_is_refused_naming_both_tiers() {
    // application reaches domain alone: search -> search-index goes to data.
    let f = variant(
        TIERS,
        "tiers-reach",
        &[("  reaches: [domain, data]\n", "  reaches: [domain]\n")],
    );
    let (code, r) = check(&f);
    assert_eq!(code, Some(1), "{r:#}");
    assert_eq!(
        violations(&r),
        one("tier_reach", "search->search-index:http", "links[3]"),
        "{r:#}"
    );
    let message = r["violations"][0]["message"].as_str().unwrap();
    assert!(
        message.starts_with(
            "links[3]: search (application) -> search-index (data) reaches a tier application does not list; application reaches domain"
        ),
        "{message}"
    );
    assert_eq!(r["kpis"]["tier_reach"], 1, "{r:#}");

    // An empty list reaches no other tier; a link within the tier passes.
    let f = variant(
        TIERS,
        "tiers-reach-none",
        &[("  reaches: [domain, data]\n", "  reaches: []\n")],
    );
    let (code, r) = check(&f);
    assert_eq!(code, Some(1), "{r:#}");
    let got: Vec<String> = violations(&r).into_iter().map(|(_, s, _)| s).collect();
    assert_eq!(
        got,
        ["search->search-index:http", "web->orders:http"],
        "{r:#}"
    );
    assert!(violations(&r)
        .iter()
        .all(|(rule, _, _)| rule == "tier_reach"));

    let broken = arch("broken/tier_reach.yaml");
    let (code, r) = check(&broken);
    assert_eq!(code, Some(1));
    assert_eq!(
        violations(&r),
        one("tier_reach", "api->store:http", "links[1]"),
        "{r:#}"
    );
    assert!(r["violations"][0]["message"]
        .as_str()
        .unwrap()
        .starts_with("links[1]: api (edge) -> store (data) reaches a tier edge does not list"));
}

#[test]
fn a_link_that_skips_a_tier_is_refused_only_with_tiers_strict() {
    // Without reaches on application, search -> search-index skips domain.
    let f = variant(TIERS, "tiers-skip", &[("  reaches: [domain, data]\n", "")]);
    let (code, r) = check(&f);
    assert_eq!(code, Some(1), "{r:#}");
    assert_eq!(
        violations(&r),
        one("tier_skip", "search->search-index:http", "links[3]"),
        "{r:#}"
    );
    let message = r["violations"][0]["message"].as_str().unwrap();
    assert!(
        message.starts_with("links[3]: search (application) -> search-index (data) skips domain"),
        "{message}"
    );
    assert_eq!(r["kpis"]["tier_skip"], 1, "{r:#}");

    // Without tiers_strict a link down the tiers passes, as before.
    let f = variant(
        TIERS,
        "tiers-skip-lax",
        &[
            ("  reaches: [domain, data]\n", ""),
            ("tiers_strict: true\n", ""),
        ],
    );
    let (code, r) = check(&f);
    assert_eq!((code, &r["valid"]), (Some(0), &Value::Bool(true)), "{r:#}");
    assert_eq!(r["kpis"]["tier_skip"], 0, "{r:#}");

    let broken = arch("broken/tier_skip.yaml");
    let (code, r) = check(&broken);
    assert_eq!(code, Some(1));
    assert_eq!(
        violations(&r),
        one("tier_skip", "api->store:http", "links[1]"),
        "{r:#}"
    );
    assert!(r["violations"][0]["message"]
        .as_str()
        .unwrap()
        .starts_with("links[1]: api (edge) -> store (data) skips application"));
}

#[test]
fn a_link_with_an_end_of_no_tier_is_a_warning_and_refused_with_strict() {
    let (code, r) = check_with(&["--strict"], &arch(TIERS));
    assert_eq!(code, Some(1), "{r:#}");
    assert_eq!(
        violations(&r),
        one("tier_missing", "customer->gateway:http", "links[0]"),
        "{r:#}"
    );
    assert_eq!(r["violations"][0]["gate"], true);
    let message = r["violations"][0]["message"].as_str().unwrap();
    assert!(
        message.starts_with("links[0]: customer (no tier) -> gateway (edge) has an end of no tier"),
        "{message}"
    );
    assert_eq!(r["kpis"]["tier_missing"], 1, "{r:#}");

    // A document without tiers has no such warning.
    let (code, r) = check_with(&["--strict"], &arch(MINIMAL));
    assert_eq!(code, Some(0), "{r:#}");
    assert_eq!(r["kpis"]["tier_missing"], 0, "{r:#}");

    let broken = arch("broken/tier_missing.yaml");
    let (code, r) = check(&broken);
    assert_eq!(code, Some(0), "{r:#}");
    assert_eq!(
        warnings(&r),
        one("tier_missing", "customer->api:http", "links[0]"),
        "{r:#}"
    );
    assert_eq!(r["warnings"][0]["gate"], false);
}

#[test]
fn a_link_up_the_tiers_is_refused_at_the_link_naming_both_tiers() {
    // payments takes domain from its group ordering, web application from storefront.
    let f = variant(
        TIERS,
        "tiers-up",
        &[(
            "- {from: orders, to: payments, carries: http, protocol: http}\n",
            "- {from: orders, to: payments, carries: http, protocol: http}\n- {from: payments, to: web, carries: http, protocol: http}\n",
        )],
    );
    let (code, r) = check(&f);
    assert_eq!(code, Some(1));
    assert_eq!(
        violations(&r),
        one("tier_direction", "payments->web:http", "links[6]"),
        "{r:#}"
    );
    let message = r["violations"][0]["message"].as_str().unwrap();
    assert!(
        message.starts_with("links[6]: payments (domain) -> web (application) goes up"),
        "{message}"
    );
    assert_eq!(r["kpis"]["tier_direction"], 1, "{r:#}");
    let broken = arch("broken/tier_direction.yaml");
    let (code, r) = check(&broken);
    assert_eq!(code, Some(1));
    assert_eq!(
        violations(&r),
        one("tier_direction", "store->api:http", "links[1]"),
        "{r:#}"
    );
    assert!(r["violations"][0]["message"]
        .as_str()
        .unwrap()
        .starts_with("links[1]: store (data) -> api (edge) goes up"));
}

#[test]
fn a_parts_own_tier_wins_over_its_groups_and_a_link_to_or_from_no_tier_passes() {
    let f = variant(
        TIERS,
        "tiers-own",
        &[
            (
                "    in: ordering\n    replicas: 1\n    image: registry.example/payments",
                "    in: ordering\n    tier: edge\n    replicas: 1\n    image: registry.example/payments",
            ),
            (
                "- {from: orders, to: payments, carries: http, protocol: http}\n",
                "- {from: orders, to: payments, carries: http, protocol: http}\n- {from: payments, to: web, carries: http, protocol: http}\n- {from: search-index, to: audit, carries: http, protocol: http}\n- {from: audit, to: gateway, carries: http, protocol: http}\n",
            ),
            (
                "  orders-data:\n",
                "  audit:\n    kind: service\n    in: shop\n    replicas: 1\n    image: registry.example/audit@sha256:2727272727272727272727272727272727272727272727272727272727272727\n    ports:\n    - 8080\n  orders-data:\n",
            ),
        ],
    );
    let (code, r) = check(&f);
    assert_eq!(code, Some(1));
    // payments names edge itself: payments -> web goes down, orders (domain) -> payments up.
    assert_eq!(
        violations(&r),
        one("tier_direction", "orders->payments:http", "links[5]"),
        "{r:#}"
    );
    assert!(r["violations"][0]["message"]
        .as_str()
        .unwrap()
        .starts_with("links[5]: orders (domain) -> payments (edge) goes up"));

    // A group in a group with no tier of its own takes the outer group's.
    let f = variant(
        TIERS,
        "tiers-nested",
        &[
            (
                "  customer:\n",
                "  checkout:\n    kind: group\n    summary: Paying for an order\n    in: ordering\n  customer:\n",
            ),
            (
                "    in: ordering\n    replicas: 1\n    image: registry.example/payments",
                "    in: checkout\n    replicas: 1\n    image: registry.example/payments",
            ),
            (
                "- {from: orders, to: payments, carries: http, protocol: http}\n",
                "- {from: orders, to: payments, carries: http, protocol: http}\n- {from: payments, to: gateway, carries: http, protocol: http}\n",
            ),
        ],
    );
    let (code, r) = check(&f);
    assert_eq!(code, Some(1));
    assert_eq!(
        violations(&r),
        one("tier_direction", "payments->gateway:http", "links[6]"),
        "{r:#}"
    );
    assert!(r["violations"][0]["message"]
        .as_str()
        .unwrap()
        .starts_with("links[6]: payments (domain) -> gateway (edge) goes up"));
}

/// minimal.yaml with `tiers` written before its parts and the given edits.
fn minimal_with(name: &str, tiers: &str, edits: &[(&str, &str)]) -> String {
    let mut all = vec![("parts:\n", tiers)];
    all.extend_from_slice(edits);
    variant(MINIMAL, name, &all)
}

#[test]
fn a_tier_of_no_declared_tier_is_unknown_value() {
    const TWO: &str = "tiers:\n- {name: edge, summary: What faces the customer}\n- {name: data, summary: Where the records are kept}\nparts:\n";
    let api = "    in: shop\n    replicas: 1\n";
    let f = minimal_with(
        "tiers-unknown",
        TWO,
        &[(api, "    in: shop\n    tier: billing\n    replicas: 1\n")],
    );
    let (code, r) = check(&f);
    assert_eq!(code, Some(1));
    assert_eq!(
        violations(&r),
        one("unknown_value", "api", "parts.api.tier"),
        "{r:#}"
    );
    let message = r["violations"][0]["message"].as_str().unwrap();
    assert!(message.contains("billing"), "{message}");
    assert!(message.contains("edge, data"), "{message}");

    let f = variant(
        MINIMAL,
        "tiers-undeclared",
        &[(api, "    in: shop\n    tier: edge\n    replicas: 1\n")],
    );
    let (code, r) = check(&f);
    assert_eq!(code, Some(1));
    assert_eq!(
        violations(&r),
        one("unknown_value", "api", "parts.api.tier"),
        "{r:#}"
    );

    // Every part but a scope and a node pool may name a tier; a scope holds parts of any tier.
    let f = minimal_with(
        "tiers-scope",
        TWO,
        &[
            (
                "  shop:\n    kind: scope\n",
                "  shop:\n    kind: scope\n    tier: edge\n",
            ),
            (api, "    in: shop\n    tier: edge\n    replicas: 1\n"),
            ("    per: api\n", "    per: api\n    tier: data\n"),
            (
                "    external: true\n",
                "    external: true\n    tier: edge\n",
            ),
        ],
    );
    let (code, r) = check(&f);
    assert_eq!(code, Some(1));
    assert_eq!(
        violations(&r),
        one("unknown_field", "shop", "parts.shop.tier"),
        "{r:#}"
    );
}

#[test]
fn tiers_of_another_form_are_refused() {
    for (name, tiers, want) in [
        (
            "not-a-list",
            "tiers: edge\nparts:\n",
            one("unknown_value", "minimal", "tiers"),
        ),
        (
            "a-name-alone",
            "tiers: [edge]\nparts:\n",
            one("unknown_value", "minimal", "tiers[0]"),
        ),
        (
            "no-summary",
            "tiers:\n- {name: edge}\nparts:\n",
            one("unknown_value", "minimal", "tiers[0]"),
        ),
        (
            "another-field",
            "tiers:\n- {name: edge, summary: What faces the customer, rank: 1}\nparts:\n",
            one("unknown_field", "minimal", "tiers[0].rank"),
        ),
        (
            "twice",
            "tiers:\n- {name: edge, summary: What faces the customer}\n- {name: edge, summary: Again}\nparts:\n",
            one("unknown_value", "minimal", "tiers[1].name"),
        ),
        (
            "reaches-not-a-list",
            "tiers:\n- {name: edge, summary: What faces the customer, reaches: data}\n- {name: data, summary: Where the records are kept}\nparts:\n",
            one("unknown_value", "minimal", "tiers[0].reaches"),
        ),
        (
            "reaches-no-tier",
            "tiers:\n- {name: edge, summary: What faces the customer, reaches: [billing]}\n- {name: data, summary: Where the records are kept}\nparts:\n",
            one("unknown_value", "minimal", "tiers[0].reaches[0]"),
        ),
        (
            "reaches-itself",
            "tiers:\n- {name: edge, summary: What faces the customer, reaches: [edge]}\n- {name: data, summary: Where the records are kept}\nparts:\n",
            one("unknown_value", "minimal", "tiers[0].reaches[0]"),
        ),
        (
            "reaches-up",
            "tiers:\n- {name: edge, summary: What faces the customer}\n- {name: data, summary: Where the records are kept, reaches: [edge]}\nparts:\n",
            one("unknown_value", "minimal", "tiers[1].reaches[0]"),
        ),
        (
            "strict-not-a-bool",
            "tiers_strict: always\ntiers:\n- {name: edge, summary: What faces the customer}\nparts:\n",
            one("unknown_value", "minimal", "tiers_strict"),
        ),
        (
            "strict-without-tiers",
            "tiers_strict: true\nparts:\n",
            one("unknown_value", "minimal", "tiers_strict"),
        ),
    ] {
        let f = minimal_with(&format!("tiers-form-{name}"), tiers, &[]);
        let (code, r) = check(&f);
        assert_eq!(code, Some(1), "{name}");
        assert_eq!(violations(&r), want, "{name}: {r:#}");
    }
}

/// The page model `render html` writes for one architecture.
fn model(name: &str, from: &str) -> Value {
    let dir = scratch(name);
    let model = dir.join("model.json");
    ok(&[
        "render",
        "html",
        "--from",
        from,
        "--out",
        dir.join("page.html").to_str().unwrap(),
        "--model",
        model.to_str().unwrap(),
    ]);
    serde_json::from_slice(&std::fs::read(&model).unwrap()).unwrap()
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

fn node<'a>(model: &'a Value, id: &str) -> &'a Value {
    model["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["id"] == id)
        .unwrap_or_else(|| panic!("no node {id}"))
}

fn badge<'a>(node: &'a Value, name: &str) -> Option<&'a str> {
    node["badges"]
        .as_array()
        .unwrap()
        .iter()
        .find(|b| b["name"] == name)
        .and_then(|b| b["value"].as_str())
}

#[test]
fn render_draws_one_band_per_tier_in_the_declared_order() {
    let m = model("tiers-render", &arch(TIERS));
    let bands: Vec<(&str, &str, &str)> = m["regions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            (
                r["id"].as_str().unwrap(),
                r["label"].as_str().unwrap(),
                r["in"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        bands,
        [
            ("tier-edge", "edge", "tier 1"),
            ("tier-application", "application", "tier 2"),
            ("tier-domain", "domain", "tier 3"),
            ("tier-data", "data", "tier 4"),
            ("tier-none", "no tier", "outside the tiers"),
        ],
        "one band per tier, top first, then the parts of no tier"
    );
    assert_eq!(m["layout"], "bands");
    // The scope shop holds parts of four tiers: a region of it in each of their bands, the first
    // under its own name. Groups nest inside it as without tiers.
    for (id, holders) in [
        ("shop", vec!["tier-edge"]),
        ("shop@tier-application", vec!["tier-application"]),
        (
            "storefront",
            vec!["tier-application", "shop@tier-application"],
        ),
        ("shop@tier-domain", vec!["tier-domain"]),
        ("ordering", vec!["tier-domain", "shop@tier-domain"]),
        ("shop@tier-data", vec!["tier-data"]),
    ] {
        let (r, path) = region_at(&m, id);
        assert_eq!(path, holders, "{id}");
        let label = id.split('@').next().unwrap();
        assert_eq!(r["label"], label, "{id}");
    }
    for (n, region, tier) in [
        ("gateway", "shop", Some("edge")),
        ("web", "storefront", Some("application")),
        ("search", "storefront", Some("application")),
        ("orders", "ordering", Some("domain")),
        ("payments", "ordering", Some("domain")),
        ("search-index", "shop@tier-data", Some("data")),
        ("orders-data", "tier-data", Some("data")),
        ("customer", "tier-none", None),
    ] {
        let x = node(&m, n);
        assert_eq!(x["region"], region, "{n}");
        assert_eq!(badge(x, "tier"), tier, "{n}");
    }
    let tiers = m["panels"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["title"] == "Tiers")
        .expect("a panel Tiers");
    assert_eq!(
        tiers["columns"],
        serde_json::json!(["tier", "summary", "parts", "reaches"])
    );
    // With tiers_strict a tier without reaches reaches the next tier down.
    assert_eq!(
        tiers["rows"],
        serde_json::json!([
            ["edge", "What faces the customer", "1", "application"],
            [
                "application",
                "The pages and the requests they make",
                "2",
                "domain, data"
            ],
            ["domain", "The rules of the shop", "2", "data"],
            ["data", "Where the records are kept", "2", "none"],
        ])
    );
    assert_eq!(m["edges"].as_array().unwrap().len(), 6, "every link drawn");
    let page: Page = serde_json::from_value(m).unwrap();
    assert_eq!(page.check(), Ok(()));

    // Without tiers_strict a tier without reaches reaches every tier below it.
    let f = variant(TIERS, "tiers-render-lax", &[("tiers_strict: true\n", "")]);
    let m = model("tiers-render-lax-out", &f);
    let reach: Vec<&str> = m["panels"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["title"] == "Tiers")
        .expect("a panel Tiers")["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r[3].as_str().unwrap())
        .collect();
    assert_eq!(
        reach,
        [
            "every tier below",
            "domain, data",
            "every tier below",
            "none"
        ]
    );

    // A tier that holds no part is still a band in its place; a page whose parts all have a
    // tier has no band "no tier".
    let f = variant(
        TIERS,
        "tiers-render-empty",
        &[
            (
                "- name: data\n",
                "- name: spare\n  summary: Nothing yet\n- name: data\n",
            ),
            (
                "    kind: human\n    external: true\n",
                "    kind: human\n    external: true\n    tier: edge\n",
            ),
        ],
    );
    let m = model("tiers-render-empty-out", &f);
    let ids: Vec<&str> = m["regions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        ids,
        [
            "tier-edge",
            "tier-application",
            "tier-domain",
            "tier-spare",
            "tier-data"
        ]
    );
    let page: Page = serde_json::from_value(m).unwrap();
    assert_eq!(page.check(), Ok(()));

    // A binding's node has no tier.
    let f = tiered(&arch("host-pool.yaml"), "tiers-render-binding");
    let dir = scratch("tiers-render-binding-out");
    let model_file = dir.join("model.json");
    ok(&[
        "render",
        "html",
        "--from",
        &f,
        "--binding",
        &arch("host-pool.binding.yaml"),
        "--out",
        dir.join("page.html").to_str().unwrap(),
        "--model",
        model_file.to_str().unwrap(),
    ]);
    let m: Value = serde_json::from_slice(&std::fs::read(&model_file).unwrap()).unwrap();
    let binding = m["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["group"] == "binding")
        .expect("the binding's node");
    assert_eq!(binding["region"], "tier-none");
    let page: Page = serde_json::from_value(m).unwrap();
    assert_eq!(page.check(), Ok(()));

    // Without tiers the bands are the layers again.
    let plain = untiered(&arch(TIERS), "tiers-render-plain");
    let m = model("tiers-render-plain-out", &plain);
    let ids: Vec<&str> = m["regions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["layer-4", "layer-5", "layer-13"]);
    assert!(m["panels"]
        .as_array()
        .unwrap()
        .iter()
        .all(|p| p["title"] != "Tiers"));
}

/// The architecture with its tiers stripped: no `tiers` nor `tiers_strict`, and no part with a
/// `tier`. Written as `arch.yaml` into a scratch directory of its own.
fn untiered(src: &str, name: &str) -> String {
    let mut doc: Yaml = serde_norway::from_str(&std::fs::read_to_string(src).unwrap()).unwrap();
    let m = doc.as_mapping_mut().unwrap();
    assert!(m.remove("tiers").is_some(), "{src} declares tiers");
    m.remove("tiers_strict");
    for (_, p) in m.get_mut("parts").unwrap().as_mapping_mut().unwrap() {
        p.as_mapping_mut().unwrap().remove("tier");
    }
    let text = serde_norway::to_string(&doc).unwrap();
    let path = scratch(name).join("arch.yaml");
    std::fs::write(&path, text).unwrap();
    path.to_string_lossy().into_owned()
}

/// The architecture with two tiers declared and every part but a scope in the first. Written as
/// `arch.yaml` into a scratch directory of its own.
fn tiered(src: &str, name: &str) -> String {
    let mut doc: Yaml = serde_norway::from_str(&std::fs::read_to_string(src).unwrap()).unwrap();
    let tiers: Yaml = serde_norway::from_str(
        "[{name: front, summary: What callers reach}, {name: back, summary: What it calls}]",
    )
    .unwrap();
    let m = doc.as_mapping_mut().unwrap();
    m.insert("tiers".into(), tiers);
    for (_, p) in m.get_mut("parts").unwrap().as_mapping_mut().unwrap() {
        if p["kind"].as_str() != Some("scope") {
            p.as_mapping_mut()
                .unwrap()
                .insert("tier".into(), "front".into());
        }
    }
    let path = scratch(name).join("arch.yaml");
    std::fs::write(&path, serde_norway::to_string(&doc).unwrap()).unwrap();
    path.to_string_lossy().into_owned()
}

fn sha256(bytes: &[u8]) -> String {
    let mut out = String::from("sha256:");
    for b in Sha256::digest(bytes) {
        let _ = write!(out, "{b:02x}");
    }
    out
}

/// Every file under a directory, recursively, by its path below it, as text.
fn tree(dir: &Path) -> BTreeMap<String, String> {
    fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, String>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(root, &p, out);
            } else {
                let rel = p.strip_prefix(root).unwrap().to_string_lossy().into_owned();
                out.insert(rel, std::fs::read_to_string(&p).unwrap());
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(dir, dir, &mut out);
    out
}

/// One generator run into a fresh directory: its exit code and every file it wrote, the coverage
/// report beside the directory under [`BESIDE`], with the source digest of `from` written as
/// `digest`.
fn generate(
    target: &str,
    from: &str,
    name: &str,
    extra: &[&str],
    digest: &str,
) -> (Option<i32>, BTreeMap<String, String>) {
    let dir = scratch(name).join("out");
    let mut args = vec!["generate", target, "--from", from, "--out"];
    args.push(dir.to_str().unwrap());
    args.extend_from_slice(extra);
    let run = cloudspec(&args);
    let mut files = tree(&dir);
    if let Ok(text) = std::fs::read_to_string(beside(&dir)) {
        files.insert(BESIDE.into(), text);
    }
    let own = sha256(&std::fs::read(from).unwrap());
    let files = files
        .into_iter()
        .map(|(k, v)| (k, v.replace(&own, digest)))
        .collect();
    (run.status.code(), files)
}

/// `generate weft` into a fresh file: its exit code and the file's bytes.
fn weft(from: &str, name: &str) -> (Option<i32>, Vec<u8>) {
    let out = scratch(name).join("submission.json");
    let run = cloudspec(&[
        "generate",
        "weft",
        "--from",
        from,
        "--out",
        out.to_str().unwrap(),
    ]);
    (run.status.code(), std::fs::read(&out).unwrap_or_default())
}

/// The outputs of `with` and `without` are the same: the same exit code, the same files, the
/// same bytes, the source digest aside.
fn same(
    what: &str,
    with: (Option<i32>, BTreeMap<String, String>),
    without: (Option<i32>, BTreeMap<String, String>),
) {
    assert_eq!(with.0, without.0, "{what}: the same exit code");
    assert!(!without.1.is_empty(), "{what}: nothing written");
    assert_eq!(
        with.1.keys().collect::<Vec<_>>(),
        without.1.keys().collect::<Vec<_>>(),
        "{what}: the same files"
    );
    for (k, v) in &with.1 {
        assert_eq!(v, &without.1[k], "{what}: {k} differs");
    }
}

#[test]
fn the_generators_ignore_tiers() {
    let with = arch(TIERS);
    let without = untiered(&with, "tiers-plain");
    let digest = sha256(&std::fs::read(&without).unwrap());
    let a = generate("kubernetes", &with, "tiers-kubernetes", &[], &digest);
    let b = generate(
        "kubernetes",
        &without,
        "tiers-kubernetes-plain",
        &[],
        &digest,
    );
    assert_eq!(b.0, Some(0), "{:?}", b.1.get(BESIDE));
    assert!(
        b.1.keys().any(|k| k.starts_with("deployment-")),
        "{:?}",
        b.1.keys()
    );
    same("generate kubernetes", a, b);
    let (ca, wa) = weft(&with, "tiers-weft");
    let (cb, wb) = weft(&without, "tiers-weft-plain");
    assert_eq!(ca, cb);
    assert!(!wb.is_empty(), "no submission written");
    assert!(wa == wb, "generate weft: the submissions differ");

    let without = arch(HOST);
    let with = tiered(&without, "tiers-host");
    let (code, r) = check(&with);
    assert_eq!((code, &r["valid"]), (Some(0), &Value::Bool(true)), "{r:#}");
    let digest = sha256(&std::fs::read(&without).unwrap());
    for scope in ["workstation", "build-node"] {
        let extra = ["--scope", scope];
        let a = generate(
            "systemd",
            &with,
            &format!("tiers-systemd-{scope}"),
            &extra,
            &digest,
        );
        let b = generate(
            "systemd",
            &without,
            &format!("tiers-systemd-{scope}-plain"),
            &extra,
            &digest,
        );
        assert_eq!(b.0, Some(0), "{scope}");
        same(&format!("generate systemd --scope {scope}"), a, b);
    }
    let (ca, wa) = weft(&with, "tiers-host-weft");
    let (cb, wb) = weft(&without, "tiers-host-weft-plain");
    assert_eq!(ca, cb);
    assert!(wa == wb, "generate weft: the submissions differ");
}
