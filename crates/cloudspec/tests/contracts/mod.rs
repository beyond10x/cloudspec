//! Contract documents and packs (`docs/layers.md` § Contract documents): every pack document is
//! valid and built in, the build contracts of the `ci` pack (`build_pool`, `source_repository`,
//! `change_review`, `mirror`) and the telemetry stores of the `core` pack (`log_store`,
//! `metric_store`, `trace_store`) declare their operations, guarantees and KPIs and name no product,
//! a floor on them is held to their lists, an architecture names a hosted contract from a sibling
//! file, a part provides it and another needs it, the check refuses each contract fault by name,
//! and `generate kubernetes` resolves a need to its providing part by name.

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{architectures, beside, cloudspec, coverage, entry, fx, generate, scratch, G};

const HOSTED: &str = "architectures/hosted-contract.yaml";

/// `cloudspec check --json` on the files: the exit code and the array it prints.
fn check(files: &[&str]) -> (Option<i32>, Vec<Value>) {
    let mut args = vec!["check", "--json"];
    args.extend(files);
    let run = cloudspec(&args);
    let out: Value = serde_json::from_slice(&run.stdout).unwrap_or_else(|e| {
        panic!(
            "{e}: {}{}",
            String::from_utf8_lossy(&run.stdout),
            String::from_utf8_lossy(&run.stderr)
        )
    });
    (run.status.code(), out.as_array().unwrap().clone())
}

/// Each violation of a report as `(rule, message)`.
fn violations(r: &Value) -> Vec<(String, String)> {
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

/// The architecture hosted-contract with its contract document, one text replacement made in
/// the architecture, in a scratch directory.
fn hosted_variant(name: &str, from: &str, to: &str) -> String {
    let src = architectures();
    let dir = scratch(name);
    std::fs::copy(
        src.join("job_queue.contract.yaml"),
        dir.join("job_queue.contract.yaml"),
    )
    .unwrap();
    let text = std::fs::read_to_string(src.join("hosted-contract.yaml")).unwrap();
    assert!(text.contains(from), "{from}");
    let path = dir.join("architecture.yaml");
    std::fs::write(&path, text.replacen(from, to, 1)).unwrap();
    path.to_string_lossy().into_owned()
}

fn pack_documents() -> Vec<PathBuf> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../contracts");
    let mut out = Vec::new();
    for pack in std::fs::read_dir(&root).unwrap() {
        for f in std::fs::read_dir(pack.unwrap().path()).unwrap() {
            out.push(f.unwrap().path());
        }
    }
    out.sort();
    out
}

#[test]
fn every_pack_document_is_valid_and_named_after_its_file() {
    let docs = pack_documents();
    let names: Vec<String> = docs
        .iter()
        .map(|p| {
            let pack = p.parent().unwrap().file_name().unwrap().to_string_lossy();
            format!("{pack}/{}", p.file_stem().unwrap().to_string_lossy())
        })
        .collect();
    assert_eq!(
        names,
        [
            "ci/artifact_cache",
            "ci/build_pool",
            "ci/change_review",
            "ci/compile_cache",
            "ci/job_runner",
            "ci/mirror",
            "ci/source_repository",
            "core/artifact_store",
            "core/cluster_api",
            "core/container_registry",
            "core/ess_runtime",
            "core/graph_store",
            "core/key_value_store",
            "core/log_store",
            "core/metric_store",
            "core/model_endpoint",
            "core/package_registry",
            "core/pubsub",
            "core/queue",
            "core/record_store",
            "core/semantic_store",
            "core/sip_outbound_proxy",
            "core/sip_registrar",
            "core/stream",
            "core/trace_store",
        ]
    );
    let files: Vec<String> = docs
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect();
    let refs: Vec<&str> = files.iter().map(String::as_str).collect();
    let (code, reports) = check(&refs);
    for (r, p) in reports.iter().zip(&docs) {
        assert_eq!(r["valid"], true, "{r:#}");
        assert_eq!(
            r["contract"].as_str(),
            Some(&*p.file_stem().unwrap().to_string_lossy())
        );
    }
    assert_eq!(code, Some(0));
}

/// An inline operation of a pack document: its name, the events it emits, its refusals.
type Op = (
    &'static str,
    &'static [&'static str],
    &'static [&'static str],
);
/// A guarantee: its setting and its values, weakest first.
type Guarantee = (&'static str, &'static [&'static str]);
/// A KPI: `(id, event, measure, unit)`.
type Kpi = (&'static str, &'static str, &'static str, &'static str);

/// What one document of the `ci` pack declares: its operations in order, guarantees, KPIs and
/// the words its summary carries.
struct Declared {
    contract: &'static str,
    operations: &'static [Op],
    guarantees: &'static [Guarantee],
    kpis: &'static [Kpi],
    summary_words: &'static [&'static str],
}

const PUSH_REFUSALS: &[&str] = &[
    "stale_ref",
    "not_fast_forward",
    "ref_protected",
    "hook_refused",
    "object_missing",
    "digest_mismatch",
];

const CI_CONTRACTS: [Declared; 4] = [
    Declared {
        contract: "build_pool",
        operations: &[
            (
                "acquire",
                &["queued", "admitted"],
                &["tokens_over_pool", "limit_invalid"],
            ),
            ("release", &["released"], &["job_unknown"]),
            ("extend", &["extended"], &["job_unknown", "ceiling_reached"]),
            ("status", &[], &[]),
            ("kill", &["killed"], &[]),
        ],
        guarantees: &[
            ("queue_order", &["none", "fifo"]),
            ("token_accounting", &["exact"]),
            ("time_limit", &["enforced"]),
            ("release_on_exit", &["none", "enforced"]),
            ("disk_floor", &["none", "admission_held"]),
            ("status_view", &["snapshot", "live"]),
        ],
        kpis: &[
            ("build_pool.queue_wait", "admitted", "duration", "s"),
            ("build_pool.queue_depth", "queued", "gauge", "jobs"),
            ("build_pool.slot_hours", "released", "sum", "slot_h"),
            ("build_pool.killed_at_limit", "killed", "count", "jobs"),
            (
                "build_pool.held_slot_cpu",
                "released",
                "ratio",
                "cpu_s_per_slot_s",
            ),
            ("build_pool.disk_holds", "queued", "count", "holds"),
        ],
        summary_words: &[
            "slot",
            "token",
            "default time limit",
            "ceiling",
            "disk floor",
            "wait in the queue",
        ],
    },
    Declared {
        contract: "source_repository",
        operations: &[
            ("push", &["pushed"], PUSH_REFUSALS),
            ("fetch", &[], &["ref_unknown"]),
            ("list_refs", &[], &[]),
            ("update_refs", &["refs_updated"], PUSH_REFUSALS),
            ("protect", &["rule_changed"], &[]),
        ],
        guarantees: &[
            ("objects", &["content_addressed"]),
            ("ref_update", &["per_ref", "atomic_set"]),
            ("ref_compare", &["compare_and_set"]),
            ("protected_refs", &["none", "enforced"]),
            ("hooks", &["none", "post_receive", "pre_receive"]),
            ("durability", &["none", "instance", "zone", "region"]),
        ],
        kpis: &[
            (
                "source_repository.push_latency_p99",
                "pushed",
                "latency_p99",
                "ms",
            ),
            ("source_repository.fetch_bytes", "fetch", "sum", "bytes"),
            (
                "source_repository.refused_pushes",
                "push",
                "count",
                "refusals",
            ),
            (
                "source_repository.ref_updates",
                "refs_updated",
                "count",
                "updates",
            ),
            (
                "source_repository.hook_time_p99",
                "push",
                "latency_p99",
                "ms",
            ),
        ],
        summary_words: &["object", "digest", "commit", "parents", "ref"],
    },
    Declared {
        contract: "change_review",
        operations: &[
            ("open", &["opened"], &["ref_unknown", "target_not_reviewed"]),
            ("update", &["head_moved"], &[]),
            ("record_check", &["check_recorded"], &["head_unknown"]),
            ("require", &["rule_changed"], &[]),
            (
                "merge",
                &["merged"],
                &[
                    "required_check_missing",
                    "check_failed",
                    "head_moved",
                    "target_moved",
                    "conflict",
                ],
            ),
            ("close", &["closed"], &[]),
        ],
        guarantees: &[
            ("merge_gate", &["required_checks_passed"]),
            ("check_binding", &["head_digest"]),
            ("target_update", &["compare_and_set"]),
        ],
        kpis: &[
            ("change_review.time_to_merge", "merged", "duration", "s"),
            (
                "change_review.check_wait",
                "check_recorded",
                "duration",
                "s",
            ),
            ("change_review.refused_merges", "merge", "count", "refusals"),
            (
                "change_review.stale_rounds",
                "head_moved",
                "count",
                "rounds",
            ),
            ("change_review.open_changes", "opened", "gauge", "changes"),
        ],
        summary_words: &["one integration branch", "policy", "configuration"],
    },
    Declared {
        contract: "mirror",
        operations: &[
            ("configure", &["configured"], &[]),
            (
                "run",
                &["pushed"],
                &[
                    "outside_rejected",
                    "outside_unreachable",
                    "credential_refused",
                ],
            ),
            ("status", &[], &[]),
        ],
        guarantees: &[
            ("direction", &["one_way"]),
            ("on_rejection", &["refused_never_forced"]),
            ("batch", &["per_ref", "atomic_set"]),
            ("ref_scope", &["declared_patterns"]),
        ],
        kpis: &[
            ("mirror.lag", "pushed", "age", "s"),
            ("mirror.runs", "run", "count", "runs"),
            ("mirror.refusals", "run", "count", "refusals"),
            ("mirror.bytes", "pushed", "sum", "bytes"),
            ("mirror.refs_behind", "run", "gauge", "refs"),
        ],
        summary_words: &["schedule", "duration", "pushes nothing"],
    },
];

/// The strings of a YAML list, empty when absent.
fn strs(v: &serde_norway::Value) -> Vec<String> {
    v.as_sequence()
        .into_iter()
        .flatten()
        .map(|x| x.as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn each_build_contract_of_the_ci_pack_declares_its_operations_guarantees_and_kpis() {
    assert_declared("ci", &CI_CONTRACTS);
}

/// Each document of `pack` declares exactly what its row of `declared` says: format, name,
/// version 1, its operations in order with their events and refusals, every refusal once, its
/// guarantees weakest first, its KPIs, and the words of its summary.
fn assert_declared(pack: &str, declared: &[Declared]) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../contracts")
        .join(pack);
    for d in declared {
        let c = d.contract;
        let doc = super::yaml_file(&root.join(format!("{c}.yaml")));
        assert_eq!(doc["format"].as_str(), Some("cloudspec-contract/1"), "{c}");
        assert_eq!(doc["contract"].as_str(), Some(c), "{c}");
        assert_eq!(doc["version"].as_u64(), Some(1), "{c}");
        let ops = doc["operations"].as_sequence().unwrap();
        let got: Vec<(String, Vec<String>, Vec<String>)> = ops
            .iter()
            .map(|o| {
                (
                    o["name"].as_str().unwrap().to_owned(),
                    strs(&o["events"]),
                    strs(&o["refusals"]),
                )
            })
            .collect();
        let want: Vec<(String, Vec<String>, Vec<String>)> = d
            .operations
            .iter()
            .map(|(n, e, r)| {
                (
                    (*n).to_owned(),
                    e.iter().map(|x| (*x).to_owned()).collect(),
                    r.iter().map(|x| (*x).to_owned()).collect(),
                )
            })
            .collect();
        assert_eq!(got, want, "{c}: operations, events, refusals");
        let mut all: Vec<String> = Vec::new();
        for (_, _, r) in &want {
            for x in r {
                if !all.contains(x) {
                    all.push(x.clone());
                }
            }
        }
        assert_eq!(strs(&doc["refusals"]), all, "{c}: every refusal, once");
        let got: Vec<(String, Vec<String>)> = doc["guarantees"]
            .as_mapping()
            .unwrap()
            .iter()
            .map(|(k, v)| (k.as_str().unwrap().to_owned(), strs(v)))
            .collect();
        let want: Vec<(String, Vec<String>)> = d
            .guarantees
            .iter()
            .map(|(k, v)| ((*k).to_owned(), v.iter().map(|x| (*x).to_owned()).collect()))
            .collect();
        assert_eq!(got, want, "{c}: guarantees, weakest first");
        let got: Vec<[String; 4]> = doc["kpis"]
            .as_sequence()
            .unwrap()
            .iter()
            .map(|k| ["id", "event", "measure", "unit"].map(|f| k[f].as_str().unwrap().to_owned()))
            .collect();
        let want: Vec<[String; 4]> = d
            .kpis
            .iter()
            .map(|(i, e, m, u)| [*i, *e, *m, *u].map(str::to_owned))
            .collect();
        assert_eq!(got, want, "{c}: KPIs");
        let summary = doc["summary"].as_str().unwrap();
        for w in d.summary_words {
            assert!(
                summary.contains(w),
                "{c}: the summary says {w:?}: {summary}"
            );
        }
    }
}

const DURABILITY: Guarantee = ("durability", &["none", "instance", "zone", "region"]);

/// The telemetry stores of the `core` pack (docs/observability.md § 2): logs, metrics, traces.
const TELEMETRY_STORES: [Declared; 3] = [
    Declared {
        contract: "log_store",
        operations: &[
            ("append", &[], &["line_too_large"]),
            ("read", &[], &["stream_unknown", "offset_expired"]),
            ("query", &[], &["query_invalid"]),
            ("expire", &[], &[]),
        ],
        guarantees: &[
            ("order", &["none", "per_stream"]),
            ("delivery", &["at_most_once", "at_least_once"]),
            DURABILITY,
        ],
        kpis: &[
            (
                "log_store.append_latency_p99",
                "append",
                "latency_p99",
                "ms",
            ),
            ("log_store.dropped_lines", "append", "count", "lines"),
            ("log_store.query_latency_p99", "query", "latency_p99", "ms"),
            ("log_store.bytes_stored", "append", "gauge", "bytes"),
        ],
        summary_words: &["line", "stream", "follow", "retention"],
    },
    Declared {
        contract: "metric_store",
        operations: &[
            (
                "write",
                &[],
                &[
                    "sample_out_of_order",
                    "kind_mismatch",
                    "series_limit_reached",
                ],
            ),
            ("query", &[], &["query_invalid"]),
            ("list_series", &[], &[]),
            ("expire", &[], &[]),
        ],
        guarantees: &[
            ("kinds", &["counter_gauge", "counter_gauge_histogram"]),
            DURABILITY,
        ],
        kpis: &[
            (
                "metric_store.write_latency_p99",
                "write",
                "latency_p99",
                "ms",
            ),
            ("metric_store.dropped_samples", "write", "count", "samples"),
            ("metric_store.active_series", "write", "gauge", "series"),
            (
                "metric_store.query_latency_p99",
                "query",
                "latency_p99",
                "ms",
            ),
        ],
        summary_words: &[
            "series",
            "sample",
            "counter",
            "gauge",
            "histogram",
            "step",
            "retention",
        ],
    },
    Declared {
        contract: "trace_store",
        operations: &[
            ("write", &[], &["span_invalid"]),
            ("get", &[], &["trace_unknown"]),
            ("query", &[], &["query_invalid"]),
            ("expire", &[], &[]),
        ],
        guarantees: &[("completeness", &["none", "per_trace"]), DURABILITY],
        kpis: &[
            (
                "trace_store.write_latency_p99",
                "write",
                "latency_p99",
                "ms",
            ),
            ("trace_store.dropped_spans", "write", "count", "spans"),
            (
                "trace_store.query_latency_p99",
                "query",
                "latency_p99",
                "ms",
            ),
            ("trace_store.traces_stored", "write", "gauge", "traces"),
        ],
        summary_words: &["span", "trace", "part", "delay", "retention"],
    },
];

#[test]
fn each_telemetry_store_of_the_core_pack_declares_its_operations_guarantees_and_kpis() {
    assert_declared("core", &TELEMETRY_STORES);
    for d in &TELEMETRY_STORES {
        let ops: Vec<&str> = d.operations.iter().map(|(n, _, _)| *n).collect();
        for (id, event, _, _) in d.kpis {
            assert!(
                ops.contains(event),
                "{}: KPI {id} counts {event}, an operation of the document",
                d.contract
            );
        }
    }
}

#[test]
fn each_telemetry_store_is_a_contract_kind_of_the_format_needing_managed_services() {
    let format: Value = serde_json::from_slice(
        &std::fs::read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("format/format.json"))
            .unwrap(),
    )
    .unwrap();
    for d in &TELEMETRY_STORES {
        let c = d.contract;
        assert_eq!(format["kinds"][c], c, "{c}: a kind of its own block");
        let block = &format["blocks"][c];
        assert_eq!(
            block["needs"],
            serde_json::json!(["managed-services"]),
            "{c}"
        );
        assert_eq!(block["fields"], format["blocks"]["queue"]["fields"], "{c}");
        assert!(
            block["note"]
                .as_str()
                .unwrap_or_default()
                .starts_with("contract of layer 1"),
            "{c}: {block}"
        );
    }
}

/// minimal.yaml with a part of each telemetry store kind beside the service, each with the given
/// floor, and a need port of the service on each.
fn with_telemetry_stores(name: &str, floors: [&str; 3]) -> (Option<i32>, Vec<Value>) {
    let base = std::fs::read_to_string(fx("architectures/minimal.yaml")).unwrap();
    let mut parts = String::new();
    let mut ports = String::new();
    let names = ["logs", "metrics", "traces"];
    for ((d, floor), part) in TELEMETRY_STORES.iter().zip(floors).zip(names) {
        let c = d.contract;
        parts.push_str(&format!(
            "  {part}:\n    kind: {c}\n    in: shop\n    floor: {{{floor}}}\n"
        ));
        ports.push_str(&format!(
            "    - {{name: {part}, direction: out, kind: need, contract: {c}/1}}\n"
        ));
    }
    let text = base
        .replacen("    - 8080\n", &format!("    - 8080\n{ports}"), 1)
        .replacen("  data:\n", &format!("{parts}  data:\n"), 1);
    let path = scratch(name).join("architecture.yaml");
    std::fs::write(&path, text).unwrap();
    check(&[path.to_str().unwrap()])
}

#[test]
fn an_architecture_with_a_part_and_a_need_on_each_telemetry_store_passes_the_check() {
    let (code, reports) = with_telemetry_stores(
        "telemetry-stores",
        [
            "order: per_stream, delivery: at_least_once, durability: zone",
            "kinds: counter_gauge_histogram, durability: region",
            "completeness: per_trace, durability: instance",
        ],
    );
    assert_eq!(violations(&reports[0]), []);
    assert_eq!(reports[0]["valid"], true, "{:#}", reports[0]);
    assert_eq!(code, Some(0));
}

#[test]
fn a_telemetry_store_floor_outside_its_list_is_refused_by_name() {
    let (code, reports) = with_telemetry_stores(
        "telemetry-stores-floor",
        [
            "order: per_stream",
            "kinds: counter_gauge",
            "completeness: whole_trace",
        ],
    );
    let got = violations(&reports[0]);
    assert_eq!(code, Some(1));
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, "guarantee_value", "{got:?}");
    assert!(
        got[0].1.starts_with("parts.traces.floor.completeness:"),
        "{got:?}"
    );
}

#[test]
fn a_need_on_the_build_pool_with_a_fifo_floor_passes_and_one_outside_its_list_is_refused() {
    let base = std::fs::read_to_string(fx("architectures/minimal.yaml")).unwrap();
    let with = |floor: &str| {
        let needs = format!(
            "    needs:\n    - {{contract: build_pool, floor: {{queue_order: {floor}}}}}\n    - {{contract: source_repository, floor: {{ref_update: atomic_set, hooks: pre_receive, durability: region}}}}\n    - {{contract: change_review/1, floor: {{merge_gate: required_checks_passed}}}}\n    - {{contract: mirror, floor: {{batch: atomic_set, on_rejection: refused_never_forced}}}}\n    ports:\n"
        );
        let text = base.replacen("    ports:\n", &needs, 1);
        let path = scratch(&format!("build-pool-{floor}")).join("architecture.yaml");
        std::fs::write(&path, text).unwrap();
        check(&[path.to_str().unwrap()])
    };
    let (code, reports) = with("fifo");
    assert_eq!(violations(&reports[0]), []);
    assert_eq!(code, Some(0));
    let (code, reports) = with("lifo");
    let got = violations(&reports[0]);
    assert_eq!(code, Some(1));
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, "guarantee_value", "{got:?}");
    assert!(
        got[0]
            .1
            .starts_with("parts.api.needs[0].floor.queue_order:"),
        "{got:?}"
    );
}

#[test]
fn a_need_on_each_pack_contract_is_built_in() {
    let mut needs = String::new();
    for p in pack_documents() {
        let name = p.file_stem().unwrap().to_string_lossy().into_owned();
        needs.push_str(&format!("    - contract: {name}/1\n"));
        // A contract that declares formats is needed in one of them (`need_format`).
        let doc = super::yaml_file(&p);
        if let Some(first) = doc["guarantees"]["format"]
            .as_sequence()
            .and_then(|f| f.first())
        {
            needs.push_str(&format!("      format: {}\n", first.as_str().unwrap()));
        }
    }
    let text = std::fs::read_to_string(fx("architectures/minimal.yaml"))
        .unwrap()
        .replacen(
            "    ports:\n",
            &format!("    needs:\n{needs}    ports:\n"),
            1,
        );
    let path = scratch("contracts-every-pack").join("architecture.yaml");
    std::fs::write(&path, text).unwrap();
    let (code, reports) = check(&[path.to_str().unwrap()]);
    assert_eq!(violations(&reports[0]), []);
    assert_eq!(code, Some(0));
}

/// The package formats, one per registry: the values of the guarantee `format` of
/// `package_registry`, and the formats the development offerings of `cloud.services` serve.
const PACKAGE_FORMATS: [&str; 5] = ["go_module", "maven", "npm", "helm", "crate"];

/// The package registry of the `core` pack (docs/layers/contracts.md § Package registries).
const PACKAGE_REGISTRY: Declared = Declared {
    contract: "package_registry",
    operations: &[
        ("publish", &[], &["access_denied", "version_exists"]),
        (
            "fetch",
            &[],
            &[
                "access_denied",
                "version_unknown",
                "upstream_digest_changed",
            ],
        ),
        ("list_versions", &[], &["access_denied"]),
        ("resolve", &[], &["access_denied", "version_unresolved"]),
        ("withdraw", &[], &["access_denied", "version_unknown"]),
    ],
    guarantees: &[
        ("format", &PACKAGE_FORMATS),
        ("upstream", &["none", "mirror"]),
        DURABILITY,
    ],
    kpis: &[
        (
            "package_registry.fetch_latency_p99",
            "fetch",
            "latency_p99",
            "ms",
        ),
        (
            "package_registry.publish_latency_p99",
            "publish",
            "latency_p99",
            "ms",
        ),
        (
            "package_registry.digest_mismatches",
            "fetch",
            "count",
            "mismatches",
        ),
    ],
    summary_words: &[
        "one package format",
        "never revised",
        "digest recorded at publish",
        "withdrawn version",
        "exact version",
        "no longer resolved",
        "read",
        "publish",
        "admin",
        "default deny",
        "mirror",
        "upstream digest",
    ],
};

#[test]
fn the_package_registry_declares_its_operations_guarantees_and_kpis() {
    assert_declared("core", &[PACKAGE_REGISTRY]);
}

/// minimal.yaml whose service holds one need, written as the YAML of one `needs` entry.
fn with_need(name: &str, need: &str) -> (Option<i32>, Vec<Value>) {
    let text = std::fs::read_to_string(fx("architectures/minimal.yaml"))
        .unwrap()
        .replacen(
            "    ports:\n",
            &format!("    needs:\n    - {need}\n    ports:\n"),
            1,
        );
    let path = scratch(name).join("architecture.yaml");
    std::fs::write(&path, text).unwrap();
    check(&[path.to_str().unwrap()])
}

#[test]
fn a_need_on_the_package_registry_names_one_format_of_its_list() {
    for f in PACKAGE_FORMATS {
        let (code, reports) = with_need(
            &format!("package-format-{f}"),
            &format!("{{contract: package_registry, format: {f}}}"),
        );
        assert_eq!(violations(&reports[0]), [], "{f}");
        assert_eq!(code, Some(0), "{f}");
    }
    for (case, need, field, says) in [
        (
            "package-format-unknown",
            "{contract: package_registry/1, format: zip_archive}",
            "parts.api.needs[0].format",
            "zip_archive is no format of contract package_registry",
        ),
        (
            "package-format-missing",
            "{contract: package_registry}",
            "parts.api.needs[0]",
            "names no format",
        ),
        (
            "package-format-elsewhere",
            "{contract: queue, format: npm}",
            "parts.api.needs[0].format",
            "contract queue declares no format",
        ),
    ] {
        let (code, reports) = with_need(case, need);
        let got = violations(&reports[0]);
        assert_eq!(code, Some(1), "{case}");
        assert_eq!(got.len(), 1, "{case}: {got:?}");
        assert_eq!(got[0].0, "need_format", "{case}: {got:?}");
        assert!(
            got[0].1.starts_with(&format!("{field}: ")),
            "{case}: {got:?}"
        );
        assert!(got[0].1.contains(says), "{case}: {got:?}");
    }
}

/// The development offerings of `cloud.services`: each kind with the contract and the format it
/// serves (`OfferingKind`, attributes `contract` and `format`; none for a container registry).
const DEVELOPMENT_KINDS: [(&str, &str, Option<&str>); 6] = [
    ("go-proxy", "package_registry", Some("go_module")),
    ("maven-repository", "package_registry", Some("maven")),
    ("npm-registry", "package_registry", Some("npm")),
    ("helm-repository", "package_registry", Some("helm")),
    ("crate-registry", "package_registry", Some("crate")),
    ("container-registry", "container_registry", None),
];

#[test]
fn each_development_offering_kind_names_its_category_contract_and_format() {
    let doc = super::yaml_file(
        &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../blocks/8-services/services.yaml"),
    );
    let types = doc["types"].as_sequence().unwrap();
    let ty = |name: &str| {
        types
            .iter()
            .find(|t| t["name"].as_str() == Some(name))
            .unwrap_or_else(|| panic!("{name} is declared"))
    };
    let categories = strs(&ty("cloud.services.OfferingCategory")["variants"]);
    assert!(
        categories.contains(&"development".to_owned()),
        "{categories:?}"
    );
    let contracts = strs(&ty("cloud.services.OfferingContract")["variants"]);
    let formats = strs(&ty("cloud.services.PackageFormat")["variants"]);
    assert_eq!(formats, PACKAGE_FORMATS, "the formats of package_registry");
    let kind = ty("cloud.services.OfferingKind");
    let attrs: Vec<(String, String)> = kind["attributes"]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|a| {
            (
                a["name"].as_str().unwrap().to_owned(),
                a["type"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    for (name, ty) in [
        ("contract", "Optional<cloud.services.OfferingContract>"),
        ("format", "Optional<cloud.services.PackageFormat>"),
    ] {
        assert!(
            attrs.contains(&(name.to_owned(), ty.to_owned())),
            "OfferingKind declares the attribute {name}: {ty}: {attrs:?}"
        );
    }
    let variants = kind["variants"].as_sequence().unwrap();
    let mut development = Vec::new();
    for v in variants {
        let name = v["name"].as_str().unwrap();
        let a = &v["attributes"];
        if a["category"].as_str() == Some("development") {
            development.push(name.to_owned());
        }
        if let Some(c) = a["contract"].as_str() {
            assert!(contracts.contains(&c.to_owned()), "{name}: {c}");
            assert!(
                pack_documents().iter().any(|p| p.file_stem().unwrap() == c),
                "{name}: {c} is a contract of a pack"
            );
        }
    }
    let want: Vec<&str> = DEVELOPMENT_KINDS.iter().map(|(k, _, _)| *k).collect();
    assert_eq!(development, want, "the kinds of the category development");
    for (k, contract, format) in DEVELOPMENT_KINDS {
        let v = variants
            .iter()
            .find(|v| v["name"].as_str() == Some(k))
            .unwrap_or_else(|| panic!("{k} is a kind"));
        let a = &v["attributes"];
        assert_eq!(a["category"].as_str(), Some("development"), "{k}");
        assert_eq!(a["contract"].as_str(), Some(contract), "{k}");
        assert_eq!(a["format"].as_str(), format, "{k}");
    }
}

#[test]
fn the_hosted_contract_is_named_from_a_sibling_file_provided_and_needed() {
    let (code, reports) = check(&[&fx(HOSTED)]);
    assert_eq!(violations(&reports[0]), []);
    assert_eq!(code, Some(0));
    let (code, reports) = check(&[&fx("architectures/job_queue.contract.yaml")]);
    assert_eq!(code, Some(0));
    assert_eq!(reports[0]["contract"], "job_queue");
}

#[test]
fn generate_kubernetes_lists_a_need_resolved_to_its_providing_part_by_name() {
    let out = generate(&fx(HOSTED), "contracts-generate");
    let cov = coverage(&beside(&out));
    let need = entry(&cov, G, "parts.worker.needs[0]");
    assert_eq!(need["status"], "mapped");
    assert_eq!(need["to"], "parts.queue.provides[0]");
    assert!(
        need["note"]
            .as_str()
            .unwrap()
            .contains("part queue on port jobs"),
        "{need}"
    );
    let left = entry(&cov, G, "parts.worker.needs[1]");
    assert_eq!(left["status"], "mapped_with_loss");
    assert!(left["note"].as_str().unwrap().contains("unbound"), "{left}");
    assert_eq!(
        entry(&cov, G, "parts.queue.provides[0]")["status"],
        "mapped"
    );
}

#[test]
fn of_several_providers_the_linked_one_resolves_and_none_linked_leaves_the_binding() {
    let second = "  worker:\n";
    let provider = "  spare:\n    kind: service\n    in: ci\n    replicas: 1\n    image: registry.example/spare@sha256:6666666666666666666666666666666666666666666666666666666666666666\n    isolation: container\n    provides:\n    - contract: job_queue\n";
    let linked = hosted_variant(
        "contracts-two-linked",
        second,
        &format!("{provider}{second}"),
    );
    let cov = coverage(&beside(&generate(&linked, "contracts-two-linked-out")));
    assert_eq!(
        entry(&cov, G, "parts.worker.needs[0]")["to"],
        "parts.queue.provides[0]"
    );

    let text = std::fs::read_to_string(&linked)
        .unwrap()
        .replacen("- {from: worker, to: queue, carries: job_queue.SubmitJob, protocol: http, to_port: jobs}\n", "[]\n", 1)
        .replacen("links:\n[]", "links: []", 1);
    std::fs::write(&linked, text).unwrap();
    let cov = coverage(&beside(&generate(&linked, "contracts-two-unlinked-out")));
    let need = entry(&cov, G, "parts.worker.needs[0]");
    assert_eq!(need["status"], "mapped_with_loss", "{need}");
    assert!(
        need["note"]
            .as_str()
            .unwrap()
            .contains("provided by queue, spare"),
        "{need}"
    );
}

#[test]
fn a_floor_or_guarantee_outside_the_contract_is_refused_by_name() {
    for (case, from, to, rule, field) in [
        (
            "contracts-floor-value",
            "floor: {order: fifo}",
            "floor: {order: lifo}",
            "guarantee_value",
            "parts.worker.needs[0].floor.order",
        ),
        (
            "contracts-floor-unknown",
            "floor: {order: fifo}",
            "floor: {priority: high}",
            "guarantee_unknown",
            "parts.worker.needs[0].floor.priority",
        ),
        (
            "contracts-need-version",
            "    - contract: job_queue/1\n      floor",
            "    - contract: job_queue/3\n      floor",
            "contract_version",
            "parts.worker.needs[0].contract",
        ),
        (
            "contracts-named-version",
            "version: 1, from",
            "version: 2, from",
            "contract_version",
            "contracts[0].version",
        ),
        (
            "contracts-named-pack",
            "- {name: job_queue, version: 1, from: job_queue.contract.yaml}",
            "- {name: job_queue, version: 1, from: job_queue.contract.yaml}\n- {name: queue, from: job_queue.contract.yaml}",
            "contract_form",
            "contracts[1].name",
        ),
        (
            "contracts-provides-port",
            "      port: jobs",
            "      port: work",
            "unknown_value",
            "parts.queue.provides[0].port",
        ),
    ] {
        let path = hosted_variant(case, from, to);
        let (code, reports) = check(&[&path]);
        let got = violations(&reports[0]);
        assert_eq!(code, Some(1), "{case}");
        assert_eq!(got.len(), 1, "{case}: {got:?}");
        assert_eq!(got[0].0, rule, "{case}: {got:?}");
        assert!(got[0].1.starts_with(&format!("{field}:")), "{case}: {got:?}");
    }
}

#[test]
fn a_named_contract_is_read_relative_to_the_architecture_file() {
    let path = hosted_variant(
        "contracts-missing-document",
        "from: job_queue.contract.yaml",
        "from: absent.contract.yaml",
    );
    let (_, reports) = check(&[&path]);
    let got = violations(&reports[0]);
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, "contract_form");
    assert!(
        got[0]
            .1
            .starts_with("contracts[0].from: absent.contract.yaml cannot be read"),
        "{got:?}"
    );
    assert!(!got[0]
        .1
        .contains(Path::new(&path).parent().unwrap().to_str().unwrap()));
}

#[test]
fn a_contract_document_fault_is_named_with_its_field() {
    let (_, reports) = check(&[&fx("architectures/broken/contract_form.yaml")]);
    let fields: Vec<String> = violations(&reports[0])
        .into_iter()
        .map(|(_, m)| {
            m.split(": ")
                .nth(2)
                .unwrap_or_else(|| panic!("{m}"))
                .to_owned()
        })
        .collect();
    assert_eq!(fields, ["owner", "guarantees.order", "kpis[0].event"]);
}

#[test]
fn the_ess_runtime_contract_states_its_probe_paths_which_need_no_caller() {
    let text = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../contracts/core/ess_runtime.yaml"),
    )
    .unwrap();
    let doc: serde_norway::Value = serde_norway::from_str(&text).unwrap();
    let probes = doc["probes"].as_mapping().expect("probes");
    let mut keys: Vec<&str> = probes.keys().map(|k| k.as_str().unwrap()).collect();
    keys.sort();
    assert_eq!(keys, ["alive", "ready"]);
    for (k, v) in probes {
        let p = v.as_str().unwrap();
        assert!(p.starts_with('/') && !p.contains(' '), "{k:?}: {p}");
    }
    assert!(doc["summary"]
        .as_str()
        .unwrap()
        .contains("without a caller"));
}

#[test]
fn a_probe_of_a_contract_document_is_a_check_name_and_an_absolute_path() {
    let dir = scratch("contract-probes");
    let base = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../contracts/core/ess_runtime.yaml"),
    )
    .unwrap();
    for (name, probes, want) in [
        (
            "good",
            "probes: {alive: /livez, ready: /readyz, startup: /startz}",
            None,
        ),
        (
            "relative",
            "probes: {alive: livez, ready: /readyz}",
            Some("probes.alive"),
        ),
        (
            "unknown",
            "probes: {alive: /livez, healthy: /h}",
            Some("probes.healthy"),
        ),
        ("not-a-map", "probes: [/livez]", Some("probes")),
    ] {
        let body: String = base
            .lines()
            .filter(|l| !l.starts_with("probes:"))
            .map(|l| format!("{l}\n"))
            .collect();
        let path = dir.join(format!("{name}.yaml"));
        std::fs::write(&path, format!("{body}{probes}\n")).unwrap();
        let (code, reports) = check(&[path.to_str().unwrap()]);
        let got = violations(&reports[0]);
        match want {
            None => {
                assert_eq!(got, [], "{name}");
                assert_eq!(code, Some(0), "{name}");
            }
            Some(field) => {
                assert_eq!(got.len(), 1, "{name}: {got:?}");
                assert_eq!(got[0].0, "contract_form", "{name}");
                assert!(got[0].1.contains(&format!("{field}: ")), "{name}: {got:?}");
                assert_eq!(code, Some(1), "{name}");
            }
        }
    }
}

#[test]
fn the_ess_runtime_contract_states_the_trusted_caller_protocol() {
    let text = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../contracts/core/ess_runtime.yaml"),
    )
    .unwrap();
    let doc: serde_norway::Value = serde_norway::from_str(&text).unwrap();
    let t = &doc["trusted_caller"];
    assert!(t.is_mapping(), "trusted_caller: {t:?}");
    let names = |v: &serde_norway::Value| -> Vec<String> {
        v.as_sequence()
            .unwrap_or_else(|| panic!("{v:?}"))
            .iter()
            .map(|x| x.as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(names(&t["caller"]["required"]), ["actor"]);
    assert_eq!(names(&t["caller"]["optional"]), ["caller"]);
    let form = t["caller"]["form"].as_str().unwrap();
    for want in [
        "one JSON object",
        "UTF-8",
        "qualified actor the system declares",
        "attribute",
        "declared type",
        "no other member",
        "twice at any depth",
        "pool.Operator",
    ] {
        assert!(form.contains(want), "caller.form lacks {want:?}: {form}");
    }
    // The example in the form is one JSON object of the form it states.
    let example = &form[form.find('{').unwrap()..=form.rfind('}').unwrap()];
    let example: serde_json::Value = serde_json::from_str(example).unwrap();
    let mut keys: Vec<&String> = example.as_object().unwrap().keys().collect();
    keys.sort();
    assert_eq!(keys, ["actor", "caller"]);
    assert!(t["secret"].as_str().unwrap().contains("shared secret"));
    assert_eq!(t["refusal"]["status"].as_u64(), Some(403));
    assert!(t["refusal"]["summary"]
        .as_str()
        .unwrap()
        .contains("writes nothing"));
    let proxy = t["proxy"].as_str().unwrap();
    assert!(
        proxy.contains("strips both headers") && proxy.contains("client request"),
        "{proxy}"
    );
}

/// A contract document's text with the top-level block `key` (its line and the indented lines
/// under it) removed.
fn without_block(text: &str, key: &str) -> String {
    let mut out = String::new();
    let mut skip = false;
    for l in text.lines() {
        if l.starts_with(&format!("{key}:")) {
            skip = true;
            continue;
        }
        if skip && l.starts_with(' ') {
            continue;
        }
        skip = false;
        out.push_str(l);
        out.push('\n');
    }
    out
}

#[test]
fn a_trusted_caller_of_a_contract_document_has_its_form() {
    let dir = scratch("contract-trusted-caller");
    let base = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../contracts/core/ess_runtime.yaml"),
    )
    .unwrap();
    let body = without_block(&base, "trusted_caller");
    assert!(!body.contains("trusted_caller"), "{body}");
    let good = "trusted_caller: {caller: {required: [actor], optional: [caller], form: one JSON object}, secret: the shared secret, refusal: {status: 403, summary: refused and writes nothing}, proxy: strips both headers}";
    for (name, field, want) in [
        ("good", good.to_owned(), None),
        (
            "no-required",
            good.replace("required: [actor], ", ""),
            Some("trusted_caller.caller.required"),
        ),
        (
            "required-not-a-list",
            good.replace("required: [actor]", "required: actor"),
            Some("trusted_caller.caller.required"),
        ),
        (
            "member-twice",
            good.replace("optional: [caller]", "optional: [actor]"),
            Some("trusted_caller.caller.optional"),
        ),
        (
            "unknown-field",
            good.replace("proxy:", "header: X-Made-Up, proxy:"),
            Some("trusted_caller.header"),
        ),
        (
            "no-secret",
            good.replace("secret: the shared secret, ", ""),
            Some("trusted_caller.secret"),
        ),
        (
            "status-not-a-refusal",
            good.replace("status: 403", "status: 200"),
            Some("trusted_caller.refusal.status"),
        ),
        (
            "not-a-map",
            "trusted_caller: [actor, caller]".to_owned(),
            Some("trusted_caller"),
        ),
    ] {
        let path = dir.join(format!("{name}.yaml"));
        std::fs::write(&path, format!("{body}{field}\n")).unwrap();
        let (code, reports) = check(&[path.to_str().unwrap()]);
        let got = violations(&reports[0]);
        match want {
            None => {
                assert_eq!(got, [], "{name}");
                assert_eq!(code, Some(0), "{name}");
            }
            Some(field) => {
                assert_eq!(got.len(), 1, "{name}: {got:?}");
                assert_eq!(got[0].0, "contract_form", "{name}");
                assert!(got[0].1.contains(&format!("{field}: ")), "{name}: {got:?}");
                assert_eq!(code, Some(1), "{name}");
            }
        }
    }
    // Without the field the document passes: it is optional.
    let path = dir.join("absent.yaml");
    std::fs::write(&path, &body).unwrap();
    let (code, reports) = check(&[path.to_str().unwrap()]);
    assert_eq!(violations(&reports[0]), []);
    assert_eq!(code, Some(0));
}

#[test]
fn the_ess_runtime_contract_states_event_delivery() {
    let text = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../contracts/core/ess_runtime.yaml"),
    )
    .unwrap();
    let doc: serde_norway::Value = serde_norway::from_str(&text).unwrap();
    let e = &doc["events"];
    assert!(e.is_mapping(), "events: {e:?}");
    let members: Vec<&str> = e["body"]["members"]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|x| x.as_str().unwrap())
        .collect();
    assert_eq!(
        members,
        ["format", "event", "component", "log", "position", "fields"]
    );
    let form = e["body"]["form"].as_str().unwrap();
    let example = &form[form.find('{').unwrap()..=form.rfind('}').unwrap()];
    let example: serde_json::Value = serde_json::from_str(example).unwrap();
    let mut keys: Vec<&String> = example.as_object().unwrap().keys().collect();
    keys.sort();
    let mut want = members.clone();
    want.sort_unstable();
    assert_eq!(keys, want, "the example is one object of the members");
    for (field, wants) in [
        (
            "request",
            &["POST", "one event per request", "loopback"][..],
        ),
        ("success", &["2xx", "not read"][..]),
        (
            "retry",
            &[
                "timeout",
                "failed connection",
                "without end",
                "commit order per component",
                "not held back",
            ][..],
        ),
        (
            "delivery",
            &["at least once", "component", "log", "position"][..],
        ),
        ("state", &["durable"][..]),
        (
            "consumers",
            &[
                "each consumer",
                "on its own",
                "commit order per component",
                "its own retry",
                "its own position",
                "holds back only its own delivery",
                "at least once per consumer",
            ][..],
        ),
    ] {
        let t = e[field]
            .as_str()
            .unwrap_or_else(|| panic!("events.{field}"));
        for w in wants {
            assert!(
                t.to_lowercase().contains(&w.to_lowercase()),
                "events.{field} lacks {w:?}: {t}"
            );
        }
    }
}

#[test]
fn an_events_field_of_a_contract_document_has_its_form() {
    let dir = scratch("contract-events");
    let base = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../contracts/core/ess_runtime.yaml"),
    )
    .unwrap();
    let body = without_block(&base, "events");
    assert!(!body.contains("\nevents:"), "{body}");
    let good = "events: {request: one POST per event, body: {members: [format, event], form: one JSON object}, success: any 2xx, retry: without end, delivery: at least once, state: durable}";
    for (name, field, want) in [
        ("good", good.to_owned(), None),
        (
            "no-members",
            good.replace("members: [format, event], ", ""),
            Some("events.body.members"),
        ),
        (
            "empty-members",
            good.replace("[format, event]", "[]"),
            Some("events.body.members"),
        ),
        (
            "member-twice",
            good.replace("[format, event]", "[format, format]"),
            Some("events.body.members"),
        ),
        (
            "no-retry",
            good.replace("retry: without end, ", ""),
            Some("events.retry"),
        ),
        (
            "no-state",
            good.replace(", state: durable", ""),
            Some("events.state"),
        ),
        (
            "unknown-field",
            good.replace("success:", "header: X-Made-Up, success:"),
            Some("events.header"),
        ),
        (
            "consumers",
            good.replace(
                "state: durable",
                "state: durable, consumers: each on its own",
            ),
            None,
        ),
        (
            "consumers-no-sentence",
            good.replace("state: durable", "state: durable, consumers: [a, b]"),
            Some("events.consumers"),
        ),
        (
            "not-a-map",
            "events: [format, event]".to_owned(),
            Some("events"),
        ),
    ] {
        let path = dir.join(format!("{name}.yaml"));
        std::fs::write(&path, format!("{body}{field}\n")).unwrap();
        let (code, reports) = check(&[path.to_str().unwrap()]);
        let got = violations(&reports[0]);
        match want {
            None => {
                assert_eq!(got, [], "{name}");
                assert_eq!(code, Some(0), "{name}");
            }
            Some(field) => {
                assert_eq!(got.len(), 1, "{name}: {got:?}");
                assert_eq!(got[0].0, "contract_form", "{name}");
                assert!(got[0].1.contains(&format!("{field}: ")), "{name}: {got:?}");
                assert_eq!(code, Some(1), "{name}");
            }
        }
    }
    // Without the field the document passes: it is optional.
    let path = dir.join("absent.yaml");
    std::fs::write(&path, &body).unwrap();
    let (code, reports) = check(&[path.to_str().unwrap()]);
    assert_eq!(violations(&reports[0]), []);
    assert_eq!(code, Some(0));
}

#[test]
fn the_ess_runtime_contract_states_durable_state() {
    let text = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../contracts/core/ess_runtime.yaml"),
    )
    .unwrap();
    let doc: serde_norway::Value = serde_norway::from_str(&text).unwrap();
    let st = &doc["state"];
    assert!(st.is_mapping(), "state: {st:?}");
    for (field, wants) in [
        (
            "directory",
            &["state directory", "every component", "durable storage"][..],
        ),
        (
            "one_runtime",
            &["one runtime", "second runtime", "refuse"][..],
        ),
        (
            "components",
            &["which components", "configuration", "system", "runtime"][..],
        ),
    ] {
        let t = st[field]
            .as_str()
            .unwrap_or_else(|| panic!("state.{field}"));
        for w in wants {
            assert!(
                t.to_lowercase().contains(&w.to_lowercase()),
                "state.{field} lacks {w:?}: {t}"
            );
        }
    }
}

#[test]
fn a_state_field_of_a_contract_document_has_its_form() {
    let dir = scratch("contract-state");
    let base = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../contracts/core/ess_runtime.yaml"),
    )
    .unwrap();
    let body = without_block(&base, "state");
    assert!(!body.contains("\nstate:"), "{body}");
    let good = "state: {directory: the state lives in the directory, one_runtime: one runtime per directory, components: the system's configuration}";
    for (name, field, want) in [
        ("good", good.to_owned(), None),
        (
            "no-directory",
            good.replace("directory: the state lives in the directory, ", ""),
            Some("state.directory"),
        ),
        (
            "no-one-runtime",
            good.replace("one_runtime: one runtime per directory, ", ""),
            Some("state.one_runtime"),
        ),
        (
            "empty-components",
            good.replace("the system's configuration", "''"),
            Some("state.components"),
        ),
        (
            "unknown-field",
            good.replace("components:", "path: /made/up, components:"),
            Some("state.path"),
        ),
        ("not-a-map", "state: [directory]".to_owned(), Some("state")),
    ] {
        let path = dir.join(format!("{name}.yaml"));
        std::fs::write(&path, format!("{body}{field}\n")).unwrap();
        let (code, reports) = check(&[path.to_str().unwrap()]);
        let got = violations(&reports[0]);
        match want {
            None => {
                assert_eq!(got, [], "{name}");
                assert_eq!(code, Some(0), "{name}");
            }
            Some(field) => {
                assert_eq!(got.len(), 1, "{name}: {got:?}");
                assert_eq!(got[0].0, "contract_form", "{name}");
                assert!(got[0].1.contains(&format!("{field}: ")), "{name}: {got:?}");
                assert_eq!(code, Some(1), "{name}");
            }
        }
    }
    // Without the field the document passes: it is optional.
    let path = dir.join("absent.yaml");
    std::fs::write(&path, &body).unwrap();
    let (code, reports) = check(&[path.to_str().unwrap()]);
    assert_eq!(violations(&reports[0]), []);
    assert_eq!(code, Some(0));
}

/// minimal.yaml with `edit(text)` applied, in a scratch directory, checked: the exit code and the
/// one report.
fn with_minimal(name: &str, edit: impl Fn(&str) -> String) -> (Option<i32>, Value) {
    let base = std::fs::read_to_string(fx("architectures/minimal.yaml")).unwrap();
    let text = edit(&base);
    assert_ne!(text, base, "{name}: the edit changed nothing");
    let path = scratch(name).join("architecture.yaml");
    std::fs::write(&path, text).unwrap();
    let (code, mut reports) = check(&[path.to_str().unwrap()]);
    (code, reports.remove(0))
}

/// minimal.yaml with the need part `cache` (its fields, each line indented four spaces) and, when
/// `carries` is given, a link from the service to it carrying that operation.
fn with_need_part(name: &str, fields: &str, carries: Option<&str>) -> (Option<i32>, Value) {
    with_minimal(name, |base| {
        let text = base.replacen(
            "  data:\n",
            &format!("  cache:\n    in: shop\n{fields}  data:\n"),
            1,
        );
        match carries {
            Some(op) => text.replacen(
                "border:\n",
                &format!("- {{from: api, to: cache, carries: {op}}}\nborder:\n"),
                1,
            ),
            None => text,
        }
    })
}

/// The guarantees a floor is set on across contracts, each with its values weakest first
/// (`docs/layers.md` § Contract needs).
const FLOOR_ORDERS: [(&str, &[&str]); 5] = [
    ("durability", &["none", "instance", "zone", "region"]),
    (
        "subscription_durability",
        &["none", "instance", "zone", "region"],
    ),
    ("consistency", &["eventual", "strong"]),
    ("delivery", &["at_most_once", "at_least_once"]),
    ("order", &["none", "per_key", "total"]),
];

#[test]
fn every_pack_contract_lists_the_values_of_a_shared_guarantee_weakest_first() {
    let mut seen = 0;
    for p in pack_documents() {
        let doc: serde_norway::Value =
            serde_norway::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
        for (setting, order) in FLOOR_ORDERS {
            let Some(values) = doc.get("guarantees").and_then(|g| g.get(setting)) else {
                continue;
            };
            let ranks: Vec<usize> = strs(values)
                .iter()
                .filter_map(|v| order.iter().position(|o| *o == v.as_str()))
                .collect();
            assert!(!ranks.is_empty(), "{}: {setting}: {values:?}", p.display());
            assert!(
                ranks.windows(2).all(|w| w[0] < w[1]),
                "{}: {setting}: {values:?}, weakest first is {order:?}",
                p.display()
            );
            seen += 1;
        }
    }
    assert!(seen >= 20, "{seen} shared guarantees read");
}

/// The form of a need part (`docs/layers.md` § Contract needs): every block of the format that is
/// a contract is a pack contract, and a part of it carries `engines` and `floor`.
#[test]
fn every_contract_block_of_the_format_is_a_pack_contract_whose_part_carries_engines_and_floor() {
    let format: Value = serde_json::from_slice(
        &std::fs::read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("format/format.json"))
            .unwrap(),
    )
    .unwrap();
    let packs: Vec<String> = pack_documents()
        .iter()
        .map(|p| p.file_stem().unwrap().to_string_lossy().into_owned())
        .collect();
    let mut seen = 0;
    for (b, block) in format["blocks"].as_object().unwrap() {
        let note = block["note"].as_str().unwrap_or_default();
        if !note.starts_with("contract of layer 1") {
            continue;
        }
        assert!(
            packs.contains(b),
            "{b}: a contract block with no pack document"
        );
        for field in ["engines", "floor"] {
            assert!(
                block["fields"].get(field).is_some(),
                "{b}: a need part carries {field}: {block}"
            );
        }
        seen += 1;
    }
    assert!(seen >= 15, "{seen} contract blocks");
}

#[test]
fn a_need_on_the_key_value_store_with_a_refused_engine_and_a_floor_linked_to_a_service_passes() {
    let (code, report) = with_need_part(
        "key-value-need",
        "    kind: key_value_store\n    engines:\n      refused: [engine-b]\n    floor:\n      durability: zone\n",
        Some("key_value_store.put"),
    );
    assert_eq!(violations(&report), [], "{report:#}");
    assert_eq!(report["valid"], true, "{report:#}");
    assert_eq!(code, Some(0));
}

#[test]
fn each_fault_of_a_contract_need_is_refused_by_its_own_rule_naming_the_part_and_the_item() {
    let part = |fields: &'static str, carries: Option<&'static str>| {
        move |name: &str| with_need_part(name, fields, carries)
    };
    let need = |entry: &'static str| {
        move |name: &str| {
            with_minimal(name, |base| {
                base.replacen(
                    "    ports:\n",
                    &format!("    needs:\n    - {entry}\n    ports:\n"),
                    1,
                )
            })
        }
    };
    type Case<'a> = (
        &'a str,
        Box<dyn Fn(&str) -> (Option<i32>, Value)>,
        &'a str,
        &'a str,
        &'a str,
        &'a str,
    );
    // (case, architecture, rule, part, path, offending item named in the message)
    let cases: Vec<Case> = vec![
        (
            "floor-guarantee-undeclared",
            Box::new(part(
                "    kind: queue\n    floor:\n      recall: high\n",
                Some("queue.enqueue"),
            )),
            "guarantee_unknown",
            "cache",
            "parts.cache.floor.recall",
            "recall",
        ),
        (
            "floor-value-outside",
            Box::new(part(
                "    kind: key_value_store\n    floor:\n      durability: planet\n",
                Some("key_value_store.put"),
            )),
            "guarantee_value",
            "cache",
            "parts.cache.floor.durability",
            "planet",
        ),
        (
            "engine-required-and-refused",
            Box::new(part(
                "    kind: key_value_store\n    engines:\n      required: [engine-a]\n      refused: [engine-b, engine-a]\n",
                Some("key_value_store.put"),
            )),
            "need_engine_conflict",
            "cache",
            "parts.cache.engines.refused[1]",
            "engine-a",
        ),
        (
            "entry-engine-required-and-refused",
            Box::new(need(
                "{contract: key_value_store, engines: {required: [engine-c], refused: [engine-c]}}",
            )),
            "need_engine_conflict",
            "api",
            "parts.api.needs[0].engines.refused[0]",
            "engine-c",
        ),
        (
            "entry-floor-value-outside",
            Box::new(need("{contract: queue, floor: {delivery: exactly_once}}")),
            "guarantee_value",
            "api",
            "parts.api.needs[0].floor.delivery",
            "exactly_once",
        ),
        (
            "entry-contract-missing",
            Box::new(need("{contract: no_such_store}")),
            "unknown_contract",
            "api",
            "parts.api.needs[0].contract",
            "no_such_store",
        ),
        (
            "part-contract-missing",
            Box::new(part(
                "    kind: no_such_store\n    floor:\n      durability: zone\n",
                None,
            )),
            "unknown_block",
            "cache",
            "parts.cache.kind",
            "no_such_store",
        ),
    ];
    for (case, arch, rule, part, path, item) in cases {
        let (code, report) = arch(case);
        let got = report["violations"].as_array().unwrap();
        assert_eq!(got.len(), 1, "{case}: {report:#}");
        let v = &got[0];
        assert_eq!(v["rule"], rule, "{case}: {v:#}");
        assert_eq!(v["subject"], part, "{case}: {v:#}");
        let message = v["message"].as_str().unwrap();
        assert!(
            message.starts_with(&format!("{path}: ")),
            "{case}: {message}"
        );
        assert!(message.contains(item), "{case}: {message}");
        assert_eq!(report["valid"], false, "{case}");
        assert_eq!(code, Some(1), "{case}");
    }
}

#[test]
fn an_engine_both_required_and_refused_is_refused_once_per_engine_on_a_need_port_too() {
    let (code, report) = with_minimal("port-engine-conflict", |base| {
        base.replacen(
            "    - 8080\n",
            "    - 8080\n    - {name: cache, direction: out, kind: need, contract: key_value_store/1, engines: {required: [engine-a, engine-b], refused: [engine-b, engine-a]}}\n",
            1,
        )
    });
    let got = violations(&report);
    assert_eq!(got.len(), 2, "{got:?}");
    for ((rule, message), (at, engine)) in got.iter().zip([
        ("parts.api.ports[1].engines.refused[0]", "engine-b"),
        ("parts.api.ports[1].engines.refused[1]", "engine-a"),
    ]) {
        assert_eq!(rule, "need_engine_conflict", "{message}");
        assert!(
            message.starts_with(&format!("{at}: {engine} ")),
            "{message}"
        );
    }
    assert_eq!(code, Some(1));
}

#[test]
fn the_reserved_remote_form_is_refused_by_name_and_counts_as_named() {
    let (_, reports) = check(&[&fx("architectures/broken/contract_remote_unsupported.yaml")]);
    let got = violations(&reports[0]);
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, "contract_remote_unsupported");
}
