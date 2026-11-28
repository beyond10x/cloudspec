//! The views the system invariants and the traffic routing read, and the actor a `node_loss`
//! fault silences by default, found in the loaded spec by their short name: the last segment of
//! `<system>.<domain>.<Name>`. Which domain declares one is the spec's own choice (a spec
//! vendored under another system name, or one whose domains were split or renamed, keeps the
//! short names), so no system or domain name is written here.
//!
//! A short name no domain declares, one more than one domain declares, or a view whose parameters
//! the reader cannot bind does not run what reads it: a default invariant or a routing is skipped
//! and reported with the reason, an invariant asked for by name is an error that gives it.
//! Nothing passes because its view is absent.

use std::collections::{BTreeMap, BTreeSet};

use ess_compiler::EssIr;
use serde::Serialize;
use serde_json::json;

use crate::coverage::Coverage;

/// A view of the loaded spec, found by its short name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct View {
    /// Its qualified name, `<system>.<domain>.<Name>`.
    pub name: String,
    /// The entity it projects, qualified (its lifecycle says which states are terminal).
    pub source: String,
    /// The parameters a read must give, in declaration order.
    pub params: Vec<String>,
    /// The fields of a row.
    pub fields: Vec<String>,
}

/// Why a short name gives no usable view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lack {
    /// No domain of the spec declares it.
    Absent(String),
    /// It is declared more than once, or its parameters cannot be bound: the sentence says which.
    Unusable(String),
}

fn short(name: &str) -> &str {
    name.rsplit('.').next().unwrap_or(name)
}

/// The view of `ir` whose short name is `name`, in whichever domain declares it.
pub fn find_view(ir: &EssIr, name: &str) -> Result<View, Lack> {
    let found: Vec<View> = ir
        .views()
        .iter()
        .filter(|(q, _)| short(&q.to_string()) == name)
        .map(|(q, v)| View {
            name: q.to_string(),
            source: v.source.name().to_string(),
            params: v.params.iter().map(|p| p.name.clone()).collect(),
            fields: v.fields.iter().map(|f| f.name.clone()).collect(),
        })
        .collect();
    match found.len() {
        0 => Err(Lack::Absent(name.to_owned())),
        1 => Ok(found.into_iter().next().expect("one")),
        _ => Err(Lack::Unusable(format!(
            "view {name} is declared in more than one domain ({})",
            found
                .iter()
                .map(|v| v.name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ))),
    }
}

/// The actor of `ir` whose short name is `name`, qualified.
pub fn find_actor(ir: &EssIr, name: &str) -> Result<String, Lack> {
    let found: Vec<String> = ir
        .actors()
        .keys()
        .map(ToString::to_string)
        .filter(|q| short(q) == name)
        .collect();
    match found.len() {
        0 => Err(Lack::Absent(name.to_owned())),
        1 => Ok(found.into_iter().next().expect("one")),
        _ => Err(Lack::Unusable(format!(
            "actor {name} is declared in more than one domain ({})",
            found.join(", ")
        ))),
    }
}

/// The parameters of `view` that `given` does not hold, as a sentence naming `by`, the source of
/// the values; `None` when every one is bound.
fn unbound(view: &View, given: &BTreeSet<String>, by: &str) -> Option<String> {
    let missing: Vec<&str> = view
        .params
        .iter()
        .filter(|p| !given.contains(*p))
        .map(String::as_str)
        .collect();
    (!missing.is_empty()).then(|| {
        format!(
            "view {} takes parameter {}, which {by} does not give",
            view.name,
            missing
                .iter()
                .map(|p| format!("`{p}`"))
                .collect::<Vec<_>>()
                .join(", ")
        )
    })
}

/// The short names of the views an invariant reads. `idempotency` reads none: it compares the
/// whole store before and after a second send.
pub fn invariant_views(name: &str) -> &'static [&'static str] {
    match name {
        "no-double-placement" => &["Assignments"],
        "quota-conservation" => &["QuotaIndex"],
        "tenant-isolation" => &["Assignments", "PlacementDecisions"],
        "closed-link" => &["PlacementDecisions", "TopologyLinks"],
        _ => &[],
    }
}

/// The fields of a row of `PlacementDecisions` that name the formation a placement belongs to,
/// in the order they are looked for: weft's `formation_id`, or the formation's workload-identity
/// prefix `formation_path`, as blocks/ names a formation below the composition (layer 9).
pub const PLACEMENT_KEYS: [&str; 2] = ["formation_id", "formation_path"];

/// The first of [`PLACEMENT_KEYS`] that `decisions` declares as a field.
pub fn placement_key(decisions: &View) -> Option<&'static str> {
    PLACEMENT_KEYS
        .into_iter()
        .find(|k| decisions.fields.iter().any(|f| f == k))
}

/// The views `invariant` reads, by short name, or every reason it cannot run. Each view is read
/// whole, so it may take no parameter; `TopologyLinks` (closed-link) takes its parameters from a
/// row of `PlacementDecisions` by name (an `account_id` or a `topology_id` both rows carry).
pub fn invariant_reads(
    ir: &EssIr,
    invariant: &str,
) -> Result<BTreeMap<&'static str, View>, Vec<Lack>> {
    let mut views = BTreeMap::new();
    let mut lacks = Vec::new();
    for name in invariant_views(invariant) {
        match find_view(ir, name) {
            Ok(v) => {
                views.insert(*name, v);
            }
            Err(l) => lacks.push(l),
        }
    }
    for name in invariant_views(invariant) {
        let Some(v) = views.get(name) else { continue };
        if *name == "PlacementDecisions" && placement_key(v).is_none() {
            lacks.push(Lack::Unusable(format!(
                "view {} declares none of {}, which closed-link groups placements by",
                v.name,
                PLACEMENT_KEYS
                    .iter()
                    .map(|k| format!("`{k}`"))
                    .collect::<Vec<_>>()
                    .join(", ")
            )));
        }
        let problem = if *name == "TopologyLinks" {
            match views.get("PlacementDecisions") {
                Some(d) => unbound(
                    v,
                    &d.fields.iter().cloned().collect(),
                    &format!("a row of {}", d.name),
                ),
                None => None,
            }
        } else {
            unbound(v, &BTreeSet::new(), "the invariant, which reads every row,")
        };
        if let Some(p) = problem {
            lacks.push(Lack::Unusable(p));
        }
    }
    if lacks.is_empty() {
        Ok(views)
    } else {
        Err(lacks)
    }
}

/// The short names of the views a traffic with a `pattern` and a `formation` reads to route its
/// messages and count the topology links they cross. `ClusterNodePools` is read too where the spec
/// declares it ([`TRAFFIC_OPTIONAL`]).
pub const TRAFFIC_VIEWS: [&str; 8] = [
    "FormationComponents",
    "FormationLinks",
    "FormationWorkloads",
    "InstanceList",
    "Topologies",
    "TopologyGroups",
    "TopologyLinks",
    "Nodes",
];

/// Read by the routing where the spec declares it: a topology group whose `node_pools` name
/// cluster node pools maps them to node pools through it. Without it a group names node pools.
pub const TRAFFIC_OPTIONAL: [&str; 1] = ["ClusterNodePools"];

/// The views the traffic routing reads, by short name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Routing {
    pub views: BTreeMap<&'static str, View>,
}

impl Routing {
    pub fn get(&self, name: &str) -> Option<&View> {
        self.views.get(name)
    }
}

/// The routing views of `ir`: those found, the short names no domain declares, and the names that
/// are declared more than once (a sentence each).
pub fn routing_views(ir: &EssIr) -> (Routing, Vec<String>, Vec<String>) {
    let mut routing = Routing::default();
    let (mut missing, mut problems) = (Vec::new(), Vec::new());
    for name in TRAFFIC_VIEWS {
        match find_view(ir, name) {
            Ok(v) => {
                routing.views.insert(name, v);
            }
            Err(Lack::Absent(n)) => missing.push(n),
            Err(Lack::Unusable(p)) => problems.push(p),
        }
    }
    for name in TRAFFIC_OPTIONAL {
        match find_view(ir, name) {
            Ok(v) => {
                routing.views.insert(name, v);
            }
            Err(Lack::Absent(_)) => {}
            Err(Lack::Unusable(p)) => problems.push(p),
        }
    }
    (routing, missing, problems)
}

/// The parameters of the routing views that a traffic giving the names `scope` (its `scope:`
/// keys, `account_id` for `account:`) cannot bind, a sentence each. A view's parameters are bound
/// by name: the formation's views (`FormationComponents`, `FormationLinks`, `FormationWorkloads`)
/// from `formation_id` and the scope, `InstanceList` from a row of `FormationWorkloads`,
/// `Topologies`, `Nodes` and `ClusterNodePools` from the scope, `TopologyGroups` and
/// `TopologyLinks` from a row of `Topologies` and the scope.
pub fn routing_unbound(routing: &Routing, scope: &BTreeSet<String>) -> Vec<String> {
    let fields_of = |name: &str| -> BTreeSet<String> {
        routing
            .get(name)
            .map(|v| v.fields.iter().cloned().collect())
            .unwrap_or_default()
    };
    let with = |mut s: BTreeSet<String>| {
        s.extend(scope.iter().cloned());
        s
    };
    let mut out = Vec::new();
    for (name, view) in &routing.views {
        let (given, by) = match *name {
            "FormationComponents" | "FormationLinks" | "FormationWorkloads" => (
                with(["formation_id".to_owned()].into()),
                "the traffic's formation or scope".to_owned(),
            ),
            "InstanceList" => (
                with(fields_of("FormationWorkloads")),
                "a row of FormationWorkloads or the traffic's scope".to_owned(),
            ),
            "TopologyGroups" | "TopologyLinks" => (
                with(fields_of("Topologies")),
                "a row of Topologies or the traffic's scope".to_owned(),
            ),
            _ => (with(BTreeSet::new()), "the traffic's scope".to_owned()),
        };
        out.extend(unbound(view, &given, &by));
    }
    out
}

/// What did not run because the spec lacks views it reads, or cannot bind their parameters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Skipped {
    /// `invariant` or `traffic`.
    pub kind: String,
    /// The invariant, or the traffic's name.
    pub name: String,
    /// The short names of the views no domain of the spec declares.
    pub missing: Vec<String>,
    /// Every other reason, a sentence each: a view declared in more than one domain, a parameter
    /// nothing binds.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub problems: Vec<String>,
}

impl Skipped {
    fn from_lacks(kind: &str, name: &str, lacks: Vec<Lack>) -> Self {
        let (mut missing, mut problems) = (Vec::new(), Vec::new());
        for l in lacks {
            match l {
                Lack::Absent(n) => missing.push(n),
                Lack::Unusable(p) => problems.push(p),
            }
        }
        Skipped {
            kind: kind.into(),
            name: name.into(),
            missing,
            problems,
        }
    }

    pub fn line(&self) -> String {
        let mut why = Vec::new();
        if !self.missing.is_empty() {
            why.push(format!(
                "the spec has no view {} in any domain",
                self.missing.join(", ")
            ));
        }
        why.extend(self.problems.iter().cloned());
        format!("{} {} skipped: {}", self.kind, self.name, why.join("; "))
    }
}

/// Splits `wanted` into the invariants the spec has every view for and those it lacks one of.
/// `explicit` names where the list was asked for by name (`--invariants`, an experiment's
/// `invariants:`): then a lacking invariant is an error giving every reason, not a skip.
pub fn resolve_invariants(
    ir: &EssIr,
    wanted: &BTreeSet<String>,
    explicit: Option<&str>,
) -> Result<(BTreeSet<String>, Vec<Skipped>), String> {
    let mut run = BTreeSet::new();
    let mut skipped = Vec::new();
    for name in wanted {
        let lacks = match invariant_reads(ir, name) {
            Ok(_) => {
                run.insert(name.clone());
                continue;
            }
            Err(lacks) => lacks,
        };
        let s = Skipped::from_lacks("invariant", name, lacks);
        if let Some(source) = explicit {
            let mut why = Vec::new();
            if !s.missing.is_empty() {
                why.push(format!(
                    "reads view {}, which the spec of system `{}` does not declare in any domain",
                    s.missing.join(", "),
                    ir.system()
                ));
            }
            why.extend(s.problems.iter().map(|p| format!("cannot run: {p}")));
            return Err(format!("{source}: invariant `{name}` {}", why.join("; ")));
        }
        skipped.push(s);
    }
    Ok((run, skipped))
}

/// A traffic's routing left out, with the missing views and the other reasons.
pub fn skipped_traffic(name: &str, missing: Vec<String>, problems: Vec<String>) -> Skipped {
    Skipped {
        kind: "traffic".into(),
        name: name.into(),
        missing,
        problems,
    }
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
