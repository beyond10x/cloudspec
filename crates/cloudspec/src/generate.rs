//! Outbound generator: `cloudspec-architecture/2` to plain Kubernetes manifests, one file per
//! object, never applied.
//!
//! A `scope` part becomes a Namespace; its `placement` constrains every pod in it: a host is a
//! `nodeSelector` on `kubernetes.io/hostname`, with loss, a pool a required node affinity on
//! `cloudspec/pool` naming the pool's `label_value`, else its name (`story:pool-label-value`),
//! several `pools` the same on the pool each workload runs on ([`crate::arch::pools::chosen`]),
//! and a lease has no form (loss). A workload's `node` narrows it: `arch` a
//! `nodeSelector` on `kubernetes.io/arch`, `pool` the same node affinity ([`node_place`]); its
//! `tolerations` are the pod's ([`tolerate`]), and so are its scope's after them, unless the
//! binding's `scope_tolerations: admission` leaves them to the cluster, which adds them at
//! admission (`story:scope-tolerations`). A `node_pool` part writes no object (loss). A
//! `workloads` part of kind `service` becomes
//! a StatefulSet when a `resources` volume is `per` it (one volumeClaimTemplate per volume), else
//! a Deployment (of shape `job`, `schedule` or `daemon` a Job, a CronJob or a DaemonSet, which has
//! no `replicas`), in the namespace of the scope it is `in`; a volume `in` the workload is one
//! PersistentVolumeClaim every pod mounts at the volume's `mount`, refused
//! (`volume_shared_read_write_once`) when it is `read_write_once` and more than one pod mounts
//! it; a Service only for the ports it serves
//! on every address (a port bound to loopback gets none); a port's Service port is its
//! `published` number when it has one, its `targetPort` and containerPort the number it is served
//! on, and a frontend's `forward` names the published number. A StatefulSet is also governed by a
//! headless Service `<part>-headless` (`serviceName`; `clusterIP: None`, the same selector and
//! served ports) for its pods' stable names; the ClusterIP Service carries its ingress. Network
//! rules select pods, not Services: the headless Service needs none of its own. An external part
//! is never deployed. A check `ready`, `alive` or `startup` is a readiness, liveness or startup
//! probe: kind `http` an `httpGet`, `tcp` a `tcpSocket` on its port, `exec` an `exec`.
//! Every object carries its source (format, digest, object path) as annotations.
//! A workload's `claims` are `resources.requests`; its `limits` (`cpu_millis`, `memory_mib`) are
//! `resources.limits`, each ceiling it leaves out the claim, and without `limits` the claims are
//! both; `limits.open_files` has no form in a pod spec (loss). Each of its `devices` is a resource
//! limit named by the binding (`devices.<kind>.resource`), its count the value, refused without
//! one (`device_resource_unbound`); its `memory` and `optional` are a loss ([`devices`]). A
//! `spread` over `node` is pod anti-affinity on the host name, required or preferred; over `zone` a
//! topology spread constraint on the zone, `DoNotSchedule` or `ScheduleAnyway` ([`spread`]).
//! Each class of `node.apart` is the pod label `cloudspec/apart-<class>: <class>` and a required
//! pod anti-affinity on the host name against it in every namespace ([`apart`]).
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
//! (`roles.<role>.checks.<step>`), else no probe, with loss. A contract need on a contract a part
//! of the architecture provides (`provides`) is mapped to that part, by name; any other need is
//! listed by name, bound when the binding names an engine (`needs.<contract>.<name>.engine`),
//! else unbound. A need is never refused and writes no object; nor does a `provides` entry.
//!
//! A `workloads` part of kind `frontend` is lowered with loss to a Deployment of the image the
//! binding's `image_build` provider built from its web bundle, a Service on its route port and an
//! Ingress that forwards each `forward` path to its unit's Service and `/` to its own; a `service`
//! with a `build_context` package runs the image built from it. Without the provider and the built
//! image the part is refused (`image_build_unprovided`). With the binding's `frontend: {lowering:
//! files}` a frontend is lowered as files instead ([`files`]): its bundle's files in ConfigMaps,
//! one projected volume over them, and a Deployment of the static-file server
//! `images.static_server`; the Service, the Ingress and the network rules stay the same. The
//! coverage entry of the part says which lowering was written. The binding's `target.ingress`
//! says how the cluster serves Ingress objects ([`ingresses`]): `{class: <name>}` puts
//! `ingressClassName` on every Ingress; `none` writes no Ingress, the frontend is served by its
//! own Service, and each forward is carried by the static-file server when the binding marks it
//! as able to forward (`frontend.forward_args`, its arguments and a network rule from the
//! frontend's pods to the unit's), else refused by name (`forward_needs_ingress`); an endpoint
//! that would be the host of an Ingress rule is refused (`endpoint_needs_ingress`). An image need
//! on `container_registry` is
//! resolved through the target's `target.registry`, else its local form, else refused
//! (`registry_unbound`); an image address is resolved through `target.registry` when one is
//! declared, its registry host dropped with loss. A workload the architecture gives no image runs
//! the binding's local image (`local_images.<part>`, `name:tag`, with loss) with
//! `imagePullPolicy: Never` on its own container alone, whatever the pod-wide policy gives the
//! other containers (`story:local-image-pull-per-container`); under a policy that pulls every
//! image (`--image-pull always | if-not-present`) it is refused (`image_missing`).
//!
//! Every pod spec carries `automountServiceAccountToken: false`: a workload gets no cluster API
//! credential unless its part declares a need `{contract: cluster_api}`; then the value is `true`.
//! The coverage report names which was written, per workload.
//!
//! A `workloads` part of kind `process` (a program on its scope's host, run as a host user) has no
//! Kubernetes form and is refused by name (`process_no_kubernetes_form`), and each of its paths
//! relative to the deploying user (`${runtime_dir}/…`, `${home}/…`), and each word of its
//! `command` and value of its `environment` naming one of them, with it
//! (`deployer_path_no_kubernetes_form`).
//! A `workloads` part of kind `ess_system` (an ESS system run by the runtime bound to its need on
//! `ess_runtime`) is a Deployment of the runtime the binding gives it (`ess_runtime.<part>`): the
//! image by digest, the system files from a directory in ConfigMaps or from an artifact as an
//! image volume, its configuration as the environment, the trusted-caller headers and Secret by
//! name, and the probe paths of the `ess_runtime` contract ([`ess`]); without the binding it is
//! refused by name (`ess_runtime_unbound`). A link to one that serves an in port reaches its
//! Service.
//! A workload's `volumes` (host directories) are `hostPath` volumes of type `Directory`,
//! mounted at their own path for `mount: same`, read-only for `mode: ro`, mapped with loss
//! (node-local data).
//! A link with `data` (push, pull or both of the data set it carries) is mapped with loss: the
//! reach between its ends is kept, the data set is moved by the runtime.
//! A `parity` between scopes is mapped with loss: it is checked by the runtime.
//!
//! The network rules of the units (default deny, one allow rule per link and per addressed egress
//! destination) are written by [`network`].
//!
//! Below HTTP (`story:l4-media-endpoints`): a `udp` port is a containerPort and a Service port of
//! `protocol: UDP`; a `tcp_udp` port both protocols (Service ports `<name>-tcp`, `<name>-udp`); a
//! `udp_range` one containerPort of protocol UDP per number and no Service port, with loss. A
//! dedicated endpoint is a Service of type LoadBalancer before the one workload its links reach
//! ([`load_balancer`], `dedicated_endpoint_unmapped` otherwise); an endpoint that is not dedicated
//! keeps `block_unmapped`. A workload that needs `network: host` gets `hostNetwork: true` and
//! `dnsPolicy: ClusterFirstWithHostNet` when the binding grants it (`grants.host_network`), and is
//! refused at admission otherwise (`host_network_ungranted`).

mod beside;
pub mod ess;
pub mod files;
pub mod network;
pub mod systemd;
pub mod weft;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_norway::{Mapping, Value};

use crate::arch::format::block_of;
use crate::cover::Step;
use crate::translate::level;
use crate::yaml::{at, dest, entries, list, map, n, s, seq, str_at, text};

pub const FORMAT: &str = crate::arch::DOCUMENT;

/// The egress annotation namespace and the one key it knows.
pub const EGRESS_PREFIX: &str = "egress.cloudspec/";
pub const EGRESS_KEY: &str = "egress.cloudspec/destinations";

pub struct Manifest {
    pub file: String,
    pub doc: Value,
}

/// The `imagePullPolicy` of every container (`None`: no field written) and the source that
/// decided it: the object named in coverage and a note; `tags` are the `--image-tag` values by
/// workload. A container whose image is the binding's local image takes [`Pull::local`] instead.
#[derive(Clone)]
pub struct Pull {
    pub policy: Option<&'static str>,
    pub object: String,
    pub note: String,
    pub tags: BTreeMap<String, String>,
    /// The registry the target declares (`target.registry: <host[:port]/prefix>`) and the object
    /// of the input that declares it.
    pub registry: Option<(String, String)>,
}

impl Pull {
    /// The pull of one container whose image is the binding's local image (`local_images.<part>`,
    /// `story:local-image-pull-per-container`): never pulled, whatever the pod-wide policy gives
    /// the other containers. `None` when the pod-wide policy pulls every image (`Always`,
    /// `IfNotPresent`), which a local image contradicts.
    fn local(&self) -> Option<Pull> {
        if matches!(self.policy, Some("Always" | "IfNotPresent")) {
            return None;
        }
        Some(Pull {
            policy: Some("Never"),
            ..self.clone()
        })
    }
}

/// The pull of the container of the part `pn` that runs the binding's local image `image`
/// (`local_images.<pn>`), its own alone; `None` after a refusal (`image_missing`) when the
/// pod-wide policy pulls every image.
fn local_image(step: &mut Step, pp: &str, pn: &str, image: &str, pull: &Pull) -> Option<Pull> {
    let local = pull.local();
    if local.is_none() {
        step.refuse(
            &format!("{pp}.image"),
            "image_missing",
            &format!("the binding's local image of {pn} (local_images.{pn}), {image}, is named by tag alone, and the images are pulled ({}): a pulled image is named by its digest", pull.object),
        );
    }
    local
}

/// The coverage of the pull policy of the one container `to` (`<kind> <ns>/<workload>
/// containers[<n>]`) whose image is the binding's local image of the part `pn`.
fn local_pull(step: &mut Step, pn: &str, to: &str, pull: &Pull) {
    let others = pull.policy.unwrap_or("no field written");
    step.mapped(
        &format!("binding.local_images.{pn}"),
        &format!("{to}.imagePullPolicy"),
        &format!("Never: the binding's local image of {pn} is never pulled; on this container alone, every other container keeps the pod-wide policy, {others} ({})", pull.object),
    );
}

/// The registry host of an image name, and the rest: the first path segment when it holds a dot
/// or a colon or is `localhost`.
fn registry_host(name: &str) -> Option<(&str, &str)> {
    let (first, rest) = name.split_once('/')?;
    (first.contains(['.', ':']) || first == "localhost").then_some((first, rest))
}

/// An image through the target's registry: `<registry>/<name>@<digest>`, the registry host the
/// name carried dropped (with loss, the host named), else mapped.
fn through_registry(
    step: &mut Step,
    obj: &str,
    to: &str,
    name: &str,
    digest: &str,
    registry: &(String, String),
) -> String {
    let (r, from) = registry;
    match registry_host(name) {
        Some((host, rest)) => {
            step.loss(
                obj,
                Some(to),
                &format!("registry host {host} dropped: the image is resolved through the registry {from} declares ({r}), by digest"),
            );
            format!("{r}/{rest}@{digest}")
        }
        None => {
            step.mapped(
                obj,
                to,
                &format!("resolved through the registry {from} declares ({r}), by digest"),
            );
            format!("{r}/{name}@{digest}")
        }
    }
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
        if let (Some((t, from)), None) = (tag, digest) {
            step.loss(
                &obj,
                Some(to),
                &format!("local images: name:tag, the binding's local image (local_images.{pn}), the tag from {from}; no digest pins its bytes"),
            );
            return (format!("{name}:{t}"), None);
        }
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
    if let Some(r) = &pull.registry {
        return (through_registry(step, &obj, to, name, d, r), None);
    }
    let note = match tag {
        Some((_, from)) => format!(
            "name@digest; the tag from {from} is ignored: a registry image is pulled by digest"
        ),
        None => "name@digest".into(),
    };
    step.mapped(&obj, to, &note);
    (format!("{name}@{d}"), None)
}

/// The entries of a workload that serve a port: its `ports` but the out ports (`direction: out`,
/// a frontend's `use`) and the contract in ports without a number (`story:contract-port-addresses`:
/// [`contract_in_ports`] covers them), and a frontend's `route`.
fn serving(p: &Value) -> Vec<&Value> {
    seq(p.get("ports"))
        .iter()
        .filter(|x| str_at(x, &["direction"]) != Some("out"))
        .filter(|x| x.get("direction").is_none() || tcp(x).is_some())
        .chain(p.get("route"))
        .collect()
}

/// The number callers name of a served entry: its `published` number, else the number it is
/// served on, for a served port and for a contract in port with a number alike.
pub(crate) fn callers_number(x: &Value) -> Option<u64> {
    if x.get("direction").is_some() {
        let served = tcp(x)?;
        return Some(x.get("published").and_then(Value::as_u64).unwrap_or(served));
    }
    crate::arch::published_port(x)
}

/// The kinds of a contract in port a part serves on a number of its own: a session, a command
/// set, a protocol from outside. An `event` port reads from a stream and is served on no address.
pub const ADDRESSED_KINDS: [&str; 3] = ["session", "command", "public_channel"];

/// The host a Kubernetes target writes for the internal name of a part on the network of the
/// architecture: the part's Service in the namespace of its scope.
pub fn service_host(part: &str, ns: &str) -> String {
    format!("{part}.{ns}.svc")
}

/// The name of the variable that gives a caller the address its out port `port` reaches
/// (`story:contract-port-addresses`): the port's name upper-cased, `-` as `_`, and `_ADDRESS`;
/// `None` when that is no variable name (`[A-Z_][A-Z0-9_]*`).
pub fn address_variable(port: &str) -> Option<String> {
    let name = format!("{}_ADDRESS", port.to_uppercase().replace('-', "_"));
    let mut chars = name.chars();
    let first = chars
        .next()
        .is_some_and(|c| c.is_ascii_uppercase() || c == '_');
    (first && chars.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'))
        .then_some(name)
}

/// The address the reach of an external part writes, as a caller names it: `reach.address` when
/// it is `host:port` (a scheme and a path dropped), else its host, or `reach.name`, with the
/// link's numeric `to_port`. `Err` names why there is none: no reach, pods, a CIDR, no port.
fn reach_address(part: &str, p: &Value, link: &Value) -> Result<String, String> {
    let Some(r) = p.get("reach") else {
        return Err(format!("{part} has no reach: no address to give"));
    };
    if r.get("pods").is_some() {
        return Err(format!("{part} is reached as pods: no single host to give"));
    }
    let written = str_at(r, &["address"]).or_else(|| str_at(r, &["name"]));
    let Some(a) = written else {
        return Err(format!("{part} has no address in its reach"));
    };
    let (scheme, rest) = match a.split_once("://") {
        Some((_, r)) => (true, r),
        None => (false, a),
    };
    if !scheme && rest.contains('/') {
        return Err(format!(
            "{part} is reached at {a}, a CIDR: no single host to give"
        ));
    }
    let rest = rest.split('/').next().unwrap_or_default();
    if let Some((host, port)) = rest.rsplit_once(':') {
        if !host.is_empty() && port.parse::<u16>().is_ok() {
            return Ok(rest.to_owned());
        }
    }
    match at(link, &["to_port"]).and_then(Value::as_u64) {
        Some(q) if !rest.is_empty() => Ok(format!("{rest}:{q}")),
        _ => Err(format!(
            "{part} is reached at {a}, which names no port, and the link names no numeric to_port"
        )),
    }
}

/// The address a link reaches on a part of the architecture on a Kubernetes target,
/// `<part>.<scope>.svc:<n>` ([`far_port`]), with `<part>.<port>`.
fn far_address(
    parts: &[(&str, &Value)],
    to: &str,
    tp: &Value,
    link: &Value,
    binding: Option<&Value>,
) -> Result<(String, String), String> {
    let (host_part, q, far) = far_port(parts, to, tp, link, binding)?;
    let Some(ns) = parts
        .iter()
        .find(|(n, _)| *n == host_part.as_str())
        .and_then(|(_, x)| str_at(x, &["in"]))
    else {
        return Err(format!("{to} is in no scope"));
    };
    Ok((format!("{}:{q}", service_host(&host_part, ns)), far))
}

/// The far end a link reaches on a part of the architecture: the part whose internal name is
/// its host (the part itself, or the runtime a part beside a runtime is served by), the number
/// callers name and `<part>.<port>`. The port is the one its `to_port` names (by name, or by the
/// number callers name), else the part's one served number; an `ess_system` is reached on the
/// port its runtime serves. `Err` names why there is none.
fn far_port(
    parts: &[(&str, &Value)],
    to: &str,
    tp: &Value,
    link: &Value,
    binding: Option<&Value>,
) -> Result<(String, u64, String), String> {
    if block_of(tp) != Some("workloads") {
        return Err(format!("{to} is no workload: no address on the network"));
    }
    if str_at(tp, &["per"]).is_some() {
        return Err(format!(
            "{to} runs per instance of a scope: no single address"
        ));
    }
    let serving_part = served_by(parts, to);
    let Some(host) = parts
        .iter()
        .map(|(n, _)| n.to_string())
        .find(|n| n == serving_part)
    else {
        return Err(format!("{to} is served by no part of the architecture"));
    };
    let to_port = link.get("to_port");
    if crate::arch::ess::is(tp) {
        let Some(q) = binding
            .and_then(|b| at(b, &["ess_runtime", to, "port"]))
            .and_then(Value::as_u64)
        else {
            return Err(format!(
                "the binding gives the runtime of {to} no port (binding.ess_runtime.{to}.port)"
            ));
        };
        let name = to_port.and_then(Value::as_str).unwrap_or("its in ports");
        return Ok((host, q, format!("{to}.{name}")));
    }
    let served: Vec<&Value> = serving(tp)
        .into_iter()
        .filter(|x| str_at(x, &["bind"]) != Some("loopback"))
        .collect();
    let found = match to_port {
        Some(Value::String(n)) => served
            .iter()
            .find(|x| str_at(x, &["name"]) == Some(n.as_str()))
            .copied(),
        Some(v) => served
            .iter()
            .find(|x| v.as_u64().is_some() && callers_number(x) == v.as_u64())
            .copied(),
        None if served.len() == 1 => Some(served[0]),
        None => None,
    };
    let Some(x) = found else {
        return Err(format!(
            "{to} serves no port on every address that the link reaches"
        ));
    };
    let Some(q) = callers_number(x) else {
        return Err(format!("the port of {to} the link reaches has no number"));
    };
    let name = str_at(x, &["name"])
        .map(String::from)
        .unwrap_or_else(|| q.to_string());
    Ok((host, q, format!("{to}.{name}")))
}

/// The variables that give a service or an agent the address each of its linked out ports
/// reaches (`story:contract-port-addresses`): `<PORT>_ADDRESS=<host>:<port>` for each link from
/// the part that names its out port (`from_port`), in the order of the links, as `env` entries.
/// A port whose name makes no variable name, or that gives the name of an earlier port, is
/// refused by name (`address_variable_form`); a link whose far end has no single address gives
/// no variable, with loss.
fn address_variables(
    step: &mut Step,
    parts: &[(&str, &Value)],
    links: &[Value],
    pn: &str,
    p: &Value,
    binding: Option<&Value>,
) -> Vec<Value> {
    let pp = format!("parts.{pn}");
    let mut out = Vec::new();
    let mut given: BTreeMap<String, String> = BTreeMap::new();
    for l in links {
        if str_at(l, &["from"]) != Some(pn) {
            continue;
        }
        let Some(port) = str_at(l, &["from_port"]) else {
            continue;
        };
        let Some(i) = seq(p.get("ports")).iter().position(|x| {
            str_at(x, &["direction"]) == Some("out") && str_at(x, &["name"]) == Some(port)
        }) else {
            continue;
        };
        let obj = format!("{pp}.ports[{i}]");
        let Some(var) = address_variable(port) else {
            step.refuse(
                &obj,
                "address_variable_form",
                &format!("out port {port} of {pn}: the variable that gives it the address it reaches is its name upper-cased with - as _ and _ADDRESS, and {port} makes no variable name ([A-Z_][A-Z0-9_]*)"),
            );
            continue;
        };
        if let Some(earlier) = given.get(&var) {
            if earlier != port {
                step.refuse(
                    &obj,
                    "address_variable_form",
                    &format!("out port {port} of {pn} gives the variable {var}, which its out port {earlier} gives already"),
                );
            } else {
                step.refuse(
                    &obj,
                    "address_variable_form",
                    &format!("out port {port} of {pn} is carried by two links: the variable {var} holds one address"),
                );
            }
            continue;
        }
        given.insert(var.clone(), port.to_owned());
        let to = str_at(l, &["to"]).unwrap_or_default();
        let Some(tp) = parts.iter().find(|(n, _)| *n == to).map(|(_, x)| *x) else {
            continue;
        };
        let external = tp.get("external").and_then(Value::as_bool) == Some(true);
        let found = if external {
            reach_address(to, tp, l).map(|a| {
                (
                    a,
                    format!("the address the reach of the external part {to} writes"),
                )
            })
        } else {
            far_address(parts, to, tp, l, binding).map(|(a, far)| {
                (
                    a,
                    format!("the address of {far} on the network of the architecture"),
                )
            })
        };
        match found {
            Ok((address, what)) => {
                step.mapped(
                    &obj,
                    &format!("env[{var}]"),
                    &format!("{var}={address}: {what}"),
                );
                out.push(map([("name", s(&var)), ("value", s(&address))]));
            }
            Err(why) => step.loss(
                &obj,
                None,
                &format!("out port {port} of {pn}: no {var}: {why}"),
            ),
        }
    }
    out
}

/// The contract in ports of a workload of kind service or agent (`story:contract-port-addresses`):
/// one with a number is served there, as a Service port named after it, at its address on the
/// network of the architecture; one of a kind the part serves ([`ADDRESSED_KINDS`]) without a
/// number is refused by name (`contract_port_unnumbered`); an `event` port is read from its
/// stream, on no address.
fn contract_in_ports(step: &mut Step, pp: &str, pn: &str, ns: &str, p: &Value) {
    for (i, x) in seq(p.get("ports")).iter().enumerate() {
        if str_at(x, &["direction"]) != Some("in") {
            continue;
        }
        let name = str_at(x, &["name"]).unwrap_or("?");
        let contract = str_at(x, &["contract"]).unwrap_or("?");
        let kind = str_at(x, &["kind"]).unwrap_or("?");
        let obj = format!("{pp}.ports[{i}]");
        match callers_number(x) {
            Some(q) => step.mapped(
                &obj,
                &format!("containerPort {}", tcp(x).unwrap_or(q)),
                &format!(
                    "contract in port {name} ({kind}, {contract}): address {}:{q} on the network of the architecture",
                    service_host(pn, ns)
                ),
            ),
            None if ADDRESSED_KINDS.contains(&kind) => step.refuse(
                &obj,
                "contract_port_unnumbered",
                &format!("contract in port {name} ({kind}, {contract}) of {pn}: a target that runs containers serves it on the number its program serves, `tcp: <n>` on the port (and `published: <n>` for the number callers name), and it names none"),
            ),
            None => step.mapped(
                &obj,
                "",
                &format!("contract in port {name} ({kind}, {contract}): read from its stream, served on no address"),
            ),
        }
    }
}

/// The TCP port of a served entry: `port`, `tcp` (`story:socket-ports`) or `tcp_udp`
/// (`story:l4-media-endpoints`).
fn tcp(x: &Value) -> Option<u64> {
    at(x, &["port"])
        .or(at(x, &["tcp"]))
        .or(at(x, &["tcp_udp"]))
        .and_then(Value::as_u64)
}

/// A workload's served ports: TCP on every address (`all`) and on loopback only (`lo`), UDP
/// (`udp`, from `udp` and `tcp_udp`; a `tcp_udp` port is in `all` too) and UDP ranges
/// (`ranges`), each in document order.
#[derive(Default)]
pub(crate) struct Served {
    pub all: Vec<u64>,
    pub lo: Vec<u64>,
    pub udp: Vec<u64>,
    pub ranges: Vec<(u64, u64)>,
}

impl Served {
    /// Whether a Service carries any of its ports: a TCP port on every address or a UDP port.
    fn service(&self) -> bool {
        !self.all.is_empty() || !self.udp.is_empty()
    }
}

/// A workload's served ports; `None` when an entry is neither a number, `{port, bind}`, `{tcp,
/// bind?}` (no bind: every address), `{udp}`, `{tcp_udp}`, `{udp_range}` nor a unix or fifo port
/// (skipped: it has no network address; [`workload`] refuses it).
pub(crate) fn served(p: &Value) -> Option<Served> {
    let mut out = Served::default();
    for x in serving(p) {
        if crate::arch::socket(x).is_some() {
            continue;
        }
        if let Some(r) = crate::arch::udp_range(x) {
            out.ranges.push(r);
            continue;
        }
        if let Some(u) = crate::arch::udp_port(x) {
            out.udp.push(u);
            if x.get("tcp_udp").is_some() {
                out.all.push(u);
            }
            continue;
        }
        let port = tcp(x);
        let bind = str_at(x, &["bind"]).or(x.get("tcp").map(|_| "all"));
        match (x.as_u64(), port, bind) {
            (Some(v), _, _) | (None, Some(v), Some("all")) => out.all.push(v),
            (None, Some(v), Some("loopback")) => out.lo.push(v),
            _ => return None,
        }
    }
    Some(out)
}

/// The Service ports of a workload for its TCP ports `tcps` and UDP ports `udps`: `port` and
/// `targetPort`, a `name` from the port's own name (lower case, any other character than a
/// letter, a digit or `-` as `-`; `-tcp` and `-udp` appended for the two halves of a `tcp_udp`
/// port; unique, else with the port appended; `port-<n>` for TCP and `udp-<n>` for UDP when the
/// Service has several ports and the port has no name), `protocol: UDP` on a UDP port, and
/// `appProtocol` when the port's protocol is `http` or `https`. The Service port is the number
/// callers name, `published` when the port declares it (`story:port-published`), and
/// `targetPort` the number it is served on.
fn service_ports(p: &Value, tcps: &[u64], udps: &[u64]) -> Vec<Value> {
    let total = tcps.len() + udps.len();
    let mut used = std::collections::BTreeSet::new();
    let mut out = Vec::new();
    for (udp, x) in tcps
        .iter()
        .map(|x| (false, *x))
        .chain(udps.iter().map(|x| (true, *x)))
    {
        let same = |y: &&Value| {
            if udp {
                crate::arch::udp_port(y) == Some(x)
            } else {
                tcp(y) == Some(x)
            }
        };
        let pubn = if udp {
            x
        } else {
            serving(p)
                .into_iter()
                .filter(|y| tcp(y) == Some(x))
                .find_map(callers_number)
                .unwrap_or(x)
        };
        let both = serving(p)
            .into_iter()
            .filter(same)
            .any(|y| y.get("tcp_udp").is_some());
        let mut m = Mapping::new();
        let label: Option<String> = serving(p)
            .into_iter()
            .filter(same)
            .find_map(|y| str_at(y, &["name"]))
            .map(|v| {
                v.to_lowercase()
                    .chars()
                    .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
                    .collect::<String>()
                    .trim_matches('-')
                    .to_owned()
            })
            .filter(|v| !v.is_empty() && v.len() <= 50)
            .map(|v| match (both, udp) {
                (true, true) => format!("{v}-udp"),
                (true, false) => format!("{v}-tcp"),
                _ => v,
            });
        let name = match label {
            Some(v) if !used.contains(&v) => Some(v),
            Some(v) => Some(format!("{v}-{pubn}")),
            None if udp => (total > 1).then(|| format!("udp-{pubn}")),
            None => (total > 1).then(|| format!("port-{pubn}")),
        };
        if let Some(v) = name {
            used.insert(v.clone());
            m.insert(s("name"), s(&v));
        }
        m.insert(s("port"), n(pubn));
        m.insert(s("targetPort"), n(x));
        if udp {
            m.insert(s("protocol"), s("UDP"));
        } else if let Some(proto @ ("http" | "https")) = serving(p)
            .into_iter()
            .filter(|y| tcp(y) == Some(x))
            .find_map(|y| str_at(y, &["protocol"]))
        {
            m.insert(s("appProtocol"), s(proto));
        }
        out.push(Value::Mapping(m));
    }
    out
}

/// Whether a workload serves a port on every address through a Service: a job or a schedule has
/// none, a process workload (refused) has none, and a UDP range alone gets none.
pub(crate) fn serves(p: &Value) -> bool {
    str_at(p, &["kind"]) != Some("process")
        && !matches!(str_at(p, &["shape"]), Some("job" | "schedule"))
        && served(p).is_some_and(|x| x.service())
}

/// Whether a link reaches a range of UDP ports of its target (`to_port` the name of a
/// `udp_range` port, or a number inside one), which no Service carries.
fn to_range(target: &Value, l: &Value) -> bool {
    let to_port = l.get("to_port");
    serving(target).into_iter().any(|x| {
        crate::arch::udp_range(x).is_some_and(|(a, b)| match to_port {
            Some(Value::String(name)) => str_at(x, &["name"]) == Some(name.as_str()),
            Some(v) => v.as_u64().is_some_and(|n| (a..=b).contains(&n)),
            None => false,
        })
    })
}

pub fn generate(
    arch: &Value,
    digest: &str,
    pull: &Pull,
    net: &network::Target,
    binding: Option<&Value>,
    files: Option<&Value>,
    base: Option<&Path>,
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
    let lowering = files::lowering(&mut step, binding)?;
    let ingresses = ingresses(binding)?;
    let not_served = ingresses == Ingresses::NotServed;
    match &ingresses {
        Ingresses::Unstated => {}
        Ingresses::Class(c) => step.mapped(
            "binding.target.ingress",
            "Ingress spec.ingressClassName",
            &format!("the cluster serves Ingress objects of class {c}: every Ingress carries ingressClassName {c}"),
        ),
        Ingresses::NotServed => step.mapped(
            "binding.target.ingress",
            "",
            "none: the cluster serves no Ingress, and none is written; a frontend is served by its own Service, and its forwards only by a static-file server that forwards (frontend.forward_args)",
        ),
    }
    let forward = files::carried(binding)?;
    let admission = scope_tolerations_mode(binding)? == ScopeTolerations::Admission;
    let src = Sources {
        binding,
        files,
        lowering,
        ingresses,
        forward,
        scope_tolerations: if admission {
            BTreeMap::new()
        } else {
            given_by_scopes(arch)
        },
    };
    let parts = entries(arch.get("parts"));
    for (u, _) in entries(binding.and_then(|b| b.get("systemd"))) {
        step.loss(
            &format!("binding.systemd.{u}"),
            None,
            "settings passed to a systemd unit: Kubernetes writes no unit",
        );
    }
    for (r, _) in entries(binding.and_then(|b| b.get("roles"))) {
        let users: Vec<&str> = parts
            .iter()
            .filter(|(_, p)| {
                str_at(p, &["package", "runtime", "role"]) == Some(r) || check_roles(p).contains(r)
            })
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
    for (k, _) in entries(binding.and_then(|b| b.get("ess_runtime"))) {
        let bp = format!("binding.ess_runtime.{k}");
        if parts
            .iter()
            .any(|(pn, p)| *pn == k && crate::arch::ess::is(p))
        {
            step.mapped(&bp, "", &format!("the runtime of the ess_system part {k}"));
        } else {
            step.loss(
                &bp,
                None,
                &format!("binds the runtime of {k}, which is no ess_system part of the architecture: nothing written"),
            );
        }
    }
    for (k, _) in entries(binding.and_then(|b| b.get("devices"))) {
        let users: Vec<&str> = parts
            .iter()
            .filter(|(_, p)| {
                block_of(p) == Some("workloads")
                    && crate::arch::devices::of(p).iter().any(|(_, d)| d.kind == k)
            })
            .map(|(pn, _)| *pn)
            .collect();
        if users.is_empty() {
            step.loss(
                &format!("binding.devices.{k}"),
                None,
                &format!("names the resource of {k} devices, which no workload of the architecture asks for"),
            );
        } else {
            step.mapped(
                &format!("binding.devices.{k}"),
                "",
                &format!("the resource of {k} devices, for {}", users.join(", ")),
            );
        }
    }
    for (i, g) in seq(binding.and_then(|b| at(b, &["grants", "host_network"])))
        .iter()
        .enumerate()
    {
        let gp = format!("binding.grants.host_network[{i}]");
        let name = text(g).unwrap_or_default();
        let needs = parts.iter().any(|(pn, p)| {
            *pn == name
                && block_of(p) == Some("workloads")
                && str_at(p, &["network"]) == Some("host")
        });
        if needs {
            step.mapped(&gp, "", &format!("grants {name} the host network it needs"));
        } else {
            step.loss(
                &gp,
                None,
                &format!("grants the host network to {name}, which does not need it (network: host); nothing written"),
            );
        }
    }
    let block = |name: &str| {
        parts
            .iter()
            .find(|(pn, _)| *pn == name)
            .and_then(|(_, p)| block_of(p))
    };
    let mut out = Vec::new();
    // The dedicated endpoints written, each with its Service as coverage names it.
    let mut balancers: BTreeMap<&str, String> = BTreeMap::new();
    // The endpoints written as the host of an Ingress rule, each with its rules as coverage
    // names them (`story:endpoint-host`).
    let mut hosted: BTreeMap<&str, String> = BTreeMap::new();
    // The ess_system parts written with a Service on the runtime's port.
    let mut ess_served: BTreeSet<&str> = BTreeSet::new();
    // The forwards the frontends' static-file servers carry, on a cluster that serves no Ingress.
    let mut forwards: Vec<network::Forward> = Vec::new();

    for (pn, p) in &parts {
        let pp = format!("parts.{pn}");
        let prov = provenance(p, digest, &pp);
        let external = p.get("external").and_then(Value::as_bool) == Some(true);
        if external && block_of(p) != Some("actors") {
            step.mapped(
                &pp,
                "",
                "an external dependency: never deployed, no object written",
            );
            continue;
        }
        match block_of(p) {
            Some("scope") => {
                out.push(Manifest {
                    file: format!("00-namespace-{pn}.yaml"),
                    doc: map([
                        ("apiVersion", s("v1")),
                        ("kind", s("Namespace")),
                        ("metadata", meta(pn, None, pn, &prov, None)),
                    ]),
                });
                step.mapped(&pp, &format!("Namespace {pn}"), "one namespace per scope");
                if let Some(v) = p.get("placement") {
                    placement_coverage(&mut step, pn, v, &parts);
                }
                scope_toleration_coverage(&mut step, pn, p, admission);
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
                        block_of(v) == Some("resources")
                            && str_at(v, &["per"]) == Some(pn)
                    })
                    .map(|(vn, v)| (*vn, *v))
                    .collect();
                let shared: Vec<Shared> = parts
                    .iter()
                    .filter(|(_, v)| shared_in(v) == Some(pn))
                    .map(|(vn, v)| Shared {
                        name: vn,
                        part: v,
                        prov: provenance(v, digest, &format!("parts.{vn}")),
                    })
                    .collect();
                needs(&mut step, &parts, seq(arch.get("links")), pn, p, binding);
                provides(&mut step, pn, p);
                let placement = parts
                    .iter()
                    .find(|(x, _)| *x == ns)
                    .and_then(|(_, sp)| sp.get("placement"));
                // The pool the workload runs on, how it was chosen, and the label value its nodes carry.
                let pool = crate::arch::pools::chosen(&parts, pn, p)
                    .map(|(x, how)| (x, how, crate::arch::pools::label_value(&parts, x)));
                // The node_address endpoints before the workload have no object: their names
                // ride on the workload's objects (`story:node-address-endpoint`).
                let at_node: Vec<&str> = seq(arch.get("links"))
                    .iter()
                    .filter(|l| str_at(l, &["to"]) == Some(pn))
                    .filter_map(|l| str_at(l, &["from"]))
                    .filter(|f| {
                        parts
                            .iter()
                            .any(|(n, x)| n == f && crate::arch::node_address(x))
                    })
                    .collect();
                let mut wprov = prov.clone();
                if !at_node.is_empty() {
                    wprov.push((NODE_ADDRESS_KEY.into(), at_node.join(",")));
                }
                if crate::arch::ess::is(p) {
                    // The runtime keeps the system's state, on the claim of the binding's `state`:
                    // a volume of the part has no claim.
                    let volumes = vols.iter().map(|(v, _)| *v).chain(shared.iter().map(|v| v.name));
                    let mut any = false;
                    for v in volumes {
                        any = true;
                        step.refuse(
                            &format!("parts.{v}"),
                            "resource_unmapped",
                            &format!("a volume of the ess_system part {pn}: the runtime keeps the system's state, durable on the claim the binding names in ess_runtime.{pn}.state; no claim is written for a volume of the part"),
                        );
                    }
                    if !any
                        && ess::lower(
                            &mut step,
                            &mut out,
                            pn,
                            p,
                            ns,
                            &wprov,
                            pull,
                            binding,
                            base,
                            placement,
                            pool,
                            &crate::arch::ess::beside_parts(&parts, pn),
                        )
                    {
                        ess_served.insert(pn);
                    }
                } else if crate::arch::ess::beside_of(p).is_some() {
                    // A part beside the runtime is a container of its pod, written with it; a
                    // volume of the part has no pod of its own to be mounted in.
                    let host = crate::arch::ess::beside_of(p).unwrap_or_default();
                    let volumes = vols.iter().map(|(v, _)| *v).chain(shared.iter().map(|v| v.name));
                    for v in volumes {
                        step.refuse(
                            &format!("parts.{v}"),
                            "resource_unmapped",
                            &format!("a volume of {pn}, which runs beside {host} in its pod: no claim is written for it in this slice"),
                        );
                    }
                } else {
                    // The address each linked out port reaches, a variable of a service or an
                    // agent (`story:contract-port-addresses`).
                    let addresses = if matches!(str_at(p, &["kind"]), Some("service" | "agent")) {
                        address_variables(&mut step, &parts, seq(arch.get("links")), pn, p, binding)
                    } else {
                        Vec::new()
                    };
                    workload(
                        &mut step, &mut out, pn, p, ns, &vols, &shared, &wprov, pull, &src,
                        placement, pool, addresses,
                    );
                }
                if str_at(p, &["kind"]) == Some("frontend") {
                    let links = seq(arch.get("links"));
                    ingress(&mut step, &mut out, &parts, links, pn, p, ns, &prov, &src);
                    if src.forward.is_some() {
                        for (i, f) in seq(p.get("forward")).iter().enumerate() {
                            if let (Some(to), Some(port)) = (
                                str_at(f, &["to"]),
                                at(f, &["port"]).and_then(Value::as_u64),
                            ) {
                                forwards.push(network::Forward {
                                    frontend: (*pn).to_owned(),
                                    index: i,
                                    path: str_at(f, &["path"]).unwrap_or("").to_owned(),
                                    to: to.to_owned(),
                                    port,
                                });
                            }
                        }
                    }
                }
            }
            Some("resources") => {
                // A volume `per` a workload is its claim template, one `in` it its one claim;
                // both are written with the workload.
                let owner = str_at(p, &["per"]).or_else(|| shared_in(p)).unwrap_or("");
                if str_at(p, &["kind"]) != Some("volume") || block(owner) != Some("workloads") {
                    step.refuse(
                        &pp,
                        "resource_unmapped",
                        "only a volume `per` a workload or `in` one maps in this slice",
                    );
                }
            }
            Some("actors") => step.loss(
                &pp,
                None,
                "an actor outside the cluster has no Kubernetes form",
            ),
            Some("node_pool") => step.loss(
                &pp,
                None,
                &format!("a node pool of the target has no object in plain manifests: the target makes its nodes (arch, zones, machines, limits, taints) and labels each cloudspec/pool: {}, which a workload's pool affinity selects", crate::arch::pools::label_of(pn, p)),
            ),
            Some("endpoints") if crate::arch::node_address(p) => step.mapped(
                &pp,
                "",
                "callers reach the workload at the address of the node that runs it: the pods on the host network bind their ports there, no object of its own",
            ),
            Some("endpoints") if crate::arch::dedicated(p) => {
                let links = seq(arch.get("links"));
                if let Some(to) = load_balancer(&mut step, &mut out, &parts, links, pn, p, &prov)
                {
                    balancers.insert(pn, to);
                }
            }
            Some("endpoints")
                if not_served && !fronted(&parts, seq(arch.get("links")), pn).is_empty() =>
            {
                let host = crate::arch::endpoint_host(pn, p).unwrap_or(pn);
                step.refuse(
                    &pp,
                    "endpoint_needs_ingress",
                    &format!("a public endpoint before a frontend is the host {host} of its Ingress rule, and the binding says the cluster serves no Ingress (target.ingress: none)"),
                );
            }
            Some("endpoints") if !fronted(&parts, seq(arch.get("links")), pn).is_empty() => {
                let rules = fronted(&parts, seq(arch.get("links")), pn).join(", ");
                let host = crate::arch::endpoint_host(pn, p).unwrap_or(pn);
                step.mapped(
                    &pp,
                    &rules,
                    &format!("a public endpoint before a frontend: the host {host} of its Ingress rule"),
                );
                hosted.insert(pn, rules);
                step.loss(
                    &format!("{pp}.layer"),
                    None,
                    &format!("a public endpoint of layer l7 needs the runtime ports dns (C3) and certificates (C4): the record that points {host} at the cluster's ingress and the certificate of {host} are the target's; the Ingress rule names the host and carries no TLS"),
                );
            }
            _ => step.refuse(
                &pp,
                "block_unmapped",
                "a block with no Kubernetes mapping in this slice",
            ),
        }
    }

    for (i, l) in seq(arch.get("links")).iter().enumerate() {
        let to = str_at(l, &["to"]).unwrap_or("");
        let obj = format!("links[{i}]");
        // A part beside the runtime is reached through the Service of the part it is beside.
        let service = format!("Service {}", served_by(&parts, to));
        let target = parts.iter().find(|(pn, _)| *pn == to).map(|(_, p)| *p);
        let plain = l.get("data").is_none();
        if let (Some(lb), true) = (balancers.get(to), plain) {
            step.mapped(&obj, lb, "reaches the endpoint's own load balancer");
            continue;
        }
        if let (Some(rules), true) = (hosted.get(to), plain) {
            step.mapped(
                &obj,
                rules,
                "reaches the endpoint: the host of the Ingress rule of the frontend behind it",
            );
            continue;
        }
        let node_address = |n: &str| {
            parts
                .iter()
                .any(|(pn, p)| *pn == n && crate::arch::node_address(p))
        };
        if node_address(to) {
            step.mapped(
                &obj,
                "",
                "reaches the endpoint: the address of the node that runs its workload, no object",
            );
            continue;
        }
        if node_address(str_at(l, &["from"]).unwrap_or("")) && plain {
            step.mapped(
                &obj,
                &format!("hostNetwork pods of {to}"),
                "callers reach the pods at their node's address, on the ports they bind there",
            );
            continue;
        }
        if plain && target.is_some_and(|t| to_range(t, l)) {
            step.loss(
                &obj,
                None,
                "to a range of UDP ports: a Service cannot carry a range; the caller reaches the target's pods at their own address (on the host network, the node's)",
            );
            continue;
        }
        let (reach, note) =
            if parts.iter().any(|(pn, p)| *pn == to && serves(p)) || ess_served.contains(to) {
                (Some(service.as_str()), "reaches the target's served ports")
            } else if network::between_units(arch, l) {
                (
                    None,
                    "the target serves no port: no Service; its network rule allows the whole unit",
                )
            } else {
                (
                    None,
                    "the target serves no port: no Service, the link has no Kubernetes form",
                )
            };
        // A data link moves a data set; Kubernetes keeps only the reach between the two ends.
        if let Some(d) = str_at(l, &["data"]) {
            let carries = str_at(l, &["carries"]).unwrap_or("");
            let protocol = str_at(l, &["protocol"]).unwrap_or("");
            let from = str_at(l, &["from"]).unwrap_or("");
            step.loss(
                &obj,
                reach,
                &format!("a data link ({d} of {carries} over {protocol}, {from} to {to}): Kubernetes moves no data set between workloads, the runtime does; {note}"),
            );
        } else if let Some(r) = reach {
            step.mapped(&obj, r, note);
        } else {
            step.loss(&obj, None, note);
        }
    }
    for x in seq(arch.get("border")) {
        let b = x.as_str().unwrap_or("");
        if let Some(lb) = balancers.get(b) {
            step.mapped(
                &format!("border.{b}"),
                lb,
                "faces outside through its own load balancer",
            );
        } else if let Some(rules) = hosted.get(b) {
            step.mapped(
                &format!("border.{b}"),
                rules,
                "faces outside on the host of the Ingress rule of the frontend behind it",
            );
        } else if parts
            .iter()
            .any(|(pn, p)| *pn == b && crate::arch::node_address(p))
        {
            step.mapped(
                &format!("border.{b}"),
                "",
                "faces outside at the address of the node that runs its workload, no object",
            );
        } else if parts.iter().any(|(pn, p)| *pn == b && serves(p)) || ess_served.contains(b) {
            step.mapped(
                &format!("border.{b}"),
                &format!("Service {}", served_by(&parts, b)),
                "",
            );
        } else {
            step.loss(
                &format!("border.{b}"),
                None,
                "faces outside, but serves no port: nothing exposed",
            );
        }
    }
    for (pp, x) in crate::arch::parities(arch) {
        let list = |k: &str| -> String {
            seq(x.get(k))
                .iter()
                .filter_map(text)
                .collect::<Vec<_>>()
                .join(", ")
        };
        step.loss(
            &pp,
            None,
            &format!(
                "checked by the runtime: work moves between scopes {} only when {} match; Kubernetes has no constraint between namespaces",
                list("scopes"),
                list("facts")
            ),
        );
    }
    network::rules(arch, digest, net, &forwards, &mut step, &mut out);
    out.sort_by(|a, b| a.file.cmp(&b.file));
    Ok((out, step))
}

/// The part whose Service carries the ports of the part `name`: the part it is placed beside, else
/// itself.
fn served_by<'a>(parts: &[(&'a str, &'a Value)], name: &'a str) -> &'a str {
    parts
        .iter()
        .find(|(pn, _)| *pn == name)
        .and_then(|(_, p)| crate::arch::ess::beside_of(p))
        .unwrap_or(name)
}

/// Each path of a process workload relative to the deploying user (`${runtime_dir}/…`,
/// `${home}/…`), and each word of its `command` and value of its `environment` naming one of
/// them (the check allows both only under `run_as: deployer`), refused by name: a node has no
/// deploying user.
fn deployer_paths(step: &mut Step, pp: &str, p: &Value) {
    let mut found = Vec::new();
    for (i, x) in seq(p.get("volumes")).iter().enumerate() {
        for k in ["host_path", "mount"] {
            found.push((format!("{pp}.volumes[{i}].{k}"), str_at(x, &[k])));
        }
    }
    for (i, x) in seq(p.get("ports")).iter().enumerate() {
        if let Some(k) = crate::arch::socket(x) {
            found.push((format!("{pp}.ports[{i}].{k}"), str_at(x, &[k])));
        }
    }
    let mut found: Vec<(String, &str)> = found
        .into_iter()
        .filter_map(|(o, v)| Some((o, v.filter(|v| crate::arch::deployer_prefix(v).is_some())?)))
        .collect();
    found.extend(crate::arch::deployer_words(pp, p));
    for (obj, v) in found {
        step.refuse(
            &obj,
            "deployer_path_no_kubernetes_form",
            &format!("{v} is relative to the deploying user; a pod runs on a node, where no deploying user and no home or runtime directory of one is known"),
        );
    }
}

/// The devices a workload asks of its node (`docs/layers/workloads.md` § Devices), each a
/// resource limit of its container: the resource name is the binding's
/// (`devices.<kind>.resource`), never the architecture's, and the count is its value. A kind the
/// binding names no resource for is refused (`device_resource_unbound`). A device's `memory` and
/// `optional` have no form in a pod spec (loss): the binding's resource names the class, and the
/// pod waits for a node that has the device.
fn devices(step: &mut Step, pp: &str, p: &Value, binding: Option<&Value>, lim: &mut Mapping) {
    for (i, d) in crate::arch::devices::of(p) {
        let dp = format!("{pp}.devices[{i}]");
        let Some(resource) = binding
            .and_then(|b| str_at(b, &["devices", d.kind, "resource"]))
            .filter(|r| !r.is_empty())
        else {
            step.refuse(
                &dp,
                "device_resource_unbound",
                &format!(
                    "a {} device: the resource name a cluster schedules it by is the binding's (devices.{}.resource), and none is given",
                    d.kind, d.kind
                ),
            );
            continue;
        };
        lim.insert(s(resource), s(&d.count.to_string()));
        step.mapped(
            &dp,
            &format!("resources.limits.{resource}"),
            &format!(
                "{} {} device(s), the resource the binding names (devices.{}.resource)",
                d.count, d.kind, d.kind
            ),
        );
        if let Some(m) = d.memory {
            step.loss(
                &format!("{dp}.memory"),
                None,
                &format!("{m} of memory per device: a pod spec counts devices of a resource, not their memory; the binding's resource names the class"),
            );
        }
        if d.optional {
            step.loss(
                &format!("{dp}.optional"),
                None,
                "an optional device: a pod spec has no optional resource, so the pod waits for a node with the device",
            );
        }
    }
}

/// The host settings of a process workload (`story:systemd-unit-fidelity`), each refused by
/// name beside the refusal of the process: a pod has no host process to apply them to.
pub const HOST_SETTINGS: [(&str, &str, &str); 6] = [
    (
        "limits",
        "limits_no_kubernetes_form",
        "ceilings of a host process",
    ),
    (
        "priority",
        "priority_no_kubernetes_form",
        "the CPU share of a host process",
    ),
    (
        "stop",
        "stop_no_kubernetes_form",
        "the stop of a host process",
    ),
    (
        "prestart",
        "prestart_no_kubernetes_form",
        "commands run on the host before a process starts",
    ),
    (
        "restart",
        "restart_no_kubernetes_form",
        "the restart of a host process",
    ),
    (
        "environment_files",
        "environment_files_no_kubernetes_form",
        "files of the host read into a process's environment",
    ),
];

/// [`HOST_SETTINGS`], `per` on a process (one host process per instance of a scope), a word
/// naming `${instance}`, and `upgrade.reload.new_pid`, each refused by name.
fn host_settings(step: &mut Step, pp: &str, p: &Value) {
    for (field, rule, what) in HOST_SETTINGS {
        if p.get(field).is_some() {
            step.refuse(
                &format!("{pp}.{field}"),
                rule,
                &format!("{what}: Kubernetes runs containers in pods and has no host process to apply it to"),
            );
        }
    }
    if let Some(s) = str_at(p, &["per"]) {
        step.refuse(
            &format!("{pp}.per"),
            "per_process_no_kubernetes_form",
            &format!("one host process per instance of scope {s}: a namespace has no instances, and a pod runs no host process"),
        );
    }
    for (obj, v) in crate::arch::instance_words(pp, p) {
        step.refuse(
            &obj,
            "instance_no_kubernetes_form",
            &format!("{v} names the instance of a scope; Kubernetes has no instance of a scope to fill in"),
        );
    }
    if at(p, &["upgrade", "reload", "new_pid"]).is_some() {
        step.refuse(
            &format!("{pp}.upgrade.reload.new_pid"),
            "new_pid_no_kubernetes_form",
            "the process ID a reloaded host process continues under: a container has no reload, a new version is a new pod",
        );
    }
}

/// What a workload is lowered from beside the architecture: the binding, the bundle's `files`
/// (none when the input is an architecture) and the binding's frontend lowering.
struct Sources<'a> {
    binding: Option<&'a Value>,
    files: Option<&'a Value>,
    lowering: files::Lowering,
    ingresses: Ingresses,
    /// The arguments of one forward, when the static-file server carries the forwards: the
    /// binding's `frontend.forward_args`, under the files lowering on a cluster that serves no
    /// Ingress.
    forward: Option<Vec<String>>,
    /// The tolerations each scope writes into the pod template of each of its workloads, by
    /// scope (`story:scope-tolerations`); none under the binding's `scope_tolerations: admission`.
    scope_tolerations: BTreeMap<String, Vec<Value>>,
}

/// Where the tolerations of a scope go (`story:scope-tolerations`): the binding's
/// `scope_tolerations`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ScopeTolerations {
    /// Into the pod template of each workload of the scope (the default, `pods`).
    Pods,
    /// Nowhere: the cluster adds them to each pod of the namespace at admission (`admission`).
    Admission,
}

/// The binding's `scope_tolerations`: `pods` when absent; a value other than `pods` and
/// `admission` is an error naming the field.
pub fn scope_tolerations_mode(binding: Option<&Value>) -> Result<ScopeTolerations, String> {
    match binding.and_then(|b| b.get("scope_tolerations")) {
        None => Ok(ScopeTolerations::Pods),
        Some(v) => match v.as_str() {
            Some("pods") => Ok(ScopeTolerations::Pods),
            Some("admission") => Ok(ScopeTolerations::Admission),
            _ => Err("binding.scope_tolerations: pods (the default: a scope's tolerations are written into the pod template of each of its workloads) or admission (the cluster adds them to each pod of the namespace at admission, and none is written)".into()),
        },
    }
}

/// The tolerations of each scope part that gives any, in their pod spec form ([`toleration`]).
fn given_by_scopes(arch: &Value) -> BTreeMap<String, Vec<Value>> {
    entries(arch.get("parts"))
        .into_iter()
        .filter(|(_, p)| block_of(p) == Some("scope"))
        .map(|(pn, p)| {
            let held = crate::arch::pools::tolerations(p);
            (
                pn.to_owned(),
                held.iter().map(toleration).collect::<Vec<_>>(),
            )
        })
        .filter(|(_, held)| !held.is_empty())
        .collect()
}

/// The coverage of a scope's tolerations: written into each pod template of the scope, or, under
/// `scope_tolerations: admission`, mapped by the binding to the cluster's admission.
fn scope_toleration_coverage(step: &mut Step, pn: &str, p: &Value, admission: bool) {
    let n = crate::arch::pools::tolerations(p).len();
    if n == 0 {
        return;
    }
    let object = format!("parts.{pn}.tolerations");
    if admission {
        step.mapped_by_binding(
            &object,
            "",
            "the cluster adds them to each pod of the namespace at admission (binding scope_tolerations: admission): no pod template carries them",
        );
    } else {
        step.mapped(
            &object,
            &format!("tolerations ({n}) of each pod template in namespace {pn}"),
            "the taints of the target's nodes every workload of the scope runs despite: written into the pod template of each workload of the scope, after its own",
        );
    }
}

/// How the target serves Ingress objects: the binding's `target.ingress`
/// (`story:frontend-forward-without-ingress`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ingresses {
    /// Not stated: every Ingress is written with no class.
    Unstated,
    /// `{class: <name>}`: every Ingress carries `ingressClassName: <name>`.
    Class(String),
    /// `none`: the cluster serves no Ingress, and none is written.
    NotServed,
}

/// The binding's `target.ingress`: `none`, `{class: <name>}`, or absent. Another form is an error
/// of the binding file.
pub fn ingresses(binding: Option<&Value>) -> Result<Ingresses, String> {
    let Some(v) = binding.and_then(|b| at(b, &["target", "ingress"])) else {
        return Ok(Ingresses::Unstated);
    };
    if v.as_str() == Some("none") {
        return Ok(Ingresses::NotServed);
    }
    v.as_mapping()
        .filter(|m| m.len() == 1)
        .and_then(|_| str_at(v, &["class"]))
        .filter(|c| !c.is_empty() && !c.contains(char::is_whitespace))
        .map(|c| Ingresses::Class(c.to_owned()))
        .ok_or_else(|| {
            "binding.target.ingress: none (the cluster serves no Ingress), or {class: <name>} (the class every Ingress carries)".into()
        })
}

/// The part a `resources` volume is `in` when it is not `per` one. When that part is a
/// workload, the volume is the workload's one volume, mounted by every instance at its `mount`.
pub fn shared_in(v: &Value) -> Option<&str> {
    let volume = block_of(v) == Some("resources")
        && str_at(v, &["kind"]) == Some("volume")
        && v.get("per").is_none();
    volume.then(|| str_at(v, &["in"])).flatten()
}

/// A volume `in` a workload, with the provenance of its part.
struct Shared<'a> {
    name: &'a str,
    part: &'a Value,
    prov: Vec<(String, String)>,
}

/// The access mode, size and mount of a volume part as a claim writes them; `None` when one is
/// refused.
fn claim_fields<'a>(
    step: &mut Step,
    vp: &str,
    v: &'a Value,
) -> Option<(&'static str, String, &'a str)> {
    let access = match str_at(v, &["access"]) {
        Some("read_write_once") | None => "ReadWriteOnce",
        Some("read_only_many") => "ReadOnlyMany",
        Some("read_write_many") => "ReadWriteMany",
        Some(_) => {
            step.refuse(
                vp,
                "volume_access",
                "known access modes: read_write_once, read_only_many, read_write_many",
            );
            return None;
        }
    };
    let Some(size) = at(v, &["size"]).and_then(text) else {
        step.refuse(vp, "volume_size", "a volume needs a size");
        return None;
    };
    let mount = match str_at(v, &["mount"]) {
        Some(m) if m.starts_with('/') => m,
        Some(_) => {
            step.refuse(vp, "volume_mount_relative", "a mount is an absolute path");
            return None;
        }
        None => {
            step.refuse(vp, "volume_mount_missing", "a volume needs `mount`");
            return None;
        }
    };
    Some((access, size, mount))
}

/// The spec of a claim or claim template: one access mode, the size requested and, when given,
/// the storage class.
fn claim_spec(access: &str, size: &str, class: Option<&str>) -> Value {
    let mut spec = Mapping::new();
    spec.insert(s("accessModes"), list(vec![s(access)]));
    spec.insert(
        s("resources"),
        map([("requests", map([("storage", s(size))]))]),
    );
    if let Some(c) = class {
        spec.insert(s("storageClassName"), s(c));
    }
    Value::Mapping(spec)
}

/// The PersistentVolumeClaim `name` in the namespace `ns`, of the part `part` with its
/// provenance: [`claim_spec`] of the access mode, the size and the storage class.
pub(super) fn claim(
    ns: &str,
    name: &str,
    part: &str,
    prov: &[(String, String)],
    spec: (&str, &str, Option<&str>),
) -> Manifest {
    let (access, size, class) = spec;
    Manifest {
        file: format!("persistentvolumeclaim-{ns}-{name}.yaml"),
        doc: map([
            ("apiVersion", s("v1")),
            ("kind", s("PersistentVolumeClaim")),
            ("metadata", meta(name, Some(ns), part, prov, None)),
            ("spec", claim_spec(access, size, class)),
        ]),
    }
}

#[allow(clippy::too_many_arguments)]
fn workload(
    step: &mut Step,
    out: &mut Vec<Manifest>,
    pn: &str,
    p: &Value,
    ns: &str,
    vols: &[(&str, &Value)],
    shared: &[Shared],
    prov: &[(String, String)],
    pull: &Pull,
    src: &Sources,
    placement: Option<&Value>,
    pool: Option<(&str, crate::arch::pools::Chosen, &str)>,
    addresses: Vec<Value>,
) {
    let binding = src.binding;
    let pp = format!("parts.{pn}");
    let (agent, frontend) = match str_at(p, &["kind"]) {
        Some("service") => (false, false),
        Some("agent") => (true, false),
        Some("frontend") => (false, true),
        Some("process") => {
            step.refuse(
                &pp,
                "process_no_kubernetes_form",
                &format!("process workload {pn} runs on its scope's host as a host user (isolation, run_as, upgrade); Kubernetes runs containers in pods and has no form for a host process"),
            );
            deployer_paths(step, &pp, p);
            host_settings(step, &pp, p);
            return;
        }
        _ => {
            // An ess_system is lowered by `ess::lower`, never here.
            step.refuse(
                &pp,
                "workload_kind",
                "only workloads of kind service, agent and frontend map in this slice",
            );
            return;
        }
    };
    let shape = if frontend {
        "service"
    } else {
        str_at(p, &["shape"]).unwrap_or("service")
    };
    let kind = match shape {
        "service" if vols.is_empty() => "Deployment",
        "service" => "StatefulSet",
        "job" => "Job",
        "schedule" => "CronJob",
        "daemon" if !agent => "DaemonSet",
        _ => {
            step.refuse(
                &format!("{pp}.shape"),
                "shape_unknown",
                "shapes of an agent workload: service, job, schedule; of a service also daemon",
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
    let mut build: Option<Built> = None;
    let mut as_files: Option<files::Served> = None;
    let mut image_need: Option<Need> = None;
    let mut local: Option<Pull> = None;
    let package = str_at(p, &["package", "kind"]);
    let lowering = if frontend {
        src.lowering
    } else {
        files::Lowering::Image
    };
    let (image, runtime_checks, document) = if lowering == files::Lowering::Refused {
        return;
    } else if lowering == files::Lowering::Files {
        let Some(f) = files::served(step, &pp, pn, p, binding, src.files) else {
            return;
        };
        let image = f.image.clone();
        as_files = Some(f);
        (image, None, None)
    } else if agent {
        let Some((image, checks)) = agent_runtime(step, &pp, pn, p, binding) else {
            return;
        };
        let Some(doc) = agent_document(step, &pp, p) else {
            return;
        };
        (image, checks, Some(doc))
    } else if frontend || package == Some("build_context") {
        let Some(b) = built(step, &pp, pn, p, frontend, binding) else {
            return;
        };
        let image = b.image.clone();
        build = Some(b);
        (image, None, None)
    } else if let Some(image) = str_at(p, &["image"]) {
        (image.to_owned(), role_checks(p, binding), None)
    } else if let Some(image) = binding.and_then(|b| str_at(b, &["local_images", pn])) {
        let Some(l) = local_image(step, &pp, pn, image, pull) else {
            return;
        };
        local = Some(l);
        (image.to_owned(), None, None)
    } else if let Some(n) = registry_need(p) {
        let image = n.name.to_owned();
        image_need = Some(n);
        (image, None, None)
    } else {
        step.refuse(
            &format!("{pp}.image"),
            "image_missing",
            "a workload needs an image with its digest, a container_registry need with a digest, a package an image_build provider built, or a local image of the binding (local_images) on a target whose images are local",
        );
        return;
    };
    let image = image.as_str();
    let edge = if src.ingresses == Ingresses::NotServed {
        "the edge's route is its own Service (target.ingress: none)"
    } else {
        "the edge's route is an Ingress"
    };
    if agent {
        step.loss(
            &pp,
            Some(&format!("{kind} {ns}/{pn}")),
            &format!("an agent workload of shape {shape}: the agent-runtime image runs the agent document, delivered by digest; Kubernetes has no agent kind"),
        );
    } else if as_files.is_some() {
        step.loss(
            &pp,
            Some(&format!("{kind} {ns}/{pn}")),
            &format!("lowering files: a frontend: its web bundle's files in ConfigMaps, served by the static-file server the binding names (images.static_server); {edge}"),
        );
    } else if frontend {
        step.loss(
            &pp,
            Some(&format!("{kind} {ns}/{pn}")),
            &format!("lowering image: a frontend: a static server image holding its web bundle, built by the binding's image_build provider; {edge}"),
        );
    } else {
        step.mapped(
            &pp,
            &format!("{kind} {ns}/{pn}"),
            match shape {
                "job" => "a service of shape job: runs to its end",
                "schedule" => "a service of shape schedule: a job started on its calendar",
                "daemon" => "a service of shape daemon: one pod on each node",
                _ if vols.is_empty() => "a service",
                _ => "a service with a volume per instance",
            },
        );
        if kind == "DaemonSet" && p.get("replicas").is_some() {
            step.loss(
                &format!("{pp}.replicas"),
                None,
                "a DaemonSet runs one pod on each node: replicas is not written",
            );
        }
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
    // The host network is a placement need the binding grants per workload
    // (`story:l4-media-endpoints`); admission refuses it ungranted.
    let host_network = str_at(p, &["network"]) == Some("host");
    if host_network {
        let granted = seq(binding.and_then(|b| at(b, &["grants", "host_network"])))
            .iter()
            .any(|g| g.as_str() == Some(pn));
        if !granted {
            step.refuse(
                &format!("{pp}.network"),
                "host_network_ungranted",
                &format!("{pn} needs its node's network (network: host), a placement need the binding grants per workload, and the binding does not grant it (grants.host_network)"),
            );
            return;
        }
        step.loss(
            &format!("{pp}.network"),
            Some(HOST_NETWORK),
            "the need network: host, granted by the binding (grants.host_network): the pod runs on its node's network and its ports are the node's, so no two instances that serve a port share a node; dnsPolicy ClusterFirstWithHostNet keeps the cluster's names; the network rules of most network plugins do not select a pod on the host network",
        );
    }

    let mut container = Mapping::new();
    container.insert(s("name"), s(pn));
    let (image, image_digest) = match &image_need {
        Some(n) => {
            let Some(x) = need_image(step, &pp, pn, n, pull) else {
                return;
            };
            x
        }
        None => container_image(step, &pp, pn, image, local.as_ref().unwrap_or(pull)),
    };
    container.insert(s("image"), s(&image));
    if let Some(policy) = local.as_ref().unwrap_or(pull).policy {
        container.insert(s("imagePullPolicy"), s(policy));
    }
    if local.is_some() {
        local_pull(step, pn, &format!("{kind} {ns}/{pn} containers[0]"), pull);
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
        container.insert(s("args"), list(args.iter().map(|a| s(a)).collect()));
    }

    for (i, x) in seq(p.get("ports")).iter().enumerate() {
        if let Some(k) = crate::arch::socket(x) {
            let path = str_at(x, &[k]).unwrap_or("");
            step.refuse(
                &format!("{pp}.ports[{i}]"),
                "socket_no_kubernetes_form",
                &format!("a {k} port ({path}) is reached through its host's file system; a pod's containers share no file system with a client in another pod, and a Service carries TCP, UDP and SCTP only"),
            );
        }
    }
    contract_in_ports(step, &pp, pn, ns, p);
    let Some(sv) = served(p) else {
        step.refuse(
            &format!("{pp}.ports"),
            "port_form",
            "a port is a number, `{port, bind}` with bind loopback or all, `{tcp, bind?}`, `{udp}`, `{tcp_udp}`, `{udp_range}`, `{unix}` or `{fifo}`",
        );
        return;
    };
    let (ports, loopback) = (&sv.all, &sv.lo);
    let lo_note = if loopback.is_empty() {
        ""
    } else {
        "; a port bound to loopback gets no containerPort and no Service"
    };
    let published: Vec<String> = serving(p)
        .into_iter()
        .filter(|x| x.get("published").is_some())
        .filter_map(|x| Some((tcp(x)?, callers_number(x)?)))
        .map(|(t, q)| format!("; port {t} published on {q}: Service port {q}, targetPort {t}"))
        .collect();
    // Ports below HTTP (`story:l4-media-endpoints`): UDP, and one port on TCP and UDP.
    let udp_notes: Vec<String> = serving(p)
        .into_iter()
        .filter_map(|x| {
            let u = crate::arch::udp_port(x)?;
            Some(if x.get("tcp_udp").is_some() {
                format!("; port {u} on TCP and UDP (tcp_udp): a containerPort and a Service port of each protocol")
            } else {
                format!("; UDP port {u}: a containerPort and a Service port of protocol UDP")
            })
        })
        .collect();
    let lo_note = format!("{lo_note}{}{}", published.concat(), udp_notes.concat());
    let lo_note = lo_note.as_str();
    let headless = format!("{pn}{HEADLESS}");
    // Each range of UDP ports: one containerPort per number, and no Service port, with loss.
    for (i, x) in seq(p.get("ports")).iter().enumerate() {
        if let Some((a, b)) = crate::arch::udp_range(x) {
            step.loss(
                &format!("{pp}.ports[{i}]"),
                Some(&format!("containerPort {a}-{b} (UDP)")),
                &format!("UDP ports {a}-{b}: a containerPort of protocol UDP each; a Service cannot carry a range, so no Service port: callers reach the pods at their own address (on the host network, the node's)"),
            );
        }
    }
    let mut container_ports: Vec<Value> = ports
        .iter()
        .map(|x| map([("containerPort", n(*x))]))
        .collect();
    let udp_numbers = sv
        .udp
        .iter()
        .copied()
        .chain(sv.ranges.iter().flat_map(|(a, b)| *a..=*b));
    container_ports
        .extend(udp_numbers.map(|x| map([("containerPort", n(x)), ("protocol", s("UDP"))])));
    if !container_ports.is_empty() {
        container.insert(s("ports"), list(container_ports));
    }
    if !sv.service() && sv.ranges.is_empty() && kind == "StatefulSet" {
        step.mapped(
            &format!("{pp}.ports"),
            &format!("Service {headless}"),
            &format!("no port served on every address: no containerPort, no ClusterIP Service; the governing Service {headless} of the StatefulSet has no port{lo_note}"),
        );
    } else if !sv.service() && !sv.ranges.is_empty() {
        step.mapped(
            &format!("{pp}.ports"),
            "containerPort",
            &format!("no port a Service carries: the containerPorts of its UDP ranges, no Service{lo_note}"),
        );
    } else if !sv.service() {
        step.mapped(
            &format!("{pp}.ports"),
            "",
            &format!("no port served on every address: no containerPort, no Service{lo_note}"),
        );
    } else {
        if kind == "StatefulSet" {
            step.mapped(
                &format!("{pp}.ports"),
                &format!("containerPort, Service {pn} and Service {headless}"),
                &format!("Service {pn} (ClusterIP) carries the ingress; Service {headless} (clusterIP: None) is the governing Service of the StatefulSet{lo_note}"),
            );
        } else if matches!(shape, "service" | "daemon") {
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

    resources(step, &pp, p, binding, &mut container);
    probes(
        step,
        &pp,
        p,
        ports,
        loopback,
        runtime_checks,
        &mut container,
    );

    let mut mounts = Vec::new();
    let mut claims = Vec::new();
    for (vn, v) in vols {
        let vp = format!("parts.{vn}");
        let Some((access, size, mount)) = claim_fields(step, &vp, v) else {
            continue;
        };
        mounts.push(map([("name", s(vn)), ("mountPath", s(mount))]));
        // A claim template cannot change in place: it is written from the volume alone, with no
        // provenance, so a change outside the volume leaves it byte-equal.
        claims.push(map([
            ("metadata", meta(vn, None, vn, &[], None)),
            ("spec", claim_spec(access, &size, None)),
        ]));
        step.mapped(
            &vp,
            &format!("volumeClaimTemplates.{vn}"),
            "a claim per instance, mounted at the volume's mount",
        );
    }
    let mut pod_volumes = Vec::new();
    // A volume `in` the workload: one PersistentVolumeClaim every pod mounts. Read-write once
    // binds it to one node, so more than one pod of the workload is refused.
    let replicas_n = at(p, &["replicas"]).and_then(Value::as_u64).unwrap_or(1);
    for v in shared {
        let vn = v.name;
        let vp = format!("parts.{vn}");
        let Some((access, size, mount)) = claim_fields(step, &vp, v.part) else {
            continue;
        };
        if access == "ReadWriteOnce" && (replicas_n > 1 || kind == "DaemonSet") {
            let pods = if kind == "DaemonSet" {
                "a DaemonSet, one pod on each node".to_owned()
            } else {
                format!("{replicas_n} replicas")
            };
            step.refuse(
                &vp,
                "volume_shared_read_write_once",
                &format!("volume {vn} is read_write_once, one node mounts it, and the workload {pn} that shares it runs {pods}: declare read_write_many, one replica, or a volume per instance"),
            );
            continue;
        }
        mounts.push(map([("name", s(vn)), ("mountPath", s(mount))]));
        pod_volumes.push(map([
            ("name", s(vn)),
            ("persistentVolumeClaim", map([("claimName", s(vn))])),
        ]));
        out.push(claim(ns, vn, vn, &v.prov, (access, &size, None)));
        step.mapped(
            &vp,
            &format!("PersistentVolumeClaim {ns}/{vn}"),
            &format!("one claim of the workload {pn}, shared by every pod of it, mounted at the volume's mount"),
        );
    }
    // Host directories (the check refused any other form): a hostPath volume each, with loss.
    for (i, x) in seq(p.get("volumes")).iter().enumerate() {
        let host = str_at(x, &["host_path"]).unwrap_or("");
        let at_path = match str_at(x, &["mount"]) {
            Some("same") | None => host,
            Some(m) => m,
        };
        let ro = str_at(x, &["mode"]) == Some("ro");
        let name = format!("host-path-{i}");
        let mut mount = Mapping::new();
        mount.insert(s("name"), s(&name));
        mount.insert(s("mountPath"), s(at_path));
        if ro {
            mount.insert(s("readOnly"), Value::Bool(true));
        }
        mounts.push(Value::Mapping(mount));
        pod_volumes.push(map([
            ("name", s(&name)),
            (
                "hostPath",
                map([("path", s(host)), ("type", s("Directory"))]),
            ),
        ]));
        step.loss(
            &format!("{pp}.volumes[{i}]"),
            Some(&format!("volumes.{name} (hostPath)")),
            &format!("node-local data: the directory {host} of whichever node the pod lands on, mounted at {at_path} {}; another node holds other data or none", if ro { "read-only" } else { "read-write" }),
        );
    }
    // The files of a frontend lowered as files: its ConfigMaps, one projected volume over them,
    // mounted read-only at the root the static-file server serves.
    if let Some(f) = &as_files {
        mounts.push(map([
            ("name", s(files::VOLUME)),
            ("mountPath", s(&f.root)),
            ("readOnly", Value::Bool(true)),
        ]));
        pod_volumes.push(f.volume.clone());
        // On a cluster that serves no Ingress, the server forwards each forward itself.
        let mut args = f.args.clone();
        if let Some(t) = &src.forward {
            let port = at(p, &["route", "port"])
                .and_then(Value::as_u64)
                .map(|x| x.to_string())
                .unwrap_or_default();
            for fw in seq(p.get("forward")) {
                args.get_or_insert_with(Vec::new)
                    .extend(files::forward_words(t, fw, &port, &f.root));
            }
        }
        if let Some(args) = &args {
            container.insert(s("args"), list(args.iter().map(|a| s(a)).collect()));
        }
        let mut cm_prov = prov.to_vec();
        cm_prov.push(("cloudspec/package-digest".into(), f.digest.clone()));
        for (name, data) in &f.configmaps {
            out.push(Manifest {
                file: format!("configmap-{ns}-{name}.yaml"),
                doc: map([
                    ("apiVersion", s("v1")),
                    ("kind", s("ConfigMap")),
                    ("metadata", meta(name, Some(ns), pn, &cm_prov, None)),
                    ("immutable", Value::Bool(true)),
                    ("binaryData", Value::Mapping(data.clone())),
                ]),
            });
        }
    }
    // The agent document: a ConfigMap of the document by digest, mounted read-only, its path and
    // digest in the environment of the runtime.
    let mut agent_digest = None;
    let mut env = Vec::new();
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
        env.push(map([
            ("name", s(AGENT_DOCUMENT_VAR)),
            ("value", s(&format!("{AGENT_DIR}/{AGENT_FILE}"))),
        ]));
        env.push(map([("name", s(AGENT_DIGEST_VAR)), ("value", s(d))]));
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
    env.extend(addresses);
    if !environment(step, &pp, pn, p, ns, &mut env) {
        return;
    }
    if !env.is_empty() {
        container.insert(s("env"), list(env));
    }
    secret_files(step, &pp, p, ns, &mut mounts, &mut pod_volumes);
    scratch(step, &pp, p, &mut mounts, &mut pod_volumes);
    if !mounts.is_empty() {
        container.insert(s("volumeMounts"), list(mounts));
    }

    // A Secret the part also mounts as a file (`secret_files`) is that file alone: as `envFrom`
    // every key of it would reach the process as an environment variable too.
    let files = crate::config::secret_files(p);
    let declared = seq(p.get("secrets"));
    let mut secrets: Vec<String> = Vec::new();
    for (i, x) in declared
        .iter()
        .enumerate()
        .filter_map(|(i, x)| Some((i, text(x)?)))
    {
        match files.iter().find(|(_, f)| f.secret == x) {
            Some((j, _)) => step.mapped(
                &format!("{pp}.secrets[{i}]"),
                &format!("volumes.secret-file-{j} (secret)"),
                &format!(
                    "Secret {x} is mounted as a file (secret_files[{j}]); no envFrom, so its keys do not reach the process as environment variables"
                ),
            ),
            None => secrets.push(x),
        }
    }
    if declared.is_empty() {
        step.mapped(
            &format!("{pp}.secrets"),
            "",
            "none declared; no secret reference written",
        );
    } else if !secrets.is_empty() {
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
    // The cluster API token: mounted only for a declared need on `cluster_api`.
    let cluster_api = seq(p.get("needs"))
        .iter()
        .position(|x| str_at(x, &["contract"]) == Some(CLUSTER_API));
    match cluster_api {
        Some(i) => step.mapped(
            &format!("{pp}.needs[{i}]"),
            "automountServiceAccountToken: true",
            "cluster API token mounted for the declared cluster_api need",
        ),
        None => step.mapped(
            &format!("{pp}.needs"),
            "automountServiceAccountToken: false",
            "cluster API token not mounted: the part declares no cluster_api need",
        ),
    }
    let mut template_prov = prov.to_vec();
    if let Some(d) = image_digest {
        template_prov.push(("cloudspec/image-digest".into(), d));
    }
    if let Some(d) = agent_digest {
        template_prov.push((AGENT_DIGEST_KEY.into(), d));
    }
    if let Some(b) = &build {
        template_prov.push(("cloudspec/package-kind".into(), b.kind.clone()));
        template_prov.push(("cloudspec/package-digest".into(), b.digest.clone()));
        if let Some(a) = &b.archive {
            template_prov.push(("cloudspec/package-archive".into(), a.clone()));
        }
        template_prov.push(("cloudspec/image-build-provider".into(), b.provider.clone()));
    }
    if let Some(f) = &as_files {
        template_prov.push(("cloudspec/package-kind".into(), f.kind.clone()));
        template_prov.push(("cloudspec/package-digest".into(), f.digest.clone()));
        template_prov.push(("cloudspec/package-archive".into(), f.archive.clone()));
    }

    let selector = map([("app.kubernetes.io/name", s(pn))]);
    let mut pod = Mapping::new();
    pod.insert(
        s("automountServiceAccountToken"),
        Value::Bool(cluster_api.is_some()),
    );
    if matches!(kind, "Job" | "CronJob") {
        pod.insert(s("restartPolicy"), s("Never"));
    }
    pod.insert(s("containers"), list(vec![Value::Mapping(container)]));
    if host_network {
        pod.insert(s("hostNetwork"), Value::Bool(true));
        pod.insert(s("dnsPolicy"), s("ClusterFirstWithHostNet"));
    }
    place(&mut pod, placement, pool);
    node_place(step, &mut pod, &pp, p, placement, pool);
    spread(step, &mut pod, &pp, p, &selector);
    tolerate(step, &mut pod, &pp, p, src.scope_tolerations.get(ns));
    if !pod_volumes.is_empty() {
        pod.insert(s("volumes"), list(pod_volumes));
    }
    let classes = apart(step, &mut pod, &pp, p);
    let template = map([
        (
            "metadata",
            labelled(
                meta("", None, pn, &template_prov, egress.as_deref()),
                &classes,
            ),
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
        "DaemonSet" => {
            spec.insert(s("selector"), map([("matchLabels", selector.clone())]));
            spec.insert(s("template"), template);
        }
        _ => {
            spec.insert(s("replicas"), replicas);
            if kind == "StatefulSet" {
                spec.insert(s("serviceName"), s(&headless));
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
    if sv.service() && !matches!(kind, "Job" | "CronJob") {
        out.push(Manifest {
            file: format!("service-{ns}-{pn}.yaml"),
            doc: map([
                ("apiVersion", s("v1")),
                ("kind", s("Service")),
                ("metadata", meta(pn, Some(ns), pn, prov, None)),
                (
                    "spec",
                    map([
                        ("selector", selector.clone()),
                        ("ports", list(service_ports(p, ports, &sv.udp))),
                    ]),
                ),
            ]),
        });
    }
    if kind == "StatefulSet" {
        let mut spec = Mapping::new();
        spec.insert(s("clusterIP"), s("None"));
        spec.insert(s("selector"), selector);
        if sv.service() {
            spec.insert(s("ports"), list(service_ports(p, ports, &sv.udp)));
        }
        out.push(Manifest {
            file: format!("service-{ns}-{headless}.yaml"),
            doc: map([
                ("apiVersion", s("v1")),
                ("kind", s("Service")),
                ("metadata", meta(&headless, Some(ns), pn, prov, None)),
                ("spec", Value::Mapping(spec)),
            ]),
        });
        let ingress = if !sv.service() {
            "it serves no port on every address, so no ClusterIP Service is written".to_owned()
        } else {
            format!("Service {ns}/{pn} (ClusterIP) carries its ingress")
        };
        step.mapped(
            &pp,
            &format!("Service {ns}/{headless}"),
            &format!("the governing Service of StatefulSet {ns}/{pn} (serviceName): headless (clusterIP: None), the pods' stable names <pod>.{headless}.{ns}.svc; {ingress}"),
        );
    }
}

/// The claims of a workload as `resources.requests` of its container and its `limits` as
/// `resources.limits`, each ceiling it leaves out the claim, with the devices it asks of its node.
fn resources(
    step: &mut Step,
    pp: &str,
    p: &Value,
    binding: Option<&Value>,
    container: &mut Mapping,
) {
    // Claims are the request; `limits` the ceiling, each one it leaves out the claim.
    let (mut req, mut lim) = (Mapping::new(), Mapping::new());
    for (k, unit, key) in [("cpu_millis", "m", "cpu"), ("memory_mib", "Mi", "memory")] {
        let claim = at(p, &["claims", k]).and_then(Value::as_u64);
        if let Some(c) = claim {
            req.insert(s(key), s(&format!("{c}{unit}")));
        }
        if let Some(l) = at(p, &["limits", k]).and_then(Value::as_u64).or(claim) {
            lim.insert(s(key), s(&format!("{l}{unit}")));
        }
    }
    devices(step, pp, p, binding, &mut lim);
    let mut res = Mapping::new();
    if !req.is_empty() {
        res.insert(s("requests"), Value::Mapping(req));
    }
    if !lim.is_empty() {
        res.insert(s("limits"), Value::Mapping(lim));
    }
    if !res.is_empty() {
        container.insert(s("resources"), Value::Mapping(res));
    }
    if p.get("limits").is_some() {
        step.mapped(&format!("{pp}.claims"), "resources.requests", "");
        step.mapped(
            &format!("{pp}.limits"),
            "resources.limits",
            "cpu_millis and memory_mib; a ceiling left out is the claim",
        );
        if at(p, &["limits", "open_files"]).is_some() {
            step.loss(
                &format!("{pp}.limits.open_files"),
                None,
                "a container has no ceiling on its open files in a pod spec; the node's container runtime sets it",
            );
        }
    } else {
        step.mapped(
            &format!("{pp}.claims"),
            "resources.requests and resources.limits",
            "",
        );
    }
}

/// The roles a workload's role checks name (`checks.<name>: {kind: role, role, step}`).
pub fn check_roles(p: &Value) -> BTreeSet<&str> {
    entries(p.get("checks"))
        .into_iter()
        .filter(|(_, c)| str_at(c, &["kind"]) == Some("role"))
        .filter_map(|(_, c)| str_at(c, &["role"]))
        .collect()
}

/// The checks the binding gives the one role a service workload's role checks name
/// (`roles.<role>.checks`, by step), as a model server's `ready`; `None` when its checks name no
/// role or more than one. A service with no role check is unchanged.
fn role_checks<'a>(p: &Value, binding: Option<&'a Value>) -> Option<&'a Value> {
    let roles = check_roles(p);
    let [role] = roles.iter().collect::<Vec<_>>()[..] else {
        return None;
    };
    binding.and_then(|b| at(b, &["roles", role, "checks"]))
}

/// The `checks` of a workload as the probes of its container: an exec check runs in it, any other
/// probes a port it serves on every address (`ports`; one on `loopback` alone is not probed); a
/// role check is the check the runtime bound to the role declares for its step (`runtime_checks`).
fn probes(
    step: &mut Step,
    pp: &str,
    p: &Value,
    ports: &[u64],
    loopback: &[u64],
    runtime_checks: Option<&Value>,
    container: &mut Mapping,
) {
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
        let any: Vec<u64> = ports.iter().chain(loopback.iter()).copied().collect();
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
        if str_at(c, &["kind"]) == Some("tcp") {
            container.insert(s(probe), map([("tcpSocket", map([("port", n(port))]))]));
            step.mapped(&obj, probe, &format!("{via}tcpSocket: a TCP connect"));
            continue;
        }
        let path = at(c, &["path"]).cloned().unwrap_or(s("/"));
        container.insert(
            s(probe),
            map([("httpGet", map([("path", path), ("port", n(port))]))]),
        );
        step.mapped(&obj, probe, via.trim_end_matches("; "));
    }
}

/// The suffix of the headless governing Service of a StatefulSet (`serviceName`).
const HEADLESS: &str = "-headless";

/// What the pod spec of a workload granted the host network holds.
const HOST_NETWORK: &str = "hostNetwork: true, dnsPolicy: ClusterFirstWithHostNet";

/// A dedicated endpoint (`story:l4-media-endpoints`): a Service of type LoadBalancer named after
/// the endpoint, in the namespace of the one workload its links reach, selecting that workload's
/// pods, on the ports the links name by `to_port` (every served port when a link names none),
/// each with its protocols; a range has no Service port (loss). The Service as coverage names it,
/// or `None` when refused (`dedicated_endpoint_unmapped`).
#[allow(clippy::too_many_arguments)]
fn load_balancer(
    step: &mut Step,
    out: &mut Vec<Manifest>,
    parts: &[(&str, &Value)],
    links: &[Value],
    pn: &str,
    p: &Value,
    prov: &[(String, String)],
) -> Option<String> {
    let pp = format!("parts.{pn}");
    let reach: Vec<&Value> = links
        .iter()
        .filter(|l| str_at(l, &["from"]) == Some(pn))
        .collect();
    let mut targets: Vec<&str> = reach.iter().filter_map(|l| str_at(l, &["to"])).collect();
    targets.sort_unstable();
    targets.dedup();
    let workload = |t: &str| {
        parts
            .iter()
            .find(|(n, _)| *n == t)
            .map(|(_, x)| *x)
            .filter(|x| {
                block_of(x) == Some("workloads")
                    && str_at(x, &["kind"]) != Some("process")
                    && x.get("external").and_then(Value::as_bool) != Some(true)
            })
    };
    let (target, tp) = match targets.as_slice() {
        [t] if workload(t).is_some() => (*t, workload(t)?),
        _ => {
            step.refuse(
                &pp,
                "dedicated_endpoint_unmapped",
                &format!("a dedicated endpoint is a LoadBalancer Service before the one workload its links reach; {pn} reaches {}", if targets.is_empty() { "nothing".to_owned() } else { targets.join(", ") }),
            );
            return None;
        }
    };
    let ns = str_at(tp, &["in"]).unwrap_or("");
    let entries = serving(tp);
    let mut chosen: Vec<&Value> = Vec::new();
    for l in &reach {
        let picked: Vec<&Value> = match l.get("to_port") {
            None => entries.clone(),
            Some(Value::String(name)) => entries
                .iter()
                .copied()
                .filter(|x| str_at(x, &["name"]) == Some(name.as_str()))
                .collect(),
            Some(v) => {
                let num = v.as_u64();
                entries
                    .iter()
                    .copied()
                    .filter(|x| {
                        num.is_some_and(|q| {
                            crate::arch::published_port(x) == Some(q)
                                || crate::arch::udp_port(x) == Some(q)
                                || crate::arch::udp_range(x)
                                    .is_some_and(|(a, b)| (a..=b).contains(&q))
                        })
                    })
                    .collect()
            }
        };
        for x in picked {
            if !chosen.iter().any(|c| std::ptr::eq(*c, x)) {
                chosen.push(x);
            }
        }
    }
    let tcps: Vec<u64> = chosen
        .iter()
        .filter(|x| str_at(x, &["bind"]) != Some("loopback"))
        .filter_map(|x| tcp(x).or(x.as_u64()))
        .collect();
    let udps: Vec<u64> = chosen
        .iter()
        .filter_map(|x| crate::arch::udp_port(x))
        .collect();
    let ranges: Vec<String> = chosen
        .iter()
        .filter_map(|x| crate::arch::udp_range(x))
        .map(|(a, b)| format!("{a}-{b}"))
        .collect();
    if tcps.is_empty() && udps.is_empty() {
        step.refuse(
            &pp,
            "dedicated_endpoint_unmapped",
            &format!("a dedicated endpoint is a LoadBalancer Service, and the ports of {target} its links reach hold none a Service carries (a range of UDP ports has no Service port)"),
        );
        return None;
    }
    let to = format!("Service {ns}/{pn} (LoadBalancer)");
    out.push(Manifest {
        file: format!("service-{ns}-{pn}.yaml"),
        doc: map([
            ("apiVersion", s("v1")),
            ("kind", s("Service")),
            ("metadata", meta(pn, Some(ns), pn, prov, None)),
            (
                "spec",
                map([
                    ("type", s("LoadBalancer")),
                    ("selector", map([("app.kubernetes.io/name", s(target))])),
                    ("ports", list(service_ports(tp, &tcps, &udps))),
                ]),
            ),
        ]),
    });
    let layer = str_at(p, &["layer"]).unwrap_or("l7");
    let mixed = if !tcps.is_empty() && !udps.is_empty() {
        "; TCP and UDP on one load balancer (mixed protocols, Kubernetes 1.26 or later)"
    } else {
        ""
    };
    let note = format!(
        "a load balancer of its own (dedicated, layer {layer}) before the pods of {target}{mixed}"
    );
    if ranges.is_empty() {
        step.mapped(&pp, &to, &note);
    } else {
        step.loss(
            &pp,
            Some(&to),
            &format!("{note}; a Service cannot carry a range: UDP ports {} have no port of the load balancer", ranges.join(", ")),
        );
    }
    Some(to)
}

/// Where an agent workload's document is mounted, the name of its pod volume and the annotation
/// that carries its digest.
const AGENT_DIR: &str = "/etc/cloudspec/agent";
const AGENT_FILE: &str = "agent.yaml";
const AGENT_VOLUME: &str = "cloudspec-agent";
const AGENT_DIGEST_KEY: &str = "cloudspec/agent-digest";
/// The annotation that names the node_address endpoints before a workload, which have no object
/// of their own (`story:node-address-endpoint`); `translate kubernetes` reads them back from it.
pub const NODE_ADDRESS_KEY: &str = "cloudspec/node-address";
/// The variables that give an agent's runtime its document's path and digest.
const AGENT_DOCUMENT_VAR: &str = "CLOUDSPEC_AGENT_DOCUMENT";
const AGENT_DIGEST_VAR: &str = "CLOUDSPEC_AGENT_DIGEST";
/// A ConfigMap holds at most 1 MiB; this leaves room for its metadata.
const AGENT_DOCUMENT_MAX: usize = 1_000_000;

/// The declared `environment` of a service or an agent after the variables the generator writes
/// itself (`story:workload-config-env-args`): a text as `value`, a secret as
/// `valueFrom.secretKeyRef` by name and key (default the variable name), never a value; each
/// secret listed as one the cluster must hold before the roll. A variable the generator writes
/// itself is refused (`environment_reserved`); false then, and nothing is written.
fn environment(
    step: &mut Step,
    pp: &str,
    pn: &str,
    p: &Value,
    ns: &str,
    env: &mut Vec<Value>,
) -> bool {
    let vars = crate::config::variables(p);
    let written: Vec<String> = env
        .iter()
        .filter_map(|e| str_at(e, &["name"]).map(String::from))
        .collect();
    let reserved: Vec<&str> = vars
        .iter()
        .map(|(k, _)| *k)
        .filter(|k| written.iter().any(|w| w == k))
        .collect();
    for k in &reserved {
        step.refuse(
            &format!("{pp}.environment.{k}"),
            "environment_reserved",
            &format!("{k} is a variable the generator writes for {pn} itself (the agent document's path or digest, or the address a linked out port reaches, <PORT>_ADDRESS); a declared value would replace it"),
        );
    }
    if !reserved.is_empty() {
        return false;
    }
    let mut texts = 0;
    for (k, v) in vars {
        match v {
            Some(crate::config::Var::Text(t)) => {
                texts += 1;
                env.push(map([("name", s(k)), ("value", s(&t))]));
            }
            Some(crate::config::Var::Secret { secret, key }) => {
                env.push(map([
                    ("name", s(k)),
                    (
                        "valueFrom",
                        map([("secretKeyRef", map([("name", s(secret)), ("key", s(key))]))]),
                    ),
                ]));
                step.mapped(
                    &format!("{pp}.environment.{k}"),
                    &format!("env[{k}].valueFrom.secretKeyRef"),
                    &format!(
                        "by name, never a value; {}",
                        crate::config::required(ns, secret, Some(key))
                    ),
                );
            }
            None => {}
        }
    }
    if texts > 0 {
        step.mapped(
            &format!("{pp}.environment"),
            "env",
            &format!("each text variable as env[].value, in document order ({texts})"),
        );
    }
    true
}

/// The `secret_files` of a service or an agent (`story:workload-config-env-args`): a `secret`
/// volume each, mounted read-only at its path; the whole Secret as a directory, or with `key`
/// that one key (`items`) as the file at the path (`subPath`). Each listed as a Secret the
/// cluster must hold before the roll.
fn secret_files(
    step: &mut Step,
    pp: &str,
    p: &Value,
    ns: &str,
    mounts: &mut Vec<Value>,
    volumes: &mut Vec<Value>,
) {
    for (i, f) in crate::config::secret_files(p) {
        let name = format!("secret-file-{i}");
        let mut mount = Mapping::new();
        mount.insert(s("name"), s(&name));
        mount.insert(s("mountPath"), s(f.path));
        let mut secret = Mapping::new();
        secret.insert(s("secretName"), s(f.secret));
        let what = match f.key {
            Some(k) => {
                mount.insert(s("subPath"), s(k));
                secret.insert(s("items"), list(vec![map([("key", s(k)), ("path", s(k))])]));
                format!("key {k} as the file {}", f.path)
            }
            None => format!("every key as a file of the directory {}", f.path),
        };
        mount.insert(s("readOnly"), Value::Bool(true));
        mounts.push(Value::Mapping(mount));
        volumes.push(map([
            ("name", s(&name)),
            ("secret", Value::Mapping(secret)),
        ]));
        step.mapped(
            &format!("{pp}.secret_files[{i}]"),
            &format!("volumes.{name} (secret)"),
            &format!(
                "mounted read-only, {what}; by name, never a value; {}",
                crate::config::required(ns, f.secret, f.key)
            ),
        );
    }
}

/// The `scratch` of a service, an agent or a frontend (`story:workload-scratch-directories`): an
/// `emptyDir` volume each, mounted read-write at its path; `size` as `sizeLimit`, memory as
/// `medium: Memory`.
fn scratch(
    step: &mut Step,
    pp: &str,
    p: &Value,
    mounts: &mut Vec<Value>,
    volumes: &mut Vec<Value>,
) {
    for (i, d) in crate::config::scratch(p) {
        let name = format!("scratch-{i}");
        mounts.push(map([("name", s(&name)), ("mountPath", s(d.path))]));
        let mut dir = Mapping::new();
        if d.memory {
            dir.insert(s("medium"), s("Memory"));
        }
        if let Some(z) = d.size {
            dir.insert(s("sizeLimit"), s(z));
        }
        volumes.push(map([("name", s(&name)), ("emptyDir", Value::Mapping(dir))]));
        let medium = if d.memory {
            "in memory (tmpfs), counted against the container's memory limit"
        } else {
            "on the node's disk"
        };
        let size = match d.size {
            Some(z) => format!("; at most {z}, the pod is evicted beyond it"),
            None => String::new(),
        };
        step.mapped(
            &format!("{pp}.scratch[{i}]"),
            &format!("volumes.{name} (emptyDir)"),
            &format!(
                "mounted read-write at {}, {medium}; empty when the pod starts and removed with it, no claim{size}",
                d.path
            ),
        );
    }
}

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

/// The image of a workload's package (`web_bundle` of a frontend, `build_context` of a service)
/// as the binding's `image_build` provider built it.
struct Built {
    image: String,
    provider: String,
    kind: String,
    digest: String,
    archive: Option<String>,
}

/// The image an `image_build` provider built from a workload's package: the binding names the
/// provider (`image_build.provider`) and the built image by digest (`image_build.images.<part>`).
/// Without either the workload is refused (`image_build_unprovided`, naming it); cloudspec runs
/// no build. `None` after a refusal.
fn built(
    step: &mut Step,
    pp: &str,
    pn: &str,
    p: &Value,
    frontend: bool,
    binding: Option<&Value>,
) -> Option<Built> {
    let obj = format!("{pp}.package");
    let kind = str_at(p, &["package", "kind"]).unwrap_or("");
    let want = if frontend {
        "web_bundle"
    } else {
        "build_context"
    };
    if kind != want {
        step.refuse(
            &obj,
            "package_kind",
            &format!(
                "a {} workload's package is of kind {want}",
                if frontend { "frontend" } else { "service" }
            ),
        );
        return None;
    }
    let field = if frontend { "digest" } else { "archive" };
    let Some(digest) = str_at(p, &["package", field]).filter(|d| d.starts_with("sha256:")) else {
        step.refuse(
            &format!("{obj}.{field}"),
            "package_digest_missing",
            &format!("workload {pn}: its {kind} package names no sha256 {field}"),
        );
        return None;
    };
    let build_kind = if frontend {
        Some("static")
    } else {
        str_at(p, &["package", "build"])
    };
    let provider = binding.and_then(|b| str_at(b, &["image_build", "provider"]));
    let image = binding.and_then(|b| str_at(b, &["image_build", "images", pn]));
    let (Some(provider), Some(image)) = (provider, image) else {
        step.refuse(
            &obj,
            "image_build_unprovided",
            &format!("workload {pn}: its {kind} package ({digest}) is served from an image an image_build provider builds, and the binding names no provider (image_build.provider) or no built image for {pn} (image_build.images.{pn}); cloudspec runs no build"),
        );
        return None;
    };
    if split_image(image)
        .2
        .is_none_or(|d| !d.starts_with("sha256:"))
    {
        step.refuse(
            &obj,
            "image_build_unprovided",
            &format!("workload {pn}: the built image the binding names (image_build.images.{pn}) has no sha256 digest"),
        );
        return None;
    }
    step.mapped(
        &obj,
        "containers[0].image",
        &format!(
            "the {kind} package by digest {digest}: the image the image_build provider {provider} built from it (build kind {}), named by the binding; no build runs",
            build_kind.unwrap_or("not declared")
        ),
    );
    Some(Built {
        image: image.to_owned(),
        provider: provider.to_owned(),
        kind: kind.to_owned(),
        digest: digest.to_owned(),
        archive: str_at(p, &["package", "archive"])
            .filter(|_| frontend)
            .map(Into::into),
    })
}

/// A workload's image as a need on `container_registry`: `{contract: container_registry, image:
/// <name>, digest, tag?}` in `needs`.
struct Need {
    object: String,
    name: String,
    digest: Option<String>,
    tag: Option<String>,
}

fn registry_need(p: &Value) -> Option<Need> {
    seq(p.get("needs")).iter().enumerate().find_map(|(i, x)| {
        (str_at(x, &["contract"]) == Some(REGISTRY)).then(|| Need {
            object: format!("needs[{i}]"),
            name: str_at(x, &["image"]).unwrap_or("").to_owned(),
            digest: str_at(x, &["digest"])
                .filter(|d| d.starts_with("sha256:"))
                .map(Into::into),
            tag: at(x, &["tag"]).and_then(text),
        })
    })
}

/// The contract a workload's image is a need on.
const REGISTRY: &str = "container_registry";

/// The contract of a workload that calls the cluster's API: its pod mounts the service account
/// token.
const CLUSTER_API: &str = "cluster_api";

/// The image of a registry need: on a local target (`target.images: local` or `--image-pull
/// never`) the local form `name:tag` (the tag from `--image-tag`, else the need's), else
/// `<registry>/<name>@<digest>` through the registry the target declares (`target.registry`);
/// with neither the workload is refused (`registry_unbound`, naming it and the need). `None`
/// after a refusal.
fn need_image(
    step: &mut Step,
    pp: &str,
    pn: &str,
    n: &Need,
    pull: &Pull,
) -> Option<(String, Option<String>)> {
    let obj = format!("{pp}.{}", n.object);
    let to = "containers[0].image";
    let Some(d) = n.digest.as_deref().filter(|_| !n.name.is_empty()) else {
        step.refuse(
            &obj,
            "image_missing",
            &format!("workload {pn}: its {REGISTRY} need names no image or no sha256 digest"),
        );
        return None;
    };
    if pull.policy == Some("Never") {
        let tag = pull
            .tags
            .get(pn)
            .map(|t| (t.as_str(), "--image-tag"))
            .or(n.tag.as_deref().map(|t| (t, "the need's tag")));
        return Some(match tag {
            Some((t, from)) => {
                step.mapped(
                    &obj,
                    to,
                    &format!("local images: name:tag, the tag from {from}; the digest kept in cloudspec/image-digest; no registry"),
                );
                (format!("{}:{t}", n.name), Some(d.to_owned()))
            }
            None => {
                step.loss(
                    &obj,
                    Some(to),
                    "local image without tag: a never-pushed image resolves by name:tag only",
                );
                (format!("{}@{d}", n.name), None)
            }
        });
    }
    let Some(r) = &pull.registry else {
        step.refuse(
            &obj,
            "registry_unbound",
            &format!("workload {pn}: its image need {} ({REGISTRY}, image {}) is bound to no registry: the binding declares neither target.registry nor target.images: local (nor --image-pull never)", n.object, n.name),
        );
        return None;
    };
    Some((through_registry(step, &obj, to, &n.name, d, r), None))
}

/// Whether a frontend has an Ingress: a route with an integer `port` not bound to loopback.
fn has_ingress(p: &Value) -> bool {
    block_of(p) == Some("workloads")
        && str_at(p, &["kind"]) == Some("frontend")
        && p.get("route").is_some_and(|r| {
            at(r, &["port"]).and_then(Value::as_u64).is_some()
                && str_at(r, &["bind"]) != Some("loopback")
        })
}

/// Whether an endpoint is one a frontend's Ingress rule names by its host
/// (`story:endpoint-host`): public, of layer l7, not dedicated.
fn ingress_endpoint(p: &Value) -> bool {
    crate::arch::routed(p)
        && !crate::arch::dedicated(p)
        && str_at(p, &["visibility"]) == Some("public")
}

/// The endpoints before a frontend, in the order of the parts, each with its host (its `host`,
/// else its part name): one rule of the frontend's Ingress each.
fn hosts_before<'a>(
    parts: &[(&'a str, &'a Value)],
    links: &[Value],
    frontend: &str,
) -> Vec<(&'a str, &'a str)> {
    parts
        .iter()
        .filter(|(_, x)| ingress_endpoint(x))
        .filter(|(en, _)| {
            links
                .iter()
                .any(|l| str_at(l, &["from"]) == Some(en) && str_at(l, &["to"]) == Some(frontend))
        })
        .filter_map(|(en, x)| Some((*en, crate::arch::endpoint_host(en, x)?)))
        .collect()
}

/// Whether `generate kubernetes` writes the endpoint `part` of `arch` as the host of an Ingress
/// rule (`story:endpoint-host`); `crate::runtime::refuse_unserved` lists its `dns` and
/// `certificates` with loss instead of refusing them.
pub fn ingress_hosted(arch: &Value, part: &str) -> bool {
    let arch = crate::marked::unmark(arch);
    let parts = entries(arch.get("parts"));
    !fronted(&parts, seq(arch.get("links")), part).is_empty()
}

/// The Ingress rules an endpoint is the host of, as coverage names them
/// (`Ingress <ns>/<frontend> spec.rules[<i>].host`): one per frontend its links reach. Empty
/// unless the endpoint is public, of layer l7 and not dedicated, and every part its links reach
/// is a frontend with an Ingress.
fn fronted(parts: &[(&str, &Value)], links: &[Value], ep: &str) -> Vec<String> {
    let Some((_, p)) = parts.iter().find(|(n, _)| *n == ep) else {
        return Vec::new();
    };
    if !ingress_endpoint(p) {
        return Vec::new();
    }
    let targets: Vec<&str> = links
        .iter()
        .filter(|l| str_at(l, &["from"]) == Some(ep))
        .filter_map(|l| str_at(l, &["to"]))
        .collect();
    let mut rules = Vec::new();
    for t in targets {
        let Some((_, f)) = parts.iter().find(|(n, x)| *n == t && has_ingress(x)) else {
            return Vec::new();
        };
        let ns = str_at(f, &["in"]).unwrap_or("");
        let i = hosts_before(parts, links, t)
            .iter()
            .position(|(en, _)| *en == ep)
            .unwrap_or(0);
        let rule = format!("Ingress {ns}/{t} spec.rules[{i}].host");
        if !rules.contains(&rule) {
            rules.push(rule);
        }
    }
    rules
}

/// The Ingress of a frontend whose route is served on every address: each `forward` path to the
/// Service of the unit it names on its port, then `/` to the frontend's own Service on its route
/// port. A forward to a part that serves no such port on every address is refused
/// (`forward_unserved`). Kubernetes routes by path prefix, the longest first. With no endpoint
/// before it the Ingress has one rule with no host; else one rule per endpoint, on its host (its
/// `host`, else its part name), each with the same paths (`story:endpoint-host`). With the
/// binding's `target.ingress: {class: <name>}` the Ingress carries `ingressClassName`.
///
/// With `target.ingress: none` (`story:frontend-forward-without-ingress`) no Ingress is written:
/// the route is the frontend's own Service, and each forward is carried by the static-file server
/// when the binding marks it as able to forward ([`files::forward_args`], under the files
/// lowering), else refused by name (`forward_needs_ingress`).
#[allow(clippy::too_many_arguments)]
fn ingress(
    step: &mut Step,
    out: &mut Vec<Manifest>,
    parts: &[(&str, &Value)],
    links: &[Value],
    pn: &str,
    p: &Value,
    ns: &str,
    prov: &[(String, String)],
    src: &Sources,
) {
    let not_served = src.ingresses == Ingresses::NotServed;
    let forwarding = src.forward.is_some();
    let pp = format!("parts.{pn}");
    let route = p.get("route");
    let port = route.and_then(|r| at(r, &["port"])).and_then(Value::as_u64);
    let (Some(r), Some(port)) = (route, port) else {
        step.refuse(
            &format!("{pp}.route"),
            "route_form",
            "a frontend needs `route` with an integer `port`",
        );
        return;
    };
    let name = format!("Ingress {ns}/{pn}");
    if str_at(r, &["bind"]) == Some("loopback") {
        step.loss(
            &format!("{pp}.route"),
            None,
            "bound to loopback: no Ingress, nothing reaches the frontend from outside the pod",
        );
        return;
    }
    let backend = |svc: &str, port: u64| {
        map([(
            "service",
            map([("name", s(svc)), ("port", map([("number", n(port))]))]),
        )])
    };
    let path = |p: &str, svc: &str, port: u64| {
        map([
            ("path", s(p)),
            ("pathType", s("Prefix")),
            ("backend", backend(svc, port)),
        ])
    };
    let mut paths = Vec::new();
    for (i, f) in seq(p.get("forward")).iter().enumerate() {
        let obj = format!("{pp}.forward[{i}]");
        let to = str_at(f, &["to"]).unwrap_or("");
        let fport = at(f, &["port"]).and_then(Value::as_u64);
        let fpath = str_at(f, &["path"]).filter(|x| x.starts_with('/'));
        let target = parts.iter().find(|(x, _)| *x == to).map(|(_, v)| *v);
        let ok = target.is_some_and(|t| {
            block_of(t) == Some("workloads")
                && str_at(t, &["in"]) == Some(ns)
                && serves(t)
                && fport.is_some_and(|fp| {
                    serving(t).into_iter().any(|x| {
                        str_at(x, &["bind"]) != Some("loopback")
                            && crate::arch::published_port(x) == Some(fp)
                    })
                })
        });
        let (Some(fport), Some(fpath), true) = (fport, fpath, ok) else {
            step.refuse(
                &obj,
                "forward_unserved",
                &format!("frontend {pn}: a forward needs an absolute `path` and a workload `to` in scope {ns} that serves its `port` on every address"),
            );
            return;
        };
        if not_served && forwarding {
            let kind = if parts
                .iter()
                .any(|(_, v)| block_of(v) == Some("resources") && str_at(v, &["per"]) == Some(pn))
            {
                "StatefulSet"
            } else {
                "Deployment"
            };
            step.mapped(
                &obj,
                &format!("{kind} {ns}/{pn} containers[0].args"),
                &format!("the forward of {fpath} on the frontend's route to Service {to} port {fport}: the static-file server forwards it (frontend.forward_args); the cluster serves no Ingress (target.ingress: none)"),
            );
            continue;
        }
        if not_served {
            step.refuse(
                &obj,
                "forward_needs_ingress",
                &format!("frontend {pn}: the forward of {fpath} to Service {to} port {fport} is a path of an Ingress, and the binding says the cluster serves no Ingress (target.ingress: none); a static-file server that forwards would carry it (frontend: {{lowering: files, forward_args}})"),
            );
            continue;
        }
        paths.push(path(fpath, to, fport));
        step.mapped(
            &obj,
            &format!("{name} spec.rules[0].http.paths[{}]", paths.len() - 1),
            &format!("the forward of {fpath} on the frontend's route to Service {to} port {fport}"),
        );
    }
    for (i, u) in seq(p.get("ports")).iter().enumerate() {
        if str_at(u, &["direction"]) != Some("out") {
            continue;
        }
        let note = if str_at(u, &["exposed_by"]) != Some("forward") {
            "an out use port, reached from the browser: no pod-to-pod rule; its provider is exposed by its own route"
        } else if not_served {
            "an out use port, reached from the browser through the frontend's own forward: public by it; the static-file server forwards it, by the network rule of the forward"
        } else {
            "an out use port, reached from the browser through the frontend's own forward: public by it; no pod-to-pod rule"
        };
        step.mapped(&format!("{pp}.ports[{i}]"), "", note);
    }
    if not_served {
        step.mapped(
            &format!("{pp}.route"),
            &format!("Service {ns}/{pn}"),
            "the frontend's route: its own Service on the route port; the cluster serves no Ingress (target.ingress: none), so no Ingress is written",
        );
        return;
    }
    paths.push(path("/", pn, port));
    step.mapped(
        &format!("{pp}.route"),
        &format!("{name} spec.rules[0].http.paths[{}]", paths.len() - 1),
        "the frontend's route: / to its own Service on the route port",
    );
    let http = map([("paths", list(paths))]);
    let hosts = hosts_before(parts, links, pn);
    let rules = if hosts.is_empty() {
        vec![map([("http", http)])]
    } else {
        hosts
            .iter()
            .map(|(_, h)| map([("host", s(h)), ("http", http.clone())]))
            .collect()
    };
    let mut spec = Mapping::new();
    if let Ingresses::Class(c) = &src.ingresses {
        spec.insert(s("ingressClassName"), s(c));
    }
    spec.insert(s("rules"), list(rules));
    out.push(Manifest {
        file: format!("ingress-{ns}-{pn}.yaml"),
        doc: map([
            ("apiVersion", s("networking.k8s.io/v1")),
            ("kind", s("Ingress")),
            ("metadata", meta(pn, Some(ns), pn, prov, None)),
            ("spec", Value::Mapping(spec)),
        ]),
    });
}

/// The contract needs of a workload. A need on a contract one part of the architecture provides
/// (the one the workload links to, when several do) is resolved to that part: mapped, the part
/// named. Any other need is left to the binding: bound when the binding names an engine for the
/// contract and the need's name (`needs.<contract>.<name>.engine`), else listed as unbound by
/// name. None writes an object in this slice, and none is refused. A need on `container_registry`
/// is the workload's image, resolved with it; a need on `cluster_api` is the pod's
/// `automountServiceAccountToken`, covered with it; the need of an `ess_system` on `ess_runtime`
/// is the runtime that runs it, covered by [`ess`].
fn needs(
    step: &mut Step,
    parts: &[(&str, &Value)],
    links: &[Value],
    pn: &str,
    p: &Value,
    binding: Option<&Value>,
) {
    for (i, x) in seq(p.get("needs")).iter().enumerate() {
        let obj = format!("parts.{pn}.needs[{i}]");
        let given = str_at(x, &["contract"]).unwrap_or("");
        let contract = crate::contracts::reference(given).0;
        if contract == CLUSTER_API
            || (contract == crate::arch::ess::RUNTIME && crate::arch::ess::is(p))
        {
            continue;
        }
        if contract == REGISTRY {
            let own = p.get("image").is_some()
                || p.get("package").is_some()
                || registry_need(p).is_some_and(|n| n.object != format!("needs[{i}]"));
            if own {
                step.loss(
                    &obj,
                    None,
                    "a container_registry need of a workload whose image comes from elsewhere (its image, its package or an earlier need): not read",
                );
            }
            continue;
        }
        let found = crate::contracts::providers(parts, links, pn, contract);
        if let [one] = found.as_slice() {
            let port = one
                .port
                .map(|x| format!(" on port {x}"))
                .unwrap_or_default();
            step.mapped(
                &obj,
                &format!("parts.{}.provides[{}]", one.part, one.index),
                &format!(
                    "{given}: resolved to part {}{port}, which provides it; no binding read",
                    one.part
                ),
            );
            continue;
        }
        let several = if found.len() > 1 {
            let names: Vec<&str> = found.iter().map(|f| f.part).collect();
            format!(
                "; provided by {} and no link from {pn} picks one, so left to the binding",
                names.join(", ")
            )
        } else {
            String::new()
        };
        let (field, name) = entries(Some(x))
            .into_iter()
            .find(|(k, _)| *k != "contract")
            .and_then(|(k, v)| Some((k, v.as_str()?)))
            .unwrap_or(("name", ""));
        let engine = binding.and_then(|b| str_at(b, &["needs", contract, name, "engine"]));
        let note = match engine {
            Some(e) => format!("{contract} {field} {name}: bound to engine {e}; no Kubernetes object for an engine in this slice{several}"),
            None => format!("{contract} {field} {name}: unbound, no binding names an engine (needs.{contract}.{name}.engine); no object written{several}"),
        };
        step.loss(&obj, None, &note);
    }
}

/// What a workload provides (`provides`): mapped with no object of its own; the part's objects
/// serve it, on the named port when one is given.
fn provides(step: &mut Step, pn: &str, p: &Value) {
    for (i, x) in seq(p.get("provides")).iter().enumerate() {
        let contract = str_at(x, &["contract"]).unwrap_or("");
        let port = str_at(x, &["port"])
            .map(|q| format!(" on port {q}"))
            .unwrap_or_default();
        step.mapped(
            &format!("parts.{pn}.provides[{i}]"),
            "",
            &format!("provides {contract}{port}: served by the objects of part {pn}; no object of its own"),
        );
    }
}

/// The node label a pool placement selects on: the target's nodes of pool `<name>` carry
/// `cloudspec/pool: <name>`.
const POOL_LABEL: &str = "cloudspec/pool";
/// The node label a host placement selects on.
const HOST_LABEL: &str = "kubernetes.io/hostname";

/// The coverage of a scope's placement (the architecture check has refused any other form): a
/// host is a node selector, with loss; a pool is a node affinity; a lease has no form.
fn placement_coverage(step: &mut Step, pn: &str, v: &Value, parts: &[(&str, &Value)]) {
    let obj = format!("parts.{pn}.placement");
    if let Some(h) = str_at(v, &["host"]) {
        step.loss(
            &obj,
            Some(&format!("nodeSelector {HOST_LABEL}: {h} on every pod of namespace {pn}")),
            &format!("host {h} is matched against the node label {HOST_LABEL}: a host that is no node of the cluster is never reached, and the scope shares the cluster's nodes and control plane with every other namespace"),
        );
    }
    let pools = crate::arch::pools::allowed(v);
    if let Some(pool) = str_at(v, &["pool"]) {
        let label = crate::arch::pools::label_value(parts, pool);
        step.mapped(
            &obj,
            &format!("nodeAffinity {POOL_LABEL} In [{label}] on every pod of namespace {pn}"),
            &format!("required node affinity: the target's nodes of pool {pool} carry the label {POOL_LABEL}: {label}"),
        );
    } else if let Some(default) = pools.first() {
        step.mapped(
            &obj,
            &format!("nodeAffinity {POOL_LABEL} In [<the pool of the workload>] on every pod of namespace {pn}"),
            &format!(
                "required node affinity on the pool each workload runs on, one of {}: its node.pool, else the first of them whose arch its node.arch names, else {default}, the default; the target's nodes of pool <name> carry the label {POOL_LABEL}: its label_value, else <name>",
                pools.join(", ")
            ),
        );
    }
    if !pools.is_empty() {
        if let Some(l) = v.get("lease") {
            let hours = at(l, &["max_hours"]).and_then(text).unwrap_or_default();
            step.loss(
                &format!("{obj}.lease"),
                None,
                &format!("a lease of at most {hours} h has no Kubernetes form: a node has no lease end; the runtime that leases the pool's machines ends them"),
            );
        }
    }
}

/// The scheduling constraint of a pod in a placed scope: `nodeSelector` for a host, a required
/// `nodeAffinity` for a pool: the workload's pool ([`crate::arch::pools::chosen`]), one of the
/// pools the scope allows.
fn place(
    pod: &mut Mapping,
    placement: Option<&Value>,
    pool: Option<(&str, crate::arch::pools::Chosen, &str)>,
) {
    let Some(v) = placement else { return };
    if let Some(h) = str_at(v, &["host"]) {
        pod.insert(s("nodeSelector"), map([(HOST_LABEL, s(h))]));
    } else if let Some((_, _, label)) = pool {
        pod.insert(s("affinity"), pool_affinity(label));
    }
}

/// The required node affinity on the pool label for one pool.
fn pool_affinity(pool: &str) -> Value {
    let term = map([(
        "matchExpressions",
        list(vec![map([
            ("key", s(POOL_LABEL)),
            ("operator", s("In")),
            ("values", list(vec![s(pool)])),
        ])]),
    )]);
    map([(
        "nodeAffinity",
        map([(
            "requiredDuringSchedulingIgnoredDuringExecution",
            map([("nodeSelectorTerms", list(vec![term]))]),
        )]),
    )])
}

/// The node label of a node's processor architecture.
const ARCH_LABEL: &str = "kubernetes.io/arch";

/// A workload's node requirement (`story:workload-node-requirements`) in its pod spec, narrowing
/// the placement of its scope: `arch` a node selector on [`ARCH_LABEL`] beside the host of a host
/// placement, `pool` the required node affinity on the pool (written once when the scope allows
/// it; the check refuses another). Without a `pool`, an `arch` in a scope of several pools names
/// the pool it chose.
fn node_place(
    step: &mut Step,
    pod: &mut Mapping,
    pp: &str,
    p: &Value,
    placement: Option<&Value>,
    chosen: Option<(&str, crate::arch::pools::Chosen, &str)>,
) {
    use crate::arch::pools::Chosen;
    let Some(req) = crate::arch::node(p) else {
        return;
    };
    let several = placement.is_some_and(|v| v.get("pools").is_some());
    if let Some(a) = req.arch {
        match pod.get_mut("nodeSelector") {
            Some(Value::Mapping(m)) => {
                m.insert(s(ARCH_LABEL), s(a));
            }
            _ => {
                pod.insert(s("nodeSelector"), map([(ARCH_LABEL, s(a))]));
            }
        }
        let on = match chosen {
            Some((c, Chosen::Arch, _)) if several => {
                format!(", on pool {c}, the first pool of its scope whose nodes are {a}")
            }
            Some((c, Chosen::Default, _)) if several => {
                format!(", on pool {c}, its scope's default: no pool of its scope is known to make {a} nodes")
            }
            _ => String::new(),
        };
        step.mapped(
            &format!("{pp}.node.arch"),
            &format!("nodeSelector {ARCH_LABEL}: {a}"),
            &format!("the pods run only on nodes whose processor is {a}{on}"),
        );
    }
    if let Some(pool) = req.pool {
        let scoped = placement.is_some_and(|v| crate::arch::pools::allowed(v).contains(&pool));
        // A named pool is the chosen one: its label value is the chosen label.
        let label = chosen.map_or(pool, |(_, _, l)| l);
        if !scoped {
            pod.insert(s("affinity"), pool_affinity(label));
        }
        step.mapped(
            &format!("{pp}.node.pool"),
            &format!("nodeAffinity {POOL_LABEL} In [{label}]"),
            &if scoped && several {
                format!("one of the pools of the scope's placement, written once: the target's nodes of pool {pool} carry the label {POOL_LABEL}: {label}")
            } else if scoped {
                format!("the pool of the scope's placement, written once: the target's nodes of pool {pool} carry the label {POOL_LABEL}: {label}")
            } else {
                format!("required node affinity: the target's nodes of pool {pool} carry the label {POOL_LABEL}: {label}")
            },
        );
    }
}

/// A workload's tolerations (`story:node-pools-in-architecture`) in its pod spec: each
/// `{key, operator, value?, effect?}`, operator `Equal` with a value and `Exists` without one, the
/// effect in its Kubernetes spelling (`NoSchedule`, `PreferNoSchedule`, `NoExecute`). After them
/// come the tolerations its scope gives (`story:scope-tolerations`), each not given already; their
/// coverage is the scope's ([`scope_toleration_coverage`]).
fn tolerate(step: &mut Step, pod: &mut Mapping, pp: &str, p: &Value, scope: Option<&Vec<Value>>) {
    let held = crate::arch::pools::tolerations(p);
    let mut items: Vec<Value> = held.iter().map(toleration).collect();
    let n = items.len();
    for t in scope.into_iter().flatten() {
        if !items.contains(t) {
            items.push(t.clone());
        }
    }
    if items.is_empty() {
        return;
    }
    pod.insert(s("tolerations"), list(items));
    if n > 0 {
        step.mapped(
            &format!("{pp}.tolerations"),
            &format!("tolerations ({n})"),
            "the taints of the target's nodes the pods run despite: a value left out is operator Exists, an effect left out every effect",
        );
    }
}

/// A toleration in its pod spec form: `{key, operator, value?, effect?}`, operator `Equal` with a
/// value and `Exists` without one, the effect in its Kubernetes spelling.
fn toleration(t: &crate::arch::pools::Mark) -> Value {
    let effect = |e: &str| match e {
        "no_schedule" => "NoSchedule",
        "prefer_no_schedule" => "PreferNoSchedule",
        _ => "NoExecute",
    };
    let mut m = Mapping::new();
    m.insert(s("key"), s(t.key));
    m.insert(
        s("operator"),
        s(if t.value.is_some() { "Equal" } else { "Exists" }),
    );
    if let Some(v) = t.value {
        m.insert(s("value"), s(v));
    }
    if let Some(e) = t.effect {
        m.insert(s("effect"), s(effect(e)));
    }
    Value::Mapping(m)
}

/// The node label of a zone, the topology key of a spread over zones.
const ZONE_LABEL: &str = "topology.kubernetes.io/zone";

/// A workload's spread (`story:workload-spread`) in its pod spec: over `node`, pod anti-affinity
/// on the host name against the workload's own pods (required, or preferred with weight 100);
/// over `zone`, a topology spread constraint of skew 1 on the zone (`DoNotSchedule` when
/// required, else `ScheduleAnyway`). The anti-affinity sits beside a pool's node affinity.
fn spread(step: &mut Step, pod: &mut Mapping, pp: &str, p: &Value, selector: &Value) {
    let Some(sp) = crate::arch::spread(p) else {
        return;
    };
    let obj = format!("{pp}.spread");
    if sp.over == "node" {
        let term = map([
            ("labelSelector", map([("matchLabels", selector.clone())])),
            ("topologyKey", s(HOST_LABEL)),
        ]);
        let (key, entry) = if sp.required {
            ("requiredDuringSchedulingIgnoredDuringExecution", term)
        } else {
            (
                "preferredDuringSchedulingIgnoredDuringExecution",
                map([("weight", n(100)), ("podAffinityTerm", term)]),
            )
        };
        let mut affinity = match pod.remove(s("affinity")) {
            Some(Value::Mapping(m)) => m,
            _ => Mapping::new(),
        };
        affinity.insert(s("podAntiAffinity"), map([(key, list(vec![entry]))]));
        pod.insert(s("affinity"), Value::Mapping(affinity));
        step.mapped(
            &obj,
            &format!("affinity.podAntiAffinity.{key}"),
            &format!(
                "no two pods of the workload on one node ({HOST_LABEL}){}",
                if sp.required {
                    ""
                } else {
                    ", preferred: the scheduler breaks it when it must"
                }
            ),
        );
    } else {
        let when = if sp.required {
            "DoNotSchedule"
        } else {
            "ScheduleAnyway"
        };
        pod.insert(
            s("topologySpreadConstraints"),
            list(vec![map([
                ("maxSkew", n(1)),
                ("topologyKey", s(ZONE_LABEL)),
                ("whenUnsatisfiable", s(when)),
                ("labelSelector", map([("matchLabels", selector.clone())])),
            ])]),
        );
        step.mapped(
            &obj,
            &format!("topologySpreadConstraints whenUnsatisfiable: {when}"),
            &format!("the pods of the workload spread evenly over the zones of the nodes ({ZONE_LABEL}), at most one more in one zone than in another"),
        );
    }
}

/// A workload's classes (`story:workload-node-separation`) in its pod spec: per class a required
/// pod anti-affinity on the host name against the pods that carry the class's label
/// (`cloudspec/apart-<class>: <class>`) in every namespace, after the spread's term when the
/// spread is required. The labels are returned, for the pod template.
fn apart(step: &mut Step, pod: &mut Mapping, pp: &str, p: &Value) -> Vec<(String, String)> {
    use crate::arch::apart::{classes, LABEL_PREFIX};
    const REQUIRED: &str = "requiredDuringSchedulingIgnoredDuringExecution";
    let labels: Vec<(String, String)> = classes(p)
        .into_iter()
        .map(|c| (format!("{LABEL_PREFIX}{c}"), c.to_owned()))
        .collect();
    if labels.is_empty() {
        return labels;
    }
    let mut terms = Vec::new();
    for (i, (key, class)) in labels.iter().enumerate() {
        terms.push(map([
            (
                "labelSelector",
                map([("matchLabels", map([(key.as_str(), s(class))]))]),
            ),
            ("namespaceSelector", Value::Mapping(Mapping::new())),
            ("topologyKey", s(HOST_LABEL)),
        ]));
        step.mapped(
            &format!("{pp}.node.apart[{i}]"),
            &format!("pod label {key}: {class}; affinity.podAntiAffinity.{REQUIRED} on {HOST_LABEL} against it"),
            &format!("no pod of a workload of class {class}, in any namespace, runs on the node of a pod of this one, nor do two of its own pods share a node"),
        );
    }
    // In place: the spread's terms and the keys of the pod keep their order.
    let mut at = &mut *pod;
    for key in ["affinity", "podAntiAffinity"] {
        if !matches!(at.get(key), Some(Value::Mapping(_))) {
            at.insert(s(key), Value::Mapping(Mapping::new()));
        }
        let Some(Value::Mapping(next)) = at.get_mut(key) else {
            unreachable!("{key} was made a mapping above")
        };
        at = next;
    }
    match at.get_mut(REQUIRED) {
        Some(Value::Sequence(xs)) => xs.extend(terms),
        _ => {
            at.insert(s(REQUIRED), list(terms));
        }
    }
    labels
}

/// Pod template metadata with further labels after its own.
fn labelled(mut metadata: Value, more: &[(String, String)]) -> Value {
    if let Some(Value::Mapping(l)) = metadata.get_mut("labels") {
        for (k, v) in more {
            l.insert(s(k), s(v));
        }
    }
    metadata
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
