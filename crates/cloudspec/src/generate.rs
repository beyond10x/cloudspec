//! Outbound generator: `cloudspec-architecture/1` to plain Kubernetes manifests, one file per
//! object, never applied.
//!
//! A `scope` part becomes a Namespace. A `workloads` part of kind `service` becomes a StatefulSet
//! when a `resources` volume is `per` it (one volumeClaimTemplate per volume), else a Deployment,
//! in the namespace of the scope it is `in`; a Service only for the ports it serves on every
//! address (a port bound to loopback gets none). An external part is never deployed. Every object
//! carries its source (format, digest, object path) as annotations.
//!
//! A `workloads` part of kind `agent` is lowered with loss to a container of its runtime image:
//! a Deployment or StatefulSet for shape `service`, a Job for `job`, a CronJob for `schedule`.
//! The runtime image is the one the part names by digest, else, from a bundle, its
//! `runtimes.<role>` `{image, tag?, digest}` (else the binding's `runtimes.<role>`), pulled by the
//! `target.images` rules of every image, else the one a `--binding <file>` (`roles.<role>.image`)
//! gives the role it names; with none the part is
//! refused (`agent_runtime_unbound`, naming it). The agent document is a ConfigMap
//! `<part>-agent`, mounted read-only at `/etc/cloudspec/agent/agent.yaml`, its digest in the
//! annotation `cloudspec/agent-digest` and in `CLOUDSPEC_AGENT_DIGEST`; a document over the
//! ConfigMap limit is refused (`agent_document_too_large`; an annotation holds less still). It
//! holds the exact bytes of `content_base64` (in `data` when UTF-8, else `binaryData`; a sha256
//! other than the digest is refused, `agent_digest_mismatch`), else the document re-serialized,
//! with loss. A check
//! of kind `role` is the check the bound runtime declares for its step
//! (`roles.<role>.checks.<step>`), else no probe, with loss. A contract need is listed by name,
//! bound when the binding names an engine (`needs.<contract>.<name>.engine`), else unbound; it is
//! never refused and writes no object.
//!
//! The network rules of the units (default deny, one allow rule per link and per addressed egress
//! destination) are written by [`network`].

pub mod network;
pub mod weft;

use std::collections::BTreeMap;

use serde_norway::{Mapping, Value};

use crate::cover::Step;
use crate::translate::level;
use crate::yaml::{at, dest, entries, list, map, n, s, seq, str_at, text};

pub const FORMAT: &str = "cloudspec-architecture/1";

/// The egress annotation namespace and the one key it knows.
pub const EGRESS_PREFIX: &str = "egress.cloudspec/";
pub const EGRESS_KEY: &str = "egress.cloudspec/destinations";

pub struct Manifest {
    pub file: String,
    pub doc: Value,
}

/// The `imagePullPolicy` of every container (`None`: no field written) and the source that
/// decided it: the object named in coverage and a note; `tags` are the `--image-tag` values by
/// workload.
pub struct Pull {
    pub policy: Option<&'static str>,
    pub object: String,
    pub note: String,
    pub tags: BTreeMap<String, String>,
}

/// An image reference `name[:tag][@digest]` in its three pieces. A colon before the last slash
/// belongs to a registry host, not a tag.
pub fn split_image(r: &str) -> (&str, Option<&str>, Option<&str>) {
    let (rest, digest) = match r.split_once('@') {
        Some((a, d)) => (a, Some(d)),
        None => (r, None),
    };
    let slash = rest.rfind('/').map_or(0, |i| i + 1);
    match rest[slash..].rfind(':') {
        Some(i) => (&rest[..slash + i], Some(&rest[slash + i + 1..]), digest),
        None => (rest, None, digest),
    }
}

/// The image a container is written with, the digest annotation when the tag replaced it, and
/// the coverage entry: a local pull resolves a never-pushed image by `name:tag` (the tag from
/// `--image-tag`, else from the image reference); a registry pull always by `name@digest`.
fn container_image(
    step: &mut Step,
    pp: &str,
    pn: &str,
    image: &str,
    pull: &Pull,
) -> (String, Option<String>) {
    let (name, ref_tag, digest) = split_image(image);
    let cli = pull.tags.get(pn).map(String::as_str);
    let tag = cli
        .map(|t| (t, "--image-tag"))
        .or(ref_tag.map(|t| (t, "the image reference")));
    let obj = format!("{pp}.image");
    let to = "containers[0].image";
    if pull.policy == Some("Never") {
        if let Some((t, from)) = tag {
            step.mapped(
                &obj,
                to,
                &format!("local images: name:tag, the tag from {from}; the digest kept in cloudspec/image-digest"),
            );
            return (format!("{name}:{t}"), digest.map(Into::into));
        }
        step.loss(
            &obj,
            Some(to),
            "local image without tag: a never-pushed image resolves by name:tag only",
        );
        return (image.into(), None);
    }
    let Some(d) = digest else {
        step.mapped(&obj, to, "as written: the image names no digest");
        return (image.into(), None);
    };
    let note = match tag {
        Some((_, from)) => format!(
            "name@digest; the tag from {from} is ignored: a registry image is pulled by digest"
        ),
        None => "name@digest".into(),
    };
    step.mapped(&obj, to, &note);
    (format!("{name}@{d}"), None)
}

/// A workload's served ports: those on every address and those on loopback only; `None` when an
/// entry is neither a number nor `{port, bind}`.
fn served(p: &Value) -> Option<(Vec<u64>, Vec<u64>)> {
    let (mut all, mut lo) = (Vec::new(), Vec::new());
    for x in seq(p.get("ports")) {
        let port = at(x, &["port"]).and_then(Value::as_u64);
        match (x.as_u64(), port, str_at(x, &["bind"])) {
            (Some(v), _, _) | (None, Some(v), Some("all")) => all.push(v),
            (None, Some(v), Some("loopback")) => lo.push(v),
            _ => return None,
        }
    }
    Some((all, lo))
}

/// The Service ports of a workload: `port` and `targetPort`, a `name` from the port's own name
/// (lower case, any other character than a letter, a digit or `-` as `-`; unique, else with the
/// port appended; `port-<n>` when the Service has several ports and the port has no name), and
/// `appProtocol` when the port's protocol is `http` or `https`.
fn service_ports(p: &Value, ports: &[u64]) -> Vec<Value> {
    let own = |port: u64, k: &str| {
        seq(p.get("ports"))
            .iter()
            .filter(|x| at(x, &["port"]).and_then(Value::as_u64) == Some(port))
            .find_map(|x| str_at(x, &[k]))
    };
    let mut used = std::collections::BTreeSet::new();
    ports
        .iter()
        .map(|&x| {
            let mut m = Mapping::new();
            let label: Option<String> = own(x, "name")
                .map(|v| {
                    v.to_lowercase()
                        .chars()
                        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
                        .collect::<String>()
                        .trim_matches('-')
                        .to_owned()
                })
                .filter(|v| !v.is_empty() && v.len() <= 50);
            let name = match label {
                Some(v) if !used.contains(&v) => Some(v),
                Some(v) => Some(format!("{v}-{x}")),
                None => (ports.len() > 1).then(|| format!("port-{x}")),
            };
            if let Some(v) = name {
                used.insert(v.clone());
                m.insert(s("name"), s(&v));
            }
            m.insert(s("port"), n(x));
            m.insert(s("targetPort"), n(x));
            if let Some(proto @ ("http" | "https")) = own(x, "protocol") {
                m.insert(s("appProtocol"), s(proto));
            }
            Value::Mapping(m)
        })
        .collect()
}

/// Whether a workload serves a port on every address through a Service: a job or a schedule has
/// none.
fn serves(p: &Value) -> bool {
    !matches!(str_at(p, &["shape"]), Some("job" | "schedule"))
        && served(p).is_some_and(|(all, _)| !all.is_empty())
}

pub fn generate(
    arch: &Value,
    digest: &str,
    pull: &Pull,
    net: &network::Target,
    binding: Option<&Value>,
) -> Result<(Vec<Manifest>, Step), String> {
    if str_at(arch, &["format"]) != Some(FORMAT) {
        return Err(format!("the input is not {FORMAT}"));
    }
    if let (Some(want), Some(got)) = (
        binding.and_then(|b| str_at(b, &["architecture"])),
        str_at(arch, &["architecture"]),
    ) {
        if want != got {
            return Err(format!(
                "the binding is for architecture {want}, the input is {got}"
            ));
        }
    }
    let mut step = Step::new("generate kubernetes", FORMAT, digest);
    let to = pull
        .policy
        .map(|_| "containers[].imagePullPolicy")
        .unwrap_or("");
    step.mapped(&pull.object, to, &pull.note);
    let parts = entries(arch.get("parts"));
    for (r, _) in entries(binding.and_then(|b| b.get("roles"))) {
        let users: Vec<&str> = parts
            .iter()
            .filter(|(_, p)| str_at(p, &["package", "runtime", "role"]) == Some(r))
            .map(|(pn, _)| *pn)
            .collect();
        if users.is_empty() {
            step.loss(
                &format!("binding.roles.{r}"),
                None,
                "binds a role no workload of the architecture asks for",
            );
        } else {
            step.mapped(
                &format!("binding.roles.{r}"),
                "",
                &format!("the runtime of role {r}, for {}", users.join(", ")),
            );
        }
    }
    let block = |name: &str| {
        parts
            .iter()
            .find(|(pn, _)| *pn == name)
            .and_then(|(_, p)| str_at(p, &["block"]))
    };
    let mut out = Vec::new();

    for (pn, p) in &parts {
        let pp = format!("parts.{pn}");
        let prov = provenance(p, digest, &pp);
        let external = p.get("external").and_then(Value::as_bool) == Some(true);
        if external && str_at(p, &["block"]) != Some("actors") {
            step.mapped(
                &pp,
                "",
                "an external dependency: never deployed, no object written",
            );
            continue;
        }
        match str_at(p, &["block"]) {
            Some("scope") => {
                out.push(Manifest {
                    file: format!("namespace-{pn}.yaml"),
                    doc: map([
                        ("apiVersion", s("v1")),
                        ("kind", s("Namespace")),
                        ("metadata", meta(pn, None, pn, &prov, None)),
                    ]),
                });
                step.mapped(&pp, &format!("Namespace {pn}"), "one namespace per scope");
            }
            Some("workloads") => {
                let ns = str_at(p, &["in"]).unwrap_or("");
                if block(ns) != Some("scope") {
                    step.refuse(&pp, "scope_missing", "a workload must be `in` a scope part");
                    continue;
                }
                let vols: Vec<(&str, &Value)> = parts
                    .iter()
                    .filter(|(_, v)| {
                        str_at(v, &["block"]) == Some("resources")
                            && str_at(v, &["per"]) == Some(pn)
                    })
                    .map(|(vn, v)| (*vn, *v))
                    .collect();
                needs(&mut step, pn, p, binding);
                workload(
                    &mut step, &mut out, pn, p, ns, &vols, &prov, digest, pull, binding,
                );
            }
            Some("resources") => {
                let owner = str_at(p, &["per"]).unwrap_or("");
                if str_at(p, &["kind"]) != Some("volume") || block(owner) != Some("workloads") {
                    step.refuse(
                        &pp,
                        "resource_unmapped",
                        "only a volume `per` a workload maps in this slice",
                    );
                }
            }
            Some("actors") => step.loss(
                &pp,
                None,
                "an actor outside the cluster has no Kubernetes form",
            ),
            _ => step.refuse(
                &pp,
                "block_unmapped",
                "a block with no Kubernetes mapping in this slice",
            ),
        }
    }

    for (i, l) in seq(arch.get("links")).iter().enumerate() {
        let to = str_at(l, &["to"]).unwrap_or("");
        if parts.iter().any(|(pn, p)| *pn == to && serves(p)) {
            step.mapped(
                &format!("links[{i}]"),
                &format!("Service {to}"),
                "reaches the target's served ports",
            );
        } else if network::between_units(arch, l) {
            step.loss(
                &format!("links[{i}]"),
                None,
                "the target serves no port: no Service; its network rule allows the whole unit",
            );
        } else {
            step.loss(
                &format!("links[{i}]"),
                None,
                "the target serves no port: no Service, the link has no Kubernetes form",
            );
        }
    }
    for x in seq(arch.get("border")) {
        let b = x.as_str().unwrap_or("");
        if parts.iter().any(|(pn, p)| *pn == b && serves(p)) {
            step.mapped(&format!("border.{b}"), &format!("Service {b}"), "");
        } else {
            step.loss(
                &format!("border.{b}"),
                None,
                "faces outside, but serves no port: nothing exposed",
            );
        }
    }
    network::rules(arch, digest, net, &mut step, &mut out);
    out.sort_by(|a, b| a.file.cmp(&b.file));
    Ok((out, step))
}

#[allow(clippy::too_many_arguments)]
fn workload(
    step: &mut Step,
    out: &mut Vec<Manifest>,
    pn: &str,
    p: &Value,
    ns: &str,
    vols: &[(&str, &Value)],
    prov: &[(String, String)],
    digest: &str,
    pull: &Pull,
    binding: Option<&Value>,
) {
    let pp = format!("parts.{pn}");
    let agent = match str_at(p, &["kind"]) {
        Some("service") => false,
        Some("agent") => true,
        _ => {
            step.refuse(
                &pp,
                "workload_kind",
                "only workloads of kind service and agent map in this slice",
            );
            return;
        }
    };
    let shape = if agent {
        str_at(p, &["shape"]).unwrap_or("service")
    } else {
        "service"
    };
    let kind = match shape {
        "service" if vols.is_empty() => "Deployment",
        "service" => "StatefulSet",
        "job" => "Job",
        "schedule" => "CronJob",
        _ => {
            step.refuse(
                &format!("{pp}.shape"),
                "shape_unknown",
                "shapes of an agent workload: service, job, schedule",
            );
            return;
        }
    };
    if !vols.is_empty() && shape != "service" {
        step.refuse(
            &pp,
            "volume_per_instance_shape",
            "a volume per instance needs shape service (a StatefulSet)",
        );
        return;
    }
    let calendar = str_at(p, &["calendar"]);
    if shape == "schedule" && calendar.is_none_or(|c| c.trim().is_empty()) {
        step.refuse(
            &format!("{pp}.calendar"),
            "shape_form",
            "shape schedule needs `calendar`, a cron rule",
        );
        return;
    }
    let (image, runtime_checks, document) = if agent {
        let Some((image, checks)) = agent_runtime(step, &pp, pn, p, binding) else {
            return;
        };
        let Some(doc) = agent_document(step, &pp, p) else {
            return;
        };
        (image, checks, Some(doc))
    } else {
        let Some(image) = str_at(p, &["image"]) else {
            step.refuse(
                &format!("{pp}.image"),
                "image_missing",
                "a workload needs an image with its digest",
            );
            return;
        };
        (image.to_owned(), None, None)
    };
    let image = image.as_str();
    if agent {
        step.loss(
            &pp,
            Some(&format!("{kind} {ns}/{pn}")),
            &format!("an agent workload of shape {shape}: the agent-runtime image runs the agent document, delivered by digest; Kubernetes has no agent kind"),
        );
    } else {
        step.mapped(
            &pp,
            &format!("{kind} {ns}/{pn}"),
            if vols.is_empty() {
                "a service"
            } else {
                "a service with a volume per instance"
            },
        );
    }

    let need = str_at(p, &["isolation"]).unwrap_or("none");
    match level(need) {
        Some(l) if l <= level("container").unwrap_or(0) => step.mapped(
            &format!("{pp}.isolation"),
            "",
            &format!("needs {need}; a pod's container gives container"),
        ),
        _ => {
            step.refuse(
                &format!("{pp}.isolation"),
                "isolation_unmet",
                &format!("needs {need}; a pod's container gives container"),
            );
            return;
        }
    }

    let mut container = Mapping::new();
    container.insert(s("name"), s(pn));
    let (image, image_digest) = container_image(step, &pp, pn, image, pull);
    container.insert(s("image"), s(&image));
    if let Some(policy) = pull.policy {
        container.insert(s("imagePullPolicy"), s(policy));
    }

    let Some((ports, loopback)) = served(p) else {
        step.refuse(
            &format!("{pp}.ports"),
            "port_form",
            "a port is a number or `{port, bind}` with bind loopback or all",
        );
        return;
    };
    let lo_note = if loopback.is_empty() {
        ""
    } else {
        "; a port bound to loopback gets no containerPort and no Service"
    };
    if ports.is_empty() {
        step.mapped(
            &format!("{pp}.ports"),
            "",
            &format!("no port served on every address: no containerPort, no Service{lo_note}"),
        );
    } else {
        container.insert(
            s("ports"),
            list(
                ports
                    .iter()
                    .map(|x| map([("containerPort", n(*x))]))
                    .collect(),
            ),
        );
        if shape == "service" {
            step.mapped(
                &format!("{pp}.ports"),
                &format!("containerPort and Service {pn}"),
                lo_note.trim_start_matches("; "),
            );
        } else {
            step.loss(
                &format!("{pp}.ports"),
                Some("containerPort"),
                &format!("shape {shape}: a containerPort, no Service for a run that ends{lo_note}"),
            );
        }
    }

    let mut res = Mapping::new();
    if let Some(c) = at(p, &["claims", "cpu_millis"]).and_then(Value::as_u64) {
        res.insert(s("cpu"), s(&format!("{c}m")));
    }
    if let Some(m) = at(p, &["claims", "memory_mib"]).and_then(Value::as_u64) {
        res.insert(s("memory"), s(&format!("{m}Mi")));
    }
    if !res.is_empty() {
        let res = Value::Mapping(res);
        container.insert(
            s("resources"),
            map([("requests", res.clone()), ("limits", res)]),
        );
    }
    step.mapped(
        &format!("{pp}.claims"),
        "resources.requests and resources.limits",
        "",
    );

    for (cn, c) in entries(p.get("checks")) {
        let obj = format!("{pp}.checks.{cn}");
        // A role check is the check its runtime declares for the step; without one, no probe.
        let (c, via) = if str_at(c, &["kind"]) == Some("role") {
            let r = str_at(c, &["role"]).unwrap_or("");
            let st = str_at(c, &["step"]).unwrap_or("");
            match runtime_checks.and_then(|cs| cs.get(st)) {
                Some(d) => (
                    d,
                    format!("the check {st} the runtime bound to role {r} declares; "),
                ),
                None => {
                    step.loss(
                        &obj,
                        None,
                        &format!("the runtime bound to role {r} declares no check for step {st}: no probe written"),
                    );
                    continue;
                }
            }
        } else {
            (c, String::new())
        };
        let probe = match cn {
            "ready" => "readinessProbe",
            "alive" => "livenessProbe",
            "startup" => "startupProbe",
            _ => {
                step.refuse(&obj, "check_name", "known checks: ready, alive, startup");
                continue;
            }
        };
        if str_at(c, &["kind"]) == Some("exec") {
            let Some(cmd) = c.get("command").filter(|x| x.is_sequence()) else {
                step.refuse(&obj, "check_form", "an exec check needs `command`, a list");
                continue;
            };
            container.insert(s(probe), map([("exec", map([("command", cmd.clone())]))]));
            step.mapped(&obj, probe, &format!("{via}exec: runs in the container"));
            continue;
        }
        let any: Vec<u64> = ports.iter().chain(&loopback).copied().collect();
        let port = at(c, &["port"])
            .and_then(Value::as_u64)
            .or(match any.as_slice() {
                [one] => Some(*one),
                _ => None,
            });
        let Some(port) = port else {
            step.loss(
                &obj,
                None,
                &format!("{via}probe not written: no served port declared"),
            );
            continue;
        };
        if loopback.contains(&port) && !ports.contains(&port) {
            step.loss(
                &obj,
                None,
                "probe not written: its port is bound to loopback and kubelet probes the pod IP",
            );
            continue;
        }
        let path = at(c, &["path"]).cloned().unwrap_or(s("/"));
        container.insert(
            s(probe),
            map([("httpGet", map([("path", path), ("port", n(port))]))]),
        );
        step.mapped(&obj, probe, via.trim_end_matches("; "));
    }

    let mut mounts = Vec::new();
    let mut claims = Vec::new();
    for (vn, v) in vols {
        let vp = format!("parts.{vn}");
        let access = match str_at(v, &["access"]) {
            Some("read_write_once") | None => "ReadWriteOnce",
            Some("read_only_many") => "ReadOnlyMany",
            Some("read_write_many") => "ReadWriteMany",
            Some(_) => {
                step.refuse(
                    &vp,
                    "volume_access",
                    "known access modes: read_write_once, read_only_many, read_write_many",
                );
                continue;
            }
        };
        let Some(size) = at(v, &["size"]).and_then(text) else {
            step.refuse(&vp, "volume_size", "a volume needs a size");
            continue;
        };
        let mount = match str_at(v, &["mount"]) {
            Some(m) if m.starts_with('/') => m,
            Some(_) => {
                step.refuse(&vp, "volume_mount_relative", "a mount is an absolute path");
                continue;
            }
            None => {
                step.refuse(&vp, "volume_mount_missing", "a volume needs `mount`");
                continue;
            }
        };
        mounts.push(map([("name", s(vn)), ("mountPath", s(mount))]));
        claims.push(map([
            (
                "metadata",
                meta(vn, None, vn, &provenance(v, digest, &vp), None),
            ),
            (
                "spec",
                map([
                    ("accessModes", list(vec![s(access)])),
                    (
                        "resources",
                        map([("requests", map([("storage", s(&size))]))]),
                    ),
                ]),
            ),
        ]));
        step.mapped(
            &vp,
            &format!("volumeClaimTemplates.{vn}"),
            "a claim per instance, mounted at the volume's mount",
        );
    }
    // The agent document: a ConfigMap of the document by digest, mounted read-only, its path and
    // digest in the environment of the runtime.
    let mut pod_volumes = Vec::new();
    let mut agent_digest = None;
    if let Some((d, bytes)) = &document {
        let cm = format!("{pn}-agent");
        let (field, stored, note) = match bytes {
            AgentBytes::Exact {
                text: Some(t),
                len,
                ..
            } => (
                "data",
                t.clone(),
                format!("the agent document's exact bytes ({len}, UTF-8, sha256 equal to the digest) in data, mounted read-only at {AGENT_DIR}/{AGENT_FILE} with its digest in {AGENT_DIGEST_KEY}"),
            ),
            AgentBytes::Exact {
                text: None,
                base64,
                len,
            } => (
                "binaryData",
                base64.clone(),
                format!("the agent document's exact bytes ({len}, not UTF-8, sha256 equal to the digest) in binaryData, mounted read-only at {AGENT_DIR}/{AGENT_FILE} with its digest in {AGENT_DIGEST_KEY}"),
            ),
            AgentBytes::Copy(t) => (
                "data",
                t.clone(),
                format!("the agent document by digest, mounted read-only at {AGENT_DIR}/{AGENT_FILE} with its digest in {AGENT_DIGEST_KEY}; no content_base64: the file is the document as the architecture holds it, re-serialized, so its bytes need not hash to the digest"),
            ),
        };
        let exact = matches!(bytes, AgentBytes::Exact { .. });
        if stored.len() > AGENT_DOCUMENT_MAX {
            step.refuse(
                &format!("{pp}.package.agent"),
                "agent_document_too_large",
                "the agent document is over the ConfigMap limit (1 MiB less room for metadata); an annotation holds less still",
            );
            return;
        }
        mounts.push(map([
            ("name", s(AGENT_VOLUME)),
            ("mountPath", s(AGENT_DIR)),
            ("readOnly", Value::Bool(true)),
        ]));
        pod_volumes.push(map([
            ("name", s(AGENT_VOLUME)),
            ("configMap", map([("name", s(&cm))])),
        ]));
        container.insert(
            s("env"),
            list(vec![
                map([
                    ("name", s("CLOUDSPEC_AGENT_DOCUMENT")),
                    ("value", s(&format!("{AGENT_DIR}/{AGENT_FILE}"))),
                ]),
                map([("name", s("CLOUDSPEC_AGENT_DIGEST")), ("value", s(d))]),
            ]),
        );
        let mut cm_prov = prov.to_vec();
        cm_prov.push((AGENT_DIGEST_KEY.into(), d.clone()));
        out.push(Manifest {
            file: format!("configmap-{ns}-{cm}.yaml"),
            doc: map([
                ("apiVersion", s("v1")),
                ("kind", s("ConfigMap")),
                ("metadata", meta(&cm, Some(ns), pn, &cm_prov, None)),
                (field, map([(AGENT_FILE, s(&stored))])),
            ]),
        });
        let obj = format!("{pp}.package.agent");
        let to = format!("ConfigMap {ns}/{cm}");
        if exact {
            step.mapped(&obj, &to, &note);
        } else {
            step.loss(&obj, Some(&to), &note);
        }
        agent_digest = Some(d.clone());
    }
    if !mounts.is_empty() {
        container.insert(s("volumeMounts"), list(mounts));
    }

    let secrets: Vec<String> = seq(p.get("secrets")).iter().filter_map(text).collect();
    if secrets.is_empty() {
        step.mapped(
            &format!("{pp}.secrets"),
            "",
            "none declared; no secret reference written",
        );
    } else {
        container.insert(
            s("envFrom"),
            list(
                secrets
                    .iter()
                    .map(|x| map([("secretRef", map([("name", s(x))]))]))
                    .collect(),
            ),
        );
        step.mapped(
            &format!("{pp}.secrets"),
            "envFrom[].secretRef",
            "by name, never a value",
        );
    }
    let Some(egress) = seq(p.get("egress"))
        .iter()
        .map(dest)
        .collect::<Option<Vec<String>>>()
    else {
        step.refuse(
            &format!("{pp}.egress"),
            "egress_form",
            "an egress entry is a name or an object with `name`",
        );
        return;
    };
    if egress.is_empty() {
        step.mapped(
            &format!("{pp}.egress"),
            "",
            "none declared; no egress annotation written",
        );
    } else {
        step.mapped(
            &format!("{pp}.egress"),
            EGRESS_KEY,
            "by destination, on the pod template",
        );
    }
    let egress = (!egress.is_empty()).then(|| egress.join(","));
    let mut template_prov = prov.to_vec();
    if let Some(d) = image_digest {
        template_prov.push(("cloudspec/image-digest".into(), d));
    }
    if let Some(d) = agent_digest {
        template_prov.push((AGENT_DIGEST_KEY.into(), d));
    }

    let selector = map([("app.kubernetes.io/name", s(pn))]);
    let mut pod = Mapping::new();
    if matches!(kind, "Job" | "CronJob") {
        pod.insert(s("restartPolicy"), s("Never"));
    }
    pod.insert(s("containers"), list(vec![Value::Mapping(container)]));
    if !pod_volumes.is_empty() {
        pod.insert(s("volumes"), list(pod_volumes));
    }
    let template = map([
        (
            "metadata",
            meta("", None, pn, &template_prov, egress.as_deref()),
        ),
        ("spec", Value::Mapping(pod)),
    ]);
    let replicas = at(p, &["replicas"]).cloned().unwrap_or(n(1));
    let mut spec = Mapping::new();
    match kind {
        "Job" | "CronJob" => {
            let job = map([
                ("parallelism", replicas.clone()),
                ("completions", replicas),
                ("template", template),
            ]);
            if kind == "Job" {
                spec = match job {
                    Value::Mapping(m) => m,
                    _ => Mapping::new(),
                };
            } else {
                spec.insert(s("schedule"), s(calendar.unwrap_or("")));
                spec.insert(s("jobTemplate"), map([("spec", job)]));
            }
        }
        _ => {
            spec.insert(s("replicas"), replicas);
            if !vols.is_empty() {
                spec.insert(s("serviceName"), s(pn));
            }
            spec.insert(s("selector"), map([("matchLabels", selector.clone())]));
            spec.insert(s("template"), template);
            if !claims.is_empty() {
                spec.insert(s("volumeClaimTemplates"), list(claims));
            }
        }
    }
    let api = match kind {
        "Job" | "CronJob" => "batch/v1",
        _ => "apps/v1",
    };
    out.push(Manifest {
        file: format!("{}-{ns}-{pn}.yaml", kind.to_lowercase()),
        doc: map([
            ("apiVersion", s(api)),
            ("kind", s(kind)),
            ("metadata", meta(pn, Some(ns), pn, prov, None)),
            ("spec", Value::Mapping(spec)),
        ]),
    });
    if !ports.is_empty() && !matches!(kind, "Job" | "CronJob") {
        out.push(Manifest {
            file: format!("service-{ns}-{pn}.yaml"),
            doc: map([
                ("apiVersion", s("v1")),
                ("kind", s("Service")),
                ("metadata", meta(pn, Some(ns), pn, prov, None)),
                (
                    "spec",
                    map([
                        ("selector", selector),
                        ("ports", list(service_ports(p, &ports))),
                    ]),
                ),
            ]),
        });
    }
}

/// Where an agent workload's document is mounted, the name of its pod volume and the annotation
/// that carries its digest.
const AGENT_DIR: &str = "/etc/cloudspec/agent";
const AGENT_FILE: &str = "agent.yaml";
const AGENT_VOLUME: &str = "cloudspec-agent";
const AGENT_DIGEST_KEY: &str = "cloudspec/agent-digest";
/// A ConfigMap holds at most 1 MiB; this leaves room for its metadata.
const AGENT_DOCUMENT_MAX: usize = 1_000_000;

/// The runtime image of an agent workload and the checks its runtime declares: the image the
/// workload names by digest, or the image the binding gives the role it names
/// (`roles.<role>.image`, with `roles.<role>.checks.<step>`). `None` after a refusal.
fn agent_runtime<'a>(
    step: &mut Step,
    pp: &str,
    pn: &str,
    p: &Value,
    binding: Option<&'a Value>,
) -> Option<(String, Option<&'a Value>)> {
    let obj = format!("{pp}.package.runtime");
    let to = "containers[0].image";
    if let Some(image) = str_at(p, &["package", "runtime", "image"]) {
        step.mapped(&obj, to, "the runtime image the workload names by digest");
        return Some((image.to_owned(), None));
    }
    let Some(role) = str_at(p, &["package", "runtime", "role"]) else {
        step.refuse(
            &obj,
            "agent_runtime_unbound",
            &format!("agent workload {pn} names neither a runtime image nor a runtime role"),
        );
        return None;
    };
    let bound = binding.and_then(|b| at(b, &["roles", role]));
    let Some(image) = bound.and_then(|r| str_at(r, &["image"])) else {
        step.refuse(
            &obj,
            "agent_runtime_unbound",
            &format!("agent workload {pn}: neither the bundle (runtimes.{role}, or the binding's runtimes.{role}) nor a --binding file (roles.{role}.image) names a runtime for role {role}"),
        );
        return None;
    };
    if split_image(image)
        .2
        .is_none_or(|d| !d.starts_with("sha256:"))
    {
        step.refuse(
            &obj,
            "runtime_digest_missing",
            &format!("the binding's runtime for role {role} names no sha256 digest"),
        );
        return None;
    }
    step.mapped(
        &obj,
        to,
        &format!(
            "the image {} gives role {role}",
            bound
                .and_then(|r| str_at(r, &["source"]))
                .unwrap_or("the --binding file")
        ),
    );
    Some((image.to_owned(), bound.and_then(|r| r.get("checks"))))
}

/// The bytes of an agent document as a ConfigMap holds them.
enum AgentBytes {
    /// The exact bytes from `content_base64`: as text when they are UTF-8, else the base64 for
    /// `binaryData`; with their length.
    Exact {
        text: Option<String>,
        base64: String,
        len: usize,
    },
    /// No exact bytes: the document re-serialized as YAML.
    Copy(String),
}

/// The digest of an agent workload's document and its bytes. The exact bytes
/// (`content_base64`) are checked against the digest (`agent_digest_mismatch`). `None` after a
/// refusal.
fn agent_document(step: &mut Step, pp: &str, p: &Value) -> Option<(String, AgentBytes)> {
    let obj = format!("{pp}.package.agent");
    let a = at(p, &["package", "agent"]);
    let digest = a
        .and_then(|a| str_at(a, &["digest"]))
        .filter(|d| d.starts_with("sha256:"));
    let content = a.and_then(|a| str_at(a, &["content_base64"]));
    let doc = a.and_then(|a| a.get("document"));
    match (digest, content, doc) {
        (Some(d), Some(c), _) => {
            let Some(bytes) = crate::yaml::base64_decode(c) else {
                step.refuse(
                    &obj,
                    "agent_content_form",
                    "package.agent.content_base64 is not standard base64",
                );
                return None;
            };
            if crate::yaml::sha256(&bytes) != d {
                step.refuse(
                    &obj,
                    "agent_digest_mismatch",
                    "the sha256 of the decoded content_base64 differs from the agent's digest",
                );
                return None;
            }
            let len = bytes.len();
            Some((
                d.to_owned(),
                AgentBytes::Exact {
                    text: String::from_utf8(bytes).ok(),
                    base64: c.chars().filter(|x| !x.is_ascii_whitespace()).collect(),
                    len,
                },
            ))
        }
        (Some(d), None, Some(doc)) => {
            let text = crate::yaml::to_string(doc).ok()?;
            Some((d.to_owned(), AgentBytes::Copy(text)))
        }
        _ => {
            step.refuse(
                &obj,
                "agent_document_missing",
                "an agent workload needs `package.agent` with a sha256 `digest` and its `content_base64` or `document`",
            );
            None
        }
    }
}

/// The contract needs of a workload: bound when the binding names an engine for the contract and
/// the need's name (`needs.<contract>.<name>.engine`), else listed as unbound by name. Neither
/// writes an object in this slice, and neither is refused.
fn needs(step: &mut Step, pn: &str, p: &Value, binding: Option<&Value>) {
    for (i, x) in seq(p.get("needs")).iter().enumerate() {
        let obj = format!("parts.{pn}.needs[{i}]");
        let contract = str_at(x, &["contract"]).unwrap_or("");
        let (field, name) = entries(Some(x))
            .into_iter()
            .find(|(k, _)| *k != "contract")
            .and_then(|(k, v)| Some((k, v.as_str()?)))
            .unwrap_or(("name", ""));
        let engine = binding.and_then(|b| str_at(b, &["needs", contract, name, "engine"]));
        let note = match engine {
            Some(e) => format!("{contract} {field} {name}: bound to engine {e}; no Kubernetes object for an engine in this slice"),
            None => format!("{contract} {field} {name}: unbound, no binding names an engine (needs.{contract}.{name}.engine); no object written"),
        };
        step.loss(&obj, None, &note);
    }
}

/// The source of a part: its own `source`, or the architecture document itself.
fn provenance(p: &Value, digest: &str, path: &str) -> Vec<(String, String)> {
    let get = |k: &str, d: &str| str_at(p, &["source", k]).unwrap_or(d).to_owned();
    vec![
        ("cloudspec/source-format".into(), get("format", FORMAT)),
        ("cloudspec/source-digest".into(), get("digest", digest)),
        ("cloudspec/source-path".into(), get("path", path)),
    ]
}

/// Object metadata; an empty `name` writes none (a pod template).
fn meta(
    name: &str,
    ns: Option<&str>,
    part: &str,
    prov: &[(String, String)],
    egress: Option<&str>,
) -> Value {
    let mut m = Mapping::new();
    if !name.is_empty() {
        m.insert(s("name"), s(name));
    }
    if let Some(ns) = ns {
        m.insert(s("namespace"), s(ns));
    }
    m.insert(
        s("labels"),
        map([
            ("app.kubernetes.io/managed-by", s("cloudspec")),
            ("app.kubernetes.io/name", s(part)),
        ]),
    );
    let mut a = Mapping::new();
    a.insert(s("cloudspec/part"), s(part));
    for (k, v) in prov {
        a.insert(s(k), s(v));
    }
    if let Some(e) = egress {
        a.insert(s(EGRESS_KEY), s(e));
    }
    m.insert(s("annotations"), Value::Mapping(a));
    Value::Mapping(m)
}
