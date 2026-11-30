//! Inbound translator: a directory of rendered Kubernetes manifests to `cloudspec-architecture/2`
//! (`story:translate-in-helm`). A Helm chart is rendered with its values before (`helm template`),
//! outside cloudspec; this translator reads what came out.
//!
//! Every `.yaml` and `.yml` file under the directory is read, in the order of its path, each
//! document of it and each item of a `List`. The source digest is the sha256 of the lines
//! `<sha256 of the file>  <path>` of every file read, the form `sha256sum` prints. An object with no
//! `metadata.namespace` is in namespace `default`, unless its kind has no namespace (a Namespace, a
//! cluster role, a resource definition: `cluster: true` in the kinds table).
//!
//! What a kind becomes is decided by its `apiVersion` and `kind` in the kinds table
//! (`translation/kubernetes-kinds.yaml`, [`super::kinds`], read once per run, listed in the
//! coverage report with its digest and every ignored row): a construct of the architecture, a
//! field of the binding (a loss: no binding is written), or ignored with a reason; any other kind,
//! a custom resource above all, is `foreign` and refused by name. The constructs:
//!
//! - a namespace (a Namespace object, or a namespace objects name) is a `scope` part; when each
//!   of its workloads names a pool (`node.pool`, below), the scope allows those pools
//!   (`placement.pools`, in the order the workloads first name them) and each workload keeps its
//!   own;
//! - a workload object is a `workloads` part of kind `service`, named after the object, a name
//!   that is no RFC 1123 label (a dot, over 63 characters) under its label as a Secret name
//!   ([`label_of`], `story:part-name-form`, `docs/layers/kubernetes-manifests.md` § Part names),
//!   its entry a loss with `renamed`, and two workloads of one label refused
//!   (`part_name_collision`): a
//!   Deployment or a StatefulSet of shape `service` (`replicas`), a DaemonSet of shape `daemon` (no
//!   `replicas`), a Job of shape `job` (`replicas` its `parallelism`), a CronJob of shape `schedule`
//!   with its `schedule` as `calendar`. Of the pod: the first container (a second one, a sidecar,
//!   is a loss); its image by digest as `image`, else a need on `container_registry` by name and
//!   tag, with loss; its container ports (TCP, UDP, both on one number), its probes as checks
//!   (`readinessProbe` `ready`, `livenessProbe` `alive`, `startupProbe` `startup`; `httpGet`
//!   `http`, `tcpSocket` `tcp`, `exec` `exec`, a port by name resolved to its number), its
//!   requests as `claims` and each
//!   limit above its request as `limits` (cpu in millicores, memory in MiB, rounded up with
//!   loss), its `env` as `environment` (a text; a Secret key by name, never a value; a ConfigMap
//!   key as the text it holds), `envFrom` Secrets as `secrets` and ConfigMaps as variables, its
//!   `args`, its Secret volumes as `secret_files`, its host directories as `volumes` and its
//!   `emptyDir` volumes as `scratch` (`sizeLimit` as `size`, `Memory` as `medium: memory`);
//!   `nodeSelector` and the one term of a required node affinity on `kubernetes.io/arch` as
//!   `node.arch` and on `cloudspec/pool` (the label `generate kubernetes` writes) as `node.pool`,
//!   with `--pools` the pool whose `label_value` the value is (`story:pool-label-value`, a value
//!   no pool declares a loss naming it, refused as `pool_undeclared` under `--strict-pools`), the
//!   pool of the first `--node-group-label` in the order given whose value a pool declares
//!   (`story:translate-strict-pools`), any other node label (a provider's node group) a loss; its
//!   tolerations as `tolerations`, but a toleration every workload of the namespace carries as
//!   the scope's `tolerations` (`story:scope-tolerations`); under `--scope-tolerations admission`
//!   the scope's tolerations are those of the scope of that name in `--pools` instead, and each
//!   workload keeps its pods' own;
//!   `hostNetwork: true` as `network: host`, the binding grant it needs listed once in the
//!   coverage (`binding: grants.host_network`, with loss: no binding is written);
//!   `automountServiceAccountToken: true` (on the pod, else on its ServiceAccount) as a need on
//!   `cluster_api`; a StatefulSet's claim templates as `resources` volumes `per` the workload;
//! - `spread`: a required or preferred pod anti-affinity on `kubernetes.io/hostname` against the
//!   workload's own pods is `{over: node}`, a topology spread constraint on
//!   `topology.kubernetes.io/zone` `{over: zone}`, required with `DoNotSchedule`;
//! - `node.apart` (`story:workload-node-separation`): a required pod anti-affinity on
//!   `kubernetes.io/hostname` whose selector requires one label (one `matchLabels` pair, or one
//!   `In` of one value) that the pods of another workload carry, in the namespaces the term
//!   reaches, or that is the label `cloudspec/apart-<class>: <class>` `generate kubernetes`
//!   writes, is the class named by the label's value; a value that is no class is a loss;
//! - a Service adds its ports to the workloads it selects: the number the pod serves (its
//!   `targetPort`), the Service port as `published` when it differs, its name and its
//!   `appProtocol`; a UDP port as `udp`, a number on TCP and UDP as `tcp_udp` (named `<n>` from
//!   the pair `<n>-tcp`, `<n>-udp`); the headless Service that governs a StatefulSet adds nothing;
//!   a `NodePort` Service puts its workloads on the `border`; a `LoadBalancer` Service is an
//!   endpoint of its own name (`<name>-endpoint` when a workload has the name), `layer: l4`,
//!   `dedicated: true`, `visibility: public`, with the protocol its ports share, on the `border`
//!   and linked to the workloads it selects;
//! - an Ingress puts the workloads of the Services it routes to on the `border`; its hosts and paths
//!   are a loss;
//! - a PersistentVolumeClaim mounted by exactly one workload is a `resources` volume `in` that
//!   workload, mounted where it mounts it; one mounted by several workloads, or by none, a volume
//!   in its scope, which workloads mount it a loss;
//! - a NetworkPolicy: a rule between the pods of two workloads is a link between them, one link
//!   per pair whatever the number of rules; an `ipBlock` an egress gives is an `egress` entry of
//!   the address; the cluster's resolver is no link; an ingress rule on UDP `port` to `endPort`
//!   makes the container's UDP ports of that run one `udp_range`;
//! - a ConfigMap, a Secret and a ServiceAccount are listed with the workloads that read them; a
//!   Secret's values are never read. A Secret name that is no DNS label (a dot, over 63
//!   characters) is written under its label ([`label_of`], `story:translate-secret-names`,
//!   `docs/layers/kubernetes-manifests.md` § Secret names), the Secret's entry a loss with
//!   `renamed`; two names of one label in a namespace are refused (`secret_name_collision`) and
//!   no reference to either is written.
//!
//! Every object is listed in the coverage report, and every field of a pod this slice does not
//! read as a loss by its path. A refused object is left out and the run exits 1, or 3 when its
//! rule is one of `--fail-on` ([`REFUSALS`] or a rule of the check). The same input
//! gives the same bytes.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use serde_norway::{Mapping, Value};

use super::{kinds, lenient};
use crate::cover::Step;
use crate::yaml::{at, entries, list, map, n, s, seq, str_at, text};

/// The source format of the coverage step and of every `source`.
pub const FORMAT: &str = "kubernetes-manifests";

/// The name of the translation step.
const STEP: &str = "translate kubernetes";

/// The node labels of a host and of a zone, the topology keys of a spread.
const HOST_LABEL: &str = "kubernetes.io/hostname";
const ZONE_LABEL: &str = "topology.kubernetes.io/zone";

/// The label of a namespace's own name.
const NS_LABEL: &str = "kubernetes.io/metadata.name";

/// The node label of a node's processor, and the node label of the pool `generate kubernetes`
/// writes (`cloudspec/pool: <name>` on the nodes of pool `<name>`).
const ARCH_LABEL: &str = "kubernetes.io/arch";
const POOL_LABEL: &str = "cloudspec/pool";

/// The rules a refusal of this translator names, sorted; beside them a translation refuses each
/// violation of the architecture check by its rule. `--fail-on` accepts these and the check's
/// (`story:translate-fail-on`); a test holds the list to the refusals of this file.
pub const REFUSALS: [&str; 9] = [
    "declared_twice",
    "foreign",
    "object_form",
    "part_name_collision",
    "part_name_form",
    "part_name_taken",
    "pool_undeclared",
    "secret_name_collision",
    "secret_name_form",
];

/// What the command line adds to a run: the namespace of an object that names none (`default`
/// when not given), the node labels whose value is a pool (`--node-group-label`), and the node
/// pools of `--pools <architecture>` as (label value, pool name) (`story:pool-label-value`), and
/// whether a value no pool declares is refused (`--strict-pools`, `story:translate-strict-pools`),
/// and under `--scope-tolerations admission` the tolerations of each scope of that architecture,
/// by scope name (`story:scope-tolerations`).
pub struct Options {
    pub namespace: String,
    pub node_group_labels: Vec<String>,
    pub pools: Option<Vec<(String, String)>>,
    pub strict_pools: bool,
    pub site_tolerations: Option<Vec<(String, Vec<Value>)>>,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            namespace: "default".into(),
            node_group_labels: Vec::new(),
            pools: None,
            strict_pools: false,
            site_tolerations: None,
        }
    }
}

/// One object of the input.
pub struct Obj {
    pub api: String,
    pub kind: String,
    pub name: String,
    pub ns: Option<String>,
    pub doc: Value,
    /// The keys given twice in the object, by their path; the last value is kept.
    pub dups: Vec<String>,
}

impl Obj {
    /// `<Kind> <namespace>/<name>`, or `<Kind> <name>` with no namespace.
    pub fn id(&self) -> String {
        match &self.ns {
            Some(ns) => format!("{} {ns}/{}", self.kind, self.name),
            None => format!("{} {}", self.kind, self.name),
        }
    }
}

/// What a kind becomes.
#[derive(Clone)]
pub enum Row {
    /// A construct of the architecture, with the shape of a workload.
    Construct {
        construct: String,
        shape: Option<String>,
    },
    /// A field of the binding, which this translator does not write.
    Binding(String),
    /// No meaning in an architecture, with the reason.
    Ignored(String),
}

/// Every object under `dir` and the digest of the files read.
pub fn read(dir: &Path, opts: &Options) -> Result<(Vec<Obj>, String), String> {
    let table = kinds::get()?;
    if !dir.is_dir() {
        return Err(format!("{}: not a directory", dir.display()));
    }
    let mut paths = Vec::new();
    walk(dir, "", &mut paths)?;
    paths.sort();
    let mut sums = String::new();
    let mut objs = Vec::new();
    for rel in &paths {
        let path = dir.join(rel);
        let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let digest = crate::yaml::sha256(&bytes);
        let _ = writeln!(sums, "{}  {rel}", digest.trim_start_matches("sha256:"));
        let body = String::from_utf8(bytes).map_err(|e| format!("{rel}: {e}"))?;
        for (doc, dups) in lenient::documents(&body).map_err(|e| format!("{rel}: {e}"))? {
            if doc.is_null() {
                continue;
            }
            let items: Vec<(Value, Vec<String>)> = if str_at(&doc, &["kind"]) == Some("List") {
                seq(doc.get("items"))
                    .iter()
                    .enumerate()
                    .map(|(i, x)| {
                        let pre = format!("items[{i}].");
                        let own = dups
                            .iter()
                            .filter_map(|p| p.strip_prefix(&pre).map(String::from))
                            .collect();
                        (x.clone(), own)
                    })
                    .collect()
            } else {
                vec![(doc, dups)]
            };
            for (d, dups) in items {
                let (Some(api), Some(kind), Some(name)) = (
                    str_at(&d, &["apiVersion"]),
                    str_at(&d, &["kind"]),
                    str_at(&d, &["metadata", "name"]),
                ) else {
                    return Err(format!(
                        "{rel}: an object without apiVersion, kind or metadata.name"
                    ));
                };
                let ns = match str_at(&d, &["metadata", "namespace"]) {
                    Some(x) => Some(x.to_owned()),
                    None => match table.row(api, kind) {
                        Some(e) if !e.cluster => Some(opts.namespace.clone()),
                        _ => None,
                    },
                };
                objs.push(Obj {
                    api: api.into(),
                    kind: kind.into(),
                    name: name.into(),
                    ns,
                    doc: d.clone(),
                    dups,
                });
            }
        }
    }
    Ok((objs, crate::yaml::sha256(sums.as_bytes())))
}

/// The `.yaml` and `.yml` files under `dir`, by their path from the root, `/` between segments.
fn walk(root: &Path, rel: &str, out: &mut Vec<String>) -> Result<(), String> {
    let dir = root.join(rel);
    for e in std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let e = e.map_err(|e| format!("{}: {e}", dir.display()))?;
        let name = e.file_name().to_string_lossy().into_owned();
        let sub = if rel.is_empty() {
            name.clone()
        } else {
            format!("{rel}/{name}")
        };
        let path = e.path();
        if path.is_dir() {
            walk(root, &sub, out)?;
        } else if name.ends_with(".yaml") || name.ends_with(".yml") {
            out.push(sub);
        }
    }
    Ok(())
}

fn source(digest: &str, path: &str) -> Value {
    map([
        ("format", s(FORMAT)),
        ("digest", s(digest)),
        ("path", s(path)),
    ])
}

/// The string pairs of a label map.
fn labels(v: Option<&Value>) -> Vec<(String, String)> {
    entries(v)
        .into_iter()
        .filter_map(|(k, v)| Some((k.to_owned(), text(v)?)))
        .collect()
}

/// Whether every pair of a selector is among the labels.
fn selects(selector: &[(String, String)], labels: &[(String, String)]) -> bool {
    selector.iter().all(|p| labels.contains(p))
}

/// The pod template of a workload object of a shape: whether the object is a bare Pod (its own
/// template), the path of the template and the template.
fn pod_template<'o>(o: &'o Obj, shape: &str) -> (bool, &'static str, Option<&'o Value>) {
    let spec = o.doc.get("spec");
    let bare = shape == "service"
        && spec.is_some_and(|x| x.get("containers").is_some() && x.get("template").is_none());
    if bare {
        (true, "", Some(&o.doc))
    } else if shape == "schedule" {
        (
            false,
            "spec.jobTemplate.spec.template",
            spec.and_then(|x| at(x, &["jobTemplate", "spec", "template"])),
        )
    } else {
        (false, "spec.template", spec.and_then(|x| x.get("template")))
    }
}

/// The one label a pod selector of a class requires (`story:workload-node-separation`): one pair
/// of `matchLabels`, or one `matchExpressions` term of operator `In` with one value, and nothing
/// else.
fn class_label(sel: Option<&Value>) -> Option<(String, String)> {
    let sel = sel?;
    let mut pairs = labels(sel.get("matchLabels"));
    for (k, _) in entries(Some(sel)) {
        if !matches!(k, "matchLabels" | "matchExpressions") {
            return None;
        }
    }
    for e in seq(sel.get("matchExpressions")) {
        match (
            str_at(e, &["key"]),
            str_at(e, &["operator"]),
            seq(e.get("values")),
        ) {
            (Some(k), Some("In"), [v]) => pairs.push((k.to_owned(), text(v)?)),
            _ => return None,
        }
    }
    match pairs.as_slice() {
        [one] => Some(one.clone()),
        _ => None,
    }
}

/// A served port of a workload as the architecture writes it: TCP, UDP or both on one number, or
/// a range of UDP ports from `port` to `end`.
#[derive(Default)]
struct Port {
    port: u64,
    tcp: bool,
    udp: bool,
    end: Option<u64>,
    /// The name of the TCP port (of the port, for a UDP port alone).
    name: Option<String>,
    /// The name of the UDP port of a number served on both.
    udp_name: Option<String>,
    protocol: Option<String>,
    published: Option<u64>,
}

impl Port {
    /// The port of a number and a protocol.
    fn of(port: u64, udp: bool) -> Self {
        Port {
            port,
            tcp: !udp,
            udp,
            ..Port::default()
        }
    }
}

/// The entry of `ports` for a number and a protocol, added when there is none: a number served on
/// TCP and on UDP is one entry.
fn port_entry(ports: &mut Vec<Port>, port: u64, udp: bool) -> usize {
    match ports.iter().position(|p| p.port == port && p.end.is_none()) {
        Some(k) => {
            if udp {
                ports[k].udp = true;
            } else {
                ports[k].tcp = true;
            }
            k
        }
        None => {
            ports.push(Port::of(port, udp));
            ports.len() - 1
        }
    }
}

/// The UDP ports `a` to `b` of a workload made one range, at the place of the first, with the
/// first one's name: true when each is a UDP port alone, or the range is there already.
fn udp_range(ports: &mut Vec<Port>, a: u64, b: u64) -> bool {
    if ports.iter().any(|p| p.port == a && p.end == Some(b)) {
        return true;
    }
    if a >= b {
        return false;
    }
    let member = |p: &Port| p.end.is_none() && p.udp && !p.tcp && (a..=b).contains(&p.port);
    if !(a..=b).all(|n| ports.iter().any(|p| p.port == n && member(p))) {
        return false;
    }
    let Some(first) = ports.iter().position(|p| p.port == a && member(p)) else {
        return false;
    };
    let name = ports[first].name.clone();
    let at = ports[..first].iter().filter(|p| !member(p)).count();
    ports.retain(|p| !member(p));
    ports.insert(
        at,
        Port {
            port: a,
            udp: true,
            end: Some(b),
            name,
            ..Port::default()
        },
    );
    true
}

/// The protocol of a container, Service or rule port: `Some(false)` TCP (the default),
/// `Some(true)` UDP, `None` another (SCTP).
fn udp_of(p: &Value) -> Option<bool> {
    match str_at(p, &["protocol"]) {
        None | Some("TCP") => Some(false),
        Some("UDP") => Some(true),
        Some(_) => None,
    }
}

/// A workload part being built.
struct Workload<'a> {
    part: String,
    ns: String,
    id: String,
    labels: Vec<(String, String)>,
    named: BTreeMap<String, u64>,
    ports: Vec<Port>,
    m: Mapping,
    egress: Vec<Value>,
    /// The governing Service of a StatefulSet (`serviceName`).
    governing: Option<&'a str>,
    /// The volume parts of its claim templates, written after it.
    volumes: Vec<(String, Mapping)>,
    /// The node_address endpoints `generate kubernetes` names on the object
    /// (`cloudspec/node-address`).
    at_node: Vec<String>,
    /// The served ports a Service fronts: number and UDP.
    fronted: BTreeSet<(u64, bool)>,
    /// Each Secret the workload names, in the order written, with its coverage entry.
    secret_refs: Vec<SecretRef>,
}

/// Where a workload names a Secret: `secrets` (an `envFrom`), a variable of `environment` or an
/// entry of `secret_files`.
enum SecretSite {
    From,
    Env(String),
    File,
}

/// A Secret a workload names, as in the source, and the index of the coverage entry of the
/// reference.
struct SecretRef {
    name: String,
    entry: usize,
    site: SecretSite,
}

/// What a Secret name or a workload name of the source is written as
/// (`story:translate-secret-names`, `story:part-name-form`).
enum Label {
    /// A DNS label: written as it is.
    Kept,
    /// Written under the derived label.
    Renamed(String),
    /// Refused by name; no reference to it is written.
    Refused { rule: &'static str, note: String },
}

// The label of a Secret name or a workload name: the one rule every inbound translator lowers a
// name by. A name that is a DNS label already is its own label.
use crate::config::label_of;

/// The pod template labels of a workload object, read before any workload is built: an
/// anti-affinity term of one workload is a class when it selects the pods of another
/// (`story:workload-node-separation`).
struct Pod {
    id: String,
    ns: String,
    name: String,
    labels: Vec<(String, String)>,
}

/// A class a pod anti-affinity term keeps apart: the label its selector requires, the workloads
/// whose pods carry it, and whether the term reaches every namespace.
struct Class {
    label: (String, String),
    others: Vec<String>,
    wide: bool,
}

/// Who reads a ConfigMap, a Secret, a ServiceAccount or a claim: `(kind, namespace, name)` to the
/// workloads and how.
type Uses = BTreeMap<(String, String, String), Vec<(String, String)>>;

struct Tr<'a> {
    digest: &'a str,
    step: Step,
    taken: BTreeMap<String, String>,
    scopes: Vec<(String, Value)>,
    workloads: Vec<Workload<'a>>,
    volumes: Vec<(String, Mapping)>,
    border: Vec<String>,
    links: BTreeMap<(String, String), String>,
    uses: Uses,
    configmaps: BTreeMap<(String, String), &'a Value>,
    accounts: BTreeMap<(String, String), &'a Value>,
    /// The workloads of each Service, by namespace and name.
    services: BTreeMap<(String, String), Vec<usize>>,
    /// The workloads on their node's network, whose binding grant is listed.
    host_network: Vec<String>,
    /// The endpoint parts of LoadBalancer Services.
    endpoints: Vec<(String, Mapping)>,
    /// The node labels whose value is a pool (`--node-group-label`).
    groups: Vec<String>,
    /// The node pools of `--pools`, as (label value, pool name).
    pools: Option<Vec<(String, String)>>,
    /// A pool label value no pool of `--pools` declares is refused (`--strict-pools`).
    strict_pools: bool,
    /// The tolerations of each scope of `--pools`, under `--scope-tolerations admission`.
    site_tolerations: Option<Vec<(String, Vec<Value>)>>,
    /// The namespace of the objects that name none.
    namespace: String,
    /// What each Secret a workload names is written as, by namespace and name.
    secret_labels: BTreeMap<(String, String), Label>,
    /// The Secret objects of the input, by namespace and name.
    secret_objects: BTreeSet<(String, String)>,
    /// What each workload's name is written as, by object (`story:part-name-form`).
    part_labels: BTreeMap<String, Label>,
    /// The pod template labels of every workload object.
    pods: Vec<Pod>,
}

/// The architecture of the objects and the coverage step. `name` is the architecture's name.
pub fn translate(
    name: &str,
    objs: &[Obj],
    digest: &str,
    opts: &Options,
) -> Result<(Value, Step), String> {
    let mut t = Tr {
        digest,
        groups: opts.node_group_labels.clone(),
        pools: opts.pools.clone(),
        strict_pools: opts.strict_pools,
        site_tolerations: opts.site_tolerations.clone(),
        namespace: opts.namespace.clone(),
        step: Step::new(STEP, FORMAT, digest),
        taken: BTreeMap::new(),
        scopes: Vec::new(),
        workloads: Vec::new(),
        volumes: Vec::new(),
        border: Vec::new(),
        links: BTreeMap::new(),
        uses: BTreeMap::new(),
        configmaps: BTreeMap::new(),
        accounts: BTreeMap::new(),
        services: BTreeMap::new(),
        host_network: Vec::new(),
        endpoints: Vec::new(),
        secret_labels: BTreeMap::new(),
        secret_objects: BTreeSet::new(),
        part_labels: BTreeMap::new(),
        pods: Vec::new(),
    };
    let table = kinds::get()?;
    t.step.mapped(
        kinds::PATH,
        "",
        &format!(
            "the kinds table {}, read once for this run: {} rows",
            table.digest,
            table.rows.len()
        ),
    );
    for e in &table.rows {
        if let Row::Ignored(reason) = &e.row {
            let count = objs
                .iter()
                .filter(|o| o.api == e.api && o.kind == e.kind)
                .count();
            t.step.mapped(
                &format!("{}: {} {}", kinds::PATH, e.api, e.kind),
                "",
                &format!("ignored: {reason} ({count} in the input)"),
            );
        }
    }
    let mut seen: BTreeMap<String, &Value> = BTreeMap::new();
    let mut by: BTreeMap<String, Vec<(&Obj, Option<&str>)>> = BTreeMap::new();
    for o in objs {
        // An object given again: the same text is read once; another text is refused, the first
        // is kept.
        match seen.get(&o.id()) {
            Some(first) if **first == o.doc => {
                t.step.mapped(
                    &format!("{}: again", o.id()),
                    "",
                    "the same object given again in the input: read once",
                );
                continue;
            }
            Some(_) => {
                t.step.refuse(
                    &format!("{}: again", o.id()),
                    "declared_twice",
                    "the object is given again with another content: the first is kept",
                );
                continue;
            }
            None => {
                seen.insert(o.id(), &o.doc);
            }
        }
        for k in &o.dups {
            t.step.loss(
                &format!("{}: {k}", o.id()),
                None,
                "the key is given twice in the manifest: the last value is kept, as the cluster's API server keeps it",
            );
        }
        let Some(entry) = table.row(&o.api, &o.kind) else {
            t.step.refuse(
                &o.id(),
                "foreign",
                &format!(
                    "{} of {} is not in the kinds table ({}): a custom resource stays foreign",
                    o.kind,
                    o.api,
                    kinds::PATH
                ),
            );
            continue;
        };
        match &entry.row {
            Row::Ignored(reason) => t.step.mapped(&o.id(), "", &format!("ignored: {reason}")),
            Row::Binding(field) => t.step.loss(
                &o.id(),
                None,
                &format!("a fact of the binding ({field}): translate kubernetes writes no binding"),
            ),
            Row::Construct { construct, shape } => {
                by.entry(construct.clone())
                    .or_default()
                    .push((o, shape.as_deref()));
                if let Some(ns) = &o.ns {
                    t.scope(ns, None);
                }
                match (construct.as_str(), &o.ns) {
                    ("workloads.service.environment", Some(ns)) => {
                        t.configmaps.insert((ns.clone(), o.name.clone()), &o.doc);
                    }
                    ("workloads.service.needs", Some(ns)) => {
                        t.accounts.insert((ns.clone(), o.name.clone()), &o.doc);
                    }
                    _ => {}
                }
            }
        }
    }
    let group = |c: &str| -> Vec<&Obj> {
        by.get(c)
            .map(|v| v.iter().map(|(o, _)| *o).collect())
            .unwrap_or_default()
    };
    for o in group("scope") {
        t.scope(&o.name, Some(o));
    }
    let workloads = by.get("workloads.service").cloned().unwrap_or_default();
    t.pods = workloads
        .iter()
        .map(|(o, shape)| Pod {
            id: o.id(),
            ns: o.ns.clone().unwrap_or_else(|| "default".into()),
            name: o.name.clone(),
            labels: labels(
                pod_template(o, shape.unwrap_or("service"))
                    .2
                    .and_then(|x| at(x, &["metadata", "labels"])),
            ),
        })
        .collect();
    t.part_names(workloads.iter().map(|(o, _)| *o));
    for (o, shape) in workloads {
        t.workload(o, shape.unwrap_or("service"));
    }
    for o in group("workloads.service.ports") {
        t.service(o);
    }
    for o in group("border") {
        t.ingress(o);
    }
    for o in group("links") {
        t.policy(o);
    }
    for o in group("resources.volume") {
        t.claim(o);
    }
    t.secret_names();
    for o in group("workloads.service.environment") {
        t.used(o, "ConfigMap");
    }
    for o in group("workloads.service.secrets") {
        t.used(o, "Secret");
    }
    t.secrets_not_given();
    for o in group("workloads.service.needs") {
        t.used(o, "ServiceAccount");
    }
    Ok(t.finish(name))
}

impl<'a> Tr<'a> {
    /// Take a part name for an object; refused when another object took it.
    fn take(&mut self, part: &str, id: &str) -> bool {
        if let Some(other) = self.taken.get(part) {
            if other != id {
                let other = other.clone();
                self.step.refuse(
                    id,
                    "part_name_taken",
                    &format!("part {part} is already {other}'s; a part name is unique in the architecture"),
                );
                return false;
            }
            return true;
        }
        self.taken.insert(part.to_owned(), id.to_owned());
        true
    }

    /// The part names of the workload objects (`story:part-name-form`): a DNS label is written
    /// as it is, any other name under its label ([`label_of`]), as a Secret name is. Two
    /// workloads of one label, one of them renamed, are refused by name
    /// (`part_name_collision`), and a name whose label is still no DNS label (`part_name_form`).
    /// Two workloads of one name that is a label already are [`Tr::take`]'s.
    fn part_names<'o>(&mut self, objs: impl Iterator<Item = &'o Obj>) {
        let mut by_label: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
        for o in objs {
            by_label
                .entry(label_of(&o.name))
                .or_default()
                .push((o.name.clone(), o.id()));
        }
        for (label, mut named) in by_label {
            named.sort();
            let renamed = named.iter().any(|(n, _)| *n != label);
            let names: Vec<&str> = named.iter().map(|(n, _)| n.as_str()).collect();
            let ids: Vec<&str> = named.iter().map(|(_, id)| id.as_str()).collect();
            for (name, id) in &named {
                let l = if !crate::config::part_name(&label) {
                    Label::Refused {
                        rule: "part_name_form",
                        note: format!("workload {name}: its part name {label} (dots to `-`, cut to 63 characters) is no RFC 1123 label either; no part is written"),
                    }
                } else if named.len() > 1 && renamed {
                    Label::Refused {
                        rule: "part_name_collision",
                        note: format!(
                            "workloads {} ({}) give one part name {label}: a part name names one workload, so neither is written",
                            names.join(", "),
                            ids.join(", ")
                        ),
                    }
                } else if label != *name {
                    Label::Renamed(label.clone())
                } else {
                    Label::Kept
                };
                self.part_labels.insert(id.clone(), l);
            }
        }
    }

    /// The scope of a namespace: from its Namespace object, else from the objects that name it.
    fn scope(&mut self, ns: &str, o: Option<&Obj>) {
        let id = o.map(Obj::id).unwrap_or_else(|| format!("namespace {ns}"));
        let part = map([("kind", s("scope")), ("source", source(self.digest, &id))]);
        match (o, self.scopes.iter().position(|(x, _)| x == ns)) {
            (None, Some(_)) => return,
            // A Namespace object after objects that named its namespace: it owns the scope.
            (Some(_), Some(i)) => {
                self.scopes[i].1 = part;
                self.taken.insert(ns.to_owned(), id.clone());
            }
            (_, None) => {
                if !self.take(ns, &id) {
                    return;
                }
                self.scopes.push((ns.to_owned(), part));
            }
        }
        if o.is_some() {
            self.step
                .mapped(&id, &format!("parts.{ns}"), "a namespace: one scope");
        }
    }

    fn use_of(&mut self, kind: &str, ns: &str, name: &str, part: &str, how: &str) {
        self.uses
            .entry((kind.into(), ns.into(), name.into()))
            .or_default()
            .push((part.into(), how.into()));
    }

    /// The Secret `name` the workload names at `site`, its reference the coverage entry pushed
    /// last.
    fn secret_ref(&self, w: &mut Workload, name: &str, site: SecretSite) {
        w.secret_refs.push(SecretRef {
            name: name.to_owned(),
            entry: self.step.entries.len().saturating_sub(1),
            site,
        });
    }

    /// The Secret names the workloads name, per namespace (`story:translate-secret-names`): a
    /// DNS label is written as it is, any other name under its label ([`label_of`]). Two
    /// names of one label are refused by name (`secret_name_collision`), and a name with no
    /// label that is a DNS label (`secret_name_form`); no reference to a refused name is
    /// written, and each such reference maps with loss. Every other reference is written under
    /// the label.
    fn secret_names(&mut self) {
        let mut by_label: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
        for (kind, ns, name) in self.uses.keys() {
            if kind == "Secret" {
                by_label
                    .entry((ns.clone(), label_of(name)))
                    .or_default()
                    .push(name.clone());
            }
        }
        for ((ns, label), originals) in by_label {
            let all = originals.join(", ");
            for o in &originals {
                let l = if !crate::config::secret_name(&label) {
                    Label::Refused {
                        rule: "secret_name_form",
                        note: format!("Secret {o}: its label {label} (dots to `-`, cut to 63 characters) is no DNS label either; no reference to it is written"),
                    }
                } else if originals.len() > 1 {
                    Label::Refused {
                        rule: "secret_name_collision",
                        note: format!("Secrets {all} of namespace {ns} give one label {label}: a label names one Secret, so no reference to either is written"),
                    }
                } else if label != *o {
                    Label::Renamed(label.clone())
                } else {
                    Label::Kept
                };
                self.secret_labels.insert((ns.clone(), o.clone()), l);
            }
        }
        let labels = &self.secret_labels;
        let step = &mut self.step;
        for w in &mut self.workloads {
            let pp = format!("parts.{}", w.part);
            let ns = w.ns.clone();
            let written = |name: &str| match labels.get(&(ns.clone(), name.to_owned())) {
                Some(Label::Renamed(l)) => Ok(l.clone()),
                Some(Label::Refused { rule, .. }) => Err(*rule),
                _ => Ok(name.to_owned()),
            };
            let mut file = 0;
            let mut files = Vec::new();
            let mut secrets = Vec::new();
            for r in &w.secret_refs {
                let label = match written(&r.name) {
                    Ok(l) => l,
                    Err(rule) => {
                        step.unwritten(
                            r.entry,
                            &format!("Secret {} is refused ({rule}): not written", r.name),
                        );
                        if let SecretSite::File = r.site {
                            file += 1;
                        }
                        continue;
                    }
                };
                match &r.site {
                    SecretSite::From => secrets.push(s(&label)),
                    SecretSite::Env(k) => {
                        if let Some(Value::Mapping(v)) =
                            w.m.get_mut("environment")
                                .and_then(|e| e.as_mapping_mut())
                                .and_then(|e| e.get_mut(k.as_str()))
                        {
                            v.insert(s("secret"), s(&label));
                        }
                    }
                    SecretSite::File => {
                        let at = seq(w.m.get("secret_files")).get(file).cloned();
                        if let Some(Value::Mapping(mut f)) = at {
                            f.insert(s("secret"), s(&label));
                            step.retarget(r.entry, &format!("{pp}.secret_files[{}]", files.len()));
                            files.push(Value::Mapping(f));
                        }
                        file += 1;
                    }
                }
            }
            let mut drop_env = Vec::new();
            for r in &w.secret_refs {
                if let (SecretSite::Env(k), Err(_)) = (&r.site, written(&r.name)) {
                    drop_env.push(k.clone());
                }
            }
            if let Some(env) = w.m.get_mut("environment").and_then(|e| e.as_mapping_mut()) {
                for k in &drop_env {
                    env.remove(k.as_str());
                }
            }
            if w.m
                .get("environment")
                .and_then(Value::as_mapping)
                .is_some_and(Mapping::is_empty)
            {
                w.m.remove("environment");
            }
            if w.m.contains_key("secrets") {
                if secrets.is_empty() {
                    w.m.remove("secrets");
                } else {
                    w.m.insert(s("secrets"), list(secrets));
                }
            }
            if w.m.contains_key("secret_files") {
                if files.is_empty() {
                    w.m.remove("secret_files");
                } else {
                    w.m.insert(s("secret_files"), list(files));
                }
            }
        }
    }

    /// The Secrets a workload names that the input does not hold and that are written under a
    /// label, or refused: one entry each, by namespace and name.
    fn secrets_not_given(&mut self) {
        let mut out = Vec::new();
        for ((ns, name), l) in &self.secret_labels {
            if matches!(l, Label::Kept) || self.secret_objects.contains(&(ns.clone(), name.clone()))
            {
                continue;
            }
            out.push((ns.clone(), name.clone()));
        }
        for (ns, name) in out {
            let id = format!("Secret {ns}/{name}");
            let users = self
                .uses
                .get(&("Secret".into(), ns.clone(), name.clone()))
                .cloned()
                .unwrap_or_default();
            let who: Vec<String> = users.iter().map(|(w, h)| format!("{w} ({h})")).collect();
            let parts: BTreeSet<String> = users.iter().map(|(w, _)| format!("parts.{w}")).collect();
            let to = parts.into_iter().collect::<Vec<_>>().join(", ");
            let named = format!(
                "not in the input, by name, never a value: named by {}",
                who.join(", ")
            );
            self.secret_entry(&id, &ns, &name, &to, &named);
        }
    }

    /// The entry of the Secret `name` of namespace `ns`, object `id`, named by the parts `to`:
    /// mapped, mapped with loss under its label, or refused by name.
    fn secret_entry(&mut self, id: &str, ns: &str, name: &str, to: &str, named: &str) {
        match self.secret_labels.get(&(ns.to_owned(), name.to_owned())) {
            Some(Label::Renamed(label)) => {
                let label = label.clone();
                self.step.loss(
                    id,
                    (!to.is_empty()).then_some(to),
                    &format!("{named}; the name {name} is no DNS label (cloud.secrets.SecretName): written as {label}"),
                );
                self.step.rename(crate::cover::Renamed {
                    kind: "Secret".into(),
                    original: name.into(),
                    label,
                });
            }
            Some(Label::Refused { rule, note }) => {
                let (rule, note) = (*rule, note.clone());
                self.step.refuse(id, rule, &note);
            }
            _ => self.step.mapped(id, to, named),
        }
    }

    /// A workload object: a `workloads` part of kind `service` and shape `shape`.
    fn workload(&mut self, o: &'a Obj, shape: &str) {
        let id = o.id();
        let ns = o.ns.clone().unwrap_or_else(|| "default".into());
        let spec = o.doc.get("spec");
        let (bare, tpath, template) = pod_template(o, shape);
        let Some(pod) = template.and_then(|x| x.get("spec")) else {
            self.step.refuse(
                &id,
                "object_form",
                &format!("{} without a pod template ({tpath}.spec)", o.kind),
            );
            return;
        };
        let renamed = match self.part_labels.get(&id) {
            Some(Label::Refused { rule, note }) => {
                let (rule, note) = (*rule, note.clone());
                self.step.refuse(&id, rule, &note);
                return;
            }
            Some(Label::Renamed(label)) => Some(label.clone()),
            _ => None,
        };
        let part = renamed.clone().unwrap_or_else(|| o.name.clone());
        if !self.take(&part, &id) {
            return;
        }
        let pp = format!("parts.{part}");
        let mut m = Mapping::new();
        m.insert(s("kind"), s("service"));
        if shape != "service" {
            m.insert(s("shape"), s(shape));
        }
        if shape == "schedule" {
            match spec.and_then(|x| str_at(x, &["schedule"])) {
                Some(c) => {
                    m.insert(s("calendar"), s(c));
                }
                None => self.step.refuse(
                    &format!("{id}: spec.schedule"),
                    "object_form",
                    "a CronJob without a schedule",
                ),
            }
        }
        m.insert(s("in"), s(&ns));
        let (field, job) = match shape {
            "job" => (Some("parallelism"), spec),
            "schedule" => (
                Some("parallelism"),
                spec.and_then(|x| at(x, &["jobTemplate", "spec"])),
            ),
            "daemon" => (None, None),
            _ => (Some("replicas"), spec),
        };
        if let Some(f) = field {
            let given = job.and_then(|x| x.get(f)).and_then(Value::as_u64);
            m.insert(s("replicas"), n(given.unwrap_or(1)));
            let completions = job
                .and_then(|x| x.get("completions"))
                .and_then(Value::as_u64);
            if shape != "service" && completions.is_some() && completions != given.or(Some(1)) {
                self.step.loss(
                    &format!("{id}: completions"),
                    None,
                    "completions differ from parallelism: a run of the architecture is one run per instance",
                );
            }
        }
        let what = match shape {
            "daemon" => "a service of shape daemon: one pod on each node".to_owned(),
            "job" => "a service of shape job: runs to its end, replicas its parallelism".into(),
            "schedule" => "a service of shape schedule: a job on its calendar".into(),
            _ => format!(
                "a service of {} replicas",
                m.get("replicas").and_then(Value::as_u64).unwrap_or(1)
            ),
        };
        let note = if bare {
            format!("{}: a service of one instance; a bare pod has no controller (Deployment, StatefulSet, DaemonSet, Job) that replaces it when it fails or its node goes", o.kind)
        } else {
            format!("{}: {what}", o.kind)
        };
        match &renamed {
            Some(label) => {
                self.step.loss(
                    &id,
                    Some(&pp),
                    &format!(
                        "{note}; the name {} is no RFC 1123 label (part_name_form): written as {label}",
                        o.name
                    ),
                );
                self.step.rename(crate::cover::Renamed {
                    kind: o.kind.clone(),
                    original: o.name.clone(),
                    label: label.clone(),
                });
            }
            None if bare => self.step.loss(&id, Some(&pp), &note),
            None => self.step.mapped(&id, &pp, &note),
        }
        let read_spec: &[&str] = &[
            "replicas",
            "selector",
            "template",
            "serviceName",
            "volumeClaimTemplates",
            "parallelism",
            "completions",
            "schedule",
            "jobTemplate",
        ];
        for (k, v) in entries(spec) {
            if !v.is_null() && !bare && !read_spec.contains(&k) {
                self.step.loss(
                    &format!("{id}: spec.{k}"),
                    None,
                    "a field of the workload object this translator does not read",
                );
            }
        }
        if shape == "schedule" {
            for (k, _) in entries(spec.and_then(|x| at(x, &["jobTemplate", "spec"]))) {
                if !["parallelism", "completions", "template"].contains(&k) {
                    self.step.loss(
                        &format!("{id}: spec.jobTemplate.spec.{k}"),
                        None,
                        "a field of the job template this translator does not read",
                    );
                }
            }
        }
        let mut w = Workload {
            part,
            ns,
            id,
            labels: labels(template.and_then(|x| at(x, &["metadata", "labels"]))),
            named: BTreeMap::new(),
            ports: Vec::new(),
            m,
            egress: Vec::new(),
            governing: spec.and_then(|x| str_at(x, &["serviceName"])),
            volumes: Vec::new(),
            at_node: o
                .doc
                .get("metadata")
                .and_then(|m| str_at(m, &["annotations", crate::generate::NODE_ADDRESS_KEY]))
                .map(|x| {
                    x.split(',')
                        .filter(|n| !n.is_empty())
                        .map(String::from)
                        .collect()
                })
                .unwrap_or_default(),
            fronted: BTreeSet::new(),
            secret_refs: Vec::new(),
        };
        self.pod(&mut w, pod, spec);
        self.workloads.push(w);
    }

    /// The pod of a workload.
    fn pod(&mut self, w: &mut Workload<'a>, pod: &'a Value, spec: Option<&'a Value>) {
        let id = w.id.clone();
        let pp = format!("parts.{}", w.part);
        let read_pod = [
            "containers",
            "volumes",
            "affinity",
            "topologySpreadConstraints",
            "automountServiceAccountToken",
            "serviceAccountName",
            "restartPolicy",
            "nodeSelector",
            "tolerations",
            "hostNetwork",
            "dnsPolicy",
        ];
        for (k, v) in entries(Some(pod)) {
            if !v.is_null() && !read_pod.contains(&k) {
                self.step.loss(
                    &format!("{id}: {k}"),
                    None,
                    "a field of the pod this translator does not read",
                );
            }
        }
        let containers = seq(pod.get("containers"));
        for i in 1..containers.len() {
            self.step.loss(
                &format!("{id}: containers[{i}]"),
                None,
                "a second container in the pod (a sidecar): a workload holds one image",
            );
        }
        let Some(c) = containers.first() else {
            self.step
                .refuse(&id, "object_form", "a pod without a container");
            return;
        };
        let read_container = [
            "name",
            "image",
            "args",
            "ports",
            "resources",
            "readinessProbe",
            "livenessProbe",
            "startupProbe",
            "env",
            "envFrom",
            "volumeMounts",
        ];
        for (k, v) in entries(Some(c)) {
            if !v.is_null() && !read_container.contains(&k) {
                self.step.loss(
                    &format!("{id}: containers[0].{k}"),
                    None,
                    "a field of the container this translator does not read",
                );
            }
        }
        self.image(w, c, &id, &pp);
        for (i, x) in seq(c.get("ports")).iter().enumerate() {
            let obj = format!("{id}: containers[0].ports[{i}]");
            let Some(port) = x.get("containerPort").and_then(Value::as_u64) else {
                self.step
                    .loss(&obj, None, "a container port without a number");
                continue;
            };
            if let Some(name) = str_at(x, &["name"]) {
                w.named.insert(name.to_owned(), port);
            }
            let Some(udp) = udp_of(x) else {
                self.step.loss(
                    &obj,
                    None,
                    "a port of another protocol than TCP and UDP (SCTP): the architecture serves TCP and UDP ports",
                );
                continue;
            };
            port_entry(&mut w.ports, port, udp);
            let host = if x.get("hostPort").is_some() {
                "; its hostPort is not read"
            } else {
                ""
            };
            self.step.mapped(
                &obj,
                &format!("{pp}.ports"),
                &format!(
                    "served on {} port {port}{host}",
                    if udp { "UDP" } else { "TCP" }
                ),
            );
        }
        self.resources(w, c, &id, &pp);
        self.checks(w, c, &id, &pp);
        self.environment(w, c, &id, &pp);
        if let Some(a) = c.get("args") {
            let words: Vec<Value> = seq(Some(a))
                .iter()
                .filter_map(text)
                .map(|x| s(&x))
                .collect();
            self.step.mapped(
                &format!("{id}: containers[0].args"),
                &format!("{pp}.args"),
                &format!(
                    "the arguments of the image's entrypoint, in order ({})",
                    words.len()
                ),
            );
            w.m.insert(s("args"), list(words));
        }
        self.mounts(w, pod, c, spec, &id, &pp);
        self.spread(w, pod, &id, &pp);
        self.node(w, pod, &id, &pp);
        self.tolerations(w, pod, &id, &pp);
        self.network(w, pod, &id, &pp);
        self.token(w, pod, &id, &pp);
    }

    /// The node requirement: `nodeSelector` and the one term of a required node affinity on
    /// `kubernetes.io/arch` (`node.arch`) and on a pool label (`node.pool`): each label named
    /// with `--node-group-label`, in the order given, then the label `generate kubernetes` writes
    /// unless it was named. The workload is in the pool of the first pool label whose value a
    /// pool declares (`story:translate-strict-pools`); a value no pool of `--pools` declares is a
    /// loss, refused (`pool_undeclared`) under `--strict-pools`. Any other node label, a
    /// preferred affinity or a term of several choices is a loss.
    fn node(&mut self, w: &mut Workload, pod: &Value, id: &str, pp: &str) {
        let mut got: Vec<(&str, String, String, String)> = Vec::new();
        let groups = self.groups.clone();
        let pool_key = |k: &str| k == POOL_LABEL || groups.iter().any(|g| g == k);
        // The place of a pool label in the order of the pool labels.
        let rank = |k: &str| groups.iter().position(|g| g == k).unwrap_or(groups.len());
        let other_label = "a node label that is neither the processor (kubernetes.io/arch), the pool label cloudspec/pool generate kubernetes writes, nor a node-group label named with --node-group-label <key>: not read";
        for (k, v) in entries(pod.get("nodeSelector")) {
            let obj = format!("{id}: nodeSelector.{k}");
            match (k, text(v)) {
                (ARCH_LABEL, Some(a)) => got.push(("arch", a, obj, ARCH_LABEL.into())),
                (k, Some(p)) if pool_key(k) => got.push(("pool", p, obj, k.into())),
                _ => self.step.loss(&obj, None, other_label),
            }
        }
        for (side, v) in entries(at(pod, &["affinity", "nodeAffinity"])) {
            let base = format!("{id}: affinity.nodeAffinity.{side}");
            if side != "requiredDuringSchedulingIgnoredDuringExecution" {
                self.step.loss(
                    &base,
                    None,
                    "a preferred node affinity: the architecture names only what a workload requires of its nodes",
                );
                continue;
            }
            let terms = seq(v.get("nodeSelectorTerms"));
            if terms.len() != 1 || entries(Some(v)).len() != 1 {
                self.step.loss(
                    &base,
                    None,
                    "a required node affinity of several terms (any one of them): the architecture names one requirement",
                );
                continue;
            }
            for (k, x) in entries(terms.first()) {
                if k != "matchExpressions" {
                    self.step.loss(
                        &format!("{base}.nodeSelectorTerms[0].{k}"),
                        None,
                        "a node field, not a label: not read",
                    );
                    continue;
                }
                for (i, e) in seq(Some(x)).iter().enumerate() {
                    let obj = format!("{base}.nodeSelectorTerms[0].matchExpressions[{i}]");
                    let values = seq(e.get("values"));
                    let one = match (str_at(e, &["operator"]), values) {
                        (Some("In"), [v]) => text(v),
                        _ => None,
                    };
                    match (str_at(e, &["key"]), one) {
                        (Some(ARCH_LABEL), Some(a)) => got.push(("arch", a, obj, ARCH_LABEL.into())),
                        (Some(k), Some(p)) if pool_key(k) => got.push(("pool", p, obj, k.into())),
                        (Some(k), None) if k == ARCH_LABEL || pool_key(k) => self.step.loss(
                            &obj,
                            None,
                            "not one value by In: the architecture names one processor and one pool",
                        ),
                        _ => self.step.loss(&obj, None, other_label),
                    }
                }
            }
        }
        // The pool labels in their order; the entries of one label keep the order they were read.
        got.sort_by_key(|(field, _, _, label)| if *field == "pool" { rank(label) } else { 0 });
        let mut node = Mapping::new();
        for (field, value, obj, label) in got {
            let mut via = None;
            let value = match (field, &self.pools) {
                ("pool", Some(pools)) => match pools.iter().find(|(l, _)| *l == value) {
                    Some((_, name)) => {
                        via = Some(value);
                        name.clone()
                    }
                    None => {
                        let names: Vec<&str> = pools.iter().map(|(_, n)| n.as_str()).collect();
                        let names = names.join(", ");
                        if self.strict_pools {
                            self.step.refuse(
                                &obj,
                                "pool_undeclared",
                                &format!(
                                    "workload {} selects nodes by label {label} value {value}: no node pool of --pools declares the value (label_value, else its name; pools: {names}); refused under --strict-pools, so no pool is written for it",
                                    w.part
                                ),
                            );
                        } else {
                            self.step.loss(
                                &obj,
                                None,
                                &format!(
                                    "pool label value {value}: no node pool of --pools declares it (label_value, else its name; pools: {names}), so no pool is written"
                                ),
                            );
                        }
                        continue;
                    }
                },
                _ => value,
            };
            if field == "arch" && !["amd64", "arm64"].contains(&value.as_str()) {
                self.step.loss(
                    &obj,
                    None,
                    &format!("processor {value}: the architecture names amd64 or arm64"),
                );
                continue;
            }
            match node.get(field).and_then(Value::as_str) {
                Some(have) if have == value => {
                    self.step
                        .mapped(&obj, &format!("{pp}.node.{field}"), "the same again");
                }
                Some(have) => {
                    let have = have.to_owned();
                    let first = if field == "pool" {
                        "the first is kept, by the order of the pool labels (each --node-group-label <key> as given, then cloudspec/pool)"
                    } else {
                        "the first is kept"
                    };
                    self.step.loss(
                        &obj,
                        None,
                        &format!("{field} {value} beside {field} {have}: {first}"),
                    );
                }
                None => {
                    node.insert(s(field), s(&value));
                    self.step.mapped(
                        &obj,
                        &format!("{pp}.node.{field}"),
                        &if field == "arch" {
                            format!("the pods run only on nodes whose processor is {value}")
                        } else if let Some(l) = &via {
                            format!("the pods run only on the nodes of pool {value}: the node label carries its label value {l} (--pools)")
                        } else {
                            format!("the pods run only on the nodes of pool {value}: the node label names the pool ({POOL_LABEL}, or a label named with --node-group-label)")
                        },
                    );
                }
            }
        }
        // The classes the pod's anti-affinity named ([`Tr::apart`]) stay beside them.
        if let Some(a) = w.m.get("node").and_then(|x| x.get("apart")) {
            node.insert(s("apart"), a.clone());
        }
        if !node.is_empty() {
            let mut sorted = Mapping::new();
            for k in ["arch", "pool", "apart"] {
                if let Some(v) = node.get(k) {
                    sorted.insert(s(k), v.clone());
                }
            }
            w.m.insert(s("node"), Value::Mapping(sorted));
        }
    }

    /// The pod's tolerations: each `{key, value?, effect?}`; `Exists` has no value. A toleration
    /// of every taint (no key) or of a time is a loss.
    fn tolerations(&mut self, w: &mut Workload, pod: &Value, id: &str, pp: &str) {
        let mut out = Vec::new();
        for (i, t) in seq(pod.get("tolerations")).iter().enumerate() {
            let obj = format!("{id}: tolerations[{i}]");
            let Some(key) = str_at(t, &["key"]).filter(|k| !k.is_empty()) else {
                self.step.loss(
                    &obj,
                    None,
                    "a toleration of every taint (no key): the architecture names the taint it tolerates",
                );
                continue;
            };
            let value = match str_at(t, &["operator"]).unwrap_or("Equal") {
                "Exists" => None,
                _ => Some(str_at(t, &["value"]).unwrap_or("")),
            };
            let effect = match str_at(t, &["effect"]).unwrap_or("") {
                "" => None,
                "NoSchedule" => Some("no_schedule"),
                "PreferNoSchedule" => Some("prefer_no_schedule"),
                "NoExecute" => Some("no_execute"),
                other => {
                    self.step.loss(
                        &obj,
                        None,
                        &format!(
                            "effect {other} is none of NoSchedule, PreferNoSchedule and NoExecute"
                        ),
                    );
                    continue;
                }
            };
            let mut m = Mapping::new();
            m.insert(s("key"), s(key));
            if let Some(v) = value {
                m.insert(s("value"), s(v));
            }
            if let Some(e) = effect {
                m.insert(s("effect"), s(e));
            }
            out.push(Value::Mapping(m));
            let to = format!("{pp}.tolerations[{}]", out.len() - 1);
            if t.get("tolerationSeconds").is_some() {
                self.step.loss(
                    &obj,
                    Some(&to),
                    "the taint tolerated; how long it is tolerated (tolerationSeconds) has no field",
                );
            } else {
                self.step.mapped(&obj, &to, "a taint the pods run despite");
            }
        }
        if !out.is_empty() {
            w.m.insert(s("tolerations"), list(out));
        }
    }

    /// `hostNetwork: true` is `network: host`; the binding grant it needs is listed once in the
    /// coverage (no binding is written). `dnsPolicy` is read beside it.
    fn network(&mut self, w: &mut Workload, pod: &Value, id: &str, pp: &str) {
        let host = pod.get("hostNetwork").and_then(Value::as_bool);
        if let Some(h) = host {
            let obj = format!("{id}: hostNetwork");
            if h {
                w.m.insert(s("network"), s("host"));
                self.host_network.push(w.part.clone());
                self.step.mapped(
                    &obj,
                    &format!("{pp}.network"),
                    "the pods run on their node's own network: network host, which the binding grants (grants.host_network)",
                );
            } else {
                self.step
                    .mapped(&obj, "", "the pods' own network: isolated, the default");
            }
        }
        if let Some(d) = str_at(pod, &["dnsPolicy"]) {
            let obj = format!("{id}: dnsPolicy");
            match (d, host == Some(true)) {
                ("ClusterFirstWithHostNet", true) | ("ClusterFirst", false) => self.step.mapped(
                    &obj,
                    "",
                    "the cluster's names, as generate kubernetes writes for the network",
                ),
                _ => self.step.loss(
                    &obj,
                    None,
                    &format!("name resolution {d}: the architecture has no field for it"),
                ),
            }
        }
    }

    fn image(&mut self, w: &mut Workload, c: &Value, id: &str, pp: &str) {
        let obj = format!("{id}: containers[0].image");
        let Some(image) = str_at(c, &["image"]) else {
            self.step.loss(&obj, None, "a container without an image");
            return;
        };
        let (name, tag, digest) = crate::generate::split_image(image);
        if digest.is_some_and(|d| {
            d.strip_prefix("sha256:")
                .is_some_and(|h| h.len() == 64 && h.chars().all(|c| c.is_ascii_hexdigit()))
        }) {
            w.m.insert(s("image"), s(image));
            self.step
                .mapped(&obj, &format!("{pp}.image"), "the image by its digest");
            return;
        }
        let mut need = Mapping::new();
        need.insert(s("contract"), s("container_registry"));
        need.insert(s("image"), s(name));
        if let Some(t) = tag {
            need.insert(s("tag"), s(t));
        }
        w.m.insert(s("needs"), list(vec![Value::Mapping(need)]));
        self.step.loss(
            &obj,
            Some(&format!("{pp}.needs[0]")),
            &format!("{image} names no sha256 digest: a need on container_registry by name and tag; no digest pins its bytes, and generate kubernetes refuses it until one is known (image_missing)"),
        );
    }

    /// Requests as `claims`, each limit above its request as `limits`.
    fn resources(&mut self, w: &mut Workload, c: &Value, id: &str, pp: &str) {
        let Some(r) = c.get("resources") else { return };
        let mut claims = Mapping::new();
        let mut limits = Mapping::new();
        let mut notes = Vec::new();
        for (key, field, unit) in [("cpu", "cpu_millis", "m"), ("memory", "memory_mib", "Mi")] {
            let read = |side: &str| -> Option<(u64, bool)> {
                let v = at(r, &[side, key])?;
                if key == "cpu" {
                    cpu(v)
                } else {
                    memory(v)
                }
            };
            let (req, lim) = (read("requests"), read("limits"));
            for (side, v) in [("requests", req), ("limits", lim)] {
                if at(r, &[side, key]).is_some() && v.is_none() {
                    notes.push(format!("{side}.{key} is no quantity this translator reads"));
                }
                if let Some((x, false)) = v {
                    notes.push(format!("{side}.{key} rounded up to {x}{unit}"));
                }
            }
            let claim = req.or(lim).map(|(x, _)| x);
            if let Some(x) = claim {
                claims.insert(s(field), n(x));
            }
            if let Some((l, _)) = lim {
                if Some(l) != claim {
                    limits.insert(s(field), n(l));
                }
            }
        }
        for side in ["requests", "limits"] {
            for (k, _) in entries(r.get(side)) {
                if !matches!(k, "cpu" | "memory") {
                    notes.push(format!("{side}.{k} has no construct"));
                }
            }
        }
        let obj = format!("{id}: containers[0].resources");
        let to = if limits.is_empty() {
            format!("{pp}.claims")
        } else {
            format!("{pp}.claims, {pp}.limits")
        };
        if !claims.is_empty() {
            w.m.insert(s("claims"), Value::Mapping(claims));
        }
        if !limits.is_empty() {
            w.m.insert(s("limits"), Value::Mapping(limits));
        }
        let base = "requests as claims, a limit above its request as limits (a request left out is the limit)";
        if notes.is_empty() {
            self.step.mapped(&obj, &to, base);
        } else {
            self.step
                .loss(&obj, Some(&to), &format!("{base}; {}", notes.join("; ")));
        }
    }

    /// A port of a probe or a Service: a number, or a container port by name.
    fn port_of(w: &Workload, v: &Value) -> Option<u64> {
        v.as_u64()
            .or_else(|| v.as_str().and_then(|x| w.named.get(x).copied()))
    }

    fn checks(&mut self, w: &mut Workload, c: &Value, id: &str, pp: &str) {
        let mut checks = Mapping::new();
        for (probe, name) in [
            ("readinessProbe", "ready"),
            ("livenessProbe", "alive"),
            ("startupProbe", "startup"),
        ] {
            // A probe set to null is absent.
            let Some(p) = c.get(probe).filter(|p| !p.is_null()) else {
                continue;
            };
            let obj = format!("{id}: containers[0].{probe}");
            let to = format!("{pp}.checks.{name}");
            let mut lost: Vec<String> = entries(Some(p))
                .into_iter()
                .map(|(k, _)| k)
                .filter(|k| !matches!(*k, "httpGet" | "tcpSocket" | "exec"))
                .map(String::from)
                .collect();
            let mut check = Mapping::new();
            if let Some(h) = p.get("httpGet") {
                check.insert(s("kind"), s("http"));
                if let Some(path) = h.get("path") {
                    check.insert(s("path"), path.clone());
                }
                for (k, _) in entries(Some(h)) {
                    if !matches!(k, "path" | "port") {
                        lost.push(format!("httpGet.{k}"));
                    }
                }
            } else if p.get("tcpSocket").is_some() {
                check.insert(s("kind"), s("tcp"));
            } else if let Some(e) = p.get("exec") {
                check.insert(s("kind"), s("exec"));
                check.insert(
                    s("command"),
                    e.get("command").cloned().unwrap_or(list(vec![])),
                );
            } else {
                self.step.loss(
                    &obj,
                    None,
                    "a probe of a kind with no check kind (http, tcp, exec): no check written",
                );
                continue;
            }
            if let Some(v) = p
                .get("httpGet")
                .or(p.get("tcpSocket"))
                .and_then(|x| x.get("port"))
            {
                match Self::port_of(w, v) {
                    Some(x) => {
                        check.insert(s("port"), n(x));
                    }
                    None => lost.push(format!(
                        "port {} names no container port",
                        text(v).unwrap_or_default()
                    )),
                }
            }
            checks.insert(s(name), Value::Mapping(check));
            if lost.is_empty() {
                self.step.mapped(&obj, &to, "");
            } else {
                self.step
                    .loss(&obj, Some(&to), &format!("not read: {}", lost.join(", ")));
            }
        }
        if !checks.is_empty() {
            w.m.insert(s("checks"), Value::Mapping(checks));
        }
    }

    fn environment(&mut self, w: &mut Workload, c: &Value, id: &str, pp: &str) {
        let mut env = Mapping::new();
        let mut secrets = Vec::new();
        for (i, f) in seq(c.get("envFrom")).iter().enumerate() {
            let obj = format!("{id}: containers[0].envFrom[{i}]");
            let prefix = str_at(f, &["prefix"]).unwrap_or("");
            if let Some(name) = str_at(f, &["secretRef", "name"]) {
                self.use_of("Secret", &w.ns, name, &w.part, "every key as a variable");
                secrets.push(s(name));
                if prefix.is_empty() {
                    self.step.mapped(
                        &obj,
                        &format!("{pp}.secrets"),
                        "every key of the Secret as a variable, by name, never a value",
                    );
                } else {
                    self.step.loss(
                        &obj,
                        Some(&format!("{pp}.secrets")),
                        &format!("every key of the Secret as a variable, by name; the prefix {prefix} is not kept"),
                    );
                }
                self.secret_ref(w, name, SecretSite::From);
            } else if let Some(name) = str_at(f, &["configMapRef", "name"]) {
                self.use_of("ConfigMap", &w.ns, name, &w.part, "every key as a variable");
                let data = self
                    .configmaps
                    .get(&(w.ns.clone(), name.to_owned()))
                    .and_then(|d| d.get("data"));
                let Some(data) = data else {
                    self.step.loss(
                        &obj,
                        None,
                        &format!(
                            "ConfigMap {}/{name} is not in the input: no variable written",
                            w.ns
                        ),
                    );
                    continue;
                };
                let mut skipped = Vec::new();
                for (k, v) in entries(Some(data)) {
                    let var = format!("{prefix}{k}");
                    if crate::config::variable(&var) {
                        env.insert(s(&var), s(&text(v).unwrap_or_default()));
                    } else {
                        skipped.push(var);
                    }
                }
                if skipped.is_empty() {
                    self.step.mapped(
                        &obj,
                        &format!("{pp}.environment"),
                        &format!("every key of ConfigMap {}/{name} as a text variable", w.ns),
                    );
                } else {
                    self.step.loss(
                        &obj,
                        Some(&format!("{pp}.environment")),
                        &format!("every key of ConfigMap {}/{name} as a text variable; no variable name: {}", w.ns, skipped.join(", ")),
                    );
                }
            } else {
                self.step
                    .loss(&obj, None, "neither a Secret nor a ConfigMap: not read");
            }
        }
        for x in seq(c.get("env")) {
            let Some(k) = str_at(x, &["name"]) else {
                continue;
            };
            let obj = format!("{id}: containers[0].env.{k}");
            let to = format!("{pp}.environment.{k}");
            if !crate::config::variable(k) {
                self.step.loss(
                    &obj,
                    None,
                    "no variable name of the architecture (a letter or _, then letters, digits and _)",
                );
                continue;
            }
            if let Some(v) = x.get("value") {
                env.insert(s(k), s(&text(v).unwrap_or_default()));
                self.step.mapped(&obj, &to, "a text");
                continue;
            }
            let from = x.get("valueFrom");
            if let Some(r) = from.and_then(|f| f.get("secretKeyRef")) {
                let (Some(name), Some(key)) = (str_at(r, &["name"]), str_at(r, &["key"])) else {
                    self.step
                        .loss(&obj, None, "a Secret reference without name or key");
                    continue;
                };
                self.use_of("Secret", &w.ns, name, &w.part, &format!("key {key} as {k}"));
                let mut v = Mapping::new();
                v.insert(s("secret"), s(name));
                if key != k {
                    v.insert(s("key"), s(key));
                }
                env.insert(s(k), Value::Mapping(v));
                if r.get("optional").is_some() {
                    self.step.loss(
                        &obj,
                        Some(&to),
                        "a Secret key by name, never a value; optional is not kept",
                    );
                } else {
                    self.step
                        .mapped(&obj, &to, "a Secret key by name, never a value");
                }
                self.secret_ref(w, name, SecretSite::Env(k.to_owned()));
            } else if let Some(r) = from.and_then(|f| f.get("configMapKeyRef")) {
                let (name, key) = (
                    str_at(r, &["name"]).unwrap_or(""),
                    str_at(r, &["key"]).unwrap_or(""),
                );
                self.use_of(
                    "ConfigMap",
                    &w.ns,
                    name,
                    &w.part,
                    &format!("key {key} as {k}"),
                );
                let value = self
                    .configmaps
                    .get(&(w.ns.clone(), name.to_owned()))
                    .and_then(|d| at(d, &["data", key]))
                    .and_then(text);
                match value {
                    Some(v) => {
                        env.insert(s(k), s(&v));
                        self.step.mapped(
                            &obj,
                            &to,
                            &format!("the text ConfigMap {}/{name} holds at key {key}", w.ns),
                        );
                    }
                    None => self.step.loss(
                        &obj,
                        None,
                        &format!("ConfigMap {}/{name} key {key} is not in the input: no variable written", w.ns),
                    ),
                }
            } else if from.is_some() {
                self.step.loss(
                    &obj,
                    None,
                    "a value Kubernetes fills in from the pod or its container: no construct",
                );
            } else {
                env.insert(s(k), s(""));
                self.step.mapped(&obj, &to, "an empty text");
            }
        }
        if !env.is_empty() {
            w.m.insert(s("environment"), Value::Mapping(env));
        }
        if !secrets.is_empty() {
            w.m.insert(s("secrets"), list(secrets));
        }
    }

    /// The volumes the container mounts: Secrets as `secret_files`, host directories as
    /// `volumes`, claims and claim templates as volume parts.
    fn mounts(
        &mut self,
        w: &mut Workload,
        pod: &Value,
        c: &Value,
        spec: Option<&Value>,
        id: &str,
        pp: &str,
    ) {
        let vols = seq(pod.get("volumes"));
        let templates = seq(spec.and_then(|x| x.get("volumeClaimTemplates")));
        let mut files = Vec::new();
        let mut host = Vec::new();
        let mut scratch = Vec::new();
        let mut mounted = BTreeSet::new();
        for (i, mnt) in seq(c.get("volumeMounts")).iter().enumerate() {
            let obj = format!("{id}: containers[0].volumeMounts[{i}]");
            let (Some(vn), Some(path)) = (str_at(mnt, &["name"]), str_at(mnt, &["mountPath"]))
            else {
                self.step
                    .loss(&obj, None, "a mount without name or mountPath");
                continue;
            };
            mounted.insert(vn.to_owned());
            let sub = str_at(mnt, &["subPath"]);
            if let Some((ti, t)) = templates
                .iter()
                .enumerate()
                .find(|(_, t)| str_at(t, &["metadata", "name"]) == Some(vn))
            {
                self.template(w, ti, t, path, id);
                continue;
            }
            let Some(v) = vols.iter().find(|v| str_at(v, &["name"]) == Some(vn)) else {
                self.step
                    .loss(&obj, None, &format!("mounts {vn}, no volume of the pod"));
                continue;
            };
            if let Some(sec) = v.get("secret") {
                let name = str_at(sec, &["secretName"]).unwrap_or("");
                let items = seq(sec.get("items"));
                let key = match (items, sub) {
                    ([], None) => Some(None),
                    ([], Some(k)) => Some(Some(k.to_owned())),
                    ([one], Some(p)) if str_at(one, &["path"]) == Some(p) => {
                        str_at(one, &["key"]).map(|k| Some(k.to_owned()))
                    }
                    _ => None,
                };
                let Some(key) = key else {
                    self.step.loss(
                        &obj,
                        None,
                        &format!("Secret {name}: items or a subPath that are neither the whole Secret nor one key as one file"),
                    );
                    continue;
                };
                self.use_of(
                    "Secret",
                    &w.ns,
                    name,
                    &w.part,
                    &format!("mounted at {path}"),
                );
                let mut f = Mapping::new();
                f.insert(s("secret"), s(name));
                if let Some(k) = &key {
                    f.insert(s("key"), s(k));
                }
                f.insert(s("path"), s(path));
                files.push(Value::Mapping(f));
                let what = match &key {
                    Some(k) => format!("key {k} of Secret {name} as the file {path}"),
                    None => format!("every key of Secret {name} as a file of {path}"),
                };
                self.step.mapped(
                    &obj,
                    &format!("{pp}.secret_files[{}]", files.len() - 1),
                    &format!("{what}, by name, never a value"),
                );
                self.secret_ref(w, name, SecretSite::File);
            } else if let Some(cm) = v.get("configMap") {
                let name = str_at(cm, &["name"]).unwrap_or("");
                self.use_of(
                    "ConfigMap",
                    &w.ns,
                    name,
                    &w.part,
                    &format!("mounted at {path}"),
                );
                self.step.loss(
                    &obj,
                    None,
                    &format!("ConfigMap {name} as files at {path}: the architecture has no construct for configuration files"),
                );
            } else if let Some(claim) = v.get("persistentVolumeClaim") {
                let name = str_at(claim, &["claimName"]).unwrap_or("");
                self.use_of("PersistentVolumeClaim", &w.ns, name, &w.part, path);
                // A claim named like its workload is the part `<workload>-<claim>`.
                let part = if name == w.part {
                    format!("{name}-{name}")
                } else {
                    name.to_owned()
                };
                self.step.mapped(
                    &obj,
                    &format!("parts.{part}.mount"),
                    &format!("claim {name} mounted at {path}"),
                );
            } else if let Some(h) = v.get("hostPath") {
                let hp = str_at(h, &["path"]).unwrap_or("");
                let mut d = Mapping::new();
                d.insert(s("host_path"), s(hp));
                d.insert(s("mount"), s(if hp == path { "same" } else { path }));
                let ro = mnt.get("readOnly").and_then(Value::as_bool) == Some(true);
                d.insert(s("mode"), s(if ro { "ro" } else { "rw" }));
                host.push(Value::Mapping(d));
                self.step.mapped(
                    &obj,
                    &format!("{pp}.volumes[{}]", host.len() - 1),
                    &format!("the host directory {hp} at {path}"),
                );
            } else if let Some(e) = v.get("emptyDir") {
                let mut d = Mapping::new();
                let mut lost = Vec::new();
                d.insert(s("path"), s(path));
                match e.get("sizeLimit").and_then(text) {
                    Some(z) if scratch_size(&z) => {
                        d.insert(s("size"), s(&z));
                    }
                    Some(z) => lost.push(format!(
                        "size limit {z} is no whole number of Ki, Mi, Gi or Ti: not written"
                    )),
                    None => {}
                }
                match str_at(e, &["medium"]).unwrap_or("") {
                    "" => {}
                    "Memory" => {
                        d.insert(s("medium"), s("memory"));
                    }
                    m => lost.push(format!("medium {m}: the architecture has disk and memory")),
                }
                if mnt.get("readOnly").and_then(Value::as_bool) == Some(true) {
                    lost.push("mounted read-only: a scratch directory is writable".into());
                }
                if sub.is_some() {
                    lost.push("a subPath of the volume: the directory is mounted whole".into());
                }
                scratch.push(Value::Mapping(d));
                let to = format!("{pp}.scratch[{}]", scratch.len() - 1);
                let what = format!("an emptyDir at {path}: a scratch directory, empty when the instance starts, gone with it");
                if lost.is_empty() {
                    self.step.mapped(&obj, &to, &what);
                } else {
                    self.step
                        .loss(&obj, Some(&to), &format!("{what}; {}", lost.join("; ")));
                }
            } else {
                self.step.loss(
                    &obj,
                    None,
                    &format!(
                        "volume {vn} at {path}: a kind of volume this translator does not read"
                    ),
                );
            }
        }
        for (i, v) in vols.iter().enumerate() {
            let vn = str_at(v, &["name"]).unwrap_or("");
            if !mounted.contains(vn) {
                self.step.loss(
                    &format!("{id}: volumes[{i}]"),
                    None,
                    &format!("volume {vn} is not mounted by the workload's container"),
                );
            }
        }
        for (i, t) in templates.iter().enumerate() {
            let tn = str_at(t, &["metadata", "name"]).unwrap_or("");
            if !mounted.contains(tn) {
                self.template(w, i, t, "", id);
            }
        }
        if !files.is_empty() {
            w.m.insert(s("secret_files"), list(files));
        }
        if !host.is_empty() {
            w.m.insert(s("volumes"), list(host));
        }
        if !scratch.is_empty() {
            w.m.insert(s("scratch"), list(scratch));
        }
    }

    /// The volume part of a claim template, `per` its workload; mounted at `path` (empty: not
    /// mounted).
    fn template(&mut self, w: &mut Workload, i: usize, t: &Value, path: &str, id: &str) {
        let obj = format!("{id}: spec.volumeClaimTemplates[{i}]");
        let tn = str_at(t, &["metadata", "name"]).unwrap_or("");
        let mut name = tn.to_owned();
        let mut notes = Vec::new();
        if self.taken.contains_key(&name) {
            name = format!("{}-{tn}", w.part);
            notes.push(format!("the name {tn} is taken: the part is {name}"));
        }
        if !self.take(&name, &obj) {
            return;
        }
        let mut v = Mapping::new();
        v.insert(s("kind"), s("volume"));
        v.insert(s("per"), s(&w.part));
        volume_fields(&mut v, t.get("spec"), &mut notes);
        if path.is_empty() {
            notes.push("not mounted by the workload's container".into());
        } else {
            v.insert(s("mount"), s(path));
        }
        v.insert(s("source"), source(self.digest, id));
        let to = format!("parts.{name}");
        let base = format!("a claim per instance of {}", w.part);
        if notes.is_empty() {
            self.step.mapped(&obj, &to, &base);
        } else {
            self.step
                .loss(&obj, Some(&to), &format!("{base}; {}", notes.join("; ")));
        }
        w.volumes.push((name, v));
    }

    /// The class a required pod anti-affinity term on the host name keeps apart
    /// (`story:workload-node-separation`): its selector requires one label ([`class_label`]) that
    /// the pods of another workload carry, in the namespaces the term reaches (its own; those of
    /// `namespaces`; every one with an empty `namespaceSelector`). `None` for any other term.
    fn class_of(&self, t: &Value, ns: &str, id: &str) -> Option<Class> {
        if !entries(Some(t)).iter().all(|(k, _)| {
            matches!(
                *k,
                "labelSelector" | "topologyKey" | "namespaceSelector" | "namespaces"
            )
        }) {
            return None;
        }
        let wide = match t.get("namespaceSelector") {
            None => false,
            Some(Value::Mapping(m)) if m.is_empty() => true,
            Some(_) => return None,
        };
        let listed: Vec<String> = seq(t.get("namespaces")).iter().filter_map(text).collect();
        let label = class_label(t.get("labelSelector"))?;
        let reached =
            |n: &str| wide || (listed.is_empty() && n == ns) || listed.iter().any(|l| l == n);
        let others: Vec<String> = self
            .pods
            .iter()
            .filter(|p| p.id != id && reached(&p.ns) && p.labels.contains(&label))
            .map(|p| p.name.clone())
            .collect();
        // The label generate kubernetes writes names its class, whoever else carries it.
        let ours = label.0 == format!("{}{}", crate::arch::apart::LABEL_PREFIX, label.1);
        (ours || !others.is_empty()).then_some(Class {
            label,
            others,
            wide,
        })
    }

    /// `node.apart` from the terms [`Tr::class_of`] found, one class per label value, written
    /// beside the node requirement [`Tr::node`] reads.
    fn apart(&mut self, w: &mut Workload, classes: Vec<(String, Class)>, id: &str, pp: &str) {
        let mut out: Vec<String> = Vec::new();
        for (path, c) in classes {
            let obj = format!("{id}: {path}");
            let (k, v) = &c.label;
            let who = if c.others.is_empty() {
                format!("the label {k}: {v} generate kubernetes writes for class {v}")
            } else {
                format!(
                    "the pods of {} carry the label {k}: {v} too",
                    c.others.join(", ")
                )
            };
            if !crate::arch::apart::class(v) {
                self.step.loss(
                    &obj,
                    None,
                    &format!(
                        "{who}, and {v} is no class ({}): not written",
                        crate::arch::apart::CLASS_FORM
                    ),
                );
                continue;
            }
            if let Some(i) = out.iter().position(|x| x == v) {
                self.step
                    .mapped(&obj, &format!("{pp}.node.apart[{i}]"), "the same again");
                continue;
            }
            out.push(v.clone());
            let scope = if c.wide {
                String::new()
            } else {
                format!(
                    "; the source keeps them apart within namespace {} (or those it names), node.apart holds across scopes",
                    w.ns
                )
            };
            self.step.mapped(
                &obj,
                &format!("{pp}.node.apart[{}]", out.len() - 1),
                &format!("{who}: no two pods of workloads of class {v} on one node{scope}"),
            );
        }
        if out.is_empty() {
            return;
        }
        let list: Vec<Value> = out.iter().map(|c| s(c)).collect();
        w.m.insert(s("node"), map([("apart", Value::Sequence(list))]));
    }

    /// `spread` from a pod anti-affinity on the host name or a topology spread on the zone,
    /// against the workload's own pods.
    fn spread(&mut self, w: &mut Workload, pod: &Value, id: &str, pp: &str) {
        let own = |sel: Option<&Value>| {
            let Some(sel) = sel else { return false };
            let keys: Vec<&str> = entries(Some(sel)).iter().map(|(k, _)| *k).collect();
            let l = labels(sel.get("matchLabels"));
            keys == ["matchLabels"] && !l.is_empty() && selects(&l, &w.labels)
        };
        let mut found: Vec<(String, &str, bool)> = Vec::new();
        let mut classes: Vec<(String, Class)> = Vec::new();
        let mut other = Vec::new();
        for (k, v) in entries(pod.get("affinity")) {
            if k == "nodeAffinity" {
                continue;
            }
            if k != "podAntiAffinity" {
                other.push(format!("affinity.{k}"));
                continue;
            }
            for (side, terms) in entries(Some(v)) {
                let required = side == "requiredDuringSchedulingIgnoredDuringExecution";
                for (i, term) in seq(Some(terms)).iter().enumerate() {
                    let path = format!("affinity.podAntiAffinity.{side}[{i}]");
                    let term = if required {
                        Some(term)
                    } else {
                        term.get("podAffinityTerm")
                    };
                    match term {
                        Some(t) if required && str_at(t, &["topologyKey"]) == Some(HOST_LABEL) => {
                            match self.class_of(t, &w.ns, &w.id) {
                                Some(c) => classes.push((path, c)),
                                None if own(t.get("labelSelector")) => {
                                    found.push((path, "node", required))
                                }
                                None => other.push(path),
                            }
                        }
                        Some(t)
                            if str_at(t, &["topologyKey"]) == Some(HOST_LABEL)
                                && own(t.get("labelSelector")) =>
                        {
                            found.push((path, "node", required))
                        }
                        _ => other.push(path),
                    }
                }
            }
        }
        for (i, c) in seq(pod.get("topologySpreadConstraints")).iter().enumerate() {
            let path = format!("topologySpreadConstraints[{i}]");
            let over = match str_at(c, &["topologyKey"]) {
                Some(ZONE_LABEL) => Some("zone"),
                Some(HOST_LABEL) => Some("node"),
                _ => None,
            };
            if let (Some(over), true) = (over, own(c.get("labelSelector"))) {
                let required = str_at(c, &["whenUnsatisfiable"]) == Some("DoNotSchedule");
                found.push((path, over, required));
            } else {
                other.push(path);
            }
        }
        for path in other {
            self.step.loss(
                &format!("{id}: {path}"),
                None,
                "a scheduling constraint that is no spread of the workload's own pods over nodes or zones, and no class of workloads kept apart",
            );
        }
        self.apart(w, classes, id, pp);
        let instances = w.m.get("replicas").and_then(Value::as_u64).unwrap_or(1);
        for (k, (path, over, required)) in found.into_iter().enumerate() {
            let obj = format!("{id}: {path}");
            if k > 0 {
                self.step.loss(
                    &obj,
                    None,
                    "a second spread: a workload has one, the first is kept",
                );
                continue;
            }
            if required && instances <= 1 {
                self.step.loss(
                    &obj,
                    None,
                    "a required spread of one instance has no meaning (the check refuses it, spread_single_instance): not written",
                );
                continue;
            }
            w.m.insert(
                s("spread"),
                map([("over", s(over)), ("required", Value::Bool(required))]),
            );
            self.step.mapped(
                &obj,
                &format!("{pp}.spread"),
                &format!(
                    "{} spread over {over}s",
                    if required {
                        "a required"
                    } else {
                        "a preferred"
                    }
                ),
            );
        }
    }

    /// The cluster API token: mounted (on the pod, else on its ServiceAccount) is a need on
    /// `cluster_api`.
    fn token(&mut self, w: &mut Workload, pod: &Value, id: &str, pp: &str) {
        let account = str_at(pod, &["serviceAccountName"]).unwrap_or("default");
        if pod.get("serviceAccountName").is_some() {
            self.use_of("ServiceAccount", &w.ns, account, &w.part, "runs as it");
        }
        let obj = format!("{id}: automountServiceAccountToken");
        let own = pod
            .get("automountServiceAccountToken")
            .and_then(Value::as_bool);
        let from_account = || {
            self.accounts
                .get(&(w.ns.clone(), account.to_owned()))
                .and_then(|a| a.get("automountServiceAccountToken"))
                .and_then(Value::as_bool)
        };
        let (mount, whose) = match own {
            Some(x) => (Some(x), "the pod"),
            None => (from_account(), "its ServiceAccount"),
        };
        match mount {
            Some(true) => {
                let need = map([("contract", s("cluster_api"))]);
                match w.m.get_mut(s("needs")) {
                    Some(Value::Sequence(xs)) => xs.push(need),
                    _ => {
                        w.m.insert(s("needs"), list(vec![need]));
                    }
                }
                self.step.mapped(
                    &obj,
                    &format!("{pp}.needs"),
                    &format!("{whose} mounts the cluster API token: a need on cluster_api"),
                );
            }
            Some(false) => self.step.mapped(
                &obj,
                "",
                &format!("{whose} mounts no cluster API token: no need on cluster_api"),
            ),
            None => self.step.loss(
                &obj,
                None,
                "not declared: Kubernetes mounts the token by default, and whether the workload calls the cluster API is not known; no need written",
            ),
        }
    }

    /// The workloads of a selector in a namespace.
    fn selected(&self, ns: &str, sel: &[(String, String)]) -> Vec<usize> {
        self.workloads
            .iter()
            .enumerate()
            .filter(|(_, w)| w.ns == ns && selects(sel, &w.labels))
            .map(|(i, _)| i)
            .collect()
    }

    fn names(&self, ws: &[usize]) -> String {
        ws.iter()
            .map(|i| self.workloads[*i].part.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// A Service: its ports on the workloads it selects.
    fn service(&mut self, o: &Obj) {
        let id = o.id();
        let ns = o.ns.clone().unwrap_or_default();
        let spec = o.doc.get("spec");
        let sel = labels(spec.and_then(|x| x.get("selector")));
        if sel.is_empty() {
            self.step.loss(
                &id,
                None,
                "selects no pods (no selector, or an ExternalName): not read",
            );
            return;
        }
        let headless = spec.and_then(|x| str_at(x, &["clusterIP"])) == Some("None");
        let ws = self.selected(&ns, &sel);
        if headless {
            if let Some(w) = self
                .workloads
                .iter()
                .find(|w| w.ns == ns && w.governing == Some(o.name.as_str()))
            {
                let part = w.part.clone();
                self.step.mapped(
                    &id,
                    &format!("parts.{part}"),
                    "the headless Service that governs the StatefulSet (serviceName): its pods' stable names; no field of its own",
                );
                self.services.insert((ns, o.name.clone()), ws);
                return;
            }
        }
        if ws.is_empty() {
            self.step
                .loss(&id, None, "selects no workload of the input");
            return;
        }
        let mut lost = Vec::new();
        let mut protocols = BTreeSet::new();
        for (j, p) in seq(spec.and_then(|x| x.get("ports"))).iter().enumerate() {
            let Some(udp) = udp_of(p) else {
                lost.push(format!("ports[{j}] is neither TCP nor UDP"));
                continue;
            };
            let Some(port) = p.get("port").and_then(Value::as_u64) else {
                lost.push(format!("ports[{j}] has no number"));
                continue;
            };
            protocols.insert(udp);
            for &wi in &ws {
                let w = &mut self.workloads[wi];
                let target = match p.get("targetPort") {
                    None => Some(port),
                    Some(v) => Self::port_of(w, v),
                };
                let Some(target) = target else {
                    lost.push(format!(
                        "ports[{j}]: targetPort names no container port of {}",
                        w.part
                    ));
                    continue;
                };
                let entry = port_entry(&mut w.ports, target, udp);
                w.fronted.insert((target, udp));
                let e = &mut w.ports[entry];
                if port != target && udp {
                    lost.push(format!(
                        "ports[{j}]: UDP {target} is reached on {port}; a UDP port is reached on its own number"
                    ));
                } else if port != target {
                    match e.published {
                        Some(x) if x != port => {
                            lost.push(format!("ports[{j}]: {target} is published on {x} already"))
                        }
                        _ => e.published = Some(port),
                    }
                }
                let slot = if udp && e.tcp {
                    &mut e.udp_name
                } else {
                    &mut e.name
                };
                if slot.is_none() {
                    *slot = str_at(p, &["name"]).map(Into::into);
                }
                if udp {
                    if p.get("appProtocol").is_some() {
                        lost.push(format!(
                            "ports[{j}]: the appProtocol of a UDP port has no field"
                        ));
                    }
                } else if e.protocol.is_none() {
                    e.protocol = str_at(p, &["appProtocol"]).map(Into::into);
                }
            }
        }
        let names = self.names(&ws);
        let kind = spec
            .and_then(|x| str_at(x, &["type"]))
            .unwrap_or("ClusterIP");
        let mut note = format!("the ports of {names}: the Service port as published where it differs from the port served");
        if kind == "NodePort" {
            for &wi in &ws {
                let part = self.workloads[wi].part.clone();
                if !self.border.contains(&part) {
                    self.border.push(part);
                }
            }
            note.push_str("; type NodePort: on the border");
        }
        let mut to = ws
            .iter()
            .map(|i| format!("parts.{}.ports", self.workloads[*i].part))
            .collect::<Vec<_>>()
            .join(", ");
        if kind == "LoadBalancer" {
            if let Some(ep) = self.endpoint(o, &ws, &protocols, &mut lost) {
                note.push_str(&format!(
                    "; type LoadBalancer: a load balancer of its own, the dedicated L4 endpoint {ep} on the border, linked to {names}"
                ));
                to.push_str(&format!(", parts.{ep}"));
            }
        }
        if lost.is_empty() {
            self.step.mapped(&id, &to, &note);
        } else {
            self.step
                .loss(&id, Some(&to), &format!("{note}; {}", lost.join("; ")));
        }
        self.services.insert((ns, o.name.clone()), ws);
    }

    /// The endpoint of a LoadBalancer Service: a `public` endpoint, layer
    /// `l4`, `dedicated`, named after the Service (`<name>-endpoint` when a workload has that
    /// name), with the protocol its ports share, a link to each workload it selects, and on the
    /// border. `None` when its name is taken.
    fn endpoint(
        &mut self,
        o: &Obj,
        ws: &[usize],
        protocols: &BTreeSet<bool>,
        lost: &mut Vec<String>,
    ) -> Option<String> {
        let id = o.id();
        let name = match self.taken.get(&o.name) {
            Some(other) if *other != id => format!("{}-endpoint", o.name),
            _ => o.name.clone(),
        };
        if !self.take(&name, &id) {
            return None;
        }
        let mut m = Mapping::new();
        m.insert(s("kind"), s("endpoint"));
        m.insert(s("visibility"), s("public"));
        match protocols.iter().collect::<Vec<_>>().as_slice() {
            [false] => {
                m.insert(s("protocol"), s("tcp"));
            }
            [true] => {
                m.insert(s("protocol"), s("udp"));
            }
            _ => lost.push(
                "TCP and UDP ports on one load balancer: the endpoint's protocol is neither, not written"
                    .into(),
            ),
        }
        m.insert(s("layer"), s("l4"));
        m.insert(s("dedicated"), Value::Bool(true));
        m.insert(s("source"), source(self.digest, &id));
        for &wi in ws {
            let part = self.workloads[wi].part.clone();
            self.links
                .entry((name.clone(), part))
                .or_insert_with(|| id.clone());
        }
        if !self.border.contains(&name) {
            self.border.push(name.clone());
        }
        self.endpoints.push((name.clone(), m));
        Some(name)
    }

    /// An Ingress: the workloads of the Services it routes to on the border.
    fn ingress(&mut self, o: &Obj) {
        let id = o.id();
        let ns = o.ns.clone().unwrap_or_default();
        let spec = o.doc.get("spec");
        let mut backends = Vec::new();
        let mut routes = Vec::new();
        if let Some(b) = spec.and_then(|x| str_at(x, &["defaultBackend", "service", "name"])) {
            backends.push(b.to_owned());
            routes.push(format!("default to {b}"));
        }
        for r in seq(spec.and_then(|x| x.get("rules"))) {
            let host = str_at(r, &["host"]).unwrap_or("*");
            for p in seq(at(r, &["http", "paths"])) {
                if let Some(b) = str_at(p, &["backend", "service", "name"]) {
                    backends.push(b.to_owned());
                    routes.push(format!(
                        "{host}{} to {b}",
                        str_at(p, &["path"]).unwrap_or("")
                    ));
                }
            }
        }
        let mut parts = Vec::new();
        let mut unknown = Vec::new();
        for b in &backends {
            match self.services.get(&(ns.clone(), b.clone())) {
                Some(ws) => {
                    for &wi in ws {
                        let part = self.workloads[wi].part.clone();
                        if !parts.contains(&part) {
                            parts.push(part);
                        }
                    }
                }
                None => unknown.push(b.clone()),
            }
        }
        for p in &parts {
            if !self.border.contains(p) {
                self.border.push(p.clone());
            }
        }
        let tls = if spec.and_then(|x| x.get("tls")).is_some() {
            "; its TLS settings are not kept"
        } else {
            ""
        };
        let missing = if unknown.is_empty() {
            String::new()
        } else {
            format!(
                "; no workload of the input behind Service {}",
                unknown.join(", ")
            )
        };
        let note = format!(
            "routes {}: the workloads behind them face outside; the hosts and paths are not kept{tls}{missing}",
            routes.join(", ")
        );
        if parts.is_empty() {
            self.step.loss(&id, None, &note);
        } else {
            self.step.loss(&id, Some("border"), &note);
        }
    }

    /// The workloads a peer of a NetworkPolicy rule names, seen from namespace `ns`.
    fn peer(&self, peer: &Value, ns: &str) -> Peer {
        if let Some(cidr) = str_at(peer, &["ipBlock", "cidr"]) {
            return Peer::Block(cidr.to_owned());
        }
        let target_ns = match peer.get("namespaceSelector") {
            None => ns.to_owned(),
            Some(sel) => {
                let l = labels(sel.get("matchLabels"));
                match l.as_slice() {
                    [(k, v)] if k == NS_LABEL && entries(Some(sel)).len() == 1 => v.clone(),
                    _ => {
                        return Peer::Unknown(
                            "a namespace selector other than one namespace by its name".into(),
                        )
                    }
                }
            }
        };
        let Some(ps) = peer.get("podSelector") else {
            return Peer::Unknown(format!(
                "every pod of namespace {target_ns}: no workload named"
            ));
        };
        if entries(Some(ps)).iter().any(|(k, _)| *k != "matchLabels") {
            return Peer::Unknown("a pod selector by expressions".into());
        }
        let sel = labels(ps.get("matchLabels"));
        if target_ns == "kube-system" && sel == [("k8s-app".to_owned(), "kube-dns".to_owned())] {
            return Peer::Resolver;
        }
        let ws = self.selected(&target_ns, &sel);
        if ws.is_empty() {
            Peer::Unknown(format!(
                "selects no workload of the input in namespace {target_ns}"
            ))
        } else {
            Peer::Workloads(ws)
        }
    }

    /// A NetworkPolicy: a link per pair of workloads its rules allow, an egress entry per address.
    fn policy(&mut self, o: &Obj) {
        let id = o.id();
        let ns = o.ns.clone().unwrap_or_default();
        let spec = o.doc.get("spec");
        let ps = spec.and_then(|x| x.get("podSelector"));
        if ps.is_some_and(|p| entries(Some(p)).iter().any(|(k, _)| *k != "matchLabels")) {
            self.step
                .loss(&id, None, "selects its pods by expressions: not read");
            return;
        }
        let selected = self.selected(&ns, &labels(ps.and_then(|p| p.get("matchLabels"))));
        let mut made = Vec::new();
        let mut open = Vec::new();
        let mut ranges = Vec::new();
        for (i, r) in seq(spec.and_then(|x| x.get("ingress"))).iter().enumerate() {
            for (k, p) in seq(r.get("ports")).iter().enumerate() {
                let (Some(a), Some(b)) = (
                    p.get("port").and_then(Value::as_u64),
                    p.get("endPort").and_then(Value::as_u64),
                ) else {
                    continue;
                };
                let obj = format!("{id}: spec.ingress[{i}].ports[{k}]");
                if udp_of(p) != Some(true) {
                    self.step.loss(
                        &obj,
                        None,
                        &format!("ports {a} to {b} of another protocol than UDP: the architecture has a range of UDP ports alone"),
                    );
                    continue;
                }
                for &wi in &selected {
                    let part = self.workloads[wi].part.clone();
                    if udp_range(&mut self.workloads[wi].ports, a, b) {
                        ranges.push(format!("{part} {a}-{b}"));
                    } else {
                        self.step.loss(
                            &obj,
                            None,
                            &format!("UDP {a} to {b} open on {part}, whose container serves not each of them on UDP alone: no range"),
                        );
                    }
                }
            }
        }
        for (side, peers_key) in [("ingress", "from"), ("egress", "to")] {
            for (i, r) in seq(spec.and_then(|x| x.get(side))).iter().enumerate() {
                let ports: Vec<u64> = seq(r.get("ports"))
                    .iter()
                    .filter(|p| str_at(p, &["protocol"]).is_none_or(|x| x == "TCP"))
                    .filter_map(|p| p.get("port").and_then(Value::as_u64))
                    .collect();
                let peers = seq(r.get(peers_key));
                if peers.is_empty() {
                    open.push(format!("{side}[{i}]"));
                    continue;
                }
                for (j, peer) in peers.iter().enumerate() {
                    let obj = format!("{id}: spec.{side}[{i}].{peers_key}[{j}]");
                    match self.peer(peer, &ns) {
                        Peer::Workloads(ws) => {
                            for &a in &selected {
                                for &b in &ws {
                                    let (from, to) = if side == "ingress" { (b, a) } else { (a, b) };
                                    let (f, t) = (
                                        self.workloads[from].part.clone(),
                                        self.workloads[to].part.clone(),
                                    );
                                    if f == t {
                                        continue;
                                    }
                                    made.push(format!("{f}->{t}"));
                                    self.links.entry((f, t)).or_insert_with(|| id.clone());
                                }
                            }
                        }
                        Peer::Resolver => self.step.mapped(
                            &obj,
                            "",
                            "the cluster's resolver (kube-dns): no link",
                        ),
                        Peer::Block(cidr) if side == "egress" => {
                            let mut to = Vec::new();
                            for &a in &selected {
                                let w = &mut self.workloads[a];
                                let addrs: Vec<String> = if ports.is_empty() {
                                    vec![cidr.clone()]
                                } else {
                                    ports.iter().map(|p| format!("{cidr}:{p}")).collect()
                                };
                                for x in addrs {
                                    w.egress.push(s(&x));
                                }
                                to.push(format!("parts.{}.egress", w.part));
                            }
                            self.step.mapped(
                                &obj,
                                &to.join(", "),
                                &format!("egress to the address {cidr}"),
                            );
                        }
                        Peer::Block(cidr) => self.step.loss(
                            &obj,
                            None,
                            &format!("ingress from the address {cidr}: the architecture names no caller by address"),
                        ),
                        Peer::Unknown(why) => self.step.loss(&obj, None, &why),
                    }
                }
            }
        }
        let mut note = if selected.is_empty() {
            "selects no workload of the input".to_owned()
        } else {
            format!("the pods of {}", self.names(&selected))
        };
        let no_rules = spec.and_then(|x| x.get("ingress")).is_none()
            && spec.and_then(|x| x.get("egress")).is_none();
        if no_rules {
            note.push_str(": a default deny, no link");
        }
        if !made.is_empty() {
            made.dedup();
            note.push_str(&format!("; links {}", made.join(", ")));
        }
        if !open.is_empty() {
            note.push_str(&format!(
                "; {} open to any peer on their ports: no link",
                open.join(", ")
            ));
        }
        ranges.dedup();
        if !ranges.is_empty() {
            note.push_str(&format!(
                "; a rule on a run of UDP ports (endPort) makes them one udp_range: {}",
                ranges.join(", ")
            ));
        }
        self.step
            .mapped(&id, if made.is_empty() { "" } else { "links" }, &note);
    }

    /// A PersistentVolumeClaim: a volume part in its scope.
    fn claim(&mut self, o: &Obj) {
        let id = o.id();
        let ns = o.ns.clone().unwrap_or_default();
        // A claim named like the workload that mounts it: `<workload>-<claim>`.
        let mut name = o.name.clone();
        let mounter = self
            .uses
            .get(&("PersistentVolumeClaim".into(), ns.clone(), o.name.clone()))
            .is_some_and(|us| us.iter().any(|(w, _)| *w == o.name));
        if self.taken.get(&name).is_some_and(|other| *other != id) && mounter {
            name = format!("{}-{}", o.name, o.name);
        }
        if !self.take(&name, &id) {
            return;
        }
        let users = self
            .uses
            .get(&("PersistentVolumeClaim".into(), ns.clone(), o.name.clone()))
            .cloned()
            .unwrap_or_default();
        let paths: BTreeSet<&str> = users.iter().map(|(_, p)| p.as_str()).collect();
        let mounters: BTreeSet<&str> = users.iter().map(|(w, _)| w.as_str()).collect();
        let who: Vec<String> = users.iter().map(|(w, p)| format!("{w} at {p}")).collect();
        // Mounted by exactly one workload: a volume `in` it, one claim all its pods share.
        let holder = match mounters.iter().collect::<Vec<_>>().as_slice() {
            [one] => Some(**one),
            _ => None,
        };
        let mut v = Mapping::new();
        let mut losses = Vec::new();
        v.insert(s("kind"), s("volume"));
        v.insert(s("in"), s(holder.unwrap_or(&ns)));
        volume_fields(&mut v, o.doc.get("spec"), &mut losses);
        let single = match paths.iter().collect::<Vec<_>>().as_slice() {
            [one] => {
                v.insert(s("mount"), s(one));
                true
            }
            _ => false,
        };
        let placed = match (holder, single) {
            (Some(w), true) => format!(
                "a volume in the workload {w}, one claim every pod of it mounts at {}",
                paths.iter().next().copied().unwrap_or_default()
            ),
            (Some(w), false) => {
                losses.push(format!(
                    "mounted at several paths ({}): no mount written",
                    who.join(", ")
                ));
                format!("a volume in the workload {w}")
            }
            (None, _) if users.is_empty() => {
                losses.push("mounted by no workload".into());
                format!("a volume in scope {ns}")
            }
            (None, _) => {
                losses.push(format!(
                    "mounted by several workloads ({}): a volume `in` a workload names one, so it stays in its scope and which workloads mount it is not written",
                    who.join(", ")
                ));
                if !single {
                    losses.push("mounted at several paths: no mount written".into());
                }
                format!("a volume in scope {ns}")
            }
        };
        v.insert(s("source"), source(self.digest, &id));
        let to = format!("parts.{name}");
        if losses.is_empty() {
            self.step.mapped(&id, &to, &placed);
        } else {
            self.step
                .loss(&id, Some(&to), &format!("{placed}; {}", losses.join("; ")));
        }
        self.volumes.push((name, v));
    }

    /// A ConfigMap, a Secret or a ServiceAccount: listed with the workloads that read it.
    fn used(&mut self, o: &Obj, kind: &str) {
        let id = o.id();
        let ns = o.ns.clone().unwrap_or_default();
        let users = self
            .uses
            .get(&(kind.into(), ns, o.name.clone()))
            .cloned()
            .unwrap_or_default();
        let who: Vec<String> = users.iter().map(|(w, h)| format!("{w} ({h})")).collect();
        let parts_of = |files: bool| {
            users
                .iter()
                .filter(|(_, h)| !files || !h.starts_with("mounted"))
                .map(|(w, _)| format!("parts.{w}"))
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect::<Vec<_>>()
                .join(", ")
        };
        let to = parts_of(false);
        let as_files = kind == "ConfigMap" && users.iter().any(|(_, h)| h.starts_with("mounted"));
        let parts: BTreeSet<&str> = users.iter().map(|(w, _)| w.as_str()).collect();
        match kind {
            _ if users.is_empty() => self.step.mapped(
                &id,
                "",
                &format!(
                    "read by no workload of the input: nothing written{}",
                    if kind == "Secret" {
                        "; its values are never read"
                    } else {
                        ""
                    }
                ),
            ),
            "ConfigMap" if as_files => {
                let env = parts_of(true);
                self.step.loss(
                    &id,
                    (!env.is_empty()).then_some(env.as_str()),
                    &format!("read by {}; as files it has no construct", who.join(", ")),
                );
            }
            "ConfigMap" => self.step.mapped(
                &id,
                &to,
                &format!("its values read into the environment of {}", who.join(", ")),
            ),
            "Secret" => {
                let ns = o.ns.clone().unwrap_or_default();
                self.secret_objects.insert((ns.clone(), o.name.clone()));
                let named = format!("by name, never a value: named by {}", who.join(", "));
                self.secret_entry(&id, &ns, &o.name, &to, &named);
            }
            _ => self.step.mapped(
                &id,
                &to,
                &format!(
                    "the identity {} run as; a pod that mounts its token needs cluster_api",
                    parts.iter().copied().collect::<Vec<_>>().join(", ")
                ),
            ),
        }
    }

    /// The architecture: the scopes, each workload with its claim templates' volumes, the claims;
    /// the links by their ends; the border.
    /// The `node_address` endpoints (`story:node-address-endpoint`): a workload on its
    /// node's network that serves a port no Service fronts (a range above all) is reached at its
    /// node's address, an endpoint `<part>-node` on the border linked to it; the endpoints
    /// `generate kubernetes` names on the object (`cloudspec/node-address`) come back by their
    /// names.
    fn node_addresses(&mut self) {
        for wi in 0..self.workloads.len() {
            let w = &self.workloads[wi];
            if w.m.get("network").and_then(Value::as_str) != Some("host") {
                continue;
            }
            let open: Vec<&Port> = w
                .ports
                .iter()
                .filter(|p| {
                    p.end.is_some()
                        || (p.tcp && !w.fronted.contains(&(p.port, false)))
                        || (p.udp && !w.fronted.contains(&(p.port, true)))
                })
                .collect();
            let (names, reached, why): (Vec<String>, Vec<&Port>, String) = if !w.at_node.is_empty()
            {
                (
                    w.at_node.clone(),
                    w.ports.iter().collect(),
                    format!(
                        "named by the annotation {} that generate kubernetes writes",
                        crate::generate::NODE_ADDRESS_KEY
                    ),
                )
            } else if !open.is_empty() {
                let which: Vec<String> = open
                    .iter()
                    .map(|p| match (p.end, p.tcp, p.udp) {
                        (Some(b), _, _) => format!("UDP {}-{b}", p.port),
                        (None, true, true) => format!("TCP and UDP {}", p.port),
                        (None, false, true) => format!("UDP {}", p.port),
                        _ => format!("TCP {}", p.port),
                    })
                    .collect();
                (
                    vec![format!("{}-node", w.part)],
                    open.clone(),
                    format!(
                        "its pods on the host network serve {} that no Service fronts",
                        which.join(", ")
                    ),
                )
            } else {
                continue;
            };
            let flags: BTreeSet<bool> = reached
                .iter()
                .flat_map(|p| {
                    let mut f = Vec::new();
                    if p.tcp && p.end.is_none() {
                        f.push(false);
                    }
                    if p.udp {
                        f.push(true);
                    }
                    f
                })
                .collect();
            let (part, id) = (w.part.clone(), w.id.clone());
            for name in names {
                if !self.take(&name, &format!("{id}: node address {name}")) {
                    continue;
                }
                let mut m = Mapping::new();
                m.insert(s("kind"), s("endpoint"));
                m.insert(s("visibility"), s("node_address"));
                match flags.iter().collect::<Vec<_>>().as_slice() {
                    [false] => {
                        m.insert(s("protocol"), s("tcp"));
                    }
                    [true] => {
                        m.insert(s("protocol"), s("udp"));
                    }
                    _ => {}
                }
                m.insert(s("layer"), s("l4"));
                m.insert(s("source"), source(self.digest, &id));
                self.links
                    .entry((name.clone(), part.clone()))
                    .or_insert_with(|| id.clone());
                if !self.border.contains(&name) {
                    self.border.push(name.clone());
                }
                self.step.mapped(
                    &format!("{id}: node address {name}"),
                    &format!("parts.{name}"),
                    &format!("callers reach {part} at the address of the node that runs it ({why}): an endpoint of visibility node_address on the border, linked to {part}"),
                );
                self.endpoints.push((name, m));
            }
        }
    }

    /// The pools of a namespace's workloads when each of them names one (`node.pool`): the
    /// scope's `pools` (`story:scope-node-pools`), in the order the workloads first name them.
    /// None when a workload names none, which a placement would put on the default.
    fn scope_pools(&self, ns: &str) -> Option<Vec<String>> {
        let mut out: Vec<String> = Vec::new();
        for w in self.workloads.iter().filter(|w| w.ns == ns) {
            let pool =
                w.m.get("node")
                    .and_then(|n| n.get("pool"))
                    .and_then(Value::as_str)?;
            if !out.iter().any(|x| x == pool) {
                out.push(pool.to_owned());
            }
        }
        (!out.is_empty()).then_some(out)
    }

    /// The tolerations of each scope (`story:scope-tolerations`), said on the namespace's one
    /// entry. Under `--scope-tolerations admission` they are those of the scope of that name in
    /// `--pools`, and each workload keeps its pods' own. Else a toleration every workload of the
    /// namespace carries is the scope's: each workload keeps the rest, and the coverage entry of
    /// each pod toleration names where it went.
    fn scope_tolerations(&mut self) -> BTreeMap<String, Vec<Value>> {
        let mut out = BTreeMap::new();
        let names: Vec<String> = self.scopes.iter().map(|(sn, _)| sn.clone()).collect();
        for sn in names {
            let id = self
                .taken
                .get(&sn)
                .cloned()
                .unwrap_or_else(|| format!("namespace {sn}"));
            let to = format!("parts.{sn}.tolerations");
            if let Some(site) = &self.site_tolerations {
                let Some((_, given)) = site.iter().find(|(n, _)| *n == sn) else {
                    continue;
                };
                let given = given.clone();
                self.step.mapped_also(
                    &id,
                    &to,
                    &format!("the scope's tolerations, {}, are those of scope {sn} of --pools (--scope-tolerations admission): the cluster adds them to each pod of the namespace at admission, so no pod carries them; each workload keeps its pods' own", given.len()),
                );
                out.insert(sn, given);
                continue;
            }
            let ws: Vec<usize> = (0..self.workloads.len())
                .filter(|&i| self.workloads[i].ns == sn)
                .collect();
            let lists: Vec<Vec<Value>> = ws
                .iter()
                .map(|&i| seq(self.workloads[i].m.get("tolerations")).to_vec())
                .collect();
            let Some(first) = lists.first() else {
                continue;
            };
            let mut common: Vec<Value> = Vec::new();
            for t in first {
                if lists.iter().all(|l| l.contains(t)) && !common.contains(t) {
                    common.push(t.clone());
                }
            }
            if common.is_empty() {
                continue;
            }
            for &i in &ws {
                let w = &mut self.workloads[i];
                let own = seq(w.m.get("tolerations")).to_vec();
                let mut kept: Vec<Value> = Vec::new();
                let mut moved: Vec<(String, String, bool)> = Vec::new();
                for (k, t) in own.iter().enumerate() {
                    let from = format!("parts.{}.tolerations[{k}]", w.part);
                    match common.iter().position(|c| c == t) {
                        Some(c) => moved.push((from, format!("{to}[{c}]"), true)),
                        None => {
                            moved.push((
                                from,
                                format!("parts.{}.tolerations[{}]", w.part, kept.len()),
                                false,
                            ));
                            kept.push(t.clone());
                        }
                    }
                }
                for e in &mut self.step.entries {
                    let Some((_, new, lifted)) = moved
                        .iter()
                        .find(|(old, _, _)| e.to.as_deref() == Some(old))
                    else {
                        continue;
                    };
                    e.to = Some(new.clone());
                    if *lifted {
                        e.note = format!(
                            "{}; every workload of namespace {sn} carries it: the scope's",
                            e.note
                        );
                    }
                }
                if kept.is_empty() {
                    w.m.shift_remove("tolerations");
                } else {
                    w.m.insert(s("tolerations"), list(kept));
                }
            }
            self.step.mapped_also(
                &id,
                &to,
                &format!("every workload of the namespace carries {} toleration(s): the scope's tolerations; each workload keeps the rest", common.len()),
            );
            out.insert(sn, common);
        }
        out
    }

    fn finish(mut self, name: &str) -> (Value, Step) {
        self.node_addresses();
        for (sn, _) in &self.scopes {
            if !self
                .taken
                .get(sn)
                .is_some_and(|id| id.starts_with("Namespace "))
            {
                self.step.mapped(
                    &format!("namespace {sn}"),
                    &format!("parts.{sn}"),
                    if *sn == self.namespace {
                        "the namespace of the objects that name none: one scope"
                    } else {
                        "a namespace the objects name and no Namespace object declares: one scope"
                    },
                );
            }
        }
        let mut parts = Mapping::new();
        for (sn, v) in &self.scopes {
            let Some(pools) = self.scope_pools(sn) else {
                parts.insert(s(sn), v.clone());
                continue;
            };
            let id = self
                .taken
                .get(sn)
                .cloned()
                .unwrap_or_else(|| format!("namespace {sn}"));
            // The pools are said on the namespace's one entry (`story:coverage-rename-one-entry`).
            self.step.mapped_also(
                &id,
                &format!("parts.{sn}.placement.pools"),
                &format!(
                    "every workload of the namespace runs on a pool its node affinity names: the scope allows those pools, {}, in the order its workloads first name them, the first its default; each workload keeps its node.pool",
                    pools.join(", ")
                ),
            );
            let mut m = Mapping::new();
            for (k, x) in v.as_mapping().into_iter().flatten() {
                m.insert(k.clone(), x.clone());
                if k.as_str() == Some("kind") {
                    m.insert(
                        s("placement"),
                        map([("pools", list(pools.iter().map(|x| s(x)).collect()))]),
                    );
                }
            }
            parts.insert(s(sn), Value::Mapping(m));
        }
        // A scope's tolerations go before its source (`story:scope-tolerations`).
        for (sn, given) in self.scope_tolerations() {
            let Some(Value::Mapping(m)) = parts.get_mut(sn.as_str()) else {
                continue;
            };
            let mut out = Mapping::new();
            for (k, x) in std::mem::take(m) {
                if k.as_str() == Some("source") {
                    out.insert(s("tolerations"), list(given.clone()));
                }
                out.insert(k, x);
            }
            *m = out;
        }
        for w in &mut self.workloads {
            for p in &mut w.ports {
                if !(p.tcp && p.udp) {
                    continue;
                }
                // One number on TCP and UDP: the Service names it `<n>-tcp` and `<n>-udp`.
                let pair = match (&p.name, &p.udp_name) {
                    (Some(t), Some(u)) => match (t.strip_suffix("-tcp"), u.strip_suffix("-udp")) {
                        (Some(a), Some(b)) if a == b => Some(a.to_owned()),
                        _ if t == u => Some(t.clone()),
                        _ => None,
                    },
                    (t, u) => t.clone().or_else(|| u.clone()),
                };
                if pair.is_none() && (p.name.is_some() || p.udp_name.is_some()) {
                    self.step.loss(
                        &format!("{}: port {}", w.id, p.port),
                        Some(&format!("parts.{}.ports", w.part)),
                        &format!(
                            "TCP and UDP on {} under the names {} and {}: a port of both has one name, none written",
                            p.port,
                            p.name.as_deref().unwrap_or("-"),
                            p.udp_name.as_deref().unwrap_or("-")
                        ),
                    );
                }
                for (what, x) in [
                    ("published", p.published.is_some()),
                    ("protocol", p.protocol.is_some()),
                ] {
                    if x {
                        self.step.loss(
                            &format!("{}: port {}", w.id, p.port),
                            Some(&format!("parts.{}.ports", w.part)),
                            &format!("the {what} of a port served on TCP and UDP has no field: not written"),
                        );
                    }
                }
                p.name = pair;
            }
            if !w.ports.is_empty() {
                let ports = w.ports.iter().map(port_value).collect();
                insert_before(&mut w.m, "ports", list(ports), PORT_AFTER);
            }
            if !w.egress.is_empty() {
                w.m.insert(s("egress"), list(std::mem::take(&mut w.egress)));
            }
            w.m.insert(s("source"), source(self.digest, &w.id));
            parts.insert(s(&w.part), Value::Mapping(w.m.clone()));
            for (vn, v) in &w.volumes {
                parts.insert(s(vn), Value::Mapping(v.clone()));
            }
        }
        for (en, e) in &self.endpoints {
            parts.insert(s(en), Value::Mapping(e.clone()));
        }
        for (vn, v) in &self.volumes {
            parts.insert(s(vn), Value::Mapping(v.clone()));
        }
        if !self.host_network.is_empty() {
            self.step.loss(
                "binding: grants.host_network",
                None,
                &format!(
                    "the binding grant the host network needs, grants.host_network: [{}]; translate kubernetes writes no binding, so generate kubernetes refuses these parts (host_network_ungranted) until a binding grants them",
                    self.host_network.join(", ")
                ),
            );
        }
        let links: Vec<Value> = self
            .links
            .iter()
            .map(|((f, t), id)| {
                map([
                    ("from", s(f)),
                    ("to", s(t)),
                    ("source", source(self.digest, id)),
                ])
            })
            .collect();
        let mut arch = Mapping::new();
        arch.insert(s("format"), s(crate::generate::FORMAT));
        arch.insert(s("architecture"), s(name));
        arch.insert(s("source"), source(self.digest, "."));
        arch.insert(s("parts"), Value::Mapping(parts));
        arch.insert(s("links"), list(links));
        arch.insert(
            s("border"),
            list(self.border.iter().map(|b| s(b)).collect()),
        );
        (Value::Mapping(arch), self.step)
    }
}

/// The fields a workload part's `ports` is written before, so that it follows the resources.
const PORT_AFTER: [&str; 10] = [
    "checks",
    "environment",
    "secrets",
    "args",
    "secret_files",
    "volumes",
    "scratch",
    "node",
    "tolerations",
    "network",
];

/// Insert `key` before the first of `before` the mapping holds, else at its end.
fn insert_before(m: &mut Mapping, key: &str, v: Value, before: [&str; 10]) {
    let mut out = Mapping::new();
    let mut done = false;
    for (k, x) in std::mem::take(m) {
        if !done && k.as_str().is_some_and(|k| before.contains(&k)) {
            out.insert(s(key), v.clone());
            done = true;
        }
        out.insert(k, x);
    }
    if !done {
        out.insert(s(key), v);
    }
    *m = out;
}

fn port_value(p: &Port) -> Value {
    if p.udp {
        let mut m = Mapping::new();
        if let Some(x) = &p.name {
            m.insert(s("name"), s(x));
        }
        match (p.end, p.tcp) {
            (Some(b), _) => m.insert(s("udp_range"), list(vec![n(p.port), n(b)])),
            (None, true) => m.insert(s("tcp_udp"), n(p.port)),
            (None, false) => m.insert(s("udp"), n(p.port)),
        };
        return Value::Mapping(m);
    }
    if p.name.is_none() && p.protocol.is_none() && p.published.is_none() {
        return n(p.port);
    }
    let mut m = Mapping::new();
    m.insert(s("port"), n(p.port));
    m.insert(s("bind"), s("all"));
    if let Some(x) = &p.name {
        m.insert(s("name"), s(x));
    }
    if let Some(x) = &p.protocol {
        m.insert(s("protocol"), s(x));
    }
    if let Some(x) = p.published {
        m.insert(s("published"), n(x));
    }
    Value::Mapping(m)
}

/// Whether a size limit has the form of a scratch directory's size: a whole number of Ki, Mi, Gi
/// or Ti.
fn scratch_size(z: &str) -> bool {
    ["Ki", "Mi", "Gi", "Ti"].iter().any(|u| {
        z.strip_suffix(u)
            .is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
    })
}

/// The access, size and sharing of a claim's spec.
fn volume_fields(v: &mut Mapping, spec: Option<&Value>, notes: &mut Vec<String>) {
    let modes = seq(spec.and_then(|x| x.get("accessModes")));
    let (access, sharing) = match modes.first().and_then(Value::as_str) {
        Some("ReadWriteOnce") | None => ("read_write_once", "exclusive"),
        Some("ReadOnlyMany") => ("read_only_many", "shared_read_only"),
        Some("ReadWriteMany") => ("read_write_many", "shared_read_write"),
        Some(other) => {
            notes.push(format!(
                "access mode {other} has no construct: read_write_once"
            ));
            ("read_write_once", "exclusive")
        }
    };
    if modes.len() > 1 {
        notes.push("only the first access mode is kept".into());
    }
    v.insert(s("access"), s(access));
    match spec
        .and_then(|x| at(x, &["resources", "requests", "storage"]))
        .and_then(text)
    {
        Some(size) => {
            v.insert(s("size"), s(&size));
        }
        None => notes.push("no size requested".into()),
    }
    v.insert(s("sharing"), s(sharing));
    if spec.and_then(|x| x.get("storageClassName")).is_some() {
        notes.push("the storage class is a fact of the target, not kept".into());
    }
}

enum Peer {
    Workloads(Vec<usize>),
    Resolver,
    Block(String),
    Unknown(String),
}

/// A decimal `<digits>[.<digits>]` as its digits and the count after the point.
fn decimal(x: &str) -> Option<(u128, u32)> {
    let (i, f) = x.split_once('.').unwrap_or((x, ""));
    let digits = format!("{i}{f}");
    if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    Some((digits.parse().ok()?, u32::try_from(f.len()).ok()?))
}

/// A CPU quantity in millicores, rounded up; false when it was rounded.
fn cpu(v: &Value) -> Option<(u64, bool)> {
    let t = text(v)?;
    let (num, scale) = match t.strip_suffix('m') {
        Some(x) => (x, 1u128),
        None => (t.as_str(), 1000),
    };
    let (m, d) = decimal(num)?;
    let den = 10u128.checked_pow(d)?;
    let x = m.checked_mul(scale)?;
    Some((u64::try_from(x.div_ceil(den)).ok()?, x % den == 0))
}

/// A memory quantity in MiB, rounded up; false when it was rounded.
fn memory(v: &Value) -> Option<(u64, bool)> {
    let t = text(v)?;
    const SUFFIXES: [(&str, u128); 12] = [
        ("Ki", 1 << 10),
        ("Mi", 1 << 20),
        ("Gi", 1 << 30),
        ("Ti", 1 << 40),
        ("Pi", 1 << 50),
        ("Ei", 1 << 60),
        ("k", 1_000),
        ("M", 1_000_000),
        ("G", 1_000_000_000),
        ("T", 1_000_000_000_000),
        ("P", 1_000_000_000_000_000),
        ("E", 1_000_000_000_000_000_000),
    ];
    let (num, mult) = SUFFIXES
        .iter()
        .find_map(|(x, m)| t.strip_suffix(x).map(|n| (n, *m)))
        .unwrap_or((t.as_str(), 1));
    let (m, d) = decimal(num)?;
    let den = 10u128.checked_pow(d)?.checked_mul(1 << 20)?;
    let x = m.checked_mul(mult)?;
    Some((u64::try_from(x.div_ceil(den)).ok()?, x % den == 0))
}
