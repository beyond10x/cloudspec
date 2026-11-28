//! Outbound generator: `cloudspec-architecture/1` to plain Kubernetes manifests, one file per
//! object, never applied.
//!
//! A `scope` part becomes a Namespace. A `workloads` part of kind `service` becomes a StatefulSet
//! when a `resources` volume is `per` it (one volumeClaimTemplate per volume), else a Deployment,
//! in the namespace of the scope it is `in`; a Service only for the ports it serves. Every object
//! carries its source (format, digest, object path) as annotations.

use serde_norway::{Mapping, Value};

use crate::cover::Step;
use crate::translate::level;
use crate::yaml::{at, entries, list, map, n, s, seq, str_at, text};

pub const FORMAT: &str = "cloudspec-architecture/1";

/// The egress annotation namespace and the one key it knows.
pub const EGRESS_PREFIX: &str = "egress.cloudspec/";
pub const EGRESS_KEY: &str = "egress.cloudspec/destinations";

pub struct Manifest {
    pub file: String,
    pub doc: Value,
}

pub fn generate(arch: &Value, digest: &str) -> Result<(Vec<Manifest>, Step), String> {
    if str_at(arch, &["format"]) != Some(FORMAT) {
        return Err(format!("the input is not {FORMAT}"));
    }
    let mut step = Step::new("generate kubernetes", FORMAT, digest);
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
                workload(&mut step, &mut out, pn, p, ns, &vols, &prov, digest);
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
        let serves = parts
            .iter()
            .any(|(pn, p)| *pn == to && !seq(p.get("ports")).is_empty());
        if serves {
            step.mapped(
                &format!("links[{i}]"),
                &format!("Service {to}"),
                "reaches the target's served ports",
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
        let serves = parts
            .iter()
            .any(|(pn, p)| *pn == b && !seq(p.get("ports")).is_empty());
        if serves {
            step.mapped(&format!("border.{b}"), &format!("Service {b}"), "");
        } else {
            step.loss(
                &format!("border.{b}"),
                None,
                "faces outside, but serves no port: nothing exposed",
            );
        }
    }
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
    step.mapped(&format!("{pp}.image"), "containers[0].image", "name@digest");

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
    container.insert(s("image"), s(image));

    let ports: Vec<u64> = seq(p.get("ports"))
        .iter()
        .filter_map(Value::as_u64)
        .collect();
    if ports.is_empty() {
        step.mapped(
            &format!("{pp}.ports"),
            "",
            "no served port declared: no containerPort, no Service",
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
            "",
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
        let port = at(c, &["port"])
            .and_then(Value::as_u64)
            .or(match ports.as_slice() {
                [one] => Some(*one),
                _ => None,
            });
        let Some(port) = port else {
            step.loss(&obj, None, "probe not written: no served port declared");
            continue;
        };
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
        mounts.push(map([("name", s(vn)), ("mountPath", s(&format!("/{vn}")))]));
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
        step.loss(
            &vp,
            Some(&format!("volumeClaimTemplates.{vn}")),
            &format!("no mount path in the input; mounted at /{vn}, the part name"),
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
    let egress: Vec<String> = seq(p.get("egress")).iter().filter_map(text).collect();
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

    let selector = map([("app.kubernetes.io/name", s(pn))]);
    let template = map([
        ("metadata", meta("", None, pn, prov, egress.as_deref())),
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
                        (
                            "ports",
                            list(
                                ports
                                    .iter()
                                    .map(|x| map([("port", n(*x)), ("targetPort", n(*x))]))
                                    .collect(),
                            ),
                        ),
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
