//! The check of a manifest set against a declared architecture (requirement R68 of
//! `story:generate-out-kubernetes`). It refuses:
//!
//! - `secret_undeclared`: a reference to a secret the architecture does not declare for the part
//!   (in `secrets`, an `environment` variable or a `secret_files` entry): `secretKeyRef`,
//!   `secretRef`, a `secret` volume or projection, `imagePullSecrets`, a `Secret` object, a
//!   kustomize `secretGenerator` entry;
//! - `secret_value`: a `Secret` with `data` or `stringData`, a `secretGenerator` with `literals`,
//!   `files` or `envs`;
//! - `egress_undeclared`: a destination in the egress annotation the part does not declare, or an
//!   egress rule of a NetworkPolicy that allows a destination the part does not declare: a rule
//!   with no `to` (every destination), an `ipBlock` that is no addressed destination of the part
//!   (a host name's address only with the binding that gives it, `check kubernetes --binding`),
//!   pods of a unit it has no link to or of a namespace and labels it does not declare, or the
//!   cluster resolver for a part with no egress entry and no link;
//! - `egress_unknown_key`: a key in the egress annotation namespace other than `destinations`;
//! - `placeholder_unlisted`: a placeholder of an address resolved at apply time
//!   (`<cluster-host:<host name>>`, `crate::generate::network::placeholder`) that the list beside
//!   the directory (`<dir>.placeholders.json`) does not hold with its host name;
//! - `placeholder_unresolved`: with the address the apply step put in place (`--cluster-host
//!   <cidr>`), a placeholder left anywhere in a manifest
//!   (`story:binding-address-resolved-at-apply`).
//!
//! A refusal names the manifest, the document, the object path and the rule, never the value.
//! The part of an object is its `cloudspec/part` annotation; an object without one is held to the
//! union of every part's declarations.
//!
//! The directory as a whole is held to the generate that wrote it, by its coverage report (beside
//! the directory as `<dir>.coverage.json` unless `--coverage` names it), and to the declared
//! architecture. It refuses:
//!
//! - `coverage_missing`: no coverage report at that path, named as the violation's `manifest`;
//! - `placeholder_list_missing`: a manifest holds a placeholder and no list of placeholders lies
//!   beside the directory, its path named as the violation's `manifest`;
//! - `generated_with_refusal`: each refused entry of the coverage report, its `object` and its
//!   rule as `refusal` (a refused generate writes no manifest);
//! - `object_missing`: an object the declared architecture needs, with its `part` and `kind`:
//!   for each workload part that is not external, its workload object (`Deployment`, or
//!   `StatefulSet` when a volume is `per` it; `Job` or `CronJob` for an agent or a service of shape `job` or
//!   `schedule`, `DaemonSet` for a service of shape `daemon`; `workload`, any of these, for a part the generator has no form for), its
//!   `Service` when it serves a port on every address, and the `Ingress` of a frontend's route
//!   that is not bound to loopback; for each volume `in` a workload part, its
//!   `PersistentVolumeClaim`, with the volume as `part`. An object is found by kind, name (the
//!   part) and namespace (the scope the part, or the workload a volume is in, is `in`);
//! - `claim_template_changed`: a StatefulSet of a workload part whose claim templates differ from
//!   the volumes `per` that part (access mode, size, a volume added or removed), with its `part`:
//!   `kubectl apply` cannot change a claim template, so the StatefulSet must be replaced. Checked
//!   with the previous output as `--dir` and the new architecture as `--declared`.
//! - `scratch_mount_differs`: a workload object (Deployment, StatefulSet, Job or CronJob) of a
//!   workload part whose `emptyDir` mounts differ from the part's `scratch`
//!   (`story:workload-scratch-directories`), with its `part`: a mount at a path no entry declares,
//!   of another medium or size limit, or read-only, and a declared entry with no mount.
//! - `shared_volume_unmounted`: a workload object of a workload part that does not mount a volume
//!   `in` that part (`story:shared-volume-claim`), with its `part`: no pod volume of the volume's
//!   PersistentVolumeClaim, or no container mount of it at the volume's `mount`.
//!
//! With a binding that says the cluster serves no Ingress (`target.ingress: none`,
//! `story:frontend-forward-without-ingress`) a frontend needs no Ingress, and it refuses:
//!
//! - `ingress_not_served`: an Ingress in the directory, at its `kind`;
//! - `forward_unrouted`: a forward of a frontend that no container of the frontend carries (the
//!   arguments of the binding's `frontend.forward_args` for it), with its `part`.
//!
//! An egress rule from a frontend's pods to a unit its forwards name is declared only with such
//! a binding that also lowers frontends as files and gives `frontend.forward_args`
//! ([`crate::generate::files::carried`], the one case `generate kubernetes` writes it); in every
//! other mode it is `egress_undeclared`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_norway::Value;

use crate::arch::format::block_of;
use crate::generate::network::{self, Allowed};
use crate::generate::{serves, EGRESS_KEY, EGRESS_PREFIX};
use crate::yaml::{at, dest, entries, seq, str_at, text};

#[derive(Serialize)]
pub struct Violation {
    pub manifest: String,
    pub document: usize,
    pub path: String,
    pub rule: &'static str,
    pub message: &'static str,
    /// `object_missing`: the part of the architecture that needs the object.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub part: Option<String>,
    /// `object_missing`: the kind of the object that is missing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// `generated_with_refusal`: the object path of the refused coverage entry.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub object: Option<String>,
    /// `generated_with_refusal`: the rule the refused coverage entry names.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refusal: Option<String>,
}

impl Violation {
    fn new(
        manifest: &str,
        document: usize,
        path: String,
        rule: &'static str,
        message: &'static str,
    ) -> Self {
        Violation {
            manifest: manifest.into(),
            document,
            path,
            rule,
            message,
            part: None,
            kind: None,
            object: None,
            refusal: None,
        }
    }
}

#[derive(Serialize)]
pub struct Report {
    pub format: &'static str,
    pub valid: bool,
    pub violations: Vec<Violation>,
}

const MSG_SECRET_REF: &str =
    "references a secret the declared architecture does not name for this part";
const MSG_SECRET_VALUE: &str = "carries a secret value; a manifest set holds secret names only";
const MSG_EGRESS: &str =
    "names an egress destination the declared architecture does not name for this part";
const MSG_EGRESS_RULE: &str =
    "a NetworkPolicy egress rule allows a destination the declared architecture does not name for this part";
const MSG_EGRESS_KEY: &str =
    "a key in the egress annotation namespace that is not known (known: destinations)";
const MSG_COVERAGE_MISSING: &str =
    "no coverage report at this path: no generate step is recorded for this manifest set";
const MSG_REFUSED: &str =
    "the generate that wrote this directory refused an object of its input; a refused generate writes no manifest";
const MSG_OBJECT: &str =
    "an object the declared architecture needs for this part is not in the directory";
const MSG_CLAIM: &str =
    "a claim template of this StatefulSet differs from the declared volumes per its part (access mode, size, a volume added or removed); kubectl apply cannot change it in place: replace the StatefulSet";
const MSG_WORKLOAD: &str =
    "the declared architecture needs a workload object (Deployment, StatefulSet, Job, CronJob or DaemonSet) for this part; none is in the directory";
const MSG_SCRATCH: &str =
    "an emptyDir mount of this workload differs from the scratch directories declared for its part (a path added, removed or moved, its medium or size limit, or a read-only mount)";
const MSG_SHARED: &str =
    "this workload does not mount a volume declared in its part (a pod volume of its PersistentVolumeClaim, mounted at the volume's mount)";
const MSG_LIST_MISSING: &str =
    "a manifest holds a placeholder of an address resolved at apply time, and no list of placeholders lies at this path";
const MSG_UNLISTED: &str =
    "a placeholder of an address resolved at apply time that the list of placeholders beside the directory does not hold with its host name";
const MSG_INGRESS: &str =
    "an Ingress, and the binding says the cluster serves none (target.ingress: none): nothing routes by it";
const MSG_UNROUTED: &str =
    "a forward of a frontend that nothing routes: the cluster serves no Ingress (target.ingress: none), and no container of the frontend carries the arguments of the binding's frontend.forward_args for it";
const MSG_UNRESOLVED: &str =
    "a placeholder of an address resolved at apply time is left where the apply step puts the address";

/// The kinds a `workload` need accepts.
const WORKLOAD_KINDS: [&str; 5] = ["Deployment", "StatefulSet", "Job", "CronJob", "DaemonSet"];

struct Declared {
    secrets: BTreeSet<String>,
    egress: BTreeSet<String>,
}

fn declared(arch: &Value, part: Option<&str>) -> Declared {
    let mut d = Declared {
        secrets: BTreeSet::new(),
        egress: BTreeSet::new(),
    };
    for (pn, p) in entries(arch.get("parts")) {
        // A part beside another runs in that part's pod: its secrets and egress are the pod's.
        if part.is_some_and(|x| x != pn && crate::arch::ess::beside_of(p) != Some(x)) {
            continue;
        }
        d.secrets.extend(crate::config::secret_names(p));
        d.egress
            .extend(seq(p.get("egress")).iter().filter_map(dest));
    }
    d
}

/// The check of the manifests in `dir`, with the coverage report of the generate that wrote them
/// at `cov`, and the addresses the binding gave host names (`network.addresses`, an `ipBlock` to
/// one of them is declared by the binding alone, and the pods it gave host names). The
/// placeholders of addresses resolved at apply time are held to the list at `list`; `applied`:
/// the apply step has put the address in their place, so none may be left. The binding, when
/// given, says whether the cluster serves Ingress objects (`target.ingress`) and how a
/// static-file server forwards (`frontend.forward_args`).
#[allow(clippy::too_many_arguments)]
pub fn check_dir(
    dir: &Path,
    cov: &Path,
    list: &Path,
    arch: &Value,
    addresses: &BTreeMap<String, String>,
    host_pods: &BTreeMap<String, network::PodSet>,
    applied: bool,
    binding: Option<&Value>,
) -> Result<Report, String> {
    let not_served = crate::generate::ingresses(binding)? == crate::generate::Ingresses::NotServed;
    // The arguments of a forward when the static-file server carries the forwards; then, and only
    // then, a frontend's pods may reach the units its forwards name.
    let carried = crate::generate::files::carried(binding)?;
    let mut files = Vec::new();
    collect(dir, &mut files)?;
    files.sort();
    let mut out = Vec::new();
    coverage(cov, &mut out)?;
    let listed = placeholder_list(list)?;
    let mut placeholders = false;
    let mut found = BTreeSet::new();
    let mut sets = Vec::new();
    let mut pods = Vec::new();
    for f in files {
        let rel = f
            .strip_prefix(dir)
            .unwrap_or(&f)
            .to_string_lossy()
            .into_owned();
        let body = std::fs::read_to_string(&f).map_err(|e| format!("{rel}: {e}"))?;
        let kustomization = matches!(
            f.file_name().and_then(|n| n.to_str()),
            Some("kustomization.yaml" | "kustomization.yml")
        );
        for (i, de) in serde_norway::Deserializer::from_str(&body).enumerate() {
            let doc = Value::deserialize(de).map_err(|e| format!("{rel}: {e}"))?;
            if doc.is_null() {
                continue;
            }
            if let (Some(kind), Some(name)) =
                (str_at(&doc, &["kind"]), str_at(&doc, &["metadata", "name"]))
            {
                let ns = str_at(&doc, &["metadata", "namespace"]).unwrap_or("");
                found.insert((kind.to_owned(), ns.to_owned(), name.to_owned()));
                if kind == "Ingress" && not_served {
                    out.push(Violation::new(
                        &rel,
                        i,
                        "kind".into(),
                        "ingress_not_served",
                        MSG_INGRESS,
                    ));
                }
                if kind == "StatefulSet" {
                    sets.push(Set {
                        manifest: rel.clone(),
                        doc: i,
                        ns: ns.to_owned(),
                        name: name.to_owned(),
                        claims: seq(at(&doc, &["spec", "volumeClaimTemplates"])).to_vec(),
                    });
                }
                if WORKLOAD_KINDS.contains(&kind) {
                    let prefix = if kind == "CronJob" {
                        "spec.jobTemplate.spec.template.spec"
                    } else {
                        "spec.template.spec"
                    };
                    let path: Vec<&str> = prefix.split('.').collect();
                    pods.push(Pod {
                        manifest: rel.clone(),
                        doc: i,
                        kind: kind.to_owned(),
                        ns: ns.to_owned(),
                        name: name.to_owned(),
                        prefix,
                        spec: at(&doc, &path).cloned().unwrap_or(Value::Null),
                    });
                }
            }
            let part = str_at(&doc, &["metadata", "annotations", "cloudspec/part"]);
            let mut c = Ctx {
                manifest: &rel,
                doc: i,
                d: declared(arch, part),
                net: network::allowed(arch, part, addresses, host_pods, carried.is_some()),
                listed: listed.as_ref(),
                applied,
                placeholders: &mut placeholders,
                out: &mut out,
            };
            c.document(&doc, kustomization);
        }
    }
    if placeholders && listed.is_none() && !applied {
        out.push(Violation::new(
            &list.to_string_lossy(),
            0,
            String::new(),
            "placeholder_list_missing",
            MSG_LIST_MISSING,
        ));
    }
    for n in needed(arch, !not_served) {
        let kinds: &[&str] = if n.kind == "workload" {
            &WORKLOAD_KINDS
        } else {
            std::slice::from_ref(&n.kind)
        };
        let present = found.iter().any(|(k, ns, name)| {
            kinds.contains(&k.as_str())
                && *name == n.part
                && n.ns.as_deref().is_none_or(|x| x == ns)
        });
        if !present {
            let message = if n.kind == "workload" {
                MSG_WORKLOAD
            } else {
                MSG_OBJECT
            };
            let mut v = Violation::new(".", 0, n.path, "object_missing", message);
            v.part = Some(n.part);
            v.kind = Some(n.kind.into());
            out.push(v);
        }
    }
    for s in &sets {
        claim_templates(arch, s, &mut out);
    }
    for p in &pods {
        scratch_mounts(arch, p, &mut out);
        shared_mounts(arch, p, &mut out);
    }
    if not_served {
        let root = crate::generate::files::root(binding);
        unrouted(arch, &pods, carried.as_deref(), &root, &mut out);
    }
    Ok(Report {
        format: "cloudspec-check/1",
        valid: out.is_empty(),
        violations: out,
    })
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let rd = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for e in rd {
        let p = e.map_err(|e| e.to_string())?.path();
        if p.is_dir() {
            collect(&p, out)?;
        } else if matches!(p.extension().and_then(|x| x.to_str()), Some("yaml" | "yml")) {
            out.push(p);
        }
    }
    Ok(())
}

/// The list of placeholders at `path` (`cloudspec-placeholders/1`), each placeholder with the
/// host name it serves; `None` when there is none.
fn placeholder_list(path: &Path) -> Result<Option<BTreeMap<String, String>>, String> {
    let name = path.to_string_lossy();
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{name}: {e}")),
    };
    let list: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| format!("{name}: {e}"))?;
    if list["format"] != "cloudspec-placeholders/1" {
        return Err(format!("{name}: not cloudspec-placeholders/1"));
    }
    let none = Vec::new();
    Ok(Some(
        list["placeholders"]
            .as_array()
            .unwrap_or(&none)
            .iter()
            .filter_map(|p| {
                Some((
                    p["placeholder"].as_str()?.to_owned(),
                    p["host"].as_str()?.to_owned(),
                ))
            })
            .collect(),
    ))
}

/// The coverage report of the generate that wrote the directory, at `path`: `coverage_missing`
/// without one, `generated_with_refusal` for each refused entry (and for a refused step that
/// lists none). Each names the path as its `manifest`. A `not_expressed` entry is left out by its
/// step, never a refusal (`story:coverage-not-expressed`), and its step is never `refused` for it.
fn coverage(path: &Path, out: &mut Vec<Violation>) -> Result<(), String> {
    let name = path.to_string_lossy().into_owned();
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            out.push(Violation::new(
                &name,
                0,
                String::new(),
                "coverage_missing",
                MSG_COVERAGE_MISSING,
            ));
            return Ok(());
        }
        Err(e) => return Err(format!("{name}: {e}")),
    };
    let cov: serde_json::Value = serde_json::from_str(&text).map_err(|e| format!("{name}: {e}"))?;
    if cov["format"] != "cloudspec-coverage/1" {
        return Err(format!("{name}: not cloudspec-coverage/1"));
    }
    let none = Vec::new();
    for (i, s) in cov["steps"].as_array().unwrap_or(&none).iter().enumerate() {
        let mut listed = false;
        for (j, e) in s["entries"].as_array().unwrap_or(&none).iter().enumerate() {
            if e["status"] != "refused" {
                continue;
            }
            listed = true;
            let mut v = Violation::new(
                &name,
                0,
                format!("steps[{i}].entries[{j}]"),
                "generated_with_refusal",
                MSG_REFUSED,
            );
            v.object = e["object"].as_str().map(Into::into);
            v.refusal = e["rule"].as_str().map(Into::into);
            out.push(v);
        }
        if !listed && s["status"] == "refused" {
            out.push(Violation::new(
                &name,
                0,
                format!("steps[{i}]"),
                "generated_with_refusal",
                MSG_REFUSED,
            ));
        }
    }
    Ok(())
}

/// A StatefulSet of the directory and its claim templates.
struct Set {
    manifest: String,
    doc: usize,
    ns: String,
    name: String,
    claims: Vec<Value>,
}

/// `claim_template_changed`: the claim templates of a StatefulSet of a workload part against the
/// volumes `per` that part in the declared architecture, as `generate kubernetes` writes them
/// (`src/generate.rs`): one template per volume, by name, with its access mode and size. A
/// template of another access mode or size, a template whose volume is not declared, and a
/// declared volume with no template each need the StatefulSet replaced.
fn claim_templates(arch: &Value, s: &Set, out: &mut Vec<Violation>) {
    let parts = entries(arch.get("parts"));
    let Some((pn, p)) = parts
        .iter()
        .find(|(n, _)| *n == s.name)
        .filter(|(_, p)| block_of(p) == Some("workloads"))
    else {
        return;
    };
    if str_at(p, &["in"]).is_some_and(|ns| ns != s.ns) {
        return;
    }
    let vols: Vec<(&str, &Value)> = parts
        .iter()
        .filter(|(_, v)| block_of(v) == Some("resources") && str_at(v, &["per"]) == Some(pn))
        .copied()
        .collect();
    let mut refuse = |path: String| {
        let mut v = Violation::new(
            &s.manifest,
            s.doc,
            path,
            "claim_template_changed",
            MSG_CLAIM,
        );
        v.part = Some((*pn).to_owned());
        v.kind = Some("StatefulSet".into());
        out.push(v);
    };
    let mut seen = BTreeSet::new();
    for (i, c) in s.claims.iter().enumerate() {
        let path = format!("spec.volumeClaimTemplates[{i}]");
        let name = str_at(c, &["metadata", "name"]).unwrap_or("");
        let Some((_, v)) = vols.iter().find(|(vn, _)| *vn == name) else {
            refuse(path);
            continue;
        };
        seen.insert(name);
        let access = match str_at(v, &["access"]) {
            Some("read_write_once") | None => Some("ReadWriteOnce"),
            Some("read_only_many") => Some("ReadOnlyMany"),
            Some("read_write_many") => Some("ReadWriteMany"),
            Some(_) => None,
        };
        let modes: Vec<&str> = seq(at(c, &["spec", "accessModes"]))
            .iter()
            .filter_map(Value::as_str)
            .collect();
        let size = at(v, &["size"]).and_then(text);
        let storage = at(c, &["spec", "resources", "requests", "storage"]).and_then(text);
        if access.is_some_and(|a| modes != [a]) || size != storage {
            refuse(path);
        }
    }
    if vols.iter().any(|(vn, _)| !seen.contains(vn)) {
        refuse("spec.volumeClaimTemplates".into());
    }
}

/// A workload object of the directory and its pod spec.
struct Pod {
    manifest: String,
    doc: usize,
    kind: String,
    ns: String,
    name: String,
    /// The object path of the pod spec.
    prefix: &'static str,
    spec: Value,
}

/// `scratch_mount_differs`: the `emptyDir` mounts of a workload object of a workload part against
/// the part's `scratch`, as `generate kubernetes` writes them (`src/generate.rs`): one emptyDir
/// per entry, mounted read-write at its path, `medium: Memory` for memory, `sizeLimit` from
/// `size`. A mount at a path no entry declares, of another medium or size, or read-only, and a
/// declared entry with no mount each differ.
fn scratch_mounts(arch: &Value, pod: &Pod, out: &mut Vec<Violation>) {
    let parts = entries(arch.get("parts"));
    let Some((pn, p)) = parts
        .iter()
        .find(|(n, _)| *n == pod.name)
        .filter(|(_, p)| block_of(p) == Some("workloads"))
    else {
        return;
    };
    if str_at(p, &["in"]).is_some_and(|ns| ns != pod.ns) {
        return;
    }
    // The parts beside this one run in its pod: their scratch is the pod's too.
    let declared: Vec<((&str, usize), crate::config::Scratch<'_>)> = std::iter::once((*pn, *p))
        .chain(crate::arch::ess::beside_parts(&parts, pn))
        .flat_map(|(n, q)| {
            crate::config::scratch(q)
                .into_iter()
                .map(move |(i, d)| ((n, i), d))
        })
        .collect();
    let empty: Vec<(&str, &Value)> = seq(pod.spec.get("volumes"))
        .iter()
        .filter_map(|v| Some((str_at(v, &["name"])?, v.get("emptyDir")?)))
        .collect();
    let mut refuse = |path: String| {
        let mut v = Violation::new(
            &pod.manifest,
            pod.doc,
            path,
            "scratch_mount_differs",
            MSG_SCRATCH,
        );
        v.part = Some((*pn).to_owned());
        v.kind = Some(pod.kind.clone());
        out.push(v);
    };
    let mut seen = BTreeSet::new();
    for (ci, c) in seq(pod.spec.get("containers")).iter().enumerate() {
        for (mi, m) in seq(c.get("volumeMounts")).iter().enumerate() {
            let Some((_, dir)) = empty.iter().find(|(n, _)| Some(*n) == str_at(m, &["name"]))
            else {
                continue;
            };
            let path = str_at(m, &["mountPath"]).unwrap_or("");
            let medium = str_at(dir, &["medium"]).unwrap_or("");
            let size = at(dir, &["sizeLimit"]).and_then(text);
            let read_only = m.get("readOnly").and_then(Value::as_bool) == Some(true);
            let same = declared.iter().find(|(_, d)| {
                crate::config::trimmed(d.path) == crate::config::trimmed(path)
                    && (medium == "Memory") == d.memory
                    && matches!(medium, "" | "Memory")
                    && d.size.map(str::to_owned) == size
            });
            match same {
                Some((i, _)) if !read_only => {
                    seen.insert(*i);
                }
                _ => refuse(format!(
                    "{}.containers[{ci}].volumeMounts[{mi}]",
                    pod.prefix
                )),
            }
        }
    }
    if declared.iter().any(|(i, _)| !seen.contains(i)) {
        refuse(format!("{}.volumes", pod.prefix));
    }
}

/// `forward_unrouted`, on a cluster that serves no Ingress (`target.ingress: none`): a forward of
/// a frontend part whose route is served on every address and that no workload object of the
/// frontend carries, as `generate kubernetes` writes it: the arguments of the binding's
/// `frontend.forward_args` for that forward ([`crate::generate::files::forward_words`]), in order,
/// among the arguments of a container. Without `forward_args` under the files lowering
/// ([`crate::generate::files::carried`]) no forward is carried.
fn unrouted(
    arch: &Value,
    pods: &[Pod],
    template: Option<&[String]>,
    root: &str,
    out: &mut Vec<Violation>,
) {
    for (pn, p) in entries(arch.get("parts")) {
        let route = p.get("route");
        let port = route.and_then(|r| at(r, &["port"])).and_then(Value::as_u64);
        if block_of(p) != Some("workloads")
            || str_at(p, &["kind"]) != Some("frontend")
            || p.get("external").and_then(Value::as_bool) == Some(true)
            || port.is_none()
            || route.and_then(|r| str_at(r, &["bind"])) == Some("loopback")
        {
            continue;
        }
        let port = port.map(|x| x.to_string()).unwrap_or_default();
        let ns = str_at(p, &["in"]);
        for (i, f) in seq(p.get("forward")).iter().enumerate() {
            let carried = template.is_some_and(|t| {
                let words = crate::generate::files::forward_words(t, f, &port, root);
                pods.iter()
                    .filter(|pod| pod.name == pn && ns.is_none_or(|x| x == pod.ns))
                    .flat_map(|pod| seq(pod.spec.get("containers")))
                    .any(|c| {
                        let args: Vec<&str> = seq(c.get("args"))
                            .iter()
                            .filter_map(Value::as_str)
                            .collect();
                        args.windows(words.len()).any(|w| w == words)
                    })
            });
            if !carried {
                let mut v = Violation::new(
                    ".",
                    0,
                    format!("parts.{pn}.forward[{i}]"),
                    "forward_unrouted",
                    MSG_UNROUTED,
                );
                v.part = Some(pn.to_owned());
                out.push(v);
            }
        }
    }
}

/// An object the declared architecture needs in the directory.
struct Need {
    part: String,
    /// The namespace: the scope the part is `in`; `None` when it names none.
    ns: Option<String>,
    /// The object kind, or `workload` for any of [`WORKLOAD_KINDS`].
    kind: &'static str,
    path: String,
}

/// The objects `generate kubernetes` writes for the declared architecture (`src/generate.rs`):
/// each workload part's workload object, its Service when it serves a port on every address, and
/// a frontend's Ingress when its route is not bound to loopback and the cluster serves Ingress
/// objects (no `target.ingress: none`). External parts are never
/// deployed.
fn needed(arch: &Value, ingress_served: bool) -> Vec<Need> {
    let parts = entries(arch.get("parts"));
    let mut out = Vec::new();
    for (pn, p) in &parts {
        // A part beside another is a container of that part's workload object: no object of
        // its own.
        if block_of(p) != Some("workloads")
            || p.get("external").and_then(Value::as_bool) == Some(true)
            || crate::arch::ess::beside_of(p).is_some()
        {
            continue;
        }
        let per = parts
            .iter()
            .any(|(_, v)| block_of(v) == Some("resources") && str_at(v, &["per"]) == Some(pn));
        let set = if per { "StatefulSet" } else { "Deployment" };
        let wkind = str_at(p, &["kind"]);
        let kind = match (wkind, str_at(p, &["shape"])) {
            (Some("agent" | "service"), Some("job")) => "Job",
            (Some("agent" | "service"), Some("schedule")) => "CronJob",
            (Some("service"), Some("daemon")) => "DaemonSet",
            (Some("service" | "frontend"), _) | (Some("agent"), None | Some("service")) => set,
            _ => "workload",
        };
        let ns = str_at(p, &["in"]).map(str::to_owned);
        let pp = format!("parts.{pn}");
        let need = |kind, path: &str| Need {
            part: (*pn).to_owned(),
            ns: ns.clone(),
            kind,
            path: path.to_owned(),
        };
        out.push(need(kind, &pp));
        if matches!(kind, "Deployment" | "StatefulSet" | "DaemonSet") && serves(p) {
            out.push(need("Service", &pp));
        }
        let route = p.get("route");
        if ingress_served
            && wkind == Some("frontend")
            && route
                .and_then(|r| at(r, &["port"]))
                .and_then(Value::as_u64)
                .is_some()
            && route.and_then(|r| str_at(r, &["bind"])) != Some("loopback")
        {
            out.push(need("Ingress", &format!("{pp}.route")));
        }
        for (vn, _) in shared_volumes(&parts, pn) {
            out.push(Need {
                part: vn.to_owned(),
                ns: ns.clone(),
                kind: "PersistentVolumeClaim",
                path: format!("parts.{vn}"),
            });
        }
    }
    out
}

/// The volumes `in` a workload part (not `per` it): its one claim each, shared by every pod.
fn shared_volumes<'a>(parts: &[(&'a str, &'a Value)], pn: &str) -> Vec<(&'a str, &'a Value)> {
    parts
        .iter()
        .filter(|(_, v)| crate::generate::shared_in(v) == Some(pn))
        .copied()
        .collect()
}

/// `shared_volume_unmounted`: a workload object of a workload part that does not mount a volume
/// `in` that part as `generate kubernetes` writes it (`src/generate.rs`): a pod volume whose
/// `persistentVolumeClaim.claimName` is the volume, and a container mount of that pod volume at
/// the volume's `mount`. The claim itself is an `object_missing` need.
fn shared_mounts(arch: &Value, pod: &Pod, out: &mut Vec<Violation>) {
    let parts = entries(arch.get("parts"));
    let Some((pn, p)) = parts
        .iter()
        .find(|(n, _)| *n == pod.name)
        .filter(|(_, p)| block_of(p) == Some("workloads"))
    else {
        return;
    };
    if str_at(p, &["in"]).is_some_and(|ns| ns != pod.ns) {
        return;
    }
    for (vn, v) in shared_volumes(&parts, pn) {
        let want = str_at(v, &["mount"]).unwrap_or("");
        let names: Vec<&str> = seq(pod.spec.get("volumes"))
            .iter()
            .filter(|x| str_at(x, &["persistentVolumeClaim", "claimName"]) == Some(vn))
            .filter_map(|x| str_at(x, &["name"]))
            .collect();
        let mounted = seq(pod.spec.get("containers")).iter().any(|c| {
            seq(c.get("volumeMounts")).iter().any(|m| {
                str_at(m, &["name"]).is_some_and(|n| names.contains(&n))
                    && str_at(m, &["mountPath"]).map(crate::config::trimmed)
                        == Some(crate::config::trimmed(want))
            })
        });
        if !mounted {
            let mut x = Violation::new(
                &pod.manifest,
                pod.doc,
                format!("{}.volumes", pod.prefix),
                "shared_volume_unmounted",
                MSG_SHARED,
            );
            x.part = Some((*pn).to_owned());
            x.kind = Some(pod.kind.clone());
            out.push(x);
        }
    }
}

/// A path segment: `.key`, or `["key"]` when the key holds a dot or a slash.
fn join(path: &str, key: &str) -> String {
    if key.contains(['.', '/']) {
        format!("{path}[\"{key}\"]")
    } else if path.is_empty() {
        key.to_owned()
    } else {
        format!("{path}.{key}")
    }
}

struct Ctx<'a> {
    manifest: &'a str,
    doc: usize,
    d: Declared,
    net: Allowed,
    /// The list of placeholders beside the directory, placeholder to host name.
    listed: Option<&'a BTreeMap<String, String>>,
    /// The apply step has put the address in place of every placeholder.
    applied: bool,
    /// Set when a manifest holds a placeholder.
    placeholders: &'a mut bool,
    out: &'a mut Vec<Violation>,
}

impl Ctx<'_> {
    fn refuse(&mut self, path: String, rule: &'static str, message: &'static str) {
        self.out
            .push(Violation::new(self.manifest, self.doc, path, rule, message));
    }

    fn name_ref(&mut self, v: &Value, key: &str, path: &str) {
        if let Some(name) = at(v, &[key]).and_then(text) {
            if !self.d.secrets.contains(&name) {
                self.refuse(join(path, key), "secret_undeclared", MSG_SECRET_REF);
            }
        }
    }

    fn document(&mut self, doc: &Value, kustomization: bool) {
        let kind = str_at(doc, &["kind"]);
        if kind == Some("Secret") {
            if let Some(m) = doc.get("metadata") {
                self.name_ref(m, "name", "metadata");
            }
            for field in ["data", "stringData"] {
                for (k, _) in entries(doc.get(field)) {
                    self.refuse(join(field, k), "secret_value", MSG_SECRET_VALUE);
                }
            }
        }
        if kustomization || kind == Some("Kustomization") {
            for (i, g) in seq(doc.get("secretGenerator")).iter().enumerate() {
                let gp = format!("secretGenerator[{i}]");
                self.name_ref(g, "name", &gp);
                for field in ["literals", "files", "envs"] {
                    for (j, _) in seq(g.get(field)).iter().enumerate() {
                        self.refuse(
                            format!("{gp}.{field}[{j}]"),
                            "secret_value",
                            MSG_SECRET_VALUE,
                        );
                    }
                }
            }
        }
        if kind == Some("NetworkPolicy") {
            self.network_policy(doc);
        }
        self.walk(doc, "", None);
    }

    fn walk(&mut self, v: &Value, path: &str, parent: Option<&str>) {
        match v {
            Value::Mapping(m) => {
                for (k, val) in m {
                    let Some(k) = k.as_str() else { continue };
                    let p = join(path, k);
                    match k {
                        "secretKeyRef" | "secretRef" => self.name_ref(val, "name", &p),
                        "secret" if val.is_mapping() => {
                            let key = if val.get("secretName").is_some() {
                                "secretName"
                            } else {
                                "name"
                            };
                            self.name_ref(val, key, &p);
                        }
                        "imagePullSecrets" => {
                            for (i, x) in seq(Some(val)).iter().enumerate() {
                                self.name_ref(x, "name", &format!("{p}[{i}]"));
                            }
                        }
                        "annotations" if parent == Some("metadata") => self.egress(val, &p),
                        _ => {}
                    }
                    self.walk(val, &p, Some(k));
                }
            }
            Value::Sequence(xs) => {
                for (i, x) in xs.iter().enumerate() {
                    self.walk(x, &format!("{path}[{i}]"), parent);
                }
            }
            Value::String(x) => {
                if let Some(host) = network::placeholder_host(x) {
                    self.placeholder(x, host, path);
                }
            }
            _ => {}
        }
    }

    /// A placeholder of an address resolved at apply time at `path`: left after the apply step,
    /// or not in the list beside the directory.
    fn placeholder(&mut self, x: &str, host: &str, path: &str) {
        *self.placeholders = true;
        if self.applied {
            self.refuse(path.to_owned(), "placeholder_unresolved", MSG_UNRESOLVED);
        } else if self
            .listed
            .is_some_and(|l| l.get(x).map(String::as_str) != Some(host))
        {
            self.refuse(path.to_owned(), "placeholder_unlisted", MSG_UNLISTED);
        }
    }

    fn network_policy(&mut self, doc: &Value) {
        let ns = str_at(doc, &["metadata", "namespace"]).unwrap_or("");
        for (i, r) in seq(at(doc, &["spec", "egress"])).iter().enumerate() {
            let rp = format!("spec.egress[{i}]");
            let to = seq(r.get("to"));
            if to.is_empty() {
                self.refuse(rp, "egress_undeclared", MSG_EGRESS_RULE);
                continue;
            }
            for (j, peer) in to.iter().enumerate() {
                if !network::peer_declared(&self.net, peer, ns) {
                    self.refuse(
                        format!("{rp}.to[{j}]"),
                        "egress_undeclared",
                        MSG_EGRESS_RULE,
                    );
                }
            }
        }
    }

    fn egress(&mut self, annotations: &Value, path: &str) {
        for (k, v) in entries(Some(annotations)) {
            if !k.starts_with(EGRESS_PREFIX) {
                continue;
            }
            let p = join(path, k);
            if k != EGRESS_KEY {
                self.refuse(p, "egress_unknown_key", MSG_EGRESS_KEY);
                continue;
            }
            let all = text(v).unwrap_or_default();
            for (i, dest) in all.split(',').map(str::trim).enumerate() {
                if !self.d.egress.contains(dest) {
                    self.refuse(format!("{p}[{i}]"), "egress_undeclared", MSG_EGRESS);
                }
            }
        }
    }
}
