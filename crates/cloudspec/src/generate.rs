//! Outbound generator: `cloudspec-architecture/1` to plain Kubernetes manifests, one file per
//! object, never applied.
//!
//! A `scope` part becomes a Namespace. A `workloads` part of kind `service` becomes a StatefulSet
//! when a `resources` volume is `per` it (one volumeClaimTemplate per volume), else a Deployment,
//! in the namespace of the scope it is `in`; a Service only for the ports it serves on every
//! address (a port bound to loopback gets none). An external part is never deployed. Every object
//! carries its source (format, digest, object path) as annotations.
//!
//! The network rules of the units (default deny, one allow rule per link and per addressed egress
//! destination) are written by [`network`].

pub mod network;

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

fn serves(p: &Value) -> bool {
    served(p).is_some_and(|(all, _)| !all.is_empty())
}

pub fn generate(
    arch: &Value,
    digest: &str,
    pull: &Pull,
    net: &network::Target,
) -> Result<(Vec<Manifest>, Step), String> {
    if str_at(arch, &["format"]) != Some(FORMAT) {
        return Err(format!("the input is not {FORMAT}"));
    }
    let mut step = Step::new("generate kubernetes", FORMAT, digest);
    let to = pull
        .policy
        .map(|_| "containers[].imagePullPolicy")
        .unwrap_or("");
    step.mapped(&pull.object, to, &pull.note);
    let parts = entries(arch.get("parts"));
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
                workload(&mut step, &mut out, pn, p, ns, &vols, &prov, digest, pull);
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
) {
    let pp = format!("parts.{pn}");
    let kind = if vols.is_empty() {
        "Deployment"
    } else {
        "StatefulSet"
    };
    if str_at(p, &["kind"]) != Some("service") {
        step.refuse(
            &pp,
            "workload_kind",
            "only workloads of kind service map in this slice",
        );
        return;
    }
    let Some(image) = str_at(p, &["image"]) else {
        step.refuse(
            &format!("{pp}.image"),
            "image_missing",
            "a workload needs an image with its digest",
        );
        return;
    };
    step.mapped(
        &pp,
        &format!("{kind} {ns}/{pn}"),
        if vols.is_empty() {
            "a service"
        } else {
            "a service with a volume per instance"
        },
    );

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
        step.mapped(
            &format!("{pp}.ports"),
            &format!("containerPort and Service {pn}"),
            lo_note.trim_start_matches("; "),
        );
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
            step.mapped(&obj, probe, "exec: runs in the container");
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
            step.loss(&obj, None, "probe not written: no served port declared");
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
        step.mapped(&obj, probe, "");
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

    let selector = map([("app.kubernetes.io/name", s(pn))]);
    let template = map([
        (
            "metadata",
            meta("", None, pn, &template_prov, egress.as_deref()),
        ),
        (
            "spec",
            map([("containers", list(vec![Value::Mapping(container)]))]),
        ),
    ]);
    let mut spec = Mapping::new();
    spec.insert(s("replicas"), at(p, &["replicas"]).cloned().unwrap_or(n(1)));
    if !vols.is_empty() {
        spec.insert(s("serviceName"), s(pn));
    }
    spec.insert(s("selector"), map([("matchLabels", selector.clone())]));
    spec.insert(s("template"), template);
    if !claims.is_empty() {
        spec.insert(s("volumeClaimTemplates"), list(claims));
    }
    out.push(Manifest {
        file: format!("{}-{ns}-{pn}.yaml", kind.to_lowercase()),
        doc: map([
            ("apiVersion", s("apps/v1")),
            ("kind", s(kind)),
            ("metadata", meta(pn, Some(ns), pn, prov, None)),
            ("spec", Value::Mapping(spec)),
        ]),
    });
    if !ports.is_empty() {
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
