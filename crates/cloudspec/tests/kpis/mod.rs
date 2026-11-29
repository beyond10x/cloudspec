//! The direction of every KPI cloudspec reports (`docs/layers.md` § KPIs): each key of `kpis` in
//! the answer of `cloudspec check --json` (the count per rule) and of `cloudspec simulate`
//! (overall, per part and per journey) has a row in `kpis/catalogue.yaml` whose `direction` is
//! `higher` or `lower` and whose `gate` is a Boolean. metaspec reads a candidate's goal from these
//! two fields (`schema/metaspec-kpis-1.schema.json`, `direction` and `gate`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use serde_json::Value;

use super::{fx, ok, yaml_file};

/// The repository root.
fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The contract document named `name`: a pack contract `contracts/<pack>/<name>.yaml` or a
/// hosted one `architectures/<name>.contract.yaml` (`docs/layers/contracts.md`).
pub(crate) fn contract_document(name: &str) -> Option<serde_norway::Value> {
    let hosted = root().join(format!("architectures/{name}.contract.yaml"));
    if hosted.is_file() {
        return Some(yaml_file(&hosted));
    }
    std::fs::read_dir(root().join("contracts"))
        .unwrap()
        .map(|e| e.unwrap().path().join(format!("{name}.yaml")))
        .find(|p| p.is_file())
        .map(|p| yaml_file(&p))
}

/// The KPIs of a contract document by id: `(event, measure, unit)`.
fn contract_kpis(doc: &serde_norway::Value) -> BTreeMap<String, (String, String, String)> {
    let s = |k: &serde_norway::Value, f: &str| k[f].as_str().unwrap().to_owned();
    doc["kpis"]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|k| (s(k, "id"), (s(k, "event"), s(k, "measure"), s(k, "unit"))))
        .collect()
}

/// The event a catalogue row of a contract KPI reads: `<system>.<domain>.<event>` for a contract
/// whose operations name an ESS domain, `<contract>.<event>` for one with inline operations.
fn qualified_event(contract: &str, doc: &serde_norway::Value, event: &str) -> String {
    match doc["operations"].as_mapping() {
        Some(_) => format!(
            "{}.{}.{event}",
            doc["operations"]["system"].as_str().unwrap(),
            doc["operations"]["domain"].as_str().unwrap()
        ),
        None => format!("{contract}.{event}"),
    }
}

/// The KPIs the pool's page and the model gateway's figures need, per contract
/// (`story:credential-pool-kpis`): `(id, event, measure, unit)`.
const POOL_KPIS: [(&str, &str, &str, &str); 10] = [
    (
        "credential_pool.requests",
        "RequestRecorded",
        "count",
        "requests",
    ),
    (
        "credential_pool.refused",
        "RequestRecorded",
        "count",
        "requests",
    ),
    (
        "credential_pool.throttled",
        "RequestRecorded",
        "count",
        "requests",
    ),
    (
        "credential_pool.unauthorized",
        "RequestRecorded",
        "count",
        "requests",
    ),
    (
        "credential_pool.queued",
        "RequestQueued",
        "gauge",
        "requests",
    ),
    (
        "credential_pool.in_flight",
        "RequestStarted",
        "gauge",
        "requests",
    ),
    (
        "credential_pool.queue_wait_p50",
        "RequestStarted",
        "latency_p50",
        "ms",
    ),
    (
        "credential_pool.queue_wait_p95",
        "RequestStarted",
        "latency_p95",
        "ms",
    ),
    (
        "credential_pool.time_to_first_byte_p50",
        "RequestRecorded",
        "latency_p50",
        "ms",
    ),
    (
        "credential_pool.time_to_first_byte_p95",
        "RequestRecorded",
        "latency_p95",
        "ms",
    ),
];

const MODEL_ENDPOINT_KPIS: [(&str, &str, &str, &str); 10] = [
    ("model_endpoint.requests", "answered", "count", "requests"),
    ("model_endpoint.success", "answered", "count", "requests"),
    (
        "model_endpoint.client_error",
        "answered",
        "count",
        "requests",
    ),
    ("model_endpoint.throttled", "answered", "count", "requests"),
    (
        "model_endpoint.server_error",
        "answered",
        "count",
        "requests",
    ),
    (
        "model_endpoint.time_to_first_byte_p50",
        "answered",
        "latency_p50",
        "ms",
    ),
    (
        "model_endpoint.time_to_first_byte_p95",
        "answered",
        "latency_p95",
        "ms",
    ),
    (
        "model_endpoint.duration_p50",
        "answered",
        "latency_p50",
        "ms",
    ),
    (
        "model_endpoint.duration_p95",
        "answered",
        "latency_p95",
        "ms",
    ),
    ("model_endpoint.in_flight", "invoke", "gauge", "requests"),
];

#[test]
fn the_pool_and_the_model_endpoint_declare_the_kpis_of_their_figures() {
    for (contract, wanted) in [
        ("credential_pool", &POOL_KPIS),
        ("model_endpoint", &MODEL_ENDPOINT_KPIS),
    ] {
        let kpis = contract_kpis(&contract_document(contract).unwrap());
        for (id, event, measure, unit) in wanted.iter() {
            assert_eq!(
                kpis.get(*id),
                Some(&(
                    (*event).to_owned(),
                    (*measure).to_owned(),
                    (*unit).to_owned()
                )),
                "{contract}: {id} with event {event}, measure {measure}, unit {unit}"
            );
        }
    }
}

/// A contract with a row in the catalogue has a row for each of its KPIs, and no row names a KPI
/// the contract does not declare: `block` the contract, the same `unit`, `reads` its event,
/// `status: planned`, a direction and `gate: false`.
#[test]
fn every_kpi_of_a_catalogued_contract_has_its_row_and_each_row_its_kpi() {
    let rows = catalogue();
    let mut by_contract: BTreeMap<String, Vec<&serde_norway::Value>> = BTreeMap::new();
    for r in rows.values() {
        let block = r["block"].as_str().unwrap();
        if contract_document(block).is_some() {
            by_contract.entry(block.to_owned()).or_default().push(r);
        }
    }
    let named: BTreeSet<&str> = by_contract.keys().map(String::as_str).collect();
    for c in ["credential_pool", "model_endpoint"] {
        assert!(
            named.contains(c),
            "{c}: its KPIs are rows of kpis/catalogue.yaml"
        );
    }
    for (contract, rows) in &by_contract {
        let doc = contract_document(contract).unwrap();
        let kpis = contract_kpis(&doc);
        let have: BTreeSet<&str> = rows.iter().map(|r| r["id"].as_str().unwrap()).collect();
        let declared: BTreeSet<&str> = kpis.keys().map(String::as_str).collect();
        assert_eq!(
            have, declared,
            "{contract}: one row per KPI of the contract"
        );
        for r in rows {
            let id = r["id"].as_str().unwrap();
            let (event, _, unit) = &kpis[id];
            assert_eq!(r["unit"].as_str(), Some(unit.as_str()), "{id}.unit");
            let reads: Vec<&str> = r["reads"]
                .as_sequence()
                .unwrap()
                .iter()
                .filter_map(|x| x.as_str())
                .collect();
            assert_eq!(
                reads,
                [qualified_event(contract, &doc, event).as_str()],
                "{id}.reads: the event of the KPI"
            );
            assert_eq!(r["status"].as_str(), Some("planned"), "{id}.status");
            assert!(
                r["direction"]
                    .as_str()
                    .is_some_and(|d| DIRECTIONS.contains(&d)),
                "{id}.direction"
            );
            assert_eq!(r["gate"].as_bool(), Some(false), "{id}.gate");
        }
    }
}

/// The names a `cloud.credentials` view or event declares, as `<View>.<field>` and
/// `<Event>.<field>`, with each view and event alone.
fn pool_homes() -> BTreeSet<String> {
    let doc = yaml_file(&root().join("blocks/8-services/credentials.yaml"));
    let mut out = BTreeSet::new();
    for kind in ["views", "events"] {
        for item in doc[kind].as_sequence().unwrap() {
            let name = item["name"].as_str().unwrap();
            let short = name.rsplit('.').next().unwrap();
            out.insert(short.to_owned());
            for f in item["fields"].as_sequence().unwrap() {
                out.insert(format!("{short}.{}", f["name"].as_str().unwrap()));
            }
        }
    }
    out
}

/// The rows of the table `| figure | where it lives | how it is read |` of the services page,
/// § Reading the pool: `(figure, the names in backticks of its second cell)`.
fn figure_table() -> Vec<(String, Vec<String>)> {
    let page = std::fs::read_to_string(root().join("docs/layers/services.md")).unwrap();
    let section = page
        .split("### Reading the pool")
        .nth(1)
        .expect("services.md has § Reading the pool");
    let section = section.split("\n## ").next().unwrap();
    let mut lines = section
        .lines()
        .skip_while(|l| !l.starts_with("| figure | where it lives | how it is read |"));
    assert!(
        lines.next().is_some(),
        "§ Reading the pool has the figure table"
    );
    lines
        .skip(1)
        .take_while(|l| l.starts_with('|'))
        .map(|l| {
            let cells: Vec<&str> = l.split('|').map(str::trim).collect();
            let names = cells[2]
                .split('`')
                .skip(1)
                .step_by(2)
                .map(String::from)
                .collect();
            (cells[1].to_owned(), names)
        })
        .collect()
}

/// Each figure of the pool's page has a home: a field of a view or event of `cloud.credentials`,
/// or a KPI of `credential_pool` or `model_endpoint`; each such KPI is in the table.
#[test]
fn each_figure_of_reading_the_pool_names_a_home_that_exists() {
    let homes = pool_homes();
    let mut kpis = BTreeSet::new();
    for c in ["credential_pool", "model_endpoint"] {
        kpis.extend(contract_kpis(&contract_document(c).unwrap()).into_keys());
    }
    let table = figure_table();
    assert!(table.len() >= 30, "{} figures", table.len());
    let mut named = BTreeSet::new();
    for (figure, names) in &table {
        assert!(!names.is_empty(), "{figure}: no home named");
        for n in names {
            assert!(
                homes.contains(n) || kpis.contains(n),
                "{figure}: {n} is no view, event or field of cloud.credentials and no KPI"
            );
            named.insert(n.clone());
        }
    }
    let wanted = POOL_KPIS.iter().chain(MODEL_ENDPOINT_KPIS.iter());
    for (id, ..) in wanted {
        assert!(named.contains(*id), "{id}: no figure of the table reads it");
    }
    for field in [
        "Capacity.usable_now",
        "Capacity.usable_with_weekly_room",
        "Capacity.usable_in_use",
        "Capacity.weekly_room_percent",
        "Members.windows",
        "Members.counted",
        "Members.login_retry_at",
        "Sessions.attempts",
        "Sessions.rebinds",
        "Sessions.queue_wait_ms",
        "Sessions.last_model",
    ] {
        assert!(
            named.contains(field),
            "{field}: no figure of the table reads it"
        );
    }
}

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
