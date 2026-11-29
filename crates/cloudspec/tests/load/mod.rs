//! The inputs of the load model (`story:load-profile-format`): a `cloudspec-load/1` profile
//! checked against an architecture with `cloudspec check --load <profile>`, the service figures a
//! part carries under `service:`, the defaults per block kind in `translation/block-service.yaml`,
//! and the first `kpis/catalogue.yaml`. Each rule of the profile has its broken file under
//! `architectures/broken/` (`arch::each_broken_architecture_is_refused_for_its_rule_alone`).

use std::collections::BTreeSet;
use std::path::PathBuf;

use serde_json::Value;

use super::{cloudspec, fx, scratch, yaml_file};

const JOURNEYS: &str = "architectures/journeys.yaml";
const PROFILE: &str = "architectures/journeys.load.yaml";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// `cloudspec check --json --load <profile> <architecture>`: the exit code and the report.
fn check_load(profile: &str, arch: &str) -> (Option<i32>, Value) {
    let run = cloudspec(&["check", "--json", "--load", profile, arch]);
    let out: Value = serde_json::from_slice(&run.stdout).unwrap_or_else(|e| {
        panic!(
            "{e}: {}{}",
            String::from_utf8_lossy(&run.stdout),
            String::from_utf8_lossy(&run.stderr)
        )
    });
    (run.status.code(), out[0].clone())
}

/// A committed file with text replacements made in order, written under the test's scratch
/// directory with the given file name.
fn edited(src: &str, case: &str, file: &str, pairs: &[(&str, &str)]) -> String {
    let mut text = std::fs::read_to_string(fx(src)).unwrap();
    for (from, to) in pairs {
        assert!(text.contains(from), "{src}: {from}");
        text = text.replacen(from, to, 1);
    }
    let path = scratch(case).join(file);
    std::fs::write(&path, text).unwrap();
    path.to_string_lossy().into_owned()
}

/// The rules of a report's violations, with the message of each.
fn refused(r: &Value) -> Vec<(String, String)> {
    r["violations"]
        .as_array()
        .unwrap_or_else(|| panic!("{r:#}"))
        .iter()
        .map(|v| {
            (
                v["rule"].as_str().unwrap().to_owned(),
                v["message"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

#[test]
fn the_hand_written_profile_names_rate_shape_run_payload_and_an_override() {
    let doc = yaml_file(&root().join(PROFILE));
    assert_eq!(doc["format"].as_str(), Some("cloudspec-load/1"));
    assert!(doc["run"]["length_s"].as_f64().unwrap() > 0.0);
    assert!(doc["run"]["warm_up_s"].as_f64().is_some());
    let journeys = doc["journeys"].as_mapping().unwrap();
    let shapes: BTreeSet<String> = journeys
        .values()
        .map(|j| match j["shape"].as_str() {
            Some(s) => s.to_owned(),
            None => j["shape"]
                .as_mapping()
                .unwrap()
                .keys()
                .next()
                .unwrap()
                .as_str()
                .unwrap()
                .to_owned(),
        })
        .collect();
    assert_eq!(
        shapes.into_iter().collect::<Vec<_>>(),
        ["poisson", "steps"],
        "the profile shows a stream and steps"
    );
    assert!(journeys.values().all(|j| j["payload"].is_mapping()));
    assert!(doc["parts"]
        .as_mapping()
        .unwrap()
        .values()
        .all(|p| p["service"].is_mapping()));
    let (code, r) = check_load(&fx(PROFILE), &fx(JOURNEYS));
    assert_eq!(code, Some(0), "{r:#}");
    assert_eq!(r["load"], fx(PROFILE).as_str());
}

/// A variant of the hand-written profile: its name, the replacements, and the one rule it is
/// refused for (none: valid).
type Case = (
    &'static str,
    &'static [(&'static str, &'static str)],
    Option<&'static str>,
);

#[test]
fn a_profile_refuses_each_fault_of_its_form_by_rule() {
    let cases: [Case; 10] = [
        ("constant", &[("shape: poisson", "shape: constant")], None),
        (
            "default-run",
            &[
                ("run: {length_s: 600, warm_up_s: 60}\n", ""),
                ("{at_s: 400, rate: 8}", "{at_s: 250, rate: 8}"),
            ],
            None,
        ),
        (
            "steps-unordered",
            &[("{at_s: 400, rate: 8}", "{at_s: 100, rate: 8}")],
            Some("load_form"),
        ),
        (
            "step-past-run",
            &[("{at_s: 400, rate: 8}", "{at_s: 600, rate: 8}")],
            Some("load_form"),
        ),
        (
            "warm-up-not-shorter",
            &[("warm_up_s: 60", "warm_up_s: 600")],
            Some("load_form"),
        ),
        (
            "step-rate-zero",
            &[("{at_s: 400, rate: 8}", "{at_s: 400, rate: 0}")],
            Some("load_rate_not_positive"),
        ),
        (
            "shape-unknown",
            &[("shape: poisson", "shape: burst")],
            Some("load_form"),
        ),
        (
            "payload-negative",
            &[("request_bytes: 512", "request_bytes: -1")],
            Some("load_form"),
        ),
        (
            "override-form",
            &[("p99: 250", "p99: 10")],
            Some("service_form"),
        ),
        (
            "format",
            &[("cloudspec-load/1", "cloudspec-load/2")],
            Some("load_form"),
        ),
    ];
    for (case, pairs, want) in cases {
        let profile = edited(PROFILE, case, "profile.load.yaml", pairs);
        let (code, r) = check_load(&profile, &fx(JOURNEYS));
        let got = refused(&r);
        match want {
            None => {
                assert_eq!(code, Some(0), "{case}: {r:#}");
                assert!(got.is_empty(), "{case}: {got:?}");
            }
            Some(rule) => {
                assert_eq!(code, Some(1), "{case}: {r:#}");
                assert!(
                    !got.is_empty() && got.iter().all(|(r, _)| r == rule),
                    "{case}: want {rule} alone, got {got:?}"
                );
                assert!(
                    got.iter().all(|(_, m)| m.starts_with("load.")),
                    "{case}: a path of the profile starts with load: {got:?}"
                );
            }
        }
    }
}

const ROUTES: &str = "simulate/routes.yaml";
const ROUTES_LOAD: &str = "simulate/routes.load.yaml";
const PAGE: &str = "{entry: web-app, share: 0.25, path: [web-app->backend]}";
const CALLS: &str = "{entry: api, share: 0.75, path: [api->backend]}";

#[test]
fn the_requests_of_a_journey_refuse_a_missing_entry_a_share_outside_0_1_and_shares_off_1() {
    let (code, r) = check_load(&fx(ROUTES_LOAD), &fx(ROUTES));
    assert_eq!(code, Some(0), "{r:#}");
    let cases: [Case; 14] = [
        (
            "no-shares",
            &[(", share: 0.25", ""), (", share: 0.75", "")],
            None,
        ),
        (
            "entry-alone",
            &[(CALLS, "{entry: api}"), (", share: 0.25", "")],
            None,
        ),
        (
            "one-request",
            &[
                ("    - {entry: api, share: 0.75, path: [api->backend]}\n", ""),
                ("share: 0.25", "share: 1"),
            ],
            None,
        ),
        (
            "no-entry",
            &[(PAGE, "{share: 0.25, path: [web-app->backend]}")],
            Some("load_form"),
        ),
        (
            "entry-unknown",
            &[(PAGE, "{entry: web-ap, share: 0.25}")],
            Some("load_unknown_part"),
        ),
        (
            "entry-not-from-actor",
            &[(PAGE, "{entry: backend, share: 0.25}")],
            Some("load_form"),
        ),
        ("share-zero", &[("share: 0.25", "share: 0")], Some("load_form")),
        (
            "share-above-one",
            &[("share: 0.25", "share: 1.25")],
            Some("load_form"),
        ),
        (
            "shares-off-one",
            &[("share: 0.25", "share: 0.5")],
            Some("load_form"),
        ),
        (
            "shares-mixed",
            &[(", share: 0.25", "")],
            Some("load_form"),
        ),
        (
            "path-unknown-link",
            &[("[api->backend]", "[api->web-app]")],
            Some("load_form"),
        ),
        (
            "path-not-chained",
            &[("[api->backend]", "[web-app->backend]")],
            Some("load_form"),
        ),
        (
            "request-field",
            &[("share: 0.25,", "share: 0.25, weight: 3,")],
            Some("load_unknown_field"),
        ),
        (
            "requests-empty",
            &[(
                "requests:\n    - {entry: web-app, share: 0.25, path: [web-app->backend]}\n    - {entry: api, share: 0.75, path: [api->backend]}\n",
                "requests: []\n",
            )],
            Some("load_form"),
        ),
    ];
    for (case, pairs, want) in cases {
        let profile = edited(ROUTES_LOAD, case, "routes.load.yaml", pairs);
        let (code, r) = check_load(&profile, &fx(ROUTES));
        let got = refused(&r);
        match want {
            None => {
                assert_eq!(code, Some(0), "{case}: {r:#}");
                assert!(got.is_empty(), "{case}: {got:?}");
            }
            Some(rule) => {
                assert_eq!(code, Some(1), "{case}: {r:#}");
                assert!(
                    !got.is_empty() && got.iter().all(|(r, _)| r == rule),
                    "{case}: want {rule} alone, got {got:?}"
                );
                assert!(
                    got.iter()
                        .all(|(_, m)| m.starts_with("load.journeys.visit.requests")),
                    "{case}: the path of the request in the profile: {got:?}"
                );
            }
        }
    }
}

const SESSIONS: &str = "simulate/sessions.yaml";
const SESSIONS_LOAD: &str = "simulate/sessions.load.yaml";
const HOLD: &str = "{exponential: 1}";

#[test]
fn a_session_refuses_a_held_part_without_capacity_and_a_hold_not_positive_by_rule() {
    let (code, r) = check_load(&fx(SESSIONS_LOAD), &fx(SESSIONS));
    assert_eq!(code, Some(0), "{r:#}");
    let cases: [Case; 20] = [
        ("hold-fixed", &[(HOLD, "{fixed: 180}")], None),
        (
            "capacity-unlimited",
            &[("sessions: 20", "sessions: unlimited")],
            None,
        ),
        (
            "capacity-word",
            &[("sessions: 20", "sessions: endless")],
            Some("load_form"),
        ),
        (
            "hold-lognormal",
            &[(HOLD, "{lognormal: {median: 60, p99: 600}}")],
            None,
        ),
        (
            "capacity-alone",
            &[(
                "    service: {time_ms: {fixed: 1}, concurrency: 64, error_rate: 0}\n    sessions: 20\n",
                "    sessions: 20\n",
            )],
            None,
        ),
        (
            "capacity-without-session",
            &[("\n    session: {hold_s: {exponential: 1}, holds: [media]}", "")],
            None,
        ),
        (
            "no-capacity",
            &[("\n    sessions: 20", "")],
            Some("load_form"),
        ),
        (
            "capacity-zero",
            &[("sessions: 20", "sessions: 0")],
            Some("load_form"),
        ),
        (
            "capacity-fraction",
            &[("sessions: 20", "sessions: 2.5")],
            Some("load_form"),
        ),
        (
            "capacity-unknown-part",
            &[("parts:\n", "parts:\n  medai:\n    sessions: 5\n")],
            Some("load_unknown_part"),
        ),
        ("hold-zero", &[(HOLD, "{exponential: 0}")], Some("load_form")),
        ("hold-negative", &[(HOLD, "{fixed: -1}")], Some("load_form")),
        (
            "hold-missing",
            &[("hold_s: {exponential: 1}, ", "")],
            Some("load_form"),
        ),
        ("hold-shape", &[(HOLD, "{uniform: 1}")], Some("load_form")),
        (
            "holds-empty",
            &[("holds: [media]", "holds: []")],
            Some("load_form"),
        ),
        (
            "holds-twice",
            &[("holds: [media]", "holds: [media, media]")],
            Some("load_form"),
        ),
        (
            "holds-unknown",
            &[("holds: [media]", "holds: [medai]")],
            Some("load_unknown_part"),
        ),
        (
            "session-field",
            &[("holds: [media]}", "holds: [media], ring_s: 5}")],
            Some("load_unknown_field"),
        ),
        (
            "session-form",
            &[(
                "session: {hold_s: {exponential: 1}, holds: [media]}",
                "session: yes",
            )],
            Some("load_form"),
        ),
        (
            "part-field",
            &[("sessions: 20", "sessions: 20\n    channels: 20")],
            Some("load_unknown_field"),
        ),
    ];
    for (case, pairs, want) in cases {
        let profile = edited(SESSIONS_LOAD, case, "sessions.load.yaml", pairs);
        let (code, r) = check_load(&profile, &fx(SESSIONS));
        let got = refused(&r);
        match want {
            None => {
                assert_eq!(code, Some(0), "{case}: {r:#}");
                assert!(got.is_empty(), "{case}: {got:?}");
            }
            Some(rule) => {
                assert_eq!(code, Some(1), "{case}: {r:#}");
                assert!(
                    !got.is_empty() && got.iter().all(|(r, _)| r == rule),
                    "{case}: want {rule} alone, got {got:?}"
                );
                assert!(
                    got.iter()
                        .all(|(_, m)| m.starts_with("load.journeys.call.session")
                            || m.starts_with("load.parts.")),
                    "{case}: the path of the session or the part in the profile: {got:?}"
                );
            }
        }
    }
}

#[test]
fn an_unreadable_profile_gives_an_error_object_for_each_architecture() {
    let dir = scratch("load-unreadable");
    let bad = dir.join("bad.load.yaml");
    std::fs::write(&bad, "journeys: [unclosed\n").unwrap();
    let run = cloudspec(&[
        "check",
        "--json",
        "--load",
        bad.to_str().unwrap(),
        &fx(JOURNEYS),
    ]);
    assert_eq!(run.status.code(), Some(1));
    let out: Value = serde_json::from_slice(&run.stdout).unwrap();
    let r = &out[0];
    assert_eq!(r["valid"], false);
    assert!(
        r["error"].as_str().unwrap().contains("bad.load.yaml"),
        "{r:#}"
    );
    let run = cloudspec(&["check", "--json", "--load"]);
    assert_eq!(
        run.status.code(),
        Some(2),
        "--load without a value is usage"
    );
}

#[test]
fn a_part_carries_service_figures_and_a_figure_of_another_form_is_refused() {
    let arch = yaml_file(&root().join(JOURNEYS));
    let with: Vec<&str> = arch["parts"]
        .as_mapping()
        .unwrap()
        .iter()
        .filter(|(_, p)| p.get("service").is_some())
        .map(|(k, _)| k.as_str().unwrap())
        .collect();
    assert!(
        !with.is_empty(),
        "journeys.yaml shows a part's service figures"
    );
    let cases: [(&str, &str, &str, &str); 5] = [
        ("p99-below-median", "p99: 400", "p99: 4", "service_form"),
        (
            "concurrency-zero",
            "error_rate: 0.01",
            "error_rate: 0.01, concurrency: 0",
            "service_form",
        ),
        (
            "error-rate-one",
            "error_rate: 0.01",
            "error_rate: 1",
            "service_form",
        ),
        (
            "figure-field",
            "error_rate: 0.01",
            "error_rate: 0.01, retries: 2",
            "service_form",
        ),
        (
            "two-distributions",
            "{lognormal: {median: 40, p99: 400}}",
            "{lognormal: {median: 40, p99: 400}, fixed: 3}",
            "service_form",
        ),
    ];
    for (case, from, to, rule) in cases {
        let file = edited(JOURNEYS, case, "journeys.yaml", &[(from, to)]);
        let run = cloudspec(&["check", "--json", &file]);
        let out: Value = serde_json::from_slice(&run.stdout).unwrap();
        let got = refused(&out[0]);
        assert_eq!(run.status.code(), Some(1), "{case}: {got:?}");
        assert!(
            !got.is_empty() && got.iter().all(|(r, _)| r == rule),
            "{case}: want {rule} alone, got {got:?}"
        );
    }
    // A group has no runtime: it takes no service figures.
    let file = edited(
        "architectures/groups.yaml",
        "group-service",
        "groups.yaml",
        &[(
            "kind: group\n",
            "kind: group\n    service: {concurrency: 1}\n",
        )],
    );
    let run = cloudspec(&["check", "--json", &file]);
    let out: Value = serde_json::from_slice(&run.stdout).unwrap();
    let got = refused(&out[0]);
    assert!(
        got.len() == 1
            && got[0].0 == "unknown_field"
            && got[0]
                .1
                .ends_with("service: a field block group does not declare"),
        "{got:?}"
    );
}

/// The compiled format table: its blocks with their kinds, and the fields of a service figure.
fn format_table() -> Value {
    serde_json::from_slice(
        &std::fs::read(root().join("crates/cloudspec/format/format.json")).unwrap(),
    )
    .unwrap()
}

/// Each figure of the block-service table as (`block` or `block.kind`, figure).
fn block_figures() -> Vec<(String, serde_norway::Value)> {
    let doc = yaml_file(&root().join("translation/block-service.yaml"));
    assert_eq!(
        doc["format"].as_str(),
        Some("cloudspec-block-service/1"),
        "translation/block-service.yaml"
    );
    let mut out = Vec::new();
    for (b, entry) in doc["blocks"].as_mapping().unwrap() {
        let b = b.as_str().unwrap();
        match entry.get("kinds") {
            Some(kinds) => {
                for (k, f) in kinds.as_mapping().unwrap() {
                    out.push((format!("{b}.{}", k.as_str().unwrap()), f.clone()));
                }
            }
            None => out.push((b.to_owned(), entry.clone())),
        }
    }
    out
}

#[test]
fn the_block_service_table_names_only_blocks_and_kinds_the_format_table_knows() {
    let format = format_table();
    let blocks = format["blocks"].as_object().unwrap();
    let figures = block_figures();
    assert!(figures.len() >= 5, "{figures:?}");
    for (name, _) in &figures {
        let (b, kind) = match name.split_once('.') {
            Some((b, k)) => (b, Some(k)),
            None => (name.as_str(), None),
        };
        let def = blocks
            .get(b)
            .unwrap_or_else(|| panic!("block-service.yaml: {b} is no block of the format table"));
        let kinds = def.get("kinds").and_then(Value::as_object);
        match (kind, kinds) {
            (Some(k), Some(ks)) => assert!(
                ks.contains_key(k),
                "block-service.yaml: {k} is no kind of block {b} in the format table"
            ),
            (Some(k), None) => panic!("block-service.yaml: block {b} has no kinds, {k} given"),
            (None, Some(_)) => {
                panic!("block-service.yaml: block {b} has kinds; give its figures per kind")
            }
            (None, None) => {}
        }
    }
}

#[test]
fn every_figure_of_the_block_service_table_is_complete_and_of_its_form() {
    let format = format_table();
    let fields: Vec<&str> = format["service"]
        .as_object()
        .expect("the format table cites the fields of a service figure")
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(fields, ["concurrency", "error_rate", "time_ms"]);
    for (name, f) in block_figures() {
        let keys: Vec<&str> = f
            .as_mapping()
            .unwrap()
            .keys()
            .map(|k| k.as_str().unwrap())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        assert_eq!(keys, fields, "{name}: every field of a figure, no other");
        let c = f["concurrency"].as_u64();
        assert!(c.is_some_and(|c| c >= 1), "{name}.concurrency");
        let e = f["error_rate"].as_f64().unwrap();
        assert!((0.0..1.0).contains(&e), "{name}.error_rate");
        let t = f["time_ms"].as_mapping().unwrap();
        assert_eq!(t.len(), 1, "{name}.time_ms: one distribution");
        let (dist, v) = t.iter().next().unwrap();
        match dist.as_str().unwrap() {
            "fixed" | "exponential" => assert!(v.as_f64().unwrap() > 0.0, "{name}"),
            "lognormal" => {
                let median = v["median"].as_f64().unwrap();
                let p99 = v["p99"].as_f64().unwrap();
                assert!(median > 0.0 && p99 > median, "{name}");
                assert_eq!(v.as_mapping().unwrap().len(), 2, "{name}");
            }
            other => panic!("{name}.time_ms: {other} is no distribution"),
        }
    }
}

/// The KPIs `cloudspec simulate` computes, with their direction: the six overall, per journey and
/// per part, then the four per route, then the four per held part.
const SIMULATE_KPIS: [(&str, &str); 14] = [
    ("cloud.throughput_rps", "higher"),
    ("cloud.latency_p50_ms", "lower"),
    ("cloud.latency_p95_ms", "lower"),
    ("cloud.latency_p99_ms", "lower"),
    ("cloud.failure_rate", "lower"),
    ("cloud.saturation", "lower"),
    ("cloud.route_latency_p50_ms", "lower"),
    ("cloud.route_latency_p95_ms", "lower"),
    ("cloud.route_latency_p99_ms", "lower"),
    ("cloud.route_rate_rps", "higher"),
    ("cloud.sessions_held_mean", "higher"),
    ("cloud.sessions_held_p95", "higher"),
    ("cloud.sessions_held_max", "higher"),
    ("cloud.sessions_refused_share", "lower"),
];

#[test]
fn the_kpi_catalogue_holds_the_simulate_kpis_in_metaspec_rows() {
    let doc = yaml_file(&root().join("kpis/catalogue.yaml"));
    assert_eq!(doc["format"].as_str(), Some("cloudspec-kpis/1"));
    let rows = doc["kpis"].as_sequence().unwrap();
    let columns: BTreeSet<&str> = [
        "id",
        "block",
        "measures",
        "over",
        "unit",
        "summary",
        "how",
        "direction",
        "gate",
        "reads",
        "status",
    ]
    .into_iter()
    .collect();
    let simulated: Vec<&serde_norway::Value> = rows
        .iter()
        .filter(|r| r["status"].as_str() == Some("simulated"))
        .collect();
    let ids: Vec<(&str, &str)> = simulated
        .iter()
        .map(|r| (r["id"].as_str().unwrap(), r["direction"].as_str().unwrap()))
        .collect();
    assert_eq!(ids, SIMULATE_KPIS);
    for r in &simulated {
        let id = r["id"].as_str().unwrap();
        let over: Vec<&str> = r["over"]
            .as_sequence()
            .unwrap()
            .iter()
            .filter_map(serde_norway::Value::as_str)
            .collect();
        let want: &[&str] = if id.starts_with("cloud.route_") {
            &["route"]
        } else if id.starts_with("cloud.sessions_") {
            &["part"]
        } else {
            &["architecture", "journey", "part"]
        };
        assert_eq!(over, want, "{id}.over");
    }
    // Every other row is a count of `cloudspec check`, status `checked` (`kpis::`), or a KPI of a
    // contract, `block` the contract and status `planned`: a runtime that plays the contract
    // measures it, no command of cloudspec computes it (`kpis::`, `docs/layers/contracts.md`).
    for r in rows {
        let id = r["id"].as_str().unwrap();
        let keys: BTreeSet<&str> = r
            .as_mapping()
            .unwrap()
            .keys()
            .map(|k| k.as_str().unwrap())
            .collect();
        assert_eq!(keys, columns, "{id}: the columns of a metaspec-kpis-1 row");
        for k in ["block", "measures", "unit", "summary", "how"] {
            assert!(
                r[k].as_str().is_some_and(|s| !s.trim().is_empty()),
                "{id}.{k}"
            );
        }
        let block = r["block"].as_str().unwrap();
        let declared = std::fs::read_dir(root().join("blocks"))
            .unwrap()
            .map(|e| e.unwrap().path())
            .any(|d| d.join(format!("{block}.yaml")).is_file());
        let contract = super::kpis::contract_document(block).is_some();
        assert!(
            declared || contract,
            "{id}.block: {block} is no block of blocks/ and no contract"
        );
        assert!(
            r["over"].as_sequence().is_some_and(|o| !o.is_empty()),
            "{id}.over"
        );
        assert!(r["reads"].is_sequence(), "{id}.reads");
        assert_eq!(r["gate"].as_bool(), Some(false), "{id}.gate");
        let (status, by) = if SIMULATE_KPIS.iter().any(|(k, _)| *k == id) {
            ("simulated", "simulate")
        } else if contract {
            assert!(
                id.starts_with(&format!("{block}.")),
                "{id}: a KPI of the contract {block} is named after it"
            );
            (
                "planned",
                "no command; a runtime of the contract measures it",
            )
        } else {
            ("checked", "check")
        };
        assert_eq!(
            r["status"].as_str(),
            Some(status),
            "{id}: computed by cloudspec {by}"
        );
    }
}
