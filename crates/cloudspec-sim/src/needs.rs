//! The views the system invariants and the traffic routing read, named relative to the system
//! of the loaded spec (`<system>.<domain>.<View>`, the system from `system:` of its
//! `system.yaml`). A spec that lacks one of them does not run what reads it: a default invariant
//! or a routing is skipped and reported by name, an invariant asked for by name is an error that
//! names the missing view. Nothing passes because its view is absent.

use std::collections::BTreeSet;

use ess_domain::name::QualifiedName;
use serde::Serialize;
use serde_json::json;

use crate::catalog::Catalog;
use crate::coverage::Coverage;

/// The views an invariant reads, relative to the system. `idempotency` reads none: it compares
/// the whole store before and after a second send.
pub fn invariant_views(name: &str) -> &'static [&'static str] {
    match name {
        "no-double-placement" => &["nodes.Assignments"],
        "quota-conservation" => &["accounts.QuotaIndex"],
        "tenant-isolation" => &["nodes.Assignments", "scheduling.PlacementDecisions"],
        "closed-link" => &["scheduling.PlacementDecisions", "cluster.TopologyLinks"],
        _ => &[],
    }
}

/// The views a traffic with a `pattern` and a `formation` reads to route its messages and count
/// the topology links they cross.
pub const TRAFFIC_VIEWS: [&str; 9] = [
    "formations.FormationComponents",
    "formations.FormationLinks",
    "workloads.WorkloadList",
    "workloads.InstanceList",
    "cluster.ClusterNodePools",
    "cluster.Topologies",
    "cluster.TopologyGroups",
    "cluster.TopologyLinks",
    "infrastructure.Nodes",
];

/// `rel` (`<domain>.<Name>`) under the system of the loaded spec.
pub fn qualified(cat: &Catalog, rel: &str) -> String {
    format!("{}.{rel}", cat.ir.system())
}

/// The views of `rels` the spec does not declare, qualified.
pub fn missing_views(cat: &Catalog, rels: &[&str]) -> Vec<String> {
    rels.iter()
        .map(|rel| qualified(cat, rel))
        .filter(|name| {
            QualifiedName::new(name.as_str())
                .map(|q| !cat.ir.views().contains_key(&q))
                .unwrap_or(true)
        })
        .collect()
}

/// What did not run because the spec lacks views it reads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Skipped {
    /// `invariant` or `traffic`.
    pub kind: String,
    /// The invariant, or the traffic's name.
    pub name: String,
    /// The views the spec lacks, qualified.
    pub missing: Vec<String>,
}

impl Skipped {
    pub fn line(&self) -> String {
        format!(
            "{} {} skipped: the spec has no view {}",
            self.kind,
            self.name,
            self.missing.join(", ")
        )
    }
}

/// Splits `wanted` into the invariants the spec has every view for and those it lacks one of.
/// `explicit` names where the list was asked for by name (`--invariants`, an experiment's
/// `invariants:`): then a lacking invariant is an error naming its missing views, not a skip.
pub fn resolve_invariants(
    cat: &Catalog,
    wanted: &BTreeSet<String>,
    explicit: Option<&str>,
) -> Result<(BTreeSet<String>, Vec<Skipped>), String> {
    let mut run = BTreeSet::new();
    let mut skipped = Vec::new();
    for name in wanted {
        let missing = missing_views(cat, invariant_views(name));
        if missing.is_empty() {
            run.insert(name.clone());
            continue;
        }
        if let Some(source) = explicit {
            return Err(format!(
                "{source}: invariant `{name}` reads view {}, which the spec of system `{}` does not declare",
                missing.join(", "),
                cat.ir.system()
            ));
        }
        skipped.push(Skipped {
            kind: "invariant".into(),
            name: name.clone(),
            missing,
        });
    }
    Ok((run, skipped))
}

/// Records `skipped` in the run's `info.skipped` (`result.json`, the page) and prints one line
/// each. Nothing is recorded when nothing was skipped.
pub fn report(cov: &Coverage, skipped: &[Skipped]) {
    if skipped.is_empty() {
        return;
    }
    for s in skipped {
        eprintln!("cloudspec-sim: {}", s.line());
    }
    let mut inner = cov.inner.lock().expect("coverage");
    inner.info.insert("skipped".into(), json!(skipped));
}
