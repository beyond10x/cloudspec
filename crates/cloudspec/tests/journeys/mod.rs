//! Journeys, link criticality and single points of failure
//! (`story:journeys-single-point-of-failure`), on `architectures/journeys.yaml`: a journey names
//! a path of links from an actor to the border and on; the check refuses one that does not chain
//! (`journey_broken`); a part whose failure fails a journey is a finding
//! (`single_point_of_failure`, a warning, a refusal with `--strict`) for one instance, instances
//! in one failure domain, or an exclusive volume; `check --json` lists the blast radius of each
//! part and the failure domains it judged; the rendered page lists both.

use std::collections::BTreeMap;

use serde_json::{json, Value};

use super::{cloudspec, files, fixtures, fx, generate, scratch, variant_many};

const JOURNEYS: &str = "architectures/journeys.yaml";

/// `cloudspec check` with the given flags on one file: the exit code, the file's report (the
/// first of the JSON array) and stdout.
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
        )
    });
    (run.status.code(), out[0].clone())
}

/// A finding as (journey, part, reason).
type Finding = (String, String, String);

/// The findings of a list, each as (journey, part, reason).
fn findings(list: &Value) -> Vec<Finding> {
    let mut out: Vec<Finding> = list
        .as_array()
        .unwrap()
        .iter()
        .map(|w| {
            assert_eq!(w["rule"], "single_point_of_failure", "{w}");
            assert_eq!(w["subject"], w["part"], "{w}");
            (
                w["journey"].as_str().unwrap().to_owned(),
                w["part"].as_str().unwrap().to_owned(),
                w["reason"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    out.sort();
    out
}

fn f(j: &str, p: &str, r: &str) -> Finding {
    (j.into(), p.into(), r.into())
}

fn rules(r: &Value) -> Vec<&str> {
    r["violations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["rule"].as_str().unwrap())
        .collect()
}

/// The journeys fixture with text replacements.
fn journeys_with(name: &str, pairs: &[(&str, &str)]) -> String {
    variant_many(JOURNEYS, name, pairs)
}

#[test]
fn the_fixture_finds_each_kind_of_single_point_of_failure_once_as_a_warning() {
    let (code, r) = check_with(&[], &fx(JOURNEYS));
    assert_eq!(code, Some(0), "{r:#}");
    assert_eq!(r["valid"], true);
    assert_eq!(r["violations"], json!([]));
    assert_eq!(
        findings(&r["warnings"]),
        [
            f("browse", "search", "exclusive_volume"),
            f("checkout", "cart", "one_instance"),
            f("checkout", "orders", "one_failure_domain"),
        ]
    );
    for w in r["warnings"].as_array().unwrap() {
        assert_eq!(w["gate"], false, "{w}");
        let m = w["message"].as_str().unwrap();
        let (j, p) = (w["journey"].as_str().unwrap(), w["part"].as_str().unwrap());
        assert!(m.contains(j) && m.contains(p), "{m}");
    }
    assert_eq!(r["kpis"]["single_point_of_failure"], 3);
    assert_eq!(r["kpis"]["journey_broken"], 0);
}

#[test]
fn strict_makes_each_finding_a_refusal() {
    let (code, r) = check_with(&["--strict"], &fx(JOURNEYS));
    assert_eq!(code, Some(1), "{r:#}");
    assert_eq!(r["valid"], false);
    assert_eq!(r["warnings"], json!([]));
    assert_eq!(findings(&r["violations"]).len(), 3);
    for v in r["violations"].as_array().unwrap() {
        assert_eq!(v["gate"], true, "{v}");
    }
    assert_eq!(r["kpis"]["single_point_of_failure"], 3);
    // --strict changes nothing on a file without findings.
    let (code, r) = check_with(&["--strict"], &fx("architectures/minimal.yaml"));
    assert_eq!((code, &r["valid"]), (Some(0), &json!(true)));
    // The flag stands before or after --json and the files.
    let run = cloudspec(&["check", "--strict", &fx(JOURNEYS)]);
    assert_eq!(run.status.code(), Some(1));
    let text = String::from_utf8_lossy(&run.stdout);
    assert_eq!(
        text.matches("[single_point_of_failure]").count(),
        3,
        "{text}"
    );
}

#[test]
fn the_text_report_names_each_warning_and_exits_0() {
    let run = cloudspec(&["check", &fx(JOURNEYS)]);
    assert_eq!(run.status.code(), Some(0));
    let text = String::from_utf8_lossy(&run.stdout);
    let lines: Vec<&str> = text.lines().collect();
    assert!(lines[0].ends_with(": valid, 3 warnings"), "{text}");
    let warned: Vec<&&str> = lines
        .iter()
        .filter(|l| l.contains("[single_point_of_failure] warning:"))
        .collect();
    assert_eq!(warned.len(), 3, "{text}");
    assert!(
        warned
            .iter()
            .any(|l| l.contains(": cart [single_point_of_failure]")),
        "{text}"
    );
}

#[test]
fn a_document_without_journeys_has_no_warnings_and_no_resilience() {
    let (code, r) = check_with(&[], &fx("architectures/minimal.yaml"));
    assert_eq!(code, Some(0));
    assert_eq!(r["warnings"], json!([]));
    assert!(r.get("resilience").is_none(), "{r:#}");
}

#[test]
fn blast_radius_lists_for_each_part_the_journeys_that_fail_with_it() {
    let (_, r) = check_with(&[], &fx(JOURNEYS));
    let res = &r["resilience"];
    assert_eq!(res["journeys"], json!(["browse", "checkout"]));
    assert_eq!(
        res["blast_radius"],
        json!({
            "cart": ["checkout"],
            "customer": [],
            "gateway": ["browse", "checkout"],
            "ledger": [],
            "orders": ["checkout"],
            "payments": [],
            "reviews": [],
            "search": ["browse"],
            "search-index": [],
            "shop": [],
        })
    );
    assert_eq!(
        res["judged"],
        json!(["instances", "spread", "exclusive_volume"])
    );
    assert_eq!(res["not_judged"], json!(["node_pool", "zone"]));
    assert!(res["note"]
        .as_str()
        .unwrap()
        .contains("node-pools-in-architecture"));
}

/// The blast radius and the findings of a variant of the fixture.
fn radius_and_findings(
    name: &str,
    pairs: &[(&str, &str)],
) -> (BTreeMap<String, Vec<String>>, Vec<Finding>) {
    let arch = journeys_with(name, pairs);
    let (code, r) = check_with(&[], &arch);
    assert_eq!(code, Some(0), "{name}: {r:#}");
    let radius = serde_json::from_value(r["resilience"]["blast_radius"].clone()).unwrap();
    (radius, findings(&r["warnings"]))
}

#[test]
fn the_blast_radius_follows_required_links_and_stops_at_degraded_optional_and_fallback() {
    // A required link to reviews: reviews fails browse, and its one instance is a finding.
    let (radius, found) = radius_and_findings(
        "journeys-reviews-required",
        &[("criticality: optional}", "criticality: required}")],
    );
    assert_eq!(radius["reviews"], ["browse"]);
    assert!(
        found.contains(&f("browse", "reviews", "one_instance")),
        "{found:?}"
    );
    // No fallback on payments: payments fails checkout; two instances preferred apart are one
    // failure domain.
    let (radius, found) = radius_and_findings(
        "journeys-payments-no-fallback",
        &[(
            "on_failure: fallback, fallback: ledger}",
            "on_failure: retry}",
        )],
    );
    assert_eq!(radius["payments"], ["checkout"]);
    assert!(
        found.contains(&f("checkout", "payments", "one_failure_domain")),
        "{found:?}"
    );
    // A degraded link to the cart: nothing past it fails checkout, and no finding there.
    let (radius, found) = radius_and_findings(
        "journeys-cart-degraded",
        &[(
            "to: cart, carries: http, protocol: http, on_failure: retry, retry: {attempts: 3, backoff_ms: 20}}",
            "to: cart, carries: http, protocol: http, criticality: degraded}",
        )],
    );
    for p in ["cart", "orders", "payments"] {
        assert_eq!(radius[p], Vec::<String>::new(), "{p}");
    }
    assert_eq!(radius["gateway"], ["browse", "checkout"]);
    assert_eq!(found, [f("browse", "search", "exclusive_volume")]);
}

#[test]
fn instances_spread_apart_by_a_required_spread_are_no_finding() {
    // orders required apart over zones: no finding left on it.
    let (_, found) = radius_and_findings(
        "journeys-orders-required",
        &[(
            "spread: {over: zone, required: false}",
            "spread: {over: zone, required: true}",
        )],
    );
    assert!(!found.iter().any(|(_, p, _)| p == "orders"), "{found:?}");
    // The gateway without its spread: one failure domain on both journeys.
    let (_, found) = radius_and_findings(
        "journeys-gateway-unspread",
        &[(
            "    spread: {over: node, required: true}\n    image: registry.example/gateway",
            "    image: registry.example/gateway",
        )],
    );
    assert!(found.contains(&f("browse", "gateway", "one_failure_domain")));
    assert!(found.contains(&f("checkout", "gateway", "one_failure_domain")));
}

#[test]
fn a_host_directory_is_an_exclusive_volume() {
    let (_, found) = radius_and_findings(
        "journeys-gateway-host",
        &[(
            "    ports: [8080]\n  search:",
            "    ports: [8080]\n    volumes: [{host_path: /srv/gateway, mount: same, mode: rw}]\n  search:",
        )],
    );
    assert!(
        found.contains(&f("browse", "gateway", "exclusive_volume")),
        "{found:?}"
    );
    assert!(
        found.contains(&f("checkout", "gateway", "exclusive_volume")),
        "{found:?}"
    );
}

/// The search index as a volume `in` search, of the given access and sharing.
fn index_in(name: &str, access: &str, sharing: &str) -> String {
    journeys_with(
        name,
        &[(
            "    per: search\n    access: read_write_once\n    size: 1Gi\n    sharing: exclusive\n",
            &format!(
                "    in: search\n    access: {access}\n    size: 1Gi\n    sharing: {sharing}\n"
            ),
        )],
    )
}

#[test]
fn a_read_write_once_volume_in_a_workload_is_an_exclusive_volume() {
    // story:exclusive-volume-in: read as a volume per the workload is.
    let arch = index_in("journeys-index-in", "read_write_once", "shared_read_write");
    let (code, r) = check_with(&[], &arch);
    assert_eq!(code, Some(0), "{r:#}");
    let found = findings(&r["warnings"]);
    assert!(
        found.contains(&f("browse", "search", "exclusive_volume")),
        "{found:?}"
    );
    let w = r["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|w| w["reason"] == "exclusive_volume")
        .unwrap();
    assert_eq!(w["gate"], false, "{w}");
    let m = w["message"].as_str().unwrap();
    assert!(m.contains("search-index") && m.contains("search"), "{m}");
    let note = r["resilience"]["note"].as_str().unwrap();
    assert!(note.contains("a volume per or in the workload"), "{note}");
    // --strict: a refusal, as for a volume per it.
    let (code, r) = check_with(&["--strict"], &arch);
    assert_eq!(code, Some(1), "{r:#}");
    assert!(
        findings(&r["violations"]).contains(&f("browse", "search", "exclusive_volume")),
        "{r:#}"
    );
    // No access named: read_write_once, the default.
    let arch = journeys_with(
        "journeys-index-in-default",
        &[(
            "    per: search\n    access: read_write_once\n    size: 1Gi\n    sharing: exclusive\n",
            "    in: search\n    size: 1Gi\n    sharing: shared_read_write\n",
        )],
    );
    let (_, r) = check_with(&[], &arch);
    assert!(
        findings(&r["warnings"]).contains(&f("browse", "search", "exclusive_volume")),
        "{r:#}"
    );
}

#[test]
fn a_read_write_many_volume_in_a_workload_is_no_exclusive_volume() {
    let arch = index_in(
        "journeys-index-many",
        "read_write_many",
        "shared_read_write",
    );
    let (code, r) = check_with(&[], &arch);
    assert_eq!(code, Some(0), "{r:#}");
    let found = findings(&r["warnings"]);
    assert!(
        !found
            .iter()
            .any(|(_, p, x)| p == "search" && x == "exclusive_volume"),
        "{found:?}"
    );
}

#[test]
fn each_broken_journey_is_refused_as_journey_broken_alone() {
    let cases: [(&str, &str, &str); 10] = [
        (
            "journeys-unchained",
            "path: [customer->gateway:http, gateway->search, search->reviews]",
            "path: [customer->gateway:http, search->reviews]",
        ),
        (
            "journeys-first-off-border",
            "border:\n- gateway\n",
            "border:\n- customer\n",
        ),
        (
            "journeys-from-not-first",
            "- name: browse\n  from: customer",
            "- name: browse\n  from: reviews",
        ),
        (
            "journeys-from-no-part",
            "- name: checkout\n  from: customer",
            "- name: checkout\n  from: visitor",
        ),
        (
            "journeys-no-link",
            "cart->orders, orders->payments]",
            "cart->orders, orders->billing]",
        ),
        (
            "journeys-two-links",
            "border:\n",
            "- {from: orders, to: payments, carries: grpc, protocol: grpc}\nborder:\n",
        ),
        (
            "journeys-empty-path",
            "path: [customer->gateway:http, gateway->search, search->reviews]",
            "path: []",
        ),
        ("journeys-same-name", "- name: checkout", "- name: browse"),
        (
            "journeys-unknown-key",
            "- name: checkout\n",
            "- name: checkout\n  weight: 3\n",
        ),
        (
            "journeys-wrong-carries",
            "path: [customer->gateway:http,",
            "path: [customer->gateway:grpc,",
        ),
    ];
    for (name, from, to) in cases {
        let arch = journeys_with(name, &[(from, to)]);
        let (code, r) = check_with(&[], &arch);
        assert_eq!(code, Some(1), "{name}: {r:#}");
        let got = rules(&r);
        assert!(
            !got.is_empty() && got.iter().all(|x| *x == "journey_broken"),
            "{name}: {r:#}"
        );
        for v in r["violations"].as_array().unwrap() {
            let m = v["message"].as_str().unwrap();
            assert!(m.starts_with("journeys["), "{name}: {m}");
        }
    }
}

#[test]
fn a_journey_from_a_part_that_is_no_actor_is_broken() {
    // The gateway is on the border but no actor: a journey starts at an actor.
    let arch = journeys_with(
        "journeys-from-gateway",
        &[(
            "- name: browse\n  from: customer\n  path: [customer->gateway:http, gateway->search, search->reviews]",
            "- name: browse\n  from: gateway\n  path: [gateway->search, search->reviews]",
        )],
    );
    let (code, r) = check_with(&[], &arch);
    assert_eq!(code, Some(1));
    let got = rules(&r);
    assert!(
        !got.is_empty() && got.iter().all(|x| *x == "journey_broken"),
        "{r:#}"
    );
    let vs = r["violations"].as_array().unwrap();
    assert!(
        vs.iter()
            .any(|v| v["message"].as_str().unwrap().contains("no actor")),
        "{r:#}"
    );
    assert!(vs.iter().all(|v| v["subject"] == "browse"), "{r:#}");
}

#[test]
fn link_criticality_on_failure_and_fallback_of_another_form_are_refused() {
    for (name, from, to, want) in [
        (
            "journeys-criticality",
            "criticality: optional}",
            "criticality: vital}",
            "unknown_value",
        ),
        (
            "journeys-on-failure",
            "on_failure: queue}",
            "on_failure: panic}",
            "unknown_value",
        ),
        (
            "journeys-fallback-missing",
            "on_failure: fallback, fallback: ledger}",
            "on_failure: fallback}",
            "unknown_value",
        ),
        (
            "journeys-fallback-stray",
            "on_failure: queue}",
            "on_failure: queue, fallback: ledger}",
            "unknown_value",
        ),
        (
            "journeys-fallback-no-part",
            "fallback: ledger}",
            "fallback: archive}",
            "unknown_link_parts",
        ),
        (
            "journeys-retry-stray",
            "on_failure: fail}",
            "on_failure: fail, retry: {attempts: 2}}",
            "unknown_value",
        ),
        (
            "journeys-retry-one-attempt",
            "retry: {attempts: 3, backoff_ms: 20}",
            "retry: {attempts: 1, backoff_ms: 20}",
            "unknown_value",
        ),
        (
            "journeys-retry-field",
            "retry: {attempts: 3, backoff_ms: 20}",
            "retry: {attempts: 3, jitter: true}",
            "unknown_value",
        ),
        (
            "journeys-retry-backoff",
            "retry: {attempts: 3, backoff_ms: 20}",
            "retry: {attempts: 3, backoff_ms: -5}",
            "unknown_value",
        ),
    ] {
        let arch = journeys_with(name, &[(from, to)]);
        let (code, r) = check_with(&[], &arch);
        assert_eq!(code, Some(1), "{name}: {r:#}");
        assert_eq!(rules(&r), [want], "{name}: {r:#}");
        let m = r["violations"][0]["message"].as_str().unwrap();
        assert!(m.starts_with("links["), "{name}: {m}");
    }
}

#[test]
fn the_journeys_fixture_generates_the_golden_manifests_with_each_spread() {
    let out = generate(&fx(JOURNEYS), "journeys-generate");
    assert_eq!(files(&out), files(&fixtures().join("kubernetes/journeys")));
}

#[test]
fn the_page_lists_the_blast_radius_and_marks_each_finding() {
    let dir = scratch("journeys-render");
    let check = dir.join("check.json");
    let run = cloudspec(&["check", "--json", &fx(JOURNEYS)]);
    assert_eq!(run.status.code(), Some(0));
    std::fs::write(&check, &run.stdout).unwrap();
    let page = dir.join("page.html");
    let model = dir.join("model.json");
    let run = cloudspec(&[
        "render",
        "html",
        "--from",
        &fx(JOURNEYS),
        "--check",
        check.to_str().unwrap(),
        "--out",
        page.to_str().unwrap(),
        "--model",
        model.to_str().unwrap(),
    ]);
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let m: Value = serde_json::from_slice(&std::fs::read(&model).unwrap()).unwrap();
    let panel = m["panels"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["title"] == "Blast radius")
        .expect("a panel Blast radius");
    assert_eq!(
        panel["columns"],
        json!(["part", "journeys that fail with it"])
    );
    let rows = panel["rows"].as_array().unwrap();
    assert!(
        rows.contains(&json!(["gateway", "browse, checkout"])),
        "{rows:?}"
    );
    assert!(rows.contains(&json!(["payments", "none"])), "{rows:?}");
    let marks: Vec<&Value> = m["marks"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|k| k["name"] == "single_point_of_failure")
        .collect();
    let mut on: Vec<&str> = marks
        .iter()
        .map(|k| k["target"]["node"].as_str().unwrap())
        .collect();
    on.sort();
    assert_eq!(on, ["cart", "orders", "search"]);
    for k in marks {
        assert_eq!(k["level"], "info", "{k}");
    }
    let warnings = m["panels"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["title"] == "Warnings")
        .expect("a panel Warnings");
    assert_eq!(warnings["rows"].as_array().unwrap().len(), 3);
}
