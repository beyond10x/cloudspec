//! A part placed beside an `ess_system` part (`beside: <part>`, `docs/layers/runtimes.md`
//! § Parts beside the runtime): a further container of the runtime's pod, after the runtime's
//! own, in the Deployment of the part it is beside. It shares the pod's network, so the runtime
//! reaches its ports on loopback, and the pod's replicas and node.
//!
//! - its container as a service's: the image (by digest, through the target's registry, a local
//!   image of the binding, a `container_registry` need or the image an `image_build` provider
//!   built), its arguments, environment, claims and limits, its `checks` as probes, its secrets
//!   by name (`envFrom`, a Secret it mounts as a file excepted), its secret files and scratch
//!   directories as pod volumes named `<part>-<volume>`, mounted in its container alone; a local
//!   image of the binding is never pulled, `imagePullPolicy: Never` on this container alone;
//! - each port it serves on every address a `containerPort`, and a port of the Service of the
//!   part it is beside, named `<part>-<port name or number>`; a port bound to loopback neither;
//!   a range of UDP ports neither, with loss: its rule in the runtime pod's NetworkPolicy is
//!   written with the others (`network.rs`);
//! - a field of the pod (`replicas`, `scale`, `spread`, `node`, `tolerations`, `network: host`,
//!   host directories, a `cluster_api` need) has no form of its own: the pod is the runtime's
//!   (a loss each); a shape other than `service` is refused (`shape_unknown`), a level of
//!   isolation above a container's too (`isolation_unmet`).

use serde_norway::{Mapping, Value};

use super::{
    built, container_image, environment, local_image, local_pull, need_image, probes,
    registry_need, resources, secret_files, served, service_ports, Pull, CLUSTER_API,
};
use crate::cover::Step;
use crate::translate::level;
use crate::yaml::{at, list, map, n, s, seq, str_at, text};

/// The longest name of a pod volume or a Service port (an RFC 1123 label).
const LABEL_MAX: usize = 63;

/// The fields of a part that belong to its pod, which is the runtime's.
const POD_FIELDS: [(&str, &str); 6] = [
    (
        "replicas",
        "the pod runs as many instances as the runtime's part",
    ),
    ("scale", "the pod scales as the runtime's part"),
    ("spread", "the pod is spread as the runtime's part"),
    (
        "node",
        "the pod runs on the node the runtime's part runs on",
    ),
    (
        "tolerations",
        "the pod tolerates what the runtime's part tolerates",
    ),
    (
        "volumes",
        "a host directory is mounted in no container of the runtime's pod",
    ),
];

/// What a part beside the runtime adds to the runtime's pod and Service.
pub(super) struct Companion {
    pub container: Value,
    /// Its pod volumes, each named `<part>-<volume>`.
    pub volumes: Vec<Value>,
    /// Its ports on the runtime's Service, each named after the part and the port.
    pub ports: Vec<Value>,
    /// The digest a local image's tag replaced, as an annotation of the pod template.
    pub annotation: Option<(String, String)>,
}

/// `<part>-<name>`, at most [`LABEL_MAX`] characters (the part's name cut first).
fn label(part: &str, name: &str) -> String {
    let keep = LABEL_MAX.saturating_sub(name.len() + 1).max(1);
    let head = &part[..part.len().min(keep)];
    let out = format!("{}-{name}", head.trim_end_matches('-'));
    out[..out.len().min(LABEL_MAX)]
        .trim_end_matches('-')
        .to_owned()
}

/// The container of the part `bn` beside the part `host`, at index `k` of the pod's
/// containers. `None` after a refusal.
#[allow(clippy::too_many_arguments)]
pub(super) fn container(
    step: &mut Step,
    bn: &str,
    p: &Value,
    host: &str,
    k: usize,
    ns: &str,
    pull: &Pull,
    binding: Option<&Value>,
) -> Option<Companion> {
    let pp = format!("parts.{bn}");
    let start = step.entries.len();
    if let Some(shape) = str_at(p, &["shape"]).filter(|x| *x != "service") {
        step.refuse(
            &format!("{pp}.shape"),
            "shape_unknown",
            &format!("{bn} runs beside {host}, a further container of its pod that runs as long as the pod; shape {shape} runs to an end: a part beside another has shape service"),
        );
        return None;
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
            return None;
        }
    }

    // The image, resolved as a service's; the binding's local image is pulled as its own.
    let mut local = None;
    let (image, digest) = if str_at(p, &["package", "kind"]) == Some("build_context") {
        let b = built(step, &pp, bn, p, false, binding)?;
        container_image(step, &pp, bn, &b.image, pull)
    } else if let Some(i) = str_at(p, &["image"]) {
        container_image(step, &pp, bn, i, pull)
    } else if let Some(i) = binding.and_then(|b| str_at(b, &["local_images", bn])) {
        let l = local.insert(local_image(step, &pp, bn, i, pull)?);
        container_image(step, &pp, bn, i, l)
    } else if let Some(need) = registry_need(p) {
        need_image(step, &pp, bn, &need, pull)?
    } else {
        step.refuse(
            &format!("{pp}.image"),
            "image_missing",
            "a workload needs an image with its digest, a container_registry need with a digest, a package an image_build provider built, or a local image of the binding (local_images) on a target whose images are local",
        );
        return None;
    };
    let mut c = Mapping::new();
    c.insert(s("name"), s(bn));
    c.insert(s("image"), s(&image));
    if let Some(policy) = local.as_ref().unwrap_or(pull).policy {
        c.insert(s("imagePullPolicy"), s(policy));
    }
    if p.get("args").is_some() {
        let args = crate::config::args(p);
        step.mapped(
            &format!("{pp}.args"),
            "args",
            &format!(
                "the arguments of the image's entrypoint, in order ({})",
                args.len()
            ),
        );
        c.insert(s("args"), list(args.iter().map(|a| s(a)).collect()));
    }

    // Its ports: a containerPort and a port of the runtime's Service each on every address.
    for (i, x) in seq(p.get("ports")).iter().enumerate() {
        if let Some(kind) = crate::arch::socket(x) {
            let path = str_at(x, &[kind]).unwrap_or("");
            step.refuse(
                &format!("{pp}.ports[{i}]"),
                "socket_no_kubernetes_form",
                &format!("a {kind} port ({path}) is reached through its host's file system; a pod's containers share no file system with a client in another pod, and a Service carries TCP, UDP and SCTP only"),
            );
            return None;
        }
        if let Some((a, b)) = crate::arch::udp_range(x) {
            step.loss(
                &format!("{pp}.ports[{i}]"),
                None,
                &format!("UDP ports {a}-{b}: no containerPort and no Service port, neither holds a range; {bn} receives them at the address of the pod of {host}, and the rule of NetworkPolicy allow-{host} decides who reaches them ({pp}.ports[{i}].udp_range)"),
            );
        }
    }
    let Some(sv) = served(p) else {
        step.refuse(
            &format!("{pp}.ports"),
            "port_form",
            "a port is a number, `{port, bind}` with bind loopback or all, `{tcp, bind?}`, `{udp}`, `{tcp_udp}`, `{udp_range}`, `{unix}` or `{fifo}`",
        );
        return None;
    };
    let mut cports: Vec<Value> = sv
        .all
        .iter()
        .map(|x| map([("containerPort", n(*x))]))
        .collect();
    cports.extend(
        sv.udp
            .iter()
            .map(|x| map([("containerPort", n(*x)), ("protocol", s("UDP"))])),
    );
    if !cports.is_empty() {
        c.insert(s("ports"), list(cports));
    }
    let ports: Vec<Value> = service_ports(p, &sv.all, &sv.udp)
        .into_iter()
        .map(|mut x| {
            let own = at(&x, &["name"])
                .and_then(text)
                .or_else(|| at(&x, &["port"]).and_then(text))
                .unwrap_or_default();
            if let Value::Mapping(m) = &mut x {
                m.insert(s("name"), s(&label(bn, &own)));
            }
            x
        })
        .collect();
    let names: Vec<String> = ports
        .iter()
        .filter_map(|x| str_at(x, &["name"]).map(str::to_owned))
        .collect();
    let lo = if sv.lo.is_empty() {
        String::new()
    } else {
        format!(
            "; on loopback alone ({}): no containerPort and no Service port, the runtime and every container of the pod reach it at 127.0.0.1",
            sv.lo.iter().map(u64::to_string).collect::<Vec<_>>().join(", ")
        )
    };
    if ports.is_empty() {
        step.mapped(
            &format!("{pp}.ports"),
            "",
            &format!("no port served on every address: no containerPort, no Service port{lo}"),
        );
    } else {
        step.mapped(
            &format!("{pp}.ports"),
            &format!("containerPort and Service {host} ports {}", names.join(", ")),
            &format!("each port served on every address is a port of the Service of {host}, the part it runs beside, named after the part and the port; a link to {bn} reaches it there{lo}"),
        );
    }

    resources(step, &pp, p, binding, &mut c);
    probes(step, &pp, p, &sv.all, &sv.lo, None, &mut c);

    let mut env = Vec::new();
    if !environment(step, &pp, bn, p, ns, &mut env) {
        return None;
    }
    if !env.is_empty() {
        c.insert(s("env"), list(env));
    }
    let (mut mounts, mut volumes) = (Vec::new(), Vec::new());
    secret_files(step, &pp, p, ns, &mut mounts, &mut volumes);
    super::scratch(step, &pp, p, &mut mounts, &mut volumes);
    // Each volume named after the part: the pod holds the volumes of every container.
    let mut renamed = Vec::new();
    for v in volumes.iter_mut() {
        let Some(old) = str_at(v, &["name"]).map(str::to_owned) else {
            continue;
        };
        let new = label(bn, &old);
        if let Value::Mapping(m) = v {
            m.insert(s("name"), s(&new));
        }
        for m in mounts.iter_mut() {
            if str_at(m, &["name"]) == Some(old.as_str()) {
                if let Value::Mapping(m) = m {
                    m.insert(s("name"), s(&new));
                }
            }
        }
        renamed.push((format!("volumes.{old} "), format!("volumes.{new} ")));
    }
    if !mounts.is_empty() {
        c.insert(s("volumeMounts"), list(mounts));
    }
    let files = crate::config::secret_files(p);
    let declared = seq(p.get("secrets"));
    let by_name: Vec<&str> = declared
        .iter()
        .filter_map(Value::as_str)
        .filter(|x| !files.iter().any(|(_, f)| f.secret == *x))
        .collect();
    if !by_name.is_empty() {
        c.insert(
            s("envFrom"),
            list(
                by_name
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
    for (f, why) in POD_FIELDS {
        if p.get(f).is_some() {
            step.loss(
                &format!("{pp}.{f}"),
                None,
                &format!("{bn} runs in the pod of {host}: {why}; the field has no form beside it"),
            );
        }
    }
    if str_at(p, &["network"]) == Some("host") {
        step.loss(
            &format!("{pp}.network"),
            None,
            &format!("{bn} runs in the pod of {host}, on the network of that pod: network host has no form beside it"),
        );
    }
    if let Some(i) = seq(p.get("needs"))
        .iter()
        .position(|x| str_at(x, &["contract"]) == Some(CLUSTER_API))
    {
        step.loss(
            &format!("{pp}.needs[{i}]"),
            None,
            &format!("{bn} runs in the pod of {host}, which mounts the cluster API token for a cluster_api need of {host} alone"),
        );
    }

    // What the shared helpers named as the pod's first container, or as a field of the one
    // container, is this one; a pod volume stays a field of the pod.
    let here = format!("containers[{k}]");
    for e in &mut step.entries[start..] {
        if let Some(to) = e.to.as_mut().filter(|t| !t.is_empty()) {
            let mut t = to.replace("containers[0]", &here);
            for (old, new) in &renamed {
                t = t.replace(old.as_str(), new);
            }
            if !t.starts_with("containers[") && !t.starts_with("volumes") {
                t = format!("{here}.{t}");
            }
            *to = t;
        }
    }
    if local.is_some() {
        local_pull(step, bn, &format!("Deployment {ns}/{host} {here}"), pull);
    }
    step.mapped(
        &pp,
        &format!("Deployment {ns}/{host} {here}"),
        &format!("placed beside the ess_system part {host}: a further container of its runtime's pod, sharing its network (the runtime reaches its ports on loopback), its replicas and its node; no workload of its own"),
    );
    let annotation = digest.map(|d| {
        let key = format!("cloudspec/image-digest.{bn}");
        let key = key[..key.len().min("cloudspec/".len() + LABEL_MAX)]
            .trim_end_matches(|c: char| !c.is_ascii_alphanumeric())
            .to_owned();
        (key, d)
    });
    Some(Companion {
        container: Value::Mapping(c),
        volumes,
        ports,
        annotation,
    })
}
