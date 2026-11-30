//! The architecture check: `cloudspec check [--json] [--strict] [--batch] <architecture>...` over
//! `cloudspec-architecture/2` documents (`docs/layers.md` § Layout). What it knows about the
//! format comes from `format/format.json` (`format.rs`). A part names its kind alone; its block is
//! worked out from the kind (`format::block_of`). Each rule is a gate:
//!
//! - `format_retired`: a `cloudspec-architecture/1` document, the one violation it gets;
//! - `part_block_removed`: a part that writes `block`, the message naming the `kind` to write;
//! - `part_name_form`: a part whose name is no RFC 1123 label (1 to 63 lower-case letters,
//!   digits and `-`, a letter or a digit at either end), which no target can give a container or
//!   a label value (`story:part-name-form`);
//! - `unknown_block`: a part's kind is no kind of the format, so it has no block; an external part
//!   may keep a kind of its source (it is never deployed), with only the fields every part has and
//!   `variant`;
//! - `unknown_link_parts`: a link's `from` or `to` names no part;
//! - `unknown_container`: `in` or `per` names no part;
//! - `container_cycle`: a part whose chain of `in` comes back to it, one violation per part on the
//!   cycle (`groups.rs`);
//! - the rules on a group's `provides` (`group_via_unknown`, `group_via_contract`), in
//!   `groups.rs`, and on the routes of a model gateway (`route_upstream_unknown`), in
//!   `routes.rs`, and on the devices a workload asks of its node (`device_kind_unknown`,
//!   `device_count_invalid`), in `devices.rs`;
//! - `border_without_part`: a name on the border is no part;
//! - `link_declared_twice`: two links with the same `from`, `to`, `carries`, `protocol`, `data`,
//!   `from_port` and `to_port`;
//! - `unknown_field`: a field no block of the part's block and kind declares, named with its path
//!   (`parts.<part>.<field>`), or an unknown top-level or link field; a block may take only some
//!   of the fields every part has (a group takes `kind`, `in` and `summary`);
//! - `unknown_protocol`: a link `protocol` outside `LinkProtocol` (`blocks/9-composition/`);
//! - `unknown_value`: an enum field with a value outside its list;
//! - `image_digest_missing`: a workload image without `@sha256:<64 hex>`,
//!   `agent_digest_missing`: an agent workload without the digest of its agent document or
//!   without its runtime, and `check_form`: a
//!   check with a field its kind does not take, and `port_published_twice`: two ports of one
//!   workload callers reach on one number, in `rules.rs`;
//! - the rules on the constructs of a host and its scopes, and on a workload's environment,
//!   arguments and secret files (`secret_file_relative`, `secret_file_path_twice`,
//!   `secret_file_path_not_admitted`), on the names and keys of the secrets a workload names
//!   (`secret_name_form`, `secret_key_form`), on a
//!   workload's scratch directories (`scratch_path_form`, `scratch_path_twice`,
//!   `scratch_path_overlaps`), and on a workload's spread (`spread_single_instance`) and its
//!   node requirement (`node_pool_outside_scope`, and `unknown_value` for a class of
//!   `node.apart`), and on a `node_address` endpoint
//!   (`node_address_without_host_network`), in `rules.rs`;
//! - the rules on a workload of kind `ess_system`, its package (`ess_package_form`,
//!   `ess_package_ref_form`, `ess_package_path_form`) and its runtime need on `ess_runtime`
//!   (`ess_runtime_need_missing`) and its configuration (`ess_configuration_form`,
//!   `ess_configuration_name_twice`, `ess_configuration_type`, `ess_configuration_value`,
//!   `ess_configuration_secret`), in `ess.rs`;
//! - `beside_target`: a part placed `beside` anything but a deployed `ess_system` part of its
//!   scope (no part, another kind, an external part, a part itself beside another), or an
//!   external part placed beside one, in `ess.rs`;
//! - `reach_pods_form`: an external part reached as pods (`reach.pods`) of another form, beside
//!   an address, or a part reached as pods that is not external, in `rules.rs`;
//! - the rules on node pools (`node_pool_form`, `unknown_node_pool`, `node_arch_unmet`,
//!   `node_taint_unmet`), in `pools.rs`;
//! - `node_apart_unmet`: a class of `node.apart` with more instances on one host or pool than it
//!   holds nodes, a warning (`gate: false`), a violation with `--strict`, in `apart.rs`;
//! - the rules on contracts (`contracts`, needs, `provides`), in `contracts.rs`, and on a hosted
//!   contract read from its clone (`--repositories <dir>`) and held to its ESS domain
//!   (`contract_clone_missing`, `contract_revision_missing`, `contract_domain_missing`,
//!   `contract_operation_missing`), in `remote.rs`;
//! - the rules on a workload's ports (`port_kind_direction`, `port_name_duplicate`,
//!   `port_transport_named`, `session_block_unknown`, `session_block_mismatch`,
//!   `session_block_not_session_port`, `session_control_unknown`,
//!   `frontend_use_not_public`, `use_unresolved`,
//!   `public_channel_off_edge`, `contract_not_accepted`, each naming the port in `port`) and on a
//!   frontend's package (`package_digest_missing`: no `sha256:<64 hex>` digest), and
//!   `unknown_value` for a port's direction or kind and a frontend's `package.kind`, in
//!   `ports.rs`;
//! - `journey_broken`, the rules on a link's `on_failure` and `fallback`, and the findings
//!   `single_point_of_failure` with each part's blast radius, in `journeys.rs`. A finding is a
//!   warning (`gate: false`, in `warnings`), a violation with `--strict`;
//! - `service_form`: a part's `service` figures of another form, in `service.rs`;
//! - `tier_direction`: a link from a part in a lower tier up to a part in a higher one,
//!   `tier_reach`: a link to a tier its tier's `reaches` does not list, `tier_skip`: with
//!   `tiers_strict`, a link past the next tier down from a tier without `reaches`, the warning
//!   `tier_missing` (a violation with `--strict`): a link with an end of no tier in a document with
//!   tiers, and `unknown_value` for a `tier` of no declared tier or `tiers`, `reaches` or
//!   `tiers_strict` of another form, in `tiers.rs`;
//! - the rules on what a part emits and where each signal goes (`telemetry_route_unknown`,
//!   `telemetry_route_kind`, `metric_measure_unknown`, `metric_from_unknown`,
//!   `trace_sampling_missing`, `scale_signal_unknown`, and `unknown_value` for another form of
//!   `logs`, `traces`, a route or a link's `trace`), in `telemetry.rs`;
//! - with `--binding <file>`, the rules that read a binding (`binding_unknown_part`,
//!   `binding_address_form`, `certificate_missing`, `session_without_channel`, and on its `programs`
//!   `program_part_kind`, `program_command_empty`, `program_environment_name`,
//!   `program_file_relative`, `program_given_twice`, and on its `roles` `runtime_digest_missing`),
//!   in `binding.rs`; without it they do not run and the report lists them in `not_run`;
//! - with `--known <file>`, a list of accepted violations each report is held to: a listed
//!   finding is `known`, a listed entry no longer found `stale` (`known.rs`);
//! - with `--load <profile>`, the rules of the load profile against each architecture
//!   (`load_form`, `load_unknown_field`, `load_unknown_journey`, `load_unknown_part`,
//!   `load_rate_not_positive`, and `service_form` for an override), in `load.rs`; the report
//!   names the profile in `load`.
//!
//! `subject` is the part, the link written `from->to:carries`, the name on the border, or the
//! contract. Fields are checked one level deep: a part's or a link's own fields, not the members
//! of their values. A `cloudspec-contract/1` document given to `cloudspec check` is checked for
//! its form alone (`contract_form`). A `cloudspec-kpi-binding/1` or `cloudspec-measured/1`
//! document is checked for its form (`kpi_binding_form`, `measured_form`), its KPI ids against
//! `kpis/catalogue.yaml` (`kpi_unknown`) and a snapshot's units against the catalogue's
//! (`kpi_unit_mismatch`), in `src/kpi/`.
//!
//! `kpis` counts the findings per rule; on an architecture it also holds the measured KPIs,
//! `requested_cpu`, `requested_memory` and `spread_headroom` (`measured.rs`).

pub mod apart;
mod binding;
mod contracts;
pub mod devices;
pub mod ess;
pub mod format;
pub mod groups;
pub mod journeys;
mod known;
mod load;
pub mod measured;
pub mod pools;
mod ports;
mod remote;
mod routes;
mod rules;
mod service;
mod telemetry;
pub mod tiers;

pub use binding::apply_programs;
pub use journeys::link_named;
pub use load::{DEFAULT_LENGTH_S, DEFAULT_WARM_UP_S, UNLIMITED};
pub use rules::{
    dedicated, deployer_prefix, deployer_word, deployer_words, endpoint_host, instance_words,
    instances, node, node_address, parities, published_port, routed, scope_of, socket, spread,
    udp_port, udp_range, INSTANCE, L4_ADDRESS,
};

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::ExitCode;

use serde::Serialize;
use serde_norway::Value;

use crate::cover::Step;
use crate::yaml::{entries, seq, str_at, text};

pub const RULES: [&str; 116] = [
    "format_retired",
    "part_block_removed",
    "part_name_form",
    "unknown_block",
    "unknown_link_parts",
    "unknown_container",
    "container_cycle",
    "group_via_unknown",
    "group_via_contract",
    "border_without_part",
    "link_declared_twice",
    "unknown_field",
    "unknown_protocol",
    "unknown_value",
    "run_as_missing",
    "placement_form",
    "host_path_relative",
    "check_form",
    "port_published_twice",
    "image_digest_missing",
    "package_digest_missing",
    "agent_digest_missing",
    "socket_cross_scope",
    "data_protocol",
    "unknown_parity_scope",
    "parity_form",
    "deployer_path_without_deployer",
    "activation_form",
    "instance_without_per",
    "secret_file_relative",
    "secret_file_path_twice",
    "secret_file_path_not_admitted",
    "secret_name_form",
    "secret_key_form",
    "scratch_path_form",
    "scratch_path_twice",
    "scratch_path_overlaps",
    "spread_single_instance",
    "node_pool_outside_scope",
    "node_apart_unmet",
    "node_pool_form",
    "unknown_node_pool",
    "node_arch_unmet",
    "node_taint_unmet",
    "node_address_without_host_network",
    "endpoint_host_form",
    "endpoint_host_path_twice",
    "port_kind_direction",
    "port_name_duplicate",
    "port_transport_named",
    "session_block_unknown",
    "session_block_mismatch",
    "session_block_not_session_port",
    "session_control_unknown",
    "frontend_use_not_public",
    "use_unresolved",
    "public_channel_off_edge",
    "contract_not_accepted",
    "route_upstream_unknown",
    "metric_measure_unknown",
    "metric_from_unknown",
    "trace_sampling_missing",
    "scale_signal_unknown",
    "telemetry_route_unknown",
    "telemetry_route_kind",
    "tier_direction",
    "tier_missing",
    "tier_reach",
    "tier_skip",
    "device_kind_unknown",
    "device_count_invalid",
    "ess_package_form",
    "ess_package_ref_form",
    "ess_package_path_form",
    "ess_runtime_need_missing",
    "ess_configuration_form",
    "ess_configuration_name_twice",
    "ess_configuration_type",
    "ess_configuration_value",
    "ess_configuration_secret",
    "beside_target",
    "reach_pods_form",
    "contract_form",
    "contract_remote_unsupported",
    "contract_clone_missing",
    "contract_revision_missing",
    "contract_domain_missing",
    "contract_operation_missing",
    "unknown_contract",
    "contract_version",
    "guarantee_unknown",
    "guarantee_value",
    "need_format",
    "need_engine_conflict",
    "journey_broken",
    "single_point_of_failure",
    "service_form",
    "load_form",
    "load_unknown_field",
    "load_unknown_journey",
    "load_unknown_part",
    "load_rate_not_positive",
    "binding_unknown_part",
    "binding_address_form",
    "session_without_channel",
    "certificate_missing",
    "program_part_kind",
    "program_command_empty",
    "program_environment_name",
    "program_file_relative",
    "program_given_twice",
    "runtime_digest_missing",
    "kpi_binding_form",
    "measured_form",
    "kpi_unknown",
    "kpi_unit_mismatch",
];

/// The form of a part name (`part_name_form`, `story:part-name-form`).
const PART_NAME_RULE: &str = "an RFC 1123 label, 1 to 63 lower-case letters, digits and `-`, beginning and ending with a letter or a digit (cloud.shared.ComponentName): the name a target gives the part's container and its label values";

pub const DOCUMENT: &str = "cloudspec-architecture/2";
/// The version before parts named their kind alone: refused as `format_retired`.
pub const RETIRED: &str = "cloudspec-architecture/1";

#[derive(Serialize)]
pub struct Violation {
    pub rule: &'static str,
    pub gate: bool,
    pub message: String,
    pub subject: String,
    /// The workload port a rule of `docs/layers.md` § 5 Workload ports names, by its name, on the
    /// part of `subject`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<String>,
    /// The object path in the document (`parts.<part>.<field>`, `links[<i>]`, `border[<i>]`).
    #[serde(skip)]
    pub path: String,
    /// A finding of `single_point_of_failure`: the journey, the part (its `subject`) and the
    /// reason (`one_instance`, `one_failure_domain`, `exclusive_volume`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub journey: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub part: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<&'static str>,
}

#[derive(Serialize)]
pub struct FileReport {
    pub file: String,
    /// The document's own `format` as read; null when it has no `format` string or the file
    /// could not be read. Right after `file`, so every key after it keeps its bytes.
    pub format: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub architecture: Option<String>,
    /// The contract of a `cloudspec-contract/1` document.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contract: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parts: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<usize>,
    pub valid: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub violations: Option<Vec<Violation>>,
    /// The findings that do not gate (`gate: false`); with `--strict` they are violations and
    /// this list is empty.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warnings: Option<Vec<Violation>>,
    /// With `--known`: the findings the list names, each with its reason (`known.rs`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub known: Option<Vec<known::Known>>,
    /// With `--known`: the entries of the list for this document the check no longer reports.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stale: Option<Vec<known::Stale>>,
    /// The count per rule and, on an architecture, the measured KPIs (`measured.rs`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kpis: Option<BTreeMap<&'static str, usize>>,
    /// Per measured KPI that counted a workload 0 for want of a claim: the workloads, named.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kpi_notes: Option<BTreeMap<&'static str, String>>,
    /// The journeys, what the check judged and each part's blast radius; only on a document that
    /// declares `journeys`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resilience: Option<journeys::Resilience>,
    /// The load profile the document was checked against (`--load`), as given.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub load: Option<String>,
    /// The binding the document was checked against (`--binding`), as given.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub binding: Option<String>,
    /// On an architecture checked without a binding: the rules that read one, which did not run
    /// ([`binding::RULES`]).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_run: Option<Vec<&'static str>>,
    /// On an architecture: the runtime ports it needs, as `cloudspec ports` answers them
    /// (`src/runtime.rs`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ports: Option<Vec<crate::runtime::Needed>>,
}

impl FileReport {
    /// The error entry of `file`; `format` is the document's own when it was read.
    fn error(file: &str, format: Option<&str>, error: String) -> Self {
        FileReport {
            file: file.into(),
            format: format.map(Into::into),
            architecture: None,
            contract: None,
            parts: None,
            links: None,
            valid: false,
            error: Some(error),
            violations: None,
            warnings: None,
            known: None,
            stale: None,
            kpis: None,
            kpi_notes: None,
            resilience: None,
            load: None,
            binding: None,
            not_run: None,
            ports: None,
        }
    }

    pub fn warnings(&self) -> &[Violation] {
        self.warnings.as_deref().unwrap_or(&[])
    }

    pub fn violations(&self) -> &[Violation] {
        self.violations.as_deref().unwrap_or(&[])
    }
}

struct Checker<'a> {
    format: &'a format::Format,
    out: Vec<Violation>,
}

impl Checker<'_> {
    fn add(&mut self, rule: &'static str, subject: &str, path: &str, message: String) {
        self.out.push(Violation {
            rule,
            gate: true,
            message,
            subject: subject.into(),
            port: None,
            path: path.into(),
            journey: None,
            part: None,
            reason: None,
        });
    }

    /// A violation of a rule on the workload port `port` of the part `subject`.
    fn add_port(
        &mut self,
        rule: &'static str,
        subject: &str,
        port: &str,
        path: &str,
        message: String,
    ) {
        self.add(rule, subject, path, message);
        if let Some(v) = self.out.last_mut() {
            v.port = Some(port.into());
        }
    }

    /// A finding that does not gate: one `single_point_of_failure` of a part on a journey.
    fn warn(
        &mut self,
        rule: &'static str,
        part: &str,
        path: &str,
        message: String,
        journey: &str,
        reason: &'static str,
    ) {
        self.out.push(Violation {
            rule,
            gate: false,
            message,
            subject: part.into(),
            port: None,
            path: path.into(),
            journey: Some(journey.into()),
            part: Some(part.into()),
            reason: Some(reason),
        });
    }

    /// `unknown_value` when the field has a list of values and `v` (or a `{value, vary}`'s value
    /// and each of its `vary`) is outside it.
    fn value(&mut self, f: &format::Field, subject: &str, path: &str, v: &Value) {
        if f.values.is_empty() {
            return;
        }
        let mut given: Vec<&Value> = vec![v];
        if let Some(x) = v.get("value") {
            given = vec![x];
            given.extend(seq(v.get("vary")));
        }
        for g in given {
            let Some(t) = text(g) else { continue };
            if !f.values.contains(&t) {
                self.add(
                    "unknown_value",
                    subject,
                    path,
                    format!("{path}: {t} is not one of {}", f.values.join(", ")),
                );
            }
        }
    }
}

/// What a part that wrote `block: <old>` (and `kind`, when it did) writes instead: `kind: <its
/// kind>` on a block with kinds (one of them when it wrote another); else `kind: <old>`, with the
/// kind it wrote as `variant` (the kind an external part kept of its source).
fn kind_for(fmt: &format::Format, old: &str, kind: Option<&str>) -> String {
    match (fmt.blocks.get(old), kind) {
        (Some(b), Some(k)) if b.kinds.contains_key(k) => format!("kind: {k}"),
        (Some(b), _) if !b.kinds.is_empty() => format!(
            "kind: <one of {}>",
            b.kinds
                .keys()
                .map(String::as_str)
                .collect::<Vec<_>>()
                .join(", ")
        ),
        (_, Some(k)) if k != old => format!("kind: {old} with variant: {k}"),
        _ => format!("kind: {old}"),
    }
}

/// The one violation of a `cloudspec-architecture/1` document: its version is retired.
fn retired(doc: &Value) -> Violation {
    Violation {
        rule: "format_retired",
        gate: true,
        message: format!(
            "format: {RETIRED} is retired; write {DOCUMENT}, where a part names its kind alone \
             (kind: service, not block: workloads with kind: service) and writes no block"
        ),
        subject: str_at(doc, &["architecture"]).unwrap_or("").into(),
        port: None,
        path: "format".into(),
        journey: None,
        part: None,
        reason: None,
    }
}

fn link_subject(l: &Value) -> String {
    let get = |k: &str| str_at(l, &[k]).unwrap_or("");
    format!("{}->{}:{}", get("from"), get("to"), get("carries"))
}

/// What a document is checked against besides itself: a load profile (`--load`) and a binding
/// (`--binding`), each as read.
#[derive(Clone, Copy, Default)]
pub struct With<'a> {
    pub load: Option<&'a Value>,
    pub binding: Option<&'a Value>,
    /// `--repositories`: the directory of the local clones a remote contract is read from.
    pub repositories: Option<&'a Path>,
}

/// The violations of one architecture document, in document order: the top level and the
/// contracts it names (each `from` relative to `base`, the architecture file's directory), the
/// parts, the links, the border; then those of the binding against the document and of the load
/// profile against it, when one is given. Each value a search may change is judged by its
/// `value` (`crate::marked`); the entries of its `vary` list are held to an enum field's values.
pub fn check(
    doc: &Value,
    base: &Path,
    with: With,
) -> (Vec<Violation>, Option<journeys::Resilience>) {
    let written = doc;
    let plain = crate::marked::unmark(doc);
    let doc = &plain;
    let (mut found, resilience) = check_document(doc, written, base, with.repositories);
    if let Some(b) = with.binding {
        let mut c = Checker {
            format: format::get(),
            out: Vec::new(),
        };
        binding::check(&mut c, doc, &entries(doc.get("parts")), b);
        found.append(&mut c.out);
    }
    if let Some(profile) = with.load {
        let mut c = Checker {
            format: format::get(),
            out: Vec::new(),
        };
        load::check(&mut c, profile, doc);
        // A path of the profile starts with `load`, so it is never read as one of the document.
        for v in &mut c.out {
            if v.path.is_empty() {
                v.path = "load".into();
                v.message = format!("load: {}", v.message);
            } else {
                v.path = format!("load.{}", v.path);
                v.message = format!("load.{}", v.message);
            }
        }
        found.append(&mut c.out);
    }
    (found, resilience)
}

/// A field as written (`w`) when it is a value a search may change, else as read (`v`).
fn as_written<'a>(w: Option<&'a Value>, v: &'a Value) -> &'a Value {
    w.filter(|w| crate::marked::parts(w).is_some()).unwrap_or(v)
}

/// `doc` with each value a search may change at its value; `written` the document as written.
fn check_document(
    doc: &Value,
    written: &Value,
    base: &Path,
    repositories: Option<&Path>,
) -> (Vec<Violation>, Option<journeys::Resilience>) {
    let mut c = Checker {
        format: format::get(),
        out: Vec::new(),
    };
    let fmt = c.format;
    let name = str_at(doc, &["architecture"]).unwrap_or("");
    for (k, _) in entries(Some(doc)) {
        if !fmt.document.iter().any(|d| d == k) {
            c.add(
                "unknown_field",
                name,
                k,
                format!("{k}: a top-level field the document form does not declare"),
            );
        }
    }
    tiers::document(&mut c, name, doc);
    let order = tiers::declared(doc);
    let named = contracts::named(&mut c, name, doc, base, repositories);
    let parts = entries(doc.get("parts"));
    let names: BTreeSet<&str> = parts.iter().map(|(n, _)| *n).collect();

    for (pn, p) in &parts {
        let pp = format!("parts.{pn}");
        if !crate::config::part_name(pn) {
            c.add(
                "part_name_form",
                pn,
                &pp,
                format!(
                    "{pp}: part {pn} is no RFC 1123 label; a part is named by {PART_NAME_RULE}"
                ),
            );
        }
        let kind = str_at(p, &["kind"]);
        let external = p.get("external").and_then(Value::as_bool) == Some(true);
        if let Some(old) = p.get("block") {
            c.add(
                "part_block_removed",
                pn,
                &format!("{pp}.block"),
                format!(
                    "{pp}.block: a part names its kind alone and no block; write {}",
                    kind_for(fmt, text(old).as_deref().unwrap_or(""), kind)
                ),
            );
            continue;
        }
        let block = format::block_of(p);
        let common = block
            .and_then(|b| fmt.blocks.get(b))
            .and_then(|d| d.part.as_ref())
            .unwrap_or(&fmt.part);
        let mut known: BTreeMap<&str, Option<&format::Field>> =
            common.iter().map(|f| (f.as_str(), None)).collect();
        match block.and_then(|b| fmt.blocks.get(b)) {
            Some(def) => {
                known.extend(def.fields.iter().map(|(k, f)| (k.as_str(), Some(f))));
                if let Some(k) = kind.and_then(|k| def.kinds.get(k)) {
                    known.extend(k.fields.iter().map(|(n, f)| (n.as_str(), Some(f))));
                }
            }
            None if external => {
                known.extend(fmt.external.iter().map(|f| (f.as_str(), None)));
            }
            None => {
                c.add(
                    "unknown_block",
                    pn,
                    &format!("{pp}.kind"),
                    format!(
                        "{pp}.kind: {} is no kind of the format, so the part has no block",
                        kind.unwrap_or("(none)"),
                    ),
                );
                continue;
            }
        }
        for (k, v) in entries(Some(p)) {
            let fp = format!("{pp}.{k}");
            match known.get(k) {
                None => {
                    let what = match block {
                        Some(b) if fmt.blocks.contains_key(b) => match str_at(p, &["kind"]) {
                            Some(kind) if !fmt.blocks[b].kinds.is_empty() => {
                                format!("block {b} of kind {kind}")
                            }
                            _ => format!("block {b}"),
                        },
                        _ => "an external part".into(),
                    };
                    c.add(
                        "unknown_field",
                        pn,
                        &fp,
                        format!("{fp}: a field {what} does not declare"),
                    );
                }
                Some(Some(f)) => {
                    let w = written.get("parts").and_then(|ps| ps.get(*pn));
                    c.value(f, pn, &fp, as_written(w.and_then(|p| p.get(k)), v));
                }
                Some(None) => {}
            }
        }
        if let (Some(v), true) = (p.get("service"), known.contains_key("service")) {
            service::figure(&mut c, pn, &format!("{pp}.service"), v);
        }
        rules::part(&mut c, pn, p, &parts);
        rules::reach(&mut c, pn, p);
        ess::part(&mut c, pn, p);
        ess::beside(&mut c, pn, p, &parts);
        pools::part(&mut c, pn, p, &parts);
        contracts::part(&mut c, &named, pn, p);
        ports::part(&mut c, pn, p);
        routes::part(&mut c, pn, p);
        devices::part(&mut c, pn, p);
        telemetry::part(&mut c, pn, p, base);
        groups::provides(&mut c, &named, pn, p, &parts);
        tiers::part(&mut c, doc, &order, pn, p);
        for k in ["in", "per"] {
            if let Some(v) = p.get(k) {
                let target = text(v).unwrap_or_default();
                if !names.contains(target.as_str()) {
                    c.add(
                        "unknown_container",
                        pn,
                        &format!("{pp}.{k}"),
                        format!("{pp}.{k}: {target} is no part"),
                    );
                }
            }
        }
        if let Err(cycle) = groups::chain(&parts, pn) {
            c.add(
                "container_cycle",
                pn,
                &format!("{pp}.in"),
                format!("{pp}.in: {pn} sits in itself: {}", cycle.join(" in ")),
            );
        }
    }

    let mut seen = BTreeSet::new();
    for (i, l) in seq(doc.get("links")).iter().enumerate() {
        let lp = format!("links[{i}]");
        let subject = link_subject(l);
        for (k, v) in entries(Some(l)) {
            match fmt.link.get(k) {
                None => c.add(
                    "unknown_field",
                    &subject,
                    &format!("{lp}.{k}"),
                    format!("{lp}.{k}: a field a link does not declare"),
                ),
                Some(f) if k == "protocol" => {
                    let t = text(v).unwrap_or_default();
                    if !f.values.is_empty() && !f.values.contains(&t) {
                        c.add(
                            "unknown_protocol",
                            &subject,
                            &format!("{lp}.protocol"),
                            format!("{lp}.protocol: {t} is not one of {}", f.values.join(", ")),
                        );
                    }
                }
                Some(f) => {
                    let w = seq(written.get("links")).get(i).and_then(|l| l.get(k));
                    c.value(f, &subject, &format!("{lp}.{k}"), as_written(w, v));
                }
            }
        }
        let missing: Vec<String> = ["from", "to"]
            .into_iter()
            .filter_map(|k| {
                let n = str_at(l, &[k]).unwrap_or("");
                (!names.contains(n)).then(|| format!("{k} {n:?}"))
            })
            .collect();
        if !missing.is_empty() {
            c.add(
                "unknown_link_parts",
                &subject,
                &lp,
                format!("{lp}: {} names no part", missing.join(" and ")),
            );
        }
        rules::link(&mut c, &lp, &subject, l, &parts);
        journeys::link(&mut c, &lp, &subject, l, &names);
        telemetry::link(&mut c, &lp, &subject, l);
        tiers::link(&mut c, doc, &order, &lp, &subject, l, &parts);
        let key: Vec<String> = [
            "from",
            "to",
            "carries",
            "protocol",
            "data",
            "from_port",
            "to_port",
        ]
        .into_iter()
        .map(|k| l.get(k).and_then(text).unwrap_or_default())
        .collect();
        if !seen.insert(key) {
            c.add(
                "link_declared_twice",
                &subject,
                &lp,
                format!("{lp}: the same link (from, to, carries, protocol, data and ports) is declared before"),
            );
        }
    }

    for (i, b) in seq(doc.get("border")).iter().enumerate() {
        let n = text(b).unwrap_or_default();
        if !names.contains(n.as_str()) {
            c.add(
                "border_without_part",
                &n,
                &format!("border[{i}]"),
                format!("border[{i}]: {n} is no part"),
            );
        }
    }
    rules::node_addresses(&mut c, doc, &parts);
    rules::endpoint_hosts(&mut c, doc, &parts);
    ports::resolve(&mut c, doc, &parts);
    rules::parity(&mut c, name, doc, &parts);
    apart::document(&mut c, &parts);
    telemetry::document(&mut c, name, doc, &parts);
    let resilience = doc.get("journeys").map(|_| {
        let valid = journeys::check(&mut c, name, doc, &parts);
        journeys::judge(&mut c, &valid, &parts)
    });
    (c.out, resilience)
}

/// The report of one document already read; its warnings stay warnings.
pub fn report(file: &str, doc: &Value) -> FileReport {
    report_with(file, doc, false)
}

/// The report of one document already read. `strict`: every warning is a violation that gates.
pub fn report_with(file: &str, doc: &Value, strict: bool) -> FileReport {
    report_load(file, doc, strict, None)
}

/// [`report_with`], and an architecture checked against the load profile `load` (its file and
/// document) when one is given; the report names the profile.
pub fn report_load(
    file: &str,
    doc: &Value,
    strict: bool,
    load: Option<(&str, &Value)>,
) -> FileReport {
    report_against(file, doc, strict, load, None, None)
}

/// [`report_load`], and an architecture checked against the binding `binding` (its file and
/// document) when one is given; the report names the binding, or lists the rules of a binding
/// as `not_run`.
pub fn report_against(
    file: &str,
    doc: &Value,
    strict: bool,
    load: Option<(&str, &Value)>,
    binding: Option<(&str, &Value)>,
    repositories: Option<&Path>,
) -> FileReport {
    let with = With {
        load: load.map(|(_, p)| p),
        binding: binding.map(|(_, b)| b),
        repositories,
    };
    let mut r = report_of(file, doc, strict, with);
    r.load = load.map(|(f, _)| f.into());
    r.binding = binding.map(|(f, _)| f.into());
    if binding.is_none() && r.error.is_none() && str_at(doc, &["format"]) == Some(DOCUMENT) {
        r.not_run = Some(binding::RULES.to_vec());
    }
    if r.error.is_none() && str_at(doc, &["format"]) == Some(DOCUMENT) {
        r.ports = Some(crate::runtime::derive(doc, binding.map(|(_, b)| b)));
    }
    r
}

fn report_of(file: &str, doc: &Value, strict: bool, with: With) -> FileReport {
    if doc.as_mapping().is_none() {
        return FileReport::error(file, None, "the document is not a mapping".into());
    }
    let format = str_at(doc, &["format"]);
    let (found, resilience) = match format {
        Some(DOCUMENT) => {
            let base = Path::new(file)
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or(Path::new("."));
            check(doc, base, with)
        }
        Some(RETIRED) => (vec![retired(doc)], None),
        Some(crate::contracts::FORMAT) => (contract_document(doc), None),
        Some(crate::kpi::BINDING) => (crate::kpi::binding(doc), None),
        Some(crate::kpi::MEASURED) => (crate::kpi::measured(doc), None),
        other => {
            return FileReport::error(
                file,
                other,
                format!(
                    "format {other:?} is none of {DOCUMENT}, {}, {} and {}",
                    crate::contracts::FORMAT,
                    crate::kpi::BINDING,
                    crate::kpi::MEASURED
                ),
            );
        }
    };
    let mut kpis: BTreeMap<&'static str, usize> = RULES.iter().map(|r| (*r, 0)).collect();
    for v in &found {
        *kpis.entry(v.rule).or_default() += 1;
    }
    let mut kpi_notes = None;
    if str_at(doc, &["format"]) == Some(DOCUMENT) {
        let (measured, notes) = measured::measure(doc);
        kpis.extend(measured);
        kpi_notes = (!notes.is_empty()).then_some(notes);
    }
    let (mut violations, mut warnings): (Vec<Violation>, Vec<Violation>) =
        found.into_iter().partition(|v| v.gate);
    if strict {
        for mut w in warnings.drain(..) {
            w.gate = true;
            violations.push(w);
        }
    }
    let architecture = matches!(str_at(doc, &["format"]), Some(DOCUMENT | RETIRED));
    FileReport {
        file: file.into(),
        format: format.map(Into::into),
        architecture: str_at(doc, &["architecture"])
            .filter(|_| architecture)
            .map(Into::into),
        contract: str_at(doc, &["contract"])
            .filter(|_| !architecture)
            .map(Into::into),
        parts: architecture.then(|| entries(doc.get("parts")).len()),
        links: architecture.then(|| seq(doc.get("links")).len()),
        valid: violations.is_empty(),
        error: None,
        violations: Some(violations),
        warnings: Some(warnings),
        known: None,
        stale: None,
        kpis: Some(kpis),
        kpi_notes,
        resilience,
        load: None,
        binding: None,
        not_run: None,
        ports: None,
    }
}

/// The form of a contract document given to `cloudspec check`: one `contract_form` per fault,
/// at its field.
fn contract_document(doc: &Value) -> Vec<Violation> {
    let subject = str_at(doc, &["contract"]).unwrap_or("contract");
    match crate::contracts::form(doc) {
        Ok(_) => Vec::new(),
        Err(faults) => faults
            .into_iter()
            .map(|f| Violation {
                rule: "contract_form",
                gate: true,
                message: format!("{}: {}", f.field, f.why),
                subject: subject.into(),
                port: None,
                path: f.field,
                journey: None,
                part: None,
                reason: None,
            })
            .collect(),
    }
}

/// A file given beside the documents (`--load`, `--binding`): its path as given and what
/// reading it gave.
type Read<'a> = (&'a str, &'a Result<Value, String>);

/// Read a YAML file given by a flag; a binding must be a mapping.
fn read_input(path: &str, mapping: bool) -> Result<Value, String> {
    let (doc, _) = crate::yaml::load(Path::new(path))?;
    if mapping && doc.as_mapping().is_none() {
        return Err(format!("{path}: the binding is not a mapping"));
    }
    Ok(doc)
}

/// The report of one file: unreadable or not YAML gives `{file, format: null, valid: false,
/// error}`. Against the load profile `load` and the binding `binding` (each its file and what
/// reading it gave), when given: one that cannot be read or is not YAML gives the error object
/// too, its error naming that file; the document itself is not read then, so `format` is null.
fn report_file(
    file: &str,
    strict: bool,
    load: Option<Read>,
    binding: Option<Read>,
    repositories: Option<&Path>,
) -> FileReport {
    let fail = |e: &String| {
        let mut r = FileReport::error(file, None, e.clone());
        r.load = load.map(|(f, _)| f.into());
        r.binding = binding.map(|(f, _)| f.into());
        r
    };
    let profile = match load {
        Some((f, Ok(p))) => Some((f, p)),
        Some((_, Err(e))) => return fail(e),
        None => None,
    };
    let bound = match binding {
        Some((f, Ok(b))) => Some((f, b)),
        Some((_, Err(e))) => return fail(e),
        None => None,
    };
    match crate::yaml::load(Path::new(file)) {
        Ok((doc, _)) => report_against(file, &doc, strict, profile, bound, repositories),
        Err(e) => FileReport::error(file, None, e),
    }
}

/// Each violation as a refused entry of `step`, by rule name.
pub fn refuse(report: &FileReport, step: &mut Step) {
    for v in report.violations() {
        step.refuse(&v.path, v.rule, &v.message);
    }
}

pub fn print_json(reports: &[FileReport]) -> Result<(), String> {
    println!(
        "{}",
        serde_json::to_string_pretty(reports).map_err(|e| e.to_string())?
    );
    Ok(())
}

/// The flags of `cloudspec check` and its documents. In a single run a word that is no flag is
/// a document; in a batch any other flag is an error.
struct Flags<'a> {
    json: bool,
    strict: bool,
    batch: bool,
    /// `--binding-beside`: in a batch, each document with the binding beside it.
    beside: bool,
    load: Option<&'a str>,
    binding: Option<&'a str>,
    /// `--known`: the list of accepted violations (`known.rs`).
    known: Option<&'a str>,
    /// `--repositories`: the directory of local clones (`remote.rs`).
    repositories: Option<&'a str>,
    files: Vec<&'a str>,
}

/// The flags that take a value.
const VALUED: [&str; 4] = ["--load", "--binding", "--known", "--repositories"];

fn flags(args: &[String]) -> Result<Flags<'_>, String> {
    let mut f = Flags {
        json: false,
        strict: false,
        batch: false,
        beside: false,
        load: None,
        binding: None,
        known: None,
        repositories: None,
        files: Vec::new(),
    };
    let batch = args.iter().any(|a| a == "--batch");
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        match a {
            "--json" => f.json = true,
            "--strict" => f.strict = true,
            "--batch" => f.batch = true,
            "--binding-beside" => f.beside = true,
            _ if VALUED.contains(&a) => {
                let v = args
                    .get(i + 1)
                    .ok_or(format!("check: {a} <file>\n{}", crate::USAGE))?;
                match a {
                    "--load" => f.load = Some(v),
                    "--binding" => f.binding = Some(v),
                    "--known" => f.known = Some(v),
                    _ => f.repositories = Some(v),
                }
                i += 1;
            }
            _ if batch && a.starts_with("--") => {
                return Err(format!("check --batch: unknown flag {a}\n{}", crate::USAGE));
            }
            _ => f.files.push(a),
        }
        i += 1;
    }
    if f.batch {
        if f.load.is_some() {
            return Err(format!(
                "check --batch: unknown flag --load\n{}",
                crate::USAGE
            ));
        }
        if f.binding.is_some() {
            return Err(format!(
                "check --batch takes the binding beside each path (--binding-beside, <name>.binding.yaml), not one --binding\n{}",
                crate::USAGE
            ));
        }
        if !f.json {
            return Err(format!("check --batch needs --json\n{}", crate::USAGE));
        }
        if f.files.is_empty() {
            return Err(format!("check --batch: no path\n{}", crate::USAGE));
        }
    } else {
        if f.beside {
            return Err(format!(
                "check: --binding-beside is a flag of --batch; a single run names its --binding\n{}",
                crate::USAGE
            ));
        }
        if f.files.is_empty() {
            return Err(crate::USAGE.into());
        }
    }
    Ok(f)
}

/// The binding beside an architecture `<dir>/<name>.yaml`: `<dir>/<name>.binding.yaml`, when
/// that file exists.
fn beside(file: &str) -> Option<String> {
    let p = Path::new(file);
    let stem = p.file_name()?.to_str()?.strip_suffix(".yaml")?;
    let b = p.with_file_name(format!("{stem}.binding.yaml"));
    b.is_file().then(|| b.to_string_lossy().into_owned())
}

/// `cloudspec check --json [--strict] --batch [--binding-beside] <path>...`: one answer
/// `{"results": [...]}`, one entry per path in argument order, each entry the object `check
/// --json <path>` prints for that path alone (an unreadable or unparsable file is its `{file,
/// format: null, valid: false, error}`); with `--binding-beside`, the object `check --json --binding
/// <name>.binding.yaml <path>` prints when that file lies beside the path, else the one without
/// a binding. With `--known`, each entry is held to the list (every entry naming its `file`).
/// Exit 0 when every entry is valid, 1 otherwise; no path, no `--json`, one `--binding`, a
/// fault of the list or any other flag is an error (exit 2) with nothing on stdout.
fn batch(f: &Flags) -> Result<ExitCode, String> {
    let list = f.known.map(|k| known::read(k, true)).transpose()?;
    let mut results: Vec<FileReport> = f
        .files
        .iter()
        .map(|file| {
            let path = if f.beside { beside(file) } else { None };
            let read = path.as_deref().map(|p| (p, read_input(p, true)));
            report_file(
                file,
                f.strict,
                None,
                read.as_ref().map(|(p, r)| (*p, r)),
                f.repositories.map(Path::new),
            )
        })
        .collect();
    if let Some(list) = &list {
        for r in &mut results {
            known::apply(r, list);
        }
    }
    // A struct, not a `Value`: each entry keeps the field order of the single answer.
    #[derive(Serialize)]
    struct Answer<'a> {
        results: &'a [FileReport],
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&Answer { results: &results }).map_err(|e| e.to_string())?
    );
    Ok(if results.iter().all(|r| r.valid) {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

/// `cloudspec check [--json] [--strict] [--load <profile>] [--binding <file>]
/// <architecture>...`: exit 0 when every file is valid, 1 otherwise. A warning leaves a file
/// valid; with `--strict` it is a violation. With `--load`, each architecture is checked against
/// the load profile too; with `--binding`, against the binding (the rules of `binding.rs`),
/// which otherwise do not run; with `--known`, each report is held to the list of accepted
/// violations (`known.rs`). With `--batch`: `batch`.
pub fn cmd(args: &[String]) -> Result<ExitCode, String> {
    let f = flags(args)?;
    if f.batch {
        return batch(&f);
    }
    let profile = f
        .load
        .map(|p| (p, crate::yaml::load(Path::new(p)).map(|(doc, _)| doc)));
    let binding = f.binding.map(|p| (p, read_input(p, true)));
    let list = f.known.map(|k| known::read(k, false)).transpose()?;
    let mut reports: Vec<FileReport> = f
        .files
        .iter()
        .map(|file| {
            report_file(
                file,
                f.strict,
                profile.as_ref().map(|(p, r)| (*p, r)),
                binding.as_ref().map(|(p, r)| (*p, r)),
                f.repositories.map(Path::new),
            )
        })
        .collect();
    if let Some(list) = &list {
        for r in &mut reports {
            known::apply(r, list);
        }
    }
    if f.json {
        print_json(&reports)?;
    } else {
        for r in &reports {
            match &r.error {
                Some(e) => println!("{}: error: {e}", r.file),
                None if r.valid && r.warnings().is_empty() => println!("{}: valid", r.file),
                None if r.valid => {
                    let n = r.warnings().len();
                    let s = if n == 1 { "" } else { "s" };
                    println!("{}: valid, {n} warning{s}", r.file);
                }
                None => {
                    for v in r.violations() {
                        println!("{}: {} [{}]: {}", r.file, v.subject, v.rule, v.message);
                    }
                }
            }
            for w in r.warnings() {
                println!(
                    "{}: {} [{}] warning: {}",
                    r.file, w.subject, w.rule, w.message
                );
            }
            for k in r.known.iter().flatten() {
                let v = &k.violation;
                println!("{}: {} [{}] known: {}", r.file, v.subject, v.rule, k.reason);
            }
            for s in r.stale.iter().flatten() {
                println!(
                    "{}: {} [{}] stale: {}; the check no longer reports it",
                    r.file, s.subject, s.rule, s.reason
                );
            }
            if let Some(rules) = &r.not_run {
                println!(
                    "{}: not run without --binding: {}",
                    r.file,
                    rules.join(", ")
                );
            }
        }
    }
    Ok(if reports.iter().all(|r| r.valid) {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}
