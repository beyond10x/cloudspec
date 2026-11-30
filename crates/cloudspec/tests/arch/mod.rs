//! The architecture check (`cloudspec check [--json]`): every architecture under
//! `architectures/` and every translator output is valid, each
//! `architectures/broken/<rule>.yaml` is refused for its rule alone and every rule has one (a rule
//! of the load profile by `architectures/broken/<rule>.load.yaml`, checked with
//! `architectures/journeys.yaml`), a load profile beside an architecture checks valid with it, no
//! hand-written architecture is left under `fixtures/cloudspec/`, a file that is not YAML gives
//! an error object, and `generate`, `render` and `translate` refuse an architecture the check
//! refuses.

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::kpis::MEASURED;
use super::{
    architectures, cloudspec, coverage, entry, fixtures, fx, scratch, variant_of, yaml_file, T,
};

pub(crate) const RULES: [&str; 116] = [
    "activation_form",
    "agent_digest_missing",
    "beside_target",
    "binding_address_form",
    "binding_unknown_part",
    "border_without_part",
    "certificate_missing",
    "check_form",
    "container_cycle",
    "contract_clone_missing",
    "contract_domain_missing",
    "contract_form",
    "contract_not_accepted",
    "contract_operation_missing",
    "contract_remote_unsupported",
    "contract_revision_missing",
    "contract_version",
    "data_protocol",
    "deployer_path_without_deployer",
    "device_count_invalid",
    "device_kind_unknown",
    "endpoint_host_form",
    "endpoint_host_path_twice",
    "ess_configuration_form",
    "ess_configuration_name_twice",
    "ess_configuration_secret",
    "ess_configuration_type",
    "ess_configuration_value",
    "ess_package_form",
    "ess_package_path_form",
    "ess_package_ref_form",
    "ess_runtime_need_missing",
    "format_retired",
    "frontend_use_not_public",
    "group_via_contract",
    "group_via_unknown",
    "guarantee_unknown",
    "guarantee_value",
    "host_path_relative",
    "image_digest_missing",
    "instance_without_per",
    "journey_broken",
    "kpi_binding_form",
    "kpi_unit_mismatch",
    "kpi_unknown",
    "link_declared_twice",
    "load_form",
    "load_rate_not_positive",
    "load_unknown_field",
    "load_unknown_journey",
    "load_unknown_part",
    "measured_form",
    "metric_from_unknown",
    "metric_measure_unknown",
    "need_engine_conflict",
    "need_format",
    "node_address_without_host_network",
    "node_apart_unmet",
    "node_arch_unmet",
    "node_pool_form",
    "node_pool_outside_scope",
    "node_taint_unmet",
    "package_digest_missing",
    "parity_form",
    "part_block_removed",
    "part_name_form",
    "placement_form",
    "port_kind_direction",
    "port_name_duplicate",
    "port_published_twice",
    "port_transport_named",
    "program_command_empty",
    "program_environment_name",
    "program_file_relative",
    "program_given_twice",
    "program_part_kind",
    "public_channel_off_edge",
    "reach_pods_form",
    "route_upstream_unknown",
    "run_as_missing",
    "runtime_digest_missing",
    "scale_signal_unknown",
    "scratch_path_form",
    "scratch_path_overlaps",
    "scratch_path_twice",
    "secret_file_path_not_admitted",
    "secret_file_path_twice",
    "secret_file_relative",
    "secret_key_form",
    "secret_name_form",
    "service_form",
    "session_block_mismatch",
    "session_block_not_session_port",
    "session_block_unknown",
    "session_control_unknown",
    "session_without_channel",
    "single_point_of_failure",
    "socket_cross_scope",
    "spread_single_instance",
    "telemetry_route_kind",
    "telemetry_route_unknown",
    "tier_direction",
    "tier_missing",
    "tier_reach",
    "tier_skip",
    "trace_sampling_missing",
    "unknown_block",
    "unknown_container",
    "unknown_contract",
    "unknown_field",
    "unknown_link_parts",
    "unknown_node_pool",
    "unknown_parity_scope",
    "unknown_protocol",
    "unknown_value",
    "use_unresolved",
];

/// The YAML files under a directory, recursively, sorted.
fn yaml_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            yaml_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "yaml") {
            out.push(p);
        }
    }
}

/// `cloudspec check --json` on the files: the exit code and the array it prints.
fn check(files: &[String]) -> (Option<i32>, Vec<Value>) {
    check_with(&[], files)
}

/// Whether a key of `kpis` is a measured KPI, not the count of a rule.
fn measured(k: &str) -> bool {
    MEASURED.iter().any(|(id, _)| *id == k)
}

/// The rules whose findings are warnings: a refusal only with `--strict`.
const WARNINGS: [&str; 3] = [
    "node_apart_unmet",
    "single_point_of_failure",
    "tier_missing",
];

/// The rules that read a binding (`--binding`), sorted: their broken architecture is valid
/// without it and refused with `broken/<rule>.binding.yaml`.
const BINDING_RULES: [&str; 10] = [
    "binding_address_form",
    "binding_unknown_part",
    "certificate_missing",
    "program_command_empty",
    "program_environment_name",
    "program_file_relative",
    "program_given_twice",
    "program_part_kind",
    "runtime_digest_missing",
    "session_without_channel",
];

/// The rules that read a clone (`--repositories`): their broken architecture is checked with the
/// repositories `remote::repositories` builds from `fixtures/repositories/`.
const REPOSITORY_RULES: [&str; 2] = ["contract_clone_missing", "contract_revision_missing"];

/// `cloudspec check --json` with the given flags on the files.
fn check_with(flags: &[&str], files: &[String]) -> (Option<i32>, Vec<Value>) {
    let mut args = vec!["check", "--json"];
    args.extend_from_slice(flags);
    args.extend(files.iter().map(String::as_str));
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

fn rules_of(r: &Value) -> Vec<&str> {
    r["violations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["rule"].as_str().unwrap())
        .collect()
}

/// The rules no file under `architectures/broken/` is refused for, each with where its refusal
/// is proven instead. Empty: every rule has its broken architecture.
const COVERED_ELSEWHERE: [(&str, &str); 0] = [];

/// The files directly in a directory (no subdirectory), sorted.
fn files_in(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_file())
        .collect();
    out.sort();
    out
}

fn name_of(p: &Path) -> String {
    p.file_name().unwrap().to_string_lossy().into_owned()
}

/// The suffixes of the files that lie beside an architecture and are none (`docs/layers.md`
/// § Layout): a binding, a contract document, a load profile.
const BESIDE_SUFFIXES: [&str; 3] = [".binding.yaml", ".contract.yaml", ".load.yaml"];

/// A file name of an architecture: `.yaml` without a suffix of [`BESIDE_SUFFIXES`].
pub(super) fn is_architecture(name: &str) -> bool {
    name.ends_with(".yaml") && !BESIDE_SUFFIXES.iter().any(|s| name.ends_with(s))
}

/// The architecture every broken load profile is checked with: it declares journeys.
const LOAD_BASE: &str = "architectures/journeys.yaml";

/// Every `contracts[].from` of the architectures in `dir`, resolved against `dir`.
fn contracts_named(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for p in files_in(dir) {
        if !is_architecture(&name_of(&p)) {
            continue;
        }
        let doc = yaml_file(&p);
        for c in doc["contracts"].as_sequence().into_iter().flatten() {
            if let Some(from) = c["from"].as_str() {
                out.push(std::fs::canonicalize(dir.join(from)).unwrap_or(dir.join(from)));
            }
        }
    }
    out
}

#[test]
fn every_architecture_in_the_architectures_directory_is_valid() {
    let dir = architectures();
    let all = files_in(&dir);
    let mut files = Vec::new();
    let mut profiles = Vec::new();
    let mut bindings = Vec::new();
    let named: Vec<PathBuf> = contracts_named(&dir)
        .into_iter()
        .chain(contracts_named(&dir.join("broken")))
        .collect();
    for p in &all {
        let name = name_of(p);
        assert!(
            name.ends_with(".yaml"),
            "{name}: only YAML in architectures/"
        );
        if let Some(stem) = name.strip_suffix(".binding.yaml") {
            assert!(
                dir.join(format!("{stem}.yaml")).is_file(),
                "{name}: a binding lies beside its architecture {stem}.yaml"
            );
            bindings.push((
                p.to_string_lossy().into_owned(),
                dir.join(format!("{stem}.yaml"))
                    .to_string_lossy()
                    .into_owned(),
            ));
        } else if let Some(stem) = name.strip_suffix(".load.yaml") {
            let arch = dir.join(format!("{stem}.yaml"));
            assert!(
                arch.is_file(),
                "{name}: a load profile lies beside its architecture {stem}.yaml"
            );
            let doc = yaml_file(p);
            assert_eq!(doc["format"].as_str(), Some("cloudspec-load/1"), "{name}");
            profiles.push((
                p.to_string_lossy().into_owned(),
                arch.to_string_lossy().into_owned(),
            ));
        } else if name.ends_with(".contract.yaml") {
            let doc = yaml_file(p);
            assert_eq!(
                doc["format"].as_str(),
                Some("cloudspec-contract/1"),
                "{name}"
            );
            let canon = std::fs::canonicalize(p).unwrap();
            assert!(
                named.contains(&canon),
                "{name}: a contract document beside the architectures is named by one of them"
            );
        } else {
            let doc = yaml_file(p);
            assert_eq!(
                doc["format"].as_str(),
                Some("cloudspec-architecture/2"),
                "{name}"
            );
            assert!(doc["source"].is_null(), "{name}: hand-written, no source");
            files.push(p.to_string_lossy().into_owned());
        }
    }
    assert!(files.len() >= 8, "{files:?}");
    let (code, reports) = check(&files);
    for r in &reports {
        assert_eq!(r["valid"], true, "{r:#}");
        assert_eq!(r["violations"].as_array().unwrap().len(), 0, "{r:#}");
    }
    assert_eq!(code, Some(0));
    assert_eq!(reports.len(), files.len());
    assert!(
        !profiles.is_empty(),
        "a load profile beside an architecture"
    );
    for (profile, arch) in &profiles {
        let (code, reports) = check_with(&["--load", profile], std::slice::from_ref(arch));
        let r = &reports[0];
        assert_eq!(r["valid"], true, "{profile}: {r:#}");
        assert_eq!(r["load"], profile.as_str(), "{r:#}");
        assert_eq!(r["violations"].as_array().unwrap().len(), 0, "{r:#}");
        assert_eq!(code, Some(0), "{profile}");
    }
    assert!(!bindings.is_empty(), "a binding beside an architecture");
    for (binding, arch) in &bindings {
        let (code, reports) = check_with(&["--binding", binding], std::slice::from_ref(arch));
        let r = &reports[0];
        assert_eq!(r["valid"], true, "{binding}: {r:#}");
        assert_eq!(r["binding"], binding.as_str(), "{r:#}");
        assert_eq!(code, Some(0), "{binding}");
    }
}

#[test]
fn no_hand_written_architecture_lies_under_fixtures_cloudspec() {
    let root = fixtures().join("cloudspec");
    assert!(
        !root.join("broken").exists(),
        "broken architectures live in architectures/broken/"
    );
    let mut paths = Vec::new();
    yaml_files(&root, &mut paths);
    let mut outputs = 0;
    for p in &paths {
        let rel = p
            .strip_prefix(&root)
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let doc = yaml_file(p);
        if doc["format"].as_str() != Some("cloudspec-architecture/2") {
            assert!(
                rel.ends_with(".binding.yaml") && !rel.contains('/'),
                "{rel}: fixtures/cloudspec/ holds translator outputs and the bindings of bundles"
            );
            continue;
        }
        // A translator output: `translate` wrote it with its coverage beside it, and both name
        // the digest of the bundle it came from.
        let digest = doc["source"]["digest"].as_str();
        let stem = p.file_stem().unwrap().to_string_lossy();
        let cov_path = p.with_file_name(format!("{stem}.coverage.json"));
        let generated = digest.is_some()
            && cov_path.is_file()
            && coverage(&cov_path)["steps"][0]["step"]
                .as_str()
                .is_some_and(|s| s.starts_with("translate "))
            && coverage(&cov_path)["steps"][0]["source"]["digest"].as_str() == digest;
        assert!(
            generated,
            "fixtures/cloudspec/{rel} is a hand-written architecture: it goes to \
             architectures/<name>.yaml (docs/layers.md § Layout)"
        );
        outputs += 1;
    }
    assert!(outputs >= 10, "{outputs} translator outputs");
}

#[test]
fn every_translator_output_and_the_render_example_is_valid() {
    let mut paths = Vec::new();
    yaml_files(&fixtures().join("cloudspec"), &mut paths);
    let files: Vec<String> = paths
        .iter()
        .filter(|p| !p.to_string_lossy().ends_with(".binding.yaml"))
        .map(|p| p.to_string_lossy().into_owned())
        .chain([fx("render/shop.yaml")])
        .collect();
    assert!(files.len() >= 10, "{files:?}");
    let (code, reports) = check(&files);
    for r in &reports {
        assert_eq!(r["valid"], true, "{r:#}");
        assert_eq!(r["violations"].as_array().unwrap().len(), 0, "{r:#}");
    }
    assert_eq!(code, Some(0));
    assert_eq!(reports.len(), files.len());
}

#[test]
fn the_minimal_example_is_valid_with_a_count_of_0_for_every_rule() {
    let (code, reports) = check(&[fx("architectures/minimal.yaml")]);
    assert_eq!(code, Some(0));
    let r = &reports[0];
    assert_eq!(r["valid"], true);
    assert_eq!(r["architecture"], "minimal");
    let kpis = r["kpis"].as_object().unwrap();
    let mut want: Vec<&str> = RULES.to_vec();
    want.extend(MEASURED.iter().map(|(id, _)| *id));
    want.sort_unstable();
    assert_eq!(kpis.keys().map(String::as_str).collect::<Vec<_>>(), want);
    for rule in RULES {
        assert_eq!(kpis[rule], 0, "{rule}");
    }
    // One instance of api claiming 100 millicores and 64 MiB, and none left when it fails.
    assert_eq!(kpis["requested_cpu"], 100);
    assert_eq!(kpis["requested_memory"], 64);
    assert_eq!(kpis["spread_headroom"], 0);
}

/// The rule table of the documentation site's command page (`docs/cli.md` § Rules of the
/// check): one row per rule of the check, in the order of [`RULES`], and no other row, each
/// linking its broken example.
#[test]
fn the_command_page_lists_every_rule_of_the_check() {
    let section = rules_section();
    let rows = rule_rows(&section);
    let named: Vec<&str> = rows.iter().map(|l| rule_of_row(l)).collect();
    assert_eq!(
        named, RULES,
        "docs/cli.md: one row per rule, in the order of RULES"
    );
    for (row, rule) in rows.iter().zip(RULES) {
        let example = if rule.starts_with("load_") {
            format!("architectures/broken/{rule}.load.yaml)")
        } else {
            format!("architectures/broken/{rule}.yaml)")
        };
        assert!(row.contains(&example), "{rule}: the row links {example}");
    }
}

/// Every row of the rule table on the command page starts with its stable anchor `rule-<rule>`,
/// and the section's contents link each rule family (the first word of a rule's name) at the
/// anchor of its first rule, in the order of [`RULES`]: a reader reaches a rule's row by one link,
/// however many rules the table holds.
#[test]
fn each_rule_row_has_its_anchor_and_each_family_a_contents_link() {
    let section = rules_section();
    let rows = rule_rows(&section);
    assert_eq!(rows.len(), RULES.len(), "docs/cli.md: one row per rule");
    for (row, rule) in rows.iter().zip(RULES) {
        let anchored = format!("| <a id=\"rule-{rule}\"></a>`{rule}` |");
        assert!(
            row.starts_with(&anchored),
            "{rule}: the row starts with {anchored}"
        );
    }
    let mut want: Vec<String> = Vec::new();
    let mut last = "";
    for rule in RULES {
        let family = rule.split('_').next().unwrap();
        if family != last {
            want.push(format!("[`{family}`](#rule-{rule})"));
            last = family;
        }
    }
    let lead = "By family, the first word of a rule's name:";
    let contents: String = section
        .split("\n\n")
        .find(|p| p.starts_with(lead))
        .unwrap_or_else(|| panic!("docs/cli.md § Rules of the check: a paragraph {lead}"))
        .replace('\n', " ");
    let linked: Vec<String> = contents
        .split("[`")
        .skip(1)
        .map(|s| format!("[`{}", &s[..=s.find(')').expect("a link ends with )")]))
        .collect();
    assert_eq!(
        linked, want,
        "docs/cli.md: the contents link each family at its first rule"
    );
}

/// The section Rules of the check of `docs/cli.md`, up to the next section.
fn rules_section() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/cli.md");
    let page = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("docs/cli.md: {e}"));
    let section = page
        .split("\n## Rules of the check\n")
        .nth(1)
        .expect("docs/cli.md has a section Rules of the check");
    section.split("\n## ").next().unwrap().to_string()
}

/// The rows of the rule table: each starts with the rule's name in code, after its anchor or not.
fn rule_rows(section: &str) -> Vec<&str> {
    section
        .lines()
        .filter(|l| l.starts_with("| `") || l.starts_with("| <a id="))
        .collect()
}

/// The rule a row names: its first code span, after the anchor if it has one.
fn rule_of_row(row: &str) -> &str {
    let cell = row.strip_prefix("| ").unwrap();
    let cell = match cell.strip_prefix("<a id=") {
        Some(rest) => &rest[rest.find("</a>").map_or(0, |i| i + "</a>".len())..],
        None => cell,
    };
    cell.strip_prefix('`')
        .and_then(|c| c.split('`').next())
        .unwrap_or("")
}

#[test]
fn each_broken_architecture_is_refused_for_its_rule_alone() {
    // The rules of the check as the CLI counts them (`RULES` of `src/arch/mod.rs`): the keys of
    // `kpis` but the measured KPIs.
    let (_, minimal) = check(&[fx("architectures/minimal.yaml")]);
    let all: Vec<String> = minimal[0]["kpis"]
        .as_object()
        .unwrap()
        .keys()
        .filter(|k| !measured(k))
        .cloned()
        .collect();
    for (rule, why) in COVERED_ELSEWHERE {
        assert!(
            all.iter().any(|r| r == rule),
            "{rule}: no rule of the check"
        );
        assert!(!why.is_empty(), "{rule}: covered elsewhere names where");
    }
    let mut want: Vec<String> = all
        .iter()
        .filter(|r| !COVERED_ELSEWHERE.iter().any(|(c, _)| c == r))
        .cloned()
        .collect();
    want.sort();
    let dir = architectures().join("broken");
    let names: Vec<String> = files_in(&dir).iter().map(|p| name_of(p)).collect();
    // Each broken file by the rule it is named for: an architecture `<rule>.yaml`, or a load
    // profile `<rule>.load.yaml` (true), checked with LOAD_BASE.
    let mut broken: Vec<(String, PathBuf, bool)> = Vec::new();
    for name in &names {
        if let Some(stem) = name.strip_suffix(".contract.yaml") {
            assert!(
                names.contains(&format!("{stem}.yaml")),
                "{name}: a contract document lies beside the broken architecture naming it"
            );
        } else if let Some(stem) = name.strip_suffix(".binding.yaml") {
            assert!(
                BINDING_RULES.contains(&stem),
                "{name}: a binding lies beside the broken architecture of a rule of the binding"
            );
            assert!(
                names.contains(&format!("{stem}.yaml")),
                "{name}: a binding lies beside its broken architecture"
            );
        } else if let Some(stem) = name.strip_suffix(".load.yaml") {
            broken.push((stem.to_owned(), dir.join(name), true));
        } else {
            let stem = name.strip_suffix(".yaml");
            assert!(stem.is_some(), "{name}: only YAML in broken/");
            broken.push((stem.unwrap().to_owned(), dir.join(name), false));
        }
    }
    broken.sort();
    let stems: Vec<String> = broken.iter().map(|(s, _, _)| s.clone()).collect();
    assert_eq!(
        stems, want,
        "one broken architecture or load profile per rule of the check, or the rule in \
         COVERED_ELSEWHERE"
    );
    // What LOAD_BASE counts alone (its warnings): a broken profile adds its rule alone to it.
    let (_, base) = check(&[fx(LOAD_BASE)]);
    let base = &base[0];
    for (rule, p, profile) in &broken {
        let rule = rule.as_str();
        if *profile {
            assert!(
                rule.starts_with("load_"),
                "{rule}: a rule of the load profile"
            );
            let flags = ["--load", p.to_str().unwrap()];
            let (code, reports) = check_with(&flags, &[fx(LOAD_BASE)]);
            let r = &reports[0];
            assert_eq!(code, Some(1), "{rule}: {r:#}");
            assert_eq!(r["valid"], false, "{rule}");
            assert_eq!(r["warnings"], base["warnings"], "{rule}: no warning added");
            let rules = rules_of(r);
            assert!(
                !rules.is_empty() && rules.iter().all(|x| *x == rule),
                "{rule}: {r:#}"
            );
            for (k, n) in r["kpis"].as_object().unwrap() {
                let added = if k == rule { rules.len() } else { 0 };
                let want = base["kpis"][k].as_u64().unwrap() as usize + added;
                assert_eq!(n, want, "{rule}: kpis.{k}");
            }
            for v in r["violations"].as_array().unwrap() {
                assert_eq!(v["gate"], true);
                let subject = v["subject"].as_str().unwrap();
                assert!(!subject.is_empty() && !subject.contains("->"), "{subject}");
            }
            continue;
        }
        let file = [p.to_string_lossy().into_owned()];
        let (code, reports) = if REPOSITORY_RULES.contains(&rule) {
            let repos = super::remote::repositories(&scratch(rule));
            check_with(&["--repositories", repos.to_str().unwrap()], &file)
        } else if BINDING_RULES.contains(&rule) {
            // A rule of the binding: valid without --binding, which says the rules did not
            // run; refused with the binding beside it.
            let (code, reports) = check(&file);
            let r = &reports[0];
            assert_eq!(code, Some(0), "{rule}: {r:#}");
            assert_eq!(r["valid"], true, "{rule}");
            assert_eq!(r["not_run"], serde_json::json!(BINDING_RULES), "{rule}");
            let binding = dir.join(format!("{rule}.binding.yaml"));
            let (code, reports) = check_with(&["--binding", binding.to_str().unwrap()], &file);
            let r = &reports[0];
            assert!(r.get("not_run").is_none(), "{rule}: {r:#}");
            assert_eq!(r["binding"], binding.to_str().unwrap(), "{rule}");
            (code, reports)
        } else if WARNINGS.contains(&rule) {
            // A warning rule: valid with warnings of that rule alone, refused with --strict.
            let (code, reports) = check(&file);
            let r = &reports[0];
            assert_eq!(code, Some(0), "{rule}: {r:#}");
            assert_eq!(r["valid"], true, "{rule}");
            assert_eq!(r["violations"].as_array().unwrap().len(), 0, "{rule}");
            let warned: Vec<&Value> = r["warnings"].as_array().unwrap().iter().collect();
            assert!(
                !warned.is_empty()
                    && warned
                        .iter()
                        .all(|w| w["rule"] == rule && w["gate"] == false),
                "{rule}: {r:#}"
            );
            check_with(&["--strict"], &file)
        } else {
            let (code, reports) = check(&file);
            assert_eq!(
                reports[0]["warnings"],
                serde_json::json!([]),
                "{rule}: no warning beside the refusal"
            );
            (code, reports)
        };
        let r = &reports[0];
        assert_eq!(code, Some(1), "{rule}");
        assert_eq!(r["valid"], false, "{rule}");
        let rules = rules_of(r);
        assert!(
            !rules.is_empty() && rules.iter().all(|x| *x == rule),
            "{rule}: {r:#}"
        );
        for (k, n) in r["kpis"].as_object().unwrap() {
            if measured(k) {
                continue;
            }
            let want = if k == rule { rules.len() } else { 0 };
            assert_eq!(n, want, "{rule}: kpis.{k}");
        }
        for v in r["violations"].as_array().unwrap() {
            assert_eq!(v["gate"], true);
            let subject = v["subject"].as_str().unwrap();
            let link = matches!(
                rule,
                "unknown_link_parts"
                    | "link_declared_twice"
                    | "unknown_protocol"
                    | "socket_cross_scope"
                    | "data_protocol"
                    | "tier_direction"
                    | "tier_missing"
                    | "tier_reach"
                    | "tier_skip"
            );
            if link {
                let (ends, carries) = subject.split_once(':').unwrap();
                assert!(ends.contains("->") && !carries.is_empty(), "{subject}");
            } else {
                assert!(!subject.is_empty() && !subject.contains("->"), "{subject}");
            }
        }
    }
}

#[test]
fn an_unknown_field_is_named_with_its_path() {
    let (_, reports) = check(&[fx("architectures/broken/unknown_field.yaml")]);
    let got: Vec<(&str, &str)> = reports[0]["violations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| {
            let m = v["message"].as_str().unwrap();
            (v["subject"].as_str().unwrap(), m.split(':').next().unwrap())
        })
        .collect();
    assert_eq!(
        got,
        [
            ("shop", "parts.shop.region"),
            ("api", "parts.api.run_as"),
            ("api", "parts.api.upgrade"),
        ]
    );
}

#[test]
fn a_file_that_is_not_yaml_gives_an_error_object() {
    let path = scratch("arch-not-yaml").join("notes.txt");
    std::fs::write(&path, "not: [yaml\n").unwrap();
    let missing = scratch("arch-missing").join("absent.yaml");
    let files = [
        path.to_string_lossy().into_owned(),
        missing.to_string_lossy().into_owned(),
    ];
    let (code, reports) = check(&files);
    assert_eq!(code, Some(1));
    for (r, f) in reports.iter().zip(&files) {
        let keys: Vec<&str> = r.as_object().unwrap().keys().map(String::as_str).collect();
        assert_eq!(keys, ["error", "file", "format", "valid"], "{r:#}");
        assert_eq!(r["file"], f.as_str());
        assert_eq!(r["format"], Value::Null, "{r:#}");
        assert_eq!(r["valid"], false);
    }
}

#[test]
fn generate_and_render_refuse_a_broken_architecture_with_the_check_printed() {
    let from = fx("architectures/broken/unknown_link_parts.yaml");
    let dir = scratch("arch-generate-broken");
    let out = dir.join("out");
    let run = cloudspec(&[
        "generate",
        "kubernetes",
        "--from",
        &from,
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(1));
    let printed: Value = serde_json::from_slice(&run.stdout).unwrap();
    assert_eq!(rules_of(&printed[0]), ["unknown_link_parts"]);
    assert_eq!(std::fs::read_dir(&out).unwrap().count(), 0, "no manifest");

    let page = dir.join("page.html");
    let run = cloudspec(&[
        "render",
        "html",
        "--from",
        &from,
        "--out",
        page.to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(1));
    assert!(!page.exists());
}

#[test]
fn translate_lists_a_violation_of_its_output_as_refused_by_rule() {
    let bundle = variant_of(
        "agenticspec/crossing/crossing.bundle.yaml",
        "arch-translate-protocol",
        "transport: http}",
        "transport: carrier-pigeon}",
    );
    let dir = Path::new(&bundle).parent().unwrap();
    let out = dir.join("arch.yaml");
    let run = cloudspec(&[
        "translate",
        "agenticspec",
        "--from",
        &bundle,
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(1));
    assert!(!out.exists(), "no architecture written on a refusal");
    let cov = coverage(&dir.join("arch.coverage.json"));
    let refused: Vec<&Value> = cov["steps"][0]["entries"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["status"] == "refused")
        .collect();
    assert_eq!(refused.len(), 1, "{refused:?}");
    assert_eq!(refused[0]["rule"], "unknown_protocol");
    assert!(refused[0]["note"]
        .as_str()
        .unwrap()
        .contains("carrier-pigeon"));
}

#[test]
fn a_link_end_packed_in_a_unit_names_the_unit_and_a_link_inside_one_unit_is_a_loss() {
    let dir = fixtures().join("cloudspec/jobs");
    let arch = yaml_file(&dir.join("scheduled-loops.jobs.yaml"));
    let parts = arch["parts"].as_mapping().unwrap();
    for l in arch["links"].as_sequence().unwrap() {
        for k in ["from", "to"] {
            assert!(parts.contains_key(&l[k]), "{l:?}");
        }
    }
    let cov = coverage(&dir.join("scheduled-loops.jobs.coverage.json"));
    let inside = entry(&cov, T, "architecture.document.links[2]");
    assert_eq!(inside["status"], "mapped_with_loss");
    assert_eq!(inside["to"], "parts.core");
    assert_eq!(
        entry(&cov, T, "architecture.document.links[0]")["to"],
        "links[0]"
    );
}
