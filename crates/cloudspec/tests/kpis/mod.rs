//! The direction of every KPI cloudspec reports (`docs/layers.md` § KPIs): each key of `kpis` in
//! the answer of `cloudspec check --json` (the count per rule) and of `cloudspec simulate`
//! (overall, per part, per journey, per route and per held part) has a row in
//! `kpis/catalogue.yaml` whose `direction` is `higher` or `lower` and whose `gate` is a Boolean.
//! metaspec reads a candidate's goal from these two fields (`schema/metaspec-kpis-1.schema.json`, `direction` and `gate`).
//!
//! Beside the counts per rule, `check --json` measures what moves with a part's replicas
//! (`story:checked-replica-kpis`): `requested_cpu` and `requested_memory`, the claims of every
//! instance of every workload, and `spread_headroom`, summed over workloads, the instances left
//! when the node, zone or pool holding the most of a workload's instances fails. A search over
//! replica counts ranks its variants by them.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use serde_json::Value;

use super::{architectures, fx, ok, scratch, yaml_file};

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
    for c in ["credential_pool", "model_endpoint", "package_registry"] {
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
const NODE_POOLS: &str = "architectures/node-pools.yaml";

/// The KPIs `check --json` measures beside the counts per rule, each with its direction.
pub(crate) const MEASURED: [(&str, &str); 3] = [
    ("requested_cpu", "lower"),
    ("requested_memory", "lower"),
    ("spread_headroom", "higher"),
];

/// The ids of [`MEASURED`].
fn measured() -> BTreeSet<String> {
    MEASURED.iter().map(|(id, _)| (*id).to_owned()).collect()
}

/// A committed architecture with each `(from, to)` replaced once, written to the scratch
/// directory of the running test as `<name>.yaml`.
fn variant(src: &str, name: &str, pairs: &[(&str, &str)]) -> String {
    let mut text = std::fs::read_to_string(fx(src)).unwrap();
    for (from, to) in pairs {
        assert!(text.contains(from), "{src}: {from}");
        text = text.replacen(from, to, 1);
    }
    let path = scratch(name).join(format!("{name}.yaml"));
    std::fs::write(&path, text).unwrap();
    path.to_string_lossy().into_owned()
}

/// The entries of one `check --json --batch` run over the paths, in argument order.
fn batch(paths: &[String]) -> Vec<Value> {
    let mut args = vec!["check", "--json", "--batch"];
    args.extend(paths.iter().map(String::as_str));
    let all = json(&args);
    let results = all["results"].as_array().unwrap().clone();
    assert_eq!(results.len(), paths.len(), "{all:#}");
    results
}

/// The measured KPIs of one answer, by id.
fn measures(r: &Value) -> BTreeMap<String, u64> {
    MEASURED
        .iter()
        .map(|(id, _)| {
            let n = r["kpis"][*id]
                .as_u64()
                .unwrap_or_else(|| panic!("kpis.{id}: a whole number in {r:#}"));
            ((*id).to_owned(), n)
        })
        .collect()
}

fn of(pairs: [(&str, u64); 3]) -> BTreeMap<String, u64> {
    pairs.iter().map(|(k, n)| ((*k).to_owned(), *n)).collect()
}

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

/// The KPI ids of `simulate` answers: overall, per part and per journey of the journeys, and per
/// route of the requests of `fixtures/simulate/routes.yaml`, and per held part of the sessions of
/// `fixtures/simulate/sessions.yaml`.
fn simulated() -> BTreeSet<String> {
    let mut all = BTreeSet::new();
    for (profile, arch) in [
        (fx(PROFILE), fx(JOURNEYS)),
        (fx("simulate/routes.load.yaml"), fx("simulate/routes.yaml")),
        (
            fx("simulate/sessions.load.yaml"),
            fx("simulate/sessions.yaml"),
        ),
    ] {
        let a = json(&["simulate", "--load", &profile, "--seed", "1", &arch]);
        all.extend(ids(&a["kpis"]));
        for k in ["per_part", "per_journey", "per_route", "per_session"] {
            for each in a[k].as_object().into_iter().flat_map(|m| m.values()) {
                all.extend(ids(each));
            }
        }
    }
    assert!(
        all.iter().any(|id| id.starts_with("cloud.route_")),
        "the per-route figures are read: {all:?}"
    );
    assert!(
        all.iter().any(|id| id.starts_with("cloud.sessions_")),
        "the per-session figures are read: {all:?}"
    );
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
fn the_rows_of_status_checked_are_the_kpis_of_check_each_count_lower_and_not_gated() {
    let rows = catalogue();
    let checked: BTreeSet<String> = rows
        .iter()
        .filter(|(_, r)| r["status"].as_str() == Some("checked"))
        .map(|(id, _)| id.clone())
        .collect();
    assert_eq!(
        checked,
        counted(),
        "one row of status checked per KPI of check"
    );
    let rules: BTreeSet<String> = super::arch::RULES.iter().map(|r| (*r).to_owned()).collect();
    assert_eq!(
        checked.difference(&rules).cloned().collect::<BTreeSet<_>>(),
        measured(),
        "beside the count per rule, check measures the KPIs of MEASURED"
    );
    for (id, direction) in MEASURED {
        let r = &rows[id];
        assert_eq!(r["direction"].as_str(), Some(direction), "{id}.direction");
        assert_eq!(r["gate"].as_bool(), Some(false), "{id}.gate");
        assert_eq!(r["block"].as_str(), Some("architecture"), "{id}.block");
        assert_ne!(r["measures"].as_str(), Some("findings"), "{id}.measures");
    }
    for id in checked.intersection(&rules) {
        let r = &rows[id];
        assert_eq!(r["measures"].as_str(), Some("findings"), "{id}.measures");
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

/// The search line of `journeys.yaml`, the replicas a search may change from 3 to 6.
const SEARCH_REPLICAS: &str = "    replicas: {value: 3, vary: {min: 3, max: 6, step: 1}}";

#[test]
fn search_replicas_3_and_6_of_journeys_answer_different_measured_kpis_in_the_batch() {
    let three = variant(JOURNEYS, "three", &[(SEARCH_REPLICAS, "    replicas: 3")]);
    let six = variant(JOURNEYS, "six", &[(SEARCH_REPLICAS, "    replicas: 6")]);
    let results = batch(&[three, six]);
    // cpu: gateway 2x100, search nx200, reviews, cart and ledger 100 each, orders 3x200,
    // payments 2x100; memory: 2x64, nx256, 64 each, 3x128, 2x64. Headroom: gateway 2 instances
    // spread over nodes, required, 1 left; search n spread over zones, required, n - 1 left;
    // orders and payments only prefer a spread, the rest run one instance: 0 each.
    assert_eq!(
        measures(&results[0]),
        of([
            ("requested_cpu", 1900),
            ("requested_memory", 1600),
            ("spread_headroom", 3)
        ]),
        "search.replicas 3"
    );
    assert_eq!(
        measures(&results[1]),
        of([
            ("requested_cpu", 2500),
            ("requested_memory", 2368),
            ("spread_headroom", 6)
        ]),
        "search.replicas 6"
    );
    for (id, _) in MEASURED {
        assert_ne!(results[0]["kpis"][id], results[1]["kpis"][id], "{id}");
    }
    // The committed document is checked at its value, 3, as the variant written plain.
    let committed = json(&["check", "--json", &fx(JOURNEYS)]);
    assert_eq!(committed[0]["kpis"], results[0]["kpis"]);
}

#[test]
fn a_workload_without_a_claim_counts_0_and_a_note_names_it() {
    let committed = json(&["check", "--json", &fx(JOURNEYS)]);
    assert!(
        committed[0].get("kpi_notes").is_none(),
        "every workload claims cpu and memory: {:#}",
        committed[0]
    );
    let ledger = "    claims: {cpu_millis: 100, memory_mib: 64}\n    isolation: container\n    ports: [8080]\nlinks:";
    let none = variant(
        JOURNEYS,
        "none",
        &[(
            ledger,
            "    isolation: container\n    ports: [8080]\nlinks:",
        )],
    );
    let cpu_only = variant(
        JOURNEYS,
        "cpu-only",
        &[(
            ledger,
            "    claims: {cpu_millis: 100}\n    isolation: container\n    ports: [8080]\nlinks:",
        )],
    );
    let results = batch(&[none, cpu_only]);
    let r = &results[0];
    assert_eq!(r["kpis"]["requested_cpu"], 1800, "{r:#}");
    assert_eq!(r["kpis"]["requested_memory"], 1536, "{r:#}");
    for id in ["requested_cpu", "requested_memory"] {
        let note = r["kpi_notes"][id].as_str().unwrap_or_default();
        assert!(note.contains("ledger"), "kpi_notes.{id}: {r:#}");
    }
    let r = &results[1];
    assert_eq!(r["kpis"]["requested_cpu"], 1900, "{r:#}");
    assert_eq!(r["kpis"]["requested_memory"], 1536, "{r:#}");
    assert!(r["kpi_notes"].get("requested_cpu").is_none(), "{r:#}");
    let note = r["kpi_notes"]["requested_memory"]
        .as_str()
        .unwrap_or_default();
    assert!(note.contains("ledger"), "{r:#}");
}

#[test]
fn spread_headroom_is_the_instances_left_when_the_fullest_failure_domain_fails() {
    let api = "    replicas: 1\n";
    let cases = [
        // One instance: none left.
        ("one", MINIMAL, vec![]),
        // Four instances required apart over nodes: each node holds one, three left.
        (
            "apart",
            MINIMAL,
            vec![(
                api,
                "    replicas: 4\n    spread: {over: node, required: true}\n",
            )],
        ),
        // Four instances and no required spread may share one node: none left.
        ("together", MINIMAL, vec![(api, "    replicas: 4\n")]),
        (
            "preferred",
            MINIMAL,
            vec![(api, "    replicas: 4\n    spread: {over: zone}\n")],
        ),
        // node-pools.yaml: gateway 3 over the 3 zones of general (2 left), search 2 over the 2
        // zones of arm (1 left), ledger 2 on fixed, whose nodes sit in one zone (0 left).
        ("pools", NODE_POOLS, vec![]),
        // gateway 4 over 3 zones: one zone holds 2 of them, 2 left; 7 over 3: 3 in one, 4 left.
        (
            "pools-4",
            NODE_POOLS,
            vec![("    replicas: 3\n", "    replicas: 4\n")],
        ),
        (
            "pools-7",
            NODE_POOLS,
            vec![("    replicas: 3\n", "    replicas: 7\n")],
        ),
    ];
    let paths: Vec<String> = cases
        .iter()
        .map(|(name, src, pairs)| variant(src, name, pairs))
        .collect();
    let results = batch(&paths);
    let got: Vec<(&str, u64)> = cases
        .iter()
        .zip(&results)
        .map(|((name, _, _), r)| (*name, measures(r)["spread_headroom"]))
        .collect();
    assert_eq!(
        got,
        [
            ("one", 0),
            ("apart", 3),
            ("together", 0),
            ("preferred", 0),
            ("pools", 3),
            ("pools-4", 3),
            ("pools-7", 5),
        ]
    );
}

#[test]
fn every_architecture_answers_the_counts_per_rule_and_the_measured_kpis_alone() {
    let mut files: Vec<String> = std::fs::read_dir(architectures())
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            p.is_file() && super::arch::is_architecture(&p.file_name().unwrap().to_string_lossy())
        })
        .map(|p| p.to_string_lossy().into_owned())
        .collect();
    files.sort();
    assert!(files.len() > 10, "{files:?}");
    let mut args = vec!["check", "--json"];
    args.extend(files.iter().map(String::as_str));
    let out = super::cloudspec(&args);
    let reports: Value = serde_json::from_slice(&out.stdout).unwrap();
    let want: BTreeSet<String> = super::arch::RULES
        .iter()
        .map(|r| (*r).to_owned())
        .chain(measured())
        .collect();
    for r in reports.as_array().unwrap() {
        assert_eq!(ids(&r["kpis"]), want, "{}", r["file"]);
    }
}

/// The table of the measured KPIs on the command page (`docs/cli.md` § KPIs of the check): one
/// row per KPI `check --json` reports beside the counts per rule, with its direction.
#[test]
fn the_command_page_lists_every_measured_kpi_with_its_direction() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/cli.md");
    let page = std::fs::read_to_string(&path).unwrap();
    let section = page
        .split("\n### KPIs of the check\n")
        .nth(1)
        .expect("docs/cli.md has a section KPIs of the check");
    let section = section.split("\n#").next().unwrap();
    let rows: Vec<(String, String)> = section
        .lines()
        .filter(|l| l.starts_with("| `"))
        .map(|l| {
            let cells: Vec<&str> = l.trim_matches('|').split('|').map(str::trim).collect();
            (
                cells[0].trim_matches('`').to_owned(),
                cells.last().unwrap().trim_matches('`').to_owned(),
            )
        })
        .collect();
    let rules: BTreeSet<String> = super::arch::RULES.iter().map(|r| (*r).to_owned()).collect();
    let reported: Vec<String> = counted().difference(&rules).cloned().collect();
    let want: Vec<(String, String)> = MEASURED
        .iter()
        .map(|(id, d)| ((*id).to_owned(), (*d).to_owned()))
        .collect();
    assert_eq!(reported, measured().into_iter().collect::<Vec<_>>());
    assert_eq!(
        rows, want,
        "docs/cli.md: one row per measured KPI, its direction last"
    );
}
