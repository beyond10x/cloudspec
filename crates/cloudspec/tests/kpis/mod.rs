//! The direction of every KPI cloudspec reports (`docs/layers.md` § KPIs): each key of `kpis` in
//! the answer of `cloudspec check --json` (the count per rule) and of `cloudspec simulate`
//! (overall, per part and per journey) has a row in `kpis/catalogue.yaml` whose `direction` is
//! `higher` or `lower` and whose `gate` is a Boolean. metaspec reads a candidate's goal from these
//! two fields (`schema/metaspec-kpis-1.schema.json`, `direction` and `gate`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use serde_json::Value;

use super::{fx, ok, yaml_file};

const MINIMAL: &str = "architectures/minimal.yaml";
const JOURNEYS: &str = "architectures/journeys.yaml";
const PROFILE: &str = "architectures/journeys.load.yaml";

/// The words of a direction in the catalogue.
const DIRECTIONS: [&str; 2] = ["higher", "lower"];

/// The rows of `kpis/catalogue.yaml` by id.
fn catalogue() -> BTreeMap<String, serde_norway::Value> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kpis/catalogue.yaml");
    let doc = yaml_file(&path);
    doc["kpis"]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|r| (r["id"].as_str().unwrap().to_owned(), r.clone()))
        .collect()
}

fn json(args: &[&str]) -> Value {
    serde_json::from_slice(&ok(args).stdout).unwrap()
}

/// The ids of a `kpis` object.
fn ids(v: &Value) -> BTreeSet<String> {
    v.as_object().unwrap().keys().cloned().collect()
}

/// The keys of `kpis` in `check --json` of the minimal architecture.
fn counted() -> BTreeSet<String> {
    ids(&json(&["check", "--json", &fx(MINIMAL)])[0]["kpis"])
}

/// The KPI ids of a `simulate` answer: overall, per part and per journey.
fn simulated() -> BTreeSet<String> {
    let a = json(&[
        "simulate",
        "--load",
        &fx(PROFILE),
        "--seed",
        "1",
        &fx(JOURNEYS),
    ]);
    let mut all = ids(&a["kpis"]);
    for k in ["per_part", "per_journey"] {
        for each in a[k].as_object().unwrap().values() {
            all.extend(ids(each));
        }
    }
    all
}

#[test]
fn every_kpi_check_and_simulate_report_has_a_direction_in_the_catalogue() {
    let rows = catalogue();
    let reported: BTreeSet<String> = counted().into_iter().chain(simulated()).collect();
    assert!(reported.len() > 6, "{reported:?}");
    let missing: Vec<&String> = reported
        .iter()
        .filter(|id| {
            !rows.get(*id).is_some_and(|r| {
                r["direction"]
                    .as_str()
                    .is_some_and(|d| DIRECTIONS.contains(&d))
            })
        })
        .collect();
    assert!(
        missing.is_empty(),
        "reported KPIs with no direction higher or lower in kpis/catalogue.yaml: {missing:?}"
    );
    for id in &reported {
        assert!(rows[id]["gate"].is_bool(), "{id}.gate: a Boolean");
    }
}

#[test]
fn the_rows_of_status_checked_are_the_counts_of_check_each_lower_and_not_gated() {
    let rows = catalogue();
    let checked: BTreeSet<String> = rows
        .iter()
        .filter(|(_, r)| r["status"].as_str() == Some("checked"))
        .map(|(id, _)| id.clone())
        .collect();
    assert_eq!(checked, counted(), "one row of status checked per rule");
    for id in &checked {
        let r = &rows[id];
        assert_eq!(
            r["direction"].as_str(),
            Some("lower"),
            "{id}: fewer findings"
        );
        assert_eq!(
            r["gate"].as_bool(),
            Some(false),
            "{id}: valid gates, not the count"
        );
        assert_eq!(r["block"].as_str(), Some("architecture"), "{id}.block");
        assert_eq!(r["over"].as_sequence().map(Vec::len), Some(1), "{id}.over");
    }
}
