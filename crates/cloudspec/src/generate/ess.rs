//! The Kubernetes form of a workload of kind `ess_system` (`story:ess-system-kubernetes-form`,
//! `docs/layers/runtimes.md` § ESS systems on Kubernetes): the runtime the binding gives the
//! part's need on `ess_runtime` (`ess_runtime.<part>`) runs the system in one Deployment.
//!
//! - `image`: the runtime's image, `<ref>@sha256:<hex>`, resolved as any container image;
//!   `port`: the TCP port it serves the system's in ports and its probes on. Without either, or
//!   with an image of no sha256 digest, the part is refused at its need (`ess_runtime_unbound`);
//!   with no `ess_runtime.<part>` at all, by that alone.
//! - `files`: the system files, `{directory: <path>}` (relative to the binding file, or
//!   absolute) packed into ConfigMaps of at most [`files::CONFIGMAP_MAX`] bytes each (keys and
//!   values; `data` for a UTF-8 file, else `binaryData`), named `<part>-system-<12 hex of the
//!   digest>-<n>`, immutable, the digest in [`DIGEST_KEY`] on each and on the pod template, in
//!   one projected volume whose files are each mounted on their own by `subPath` at their path
//!   under [`MOUNT`], plain files and not links into `..data/`; or `{image:
//!   <ref>@sha256:<hex>}`, an artifact mounted whole as an image volume at [`MOUNT`]. Either is
//!   read-only. Refused: `ess_system_files_unbound` (no
//!   `files`, neither form, an image of no sha256 digest), `ess_system_files_unreadable` (the
//!   directory cannot be read, holds no file, or holds an entry that is neither a regular file
//!   nor a directory, or a name that is not UTF-8), `ess_system_files_too_large` (more than
//!   [`FILES_MAX`] bytes, or one file over one ConfigMap).
//! - the part's `configuration`: each entry an environment variable under its name, the
//!   binding's value (`configuration.<name>`) else the part's; refused: a required entry with
//!   neither (`ess_configuration_unbound`), a binding value not of the entry's type
//!   (`ess_configuration_binding_value`), a name that is no variable name or starts with
//!   `CLOUDSPEC_` (`ess_configuration_env_name`). A binding name of no entry is a loss.
//! - `trusted_caller: {caller_header, secret_header, secret, key?}`: the header the caller
//!   reaches the runtime in (one JSON object, the form the `ess_runtime` contract states in
//!   `trusted_caller`), the header the shared secret reaches it in, and the Secret, one of the
//!   part's `secrets`, whose key (default [`TOKEN_KEY`]) holds the shared secret, referenced by
//!   name. The manifests contain no proxy: what fronts the runtime strips client-sent copies of
//!   both headers and sets them (the coverage says so). Refused: `ess_trusted_caller_unbound`
//!   (none, the earlier `header` field, a header missing or no HTTP field name, the two headers
//!   one field, a secret or key of another form, a Secret the part does not declare),
//!   `ess_trusted_caller_value` (any other field: a value is never written into a binding).
//! - the probes: each check the `ess_runtime` contract states (`probes`) an `httpGet` on the
//!   port; the paths need no caller.
//! - the part's other `secrets`: `envFrom` by name. `replicas` as for a service; `scale` a loss.
//!   A Service on the port when the part has an in port.
//! - `state: {size, storage_class?}`: the durable state the `ess_runtime` contract states
//!   (`state`). A PersistentVolumeClaim `<part>-state` of that size (and class), read-write once,
//!   mounted read-write at [`STATE_MOUNT`] in the runtime's container alone and named in
//!   `CLOUDSPEC_ESS_STATE_DIR`; the Deployment runs one replica with the `Recreate` strategy, so
//!   two pods never hold the directory. Refused: `ess_state_form` (another form, no size, a
//!   contract that states no state), `ess_state_size` (a size that is no Kubernetes quantity
//!   above zero), `ess_state_storage_class` (a class that is no DNS subdomain),
//!   `ess_state_replicas` (more than one replica, a scale rule above one, or replicas a search
//!   may change, [`varied`]).
//! - `events`: delivery to a part beside the runtime ([`events`]), accepted with `state` alone.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_norway::{Mapping, Value};

use super::{
    container_image, files, meta, node_place, place, split_image, spread, tolerate, Manifest, Pull,
    CLUSTER_API,
};
use crate::cover::Step;
use crate::yaml::{at, entries, list, map, n, s, seq, str_at, text};

/// Where the system files are mounted, and the pod volume that holds them.
pub const MOUNT: &str = "/etc/cloudspec/ess-system";
pub const VOLUME: &str = "ess-system";
/// The total of the system files of the directory form at most: 8 MiB.
pub const FILES_MAX: usize = 8 * 1024 * 1024;
/// The annotations of an object a client-side apply writes hold at most this many bytes
/// (`kubectl.kubernetes.io/last-applied-configuration`); a ConfigMap over it is applied
/// server-side.
pub const CLIENT_APPLY_MAX: usize = 262_144;
/// The digest of the system files of the directory form, on each ConfigMap and the pod template.
pub const DIGEST_KEY: &str = "cloudspec/system-files-digest";
/// The artifact of the system files, on the pod template.
const IMAGE_KEY: &str = "cloudspec/system-files-image";
/// The key of the trusted-caller Secret when the binding names none.
pub const TOKEN_KEY: &str = "token";

const DIR_VAR: &str = "CLOUDSPEC_ESS_SYSTEM_DIR";
const DOMAIN_VAR: &str = "CLOUDSPEC_ESS_DOMAIN";
const SYSTEM_VAR: &str = "CLOUDSPEC_ESS_SYSTEM";
const PORT_VAR: &str = "CLOUDSPEC_ESS_PORT";
const CALLER_HEADER_VAR: &str = "CLOUDSPEC_ESS_CALLER_HEADER";
const SECRET_HEADER_VAR: &str = "CLOUDSPEC_ESS_SECRET_HEADER";
const TOKEN_VAR: &str = "CLOUDSPEC_ESS_TRUSTED_CALLER_TOKEN";
/// Where the runtime's state directory is mounted, read-write, and the pod volume of its claim.
pub const STATE_MOUNT: &str = "/var/lib/cloudspec/state";
pub const STATE_VOLUME: &str = "state";
const STATE_VAR: &str = "CLOUDSPEC_ESS_STATE_DIR";
/// The form of `ess_runtime.<part>.state`, as a refusal names it.
const STATE_FORM: &str = "{size, storage_class?}: the size of the claim the runtime keeps its state on, a Kubernetes quantity, and its storage class, a DNS subdomain (default: the cluster's default class)";

/// The durable state a binding names: the size and the storage class of its claim.
struct State {
    size: String,
    class: Option<String>,
}

/// The trusted caller a binding names: the two header names, the Secret and its key.
struct Caller {
    caller_header: String,
    secret_header: String,
    secret: String,
    key: String,
}
const RESERVED: &str = "CLOUDSPEC_";

/// The system files as the pod reads them.
enum Files {
    /// The ConfigMaps (name, `data`, `binaryData`, bytes), the projected volume over them, the
    /// paths of its items in their order, the digest and the coverage of the package.
    Directory {
        configmaps: Vec<(String, Mapping, Mapping, usize)>,
        volume: Value,
        paths: Vec<String>,
        digest: String,
        note: String,
        /// The qualified names of the events the domain files declare: of the one domain the
        /// package names, else of every domain of the system.
        published: BTreeSet<String>,
    },
    /// The artifact, by digest.
    Artifact { reference: String },
}

/// The object of the part's need on `ess_runtime`: the first `needs` entry on it, else the
/// first port of kind need on it.
fn need_object(p: &Value) -> String {
    let on = crate::arch::ess::on_runtime;
    if let Some(i) = seq(p.get("needs")).iter().position(on) {
        return format!("needs[{i}]");
    }
    seq(p.get("ports"))
        .iter()
        .position(|x| str_at(x, &["kind"]) == Some("need") && on(x))
        .map_or("needs".into(), |i| format!("ports[{i}]"))
}

/// The lowering of one `ess_system` part: its objects into `out`, its coverage into `step`.
/// Whether a Service was written.
#[allow(clippy::too_many_arguments)]
pub(super) fn lower(
    step: &mut Step,
    out: &mut Vec<Manifest>,
    pn: &str,
    p: &Value,
    ns: &str,
    prov: &[(String, String)],
    pull: &Pull,
    binding: Option<&Value>,
    base: Option<&Path>,
    placement: Option<&Value>,
    pool: Option<(&str, crate::arch::pools::Chosen, &str)>,
    companions: &[(&str, &Value)],
) -> bool {
    let pp = format!("parts.{pn}");
    let need = format!("{pp}.{}", need_object(p));
    let bp = format!("binding.ess_runtime.{pn}");
    let Some(b) = binding.and_then(|b| at(b, &["ess_runtime", pn])) else {
        step.refuse(
            &need,
            "ess_runtime_unbound",
            &format!("ess_system workload {pn}: the binding gives no runtime to its need on ess_runtime ({bp}: image by digest, port, files, trusted_caller); cloudspec names no runtime of its own"),
        );
        return false;
    };
    let mut ok = true;
    let image = match str_at(b, &["image"]) {
        Some(i) if split_image(i).2.is_some_and(|d| d.starts_with("sha256:")) => Some(i),
        found => {
            let why = match found {
                Some(_) => format!("the runtime image it names ({bp}.image) has no sha256 digest"),
                None => format!("it names no runtime image ({bp}.image)"),
            };
            step.refuse(
                &need,
                "ess_runtime_unbound",
                &format!("ess_system workload {pn}: {why}; the runtime is named by digest, <ref>@sha256:<hex>, as a built image is"),
            );
            ok = false;
            None
        }
    };
    let port = at(b, &["port"])
        .and_then(Value::as_u64)
        .filter(|x| (1..=65535).contains(x));
    if port.is_none() {
        step.refuse(
            &need,
            "ess_runtime_unbound",
            &format!("ess_system workload {pn}: the binding names no port the runtime serves the system and its probes on ({bp}.port, 1 to 65535)"),
        );
        ok = false;
    }
    // story:contract-port-addresses: the runtime serves every in port on its own port, the
    // address of each on the network of the architecture; a number on an in port names another.
    for (i, x) in seq(p.get("ports")).iter().enumerate() {
        if str_at(x, &["direction"]) != Some("in") {
            continue;
        }
        let name = str_at(x, &["name"]).unwrap_or("?");
        let contract = str_at(x, &["contract"]).unwrap_or("?");
        let obj = format!("{pp}.ports[{i}]");
        let numbered = ["tcp", "port", "published", "udp", "tcp_udp", "udp_range"]
            .iter()
            .any(|k| x.get(*k).is_some());
        if numbered {
            step.refuse(
                &obj,
                "ess_port_number",
                &format!("in port {name} of ess_system workload {pn} names a number: the runtime serves every in port on the port the binding gives it ({bp}.port), so an in port names none"),
            );
            ok = false;
        } else if let Some(q) = port {
            step.mapped(
                &obj,
                &format!("containerPort {q}"),
                &format!(
                    "contract in port {name} ({contract}): address {}:{q} on the network of the architecture, served by the runtime ({bp}.port)",
                    super::service_host(pn, ns)
                ),
            );
        }
    }
    let sys = system_files(step, &pp, pn, p, b, &bp, base);
    ok &= sys.is_some();
    let caller = trusted_caller(step, pn, p, b, &bp, ns);
    ok &= caller.is_some();
    let config = configuration(step, &pp, pn, p, b, &bp);
    ok &= config.is_some();
    let published = match &sys {
        Some(Files::Directory { published, .. }) => Some(published),
        _ => None,
    };
    let state = state(step, pn, p, b, &bp);
    ok &= state.is_some();
    // An events entry is judged with `state` given; a fault of `state` is refused on its own.
    let delivery = events(
        step,
        pn,
        b,
        &bp,
        companions,
        published,
        b.get("state").is_some(),
    );
    ok &= delivery.is_some();
    let (
        Some(image),
        Some(port),
        Some(sys),
        Some(caller),
        Some(config),
        Some(state),
        Some(delivery),
        true,
    ) = (image, port, sys, caller, config, state, delivery, ok)
    else {
        return false;
    };
    let Caller {
        caller_header,
        secret_header,
        secret,
        key,
    } = caller;

    let mut container = Mapping::new();
    container.insert(s("name"), s(pn));
    let (image, image_digest) = container_image(step, &pp, pn, image, pull);
    container.insert(s("image"), s(&image));
    if let Some(policy) = pull.policy {
        container.insert(s("imagePullPolicy"), s(policy));
    }
    container.insert(s("ports"), list(vec![map([("containerPort", n(port))])]));

    let (which, name) = match (
        str_at(p, &["package", "domain"]),
        str_at(p, &["package", "system"]),
    ) {
        (Some(d), _) => ("domain", d),
        (None, sname) => ("system", sname.unwrap_or("")),
    };
    let var = |k: &str, v: &str| map([("name", s(k)), ("value", s(v))]);
    let mut env = vec![
        var(DIR_VAR, MOUNT),
        var(
            if which == "domain" {
                DOMAIN_VAR
            } else {
                SYSTEM_VAR
            },
            name,
        ),
        var(PORT_VAR, &port.to_string()),
        var(CALLER_HEADER_VAR, &caller_header),
        var(SECRET_HEADER_VAR, &secret_header),
        map([
            ("name", s(TOKEN_VAR)),
            (
                "valueFrom",
                map([(
                    "secretKeyRef",
                    map([("name", s(&secret)), ("key", s(&key))]),
                )]),
            ),
        ]),
    ];
    if state.is_some() {
        env.push(var(STATE_VAR, STATE_MOUNT));
    }
    env.extend(delivery.iter().map(|(k, v)| var(k, v)));
    env.extend(config.iter().map(|(k, v)| var(k, v)));
    container.insert(s("env"), list(env));

    // The part's secrets by name; the trusted-caller Secret only as its one key.
    let declared = seq(p.get("secrets"));
    let mut others = Vec::new();
    for (i, x) in declared
        .iter()
        .enumerate()
        .filter_map(|(i, x)| Some((i, text(x)?)))
    {
        if x == secret {
            step.mapped(
                &format!("{pp}.secrets[{i}]"),
                &format!("env[{TOKEN_VAR}].valueFrom.secretKeyRef"),
                &format!(
                    "the trusted-caller Secret the binding names ({bp}.trusted_caller), its key {key} alone; no envFrom, so no other key of it reaches the runtime; by name, never a value; {}",
                    crate::config::required(ns, &secret, Some(&key))
                ),
            );
        } else {
            others.push(x);
        }
    }
    if !others.is_empty() {
        container.insert(
            s("envFrom"),
            list(
                others
                    .iter()
                    .map(|x| map([("secretRef", map([("name", s(x))]))]))
                    .collect(),
            ),
        );
        step.mapped(
            &format!("{pp}.secrets"),
            "envFrom[].secretRef",
            "the secrets the runtime gives the system, by name, never a value",
        );
    }

    let probes = crate::contracts::packs()
        .get(crate::arch::ess::RUNTIME)
        .map(|(_, k)| k.probes.clone())
        .unwrap_or_default();
    let mut written = Vec::new();
    let mut kinds = Vec::new();
    for (check, probe) in [
        ("alive", "livenessProbe"),
        ("ready", "readinessProbe"),
        ("startup", "startupProbe"),
    ] {
        if let Some(path) = probes.get(check) {
            container.insert(
                s(probe),
                map([("httpGet", map([("path", s(path)), ("port", n(port))]))]),
            );
            written.push(format!("{probe} GET {path}"));
            kinds.push(probe);
        }
    }
    let probe_note = if written.is_empty() {
        "the ess_runtime contract states no probe paths: no probe written".to_owned()
    } else {
        format!(
            "{} on that port, the paths the ess_runtime contract states (probes), which need no caller",
            written.join(" and ")
        )
    };
    // A projected volume mounted whole is a directory of links into `..data/`: each file of the
    // directory form is mounted on its own by `subPath`, so the runtime reads a plain file.
    let mut mounts: Vec<Value> = match &sys {
        Files::Directory { paths, .. } => paths
            .iter()
            .map(|path| {
                map([
                    ("name", s(VOLUME)),
                    ("mountPath", s(&format!("{MOUNT}/{path}"))),
                    ("subPath", s(path)),
                    ("readOnly", Value::Bool(true)),
                ])
            })
            .collect(),
        Files::Artifact { .. } => vec![map([
            ("name", s(VOLUME)),
            ("mountPath", s(MOUNT)),
            ("readOnly", Value::Bool(true)),
        ])],
    };
    // The state directory: read-write, in the runtime's container alone.
    if state.is_some() {
        mounts.push(map([
            ("name", s(STATE_VOLUME)),
            ("mountPath", s(STATE_MOUNT)),
        ]));
    }
    container.insert(s("volumeMounts"), list(mounts));
    let to_need = format!("containers[0] (image{})", {
        kinds.iter().map(|k| format!(", {k}")).collect::<String>()
    });
    step.mapped(
        &need,
        &to_need,
        &format!("the runtime of its need on ess_runtime: the image {bp}.image by digest, serving the system on port {port} ({bp}.port); {probe_note}"),
    );
    step.mapped(
        &format!("{bp}.trusted_caller"),
        &format!("env {CALLER_HEADER_VAR}, {SECRET_HEADER_VAR}, {TOKEN_VAR}"),
        &format!("the runtime accepts a call only with the header {caller_header} holding the caller as one JSON object {{\"actor\": <qualified actor>, \"caller\"?: {{<attribute>: <value>}}}} and the header {secret_header} holding the value of Secret {ns}/{secret} (key {key}), referenced by name, never a value, in the form the ess_runtime contract states (trusted_caller); any other call is refused (403) and writes nothing; its probes need no caller; these manifests contain no proxy: whatever fronts the runtime must strip client-sent copies of both headers from every request and set them itself"),
    );

    let mut template_prov = prov.to_vec();
    if let Some(d) = image_digest {
        template_prov.push(("cloudspec/image-digest".into(), d));
    }
    for k in ["repository", "ref", "path", "domain", "system"] {
        if let Some(v) = str_at(p, &["package", k]) {
            template_prov.push((format!("cloudspec/ess-{k}"), v.to_owned()));
        }
    }
    let package = format!(
        "the package ({} at {}, path {}) is provenance in the pod template's annotations: cloudspec does not fetch it nor check that the files are its own",
        str_at(p, &["package", "repository"]).unwrap_or(""),
        str_at(p, &["package", "ref"]).unwrap_or(""),
        str_at(p, &["package", "path"]).unwrap_or(""),
    );
    let mut pod_volumes = Vec::new();
    match sys {
        Files::Directory {
            configmaps,
            volume,
            digest,
            note,
            ..
        } => {
            template_prov.push((DIGEST_KEY.into(), digest.clone()));
            pod_volumes.push(volume);
            let mut cm_prov = prov.to_vec();
            cm_prov.push((DIGEST_KEY.into(), digest));
            let names: Vec<String> = configmaps
                .iter()
                .map(|(n, ..)| format!("ConfigMap {ns}/{n}"))
                .collect();
            for (cm, data, binary, _) in configmaps {
                let mut doc = Mapping::new();
                doc.insert(s("apiVersion"), s("v1"));
                doc.insert(s("kind"), s("ConfigMap"));
                doc.insert(s("metadata"), meta(&cm, Some(ns), pn, &cm_prov, None));
                doc.insert(s("immutable"), Value::Bool(true));
                if !data.is_empty() {
                    doc.insert(s("data"), Value::Mapping(data));
                }
                if !binary.is_empty() {
                    doc.insert(s("binaryData"), Value::Mapping(binary));
                }
                out.push(Manifest {
                    file: format!("configmap-{ns}-{cm}.yaml"),
                    doc: Value::Mapping(doc),
                });
            }
            step.loss(
                &format!("{pp}.package"),
                Some(&names.join(", ")),
                &format!("{note}; {package}"),
            );
        }
        Files::Artifact { reference } => {
            template_prov.push((IMAGE_KEY.into(), reference.clone()));
            let mut img = Mapping::new();
            img.insert(s("reference"), s(&reference));
            if let Some(policy) = pull.policy {
                img.insert(s("pullPolicy"), s(policy));
            }
            pod_volumes.push(map([("name", s(VOLUME)), ("image", Value::Mapping(img))]));
            step.loss(
                &format!("{pp}.package"),
                Some(&format!("volumes.{VOLUME} (image)")),
                &format!("system files artifact: the image {reference} by digest ({bp}.files.image), mounted read-only as an image volume at {MOUNT}; an image volume needs Kubernetes 1.33 or later with the feature gate ImageVolume on, and a container runtime that mounts images; {package}"),
            );
        }
    }

    // The durable state: one claim, read-write once, the pod's volume of it.
    if let Some(State { size, class }) = &state {
        let name = format!("{pn}-state");
        out.push(super::claim(
            ns,
            &name,
            pn,
            prov,
            ("ReadWriteOnce", size, class.as_deref()),
        ));
        pod_volumes.push(map([
            ("name", s(STATE_VOLUME)),
            ("persistentVolumeClaim", map([("claimName", s(&name))])),
        ]));
        let class_note = match class {
            Some(c) => format!("storage class {c}"),
            None => "the cluster's default storage class".to_owned(),
        };
        step.mapped(
            &format!("{bp}.state"),
            &format!("PersistentVolumeClaim {ns}/{name}, volumes.{STATE_VOLUME} mounted at {STATE_MOUNT}, env {STATE_VAR}, strategy Recreate"),
            &format!("the runtime keeps the state of every component bound to durable storage in the state directory it is given, one runtime per directory (the ess_runtime contract, state): a claim of {size} in {class_note}, ReadWriteOnce, mounted read-write at {STATE_MOUNT} in the runtime's container alone and named in {STATE_VAR}; the Deployment runs one replica with the Recreate strategy, so the old pod is gone before a new one starts and two pods never hold the directory; which components are durable is the configuration of the system and of the runtime"),
        );
    }

    // The parts beside the runtime: further containers of its pod, their ports on its Service.
    let mut containers = vec![Value::Mapping(container)];
    let mut beside_ports = Vec::new();
    for (i, (bn, bp)) in companions.iter().enumerate() {
        let Some(c) = super::beside::container(step, bn, bp, pn, i + 1, ns, pull, binding) else {
            return false;
        };
        containers.push(c.container);
        pod_volumes.extend(c.volumes);
        beside_ports.extend(c.ports);
        template_prov.extend(c.annotation);
    }

    // The egress of the runtime's part and of each part beside it: one annotation of the pod they
    // share (its NetworkPolicy rules are written with the others, `network.rs`).
    let mut egress: Vec<String> = Vec::new();
    for (en, ep) in std::iter::once((pn, p)).chain(companions.iter().copied()) {
        let Some(dests) = seq(ep.get("egress"))
            .iter()
            .map(crate::yaml::dest)
            .collect::<Option<Vec<String>>>()
        else {
            step.refuse(
                &format!("parts.{en}.egress"),
                "egress_form",
                "an egress entry is a name or an object with `name`",
            );
            return false;
        };
        if dests.is_empty() {
            continue;
        }
        step.mapped(
            &format!("parts.{en}.egress"),
            super::EGRESS_KEY,
            &format!("by destination, on the template of the pod of {pn}"),
        );
        for d in dests {
            if !egress.contains(&d) {
                egress.push(d);
            }
        }
    }
    let egress = (!egress.is_empty()).then(|| egress.join(","));

    let in_ports: Vec<&str> = seq(p.get("ports"))
        .iter()
        .filter(|x| str_at(x, &["direction"]) != Some("out"))
        .map(|x| str_at(x, &["name"]).unwrap_or("?"))
        .collect();
    let service = !in_ports.is_empty() || !beside_ports.is_empty();
    if !in_ports.is_empty() {
        step.mapped(
            &format!("{pp}.ports"),
            &format!("containerPort {port} and Service {pn}"),
            &format!(
                "every in port ({}) is served by the runtime on port {port} ({bp}.port)",
                in_ports.join(", ")
            ),
        );
    } else {
        step.mapped(
            &format!("{pp}.ports"),
            &format!("containerPort {port}"),
            if beside_ports.is_empty() {
                "no in port: no Service; the port carries the probes"
            } else {
                "no in port: the port carries the probes alone; the Service carries the ports of the parts beside it"
            },
        );
    }
    if let Some(sc) = p.get("scale") {
        let f = |k: &str| at(sc, &[k]).and_then(text).unwrap_or_default();
        step.loss(
            &format!("{pp}.scale"),
            None,
            &format!("a scale rule (min {}, max {}, signal {}) has no form in plain manifests: no HorizontalPodAutoscaler is written; the Deployment runs replicas", f("min"), f("max"), f("signal")),
        );
    }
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

    let selector = map([("app.kubernetes.io/name", s(pn))]);
    let mut pod = Mapping::new();
    pod.insert(
        s("automountServiceAccountToken"),
        Value::Bool(cluster_api.is_some()),
    );
    pod.insert(s("containers"), list(containers));
    place(&mut pod, placement, pool);
    node_place(step, &mut pod, &pp, p, placement, pool);
    spread(step, &mut pod, &pp, p, &selector);
    tolerate(step, &mut pod, &pp, p, None);
    pod.insert(s("volumes"), list(pod_volumes));
    let template = map([
        (
            "metadata",
            meta("", None, pn, &template_prov, egress.as_deref()),
        ),
        ("spec", Value::Mapping(pod)),
    ]);
    let replicas = at(p, &["replicas"]).cloned().unwrap_or(n(1));
    let what = if which == "domain" {
        format!("the domain {name}")
    } else {
        format!("the whole system {name}")
    };
    let runs = if state.is_some() {
        format!("one replica with the Recreate strategy, its state durable ({bp}.state)")
    } else {
        "its replicas as a service's".to_owned()
    };
    step.mapped(
        &pp,
        &format!("Deployment {ns}/{pn}"),
        &format!("an ess_system: the runtime the binding gives ({bp}) runs {what} from its system files, {runs}"),
    );
    let mut spec = Mapping::new();
    spec.insert(s("replicas"), replicas);
    spec.insert(s("selector"), map([("matchLabels", selector.clone())]));
    if state.is_some() {
        spec.insert(s("strategy"), map([("type", s("Recreate"))]));
    }
    spec.insert(s("template"), template);
    out.push(Manifest {
        file: format!("deployment-{ns}-{pn}.yaml"),
        doc: map([
            ("apiVersion", s("apps/v1")),
            ("kind", s("Deployment")),
            ("metadata", meta(pn, Some(ns), pn, prov, None)),
            ("spec", Value::Mapping(spec)),
        ]),
    });
    // The runtime's port when the part has an in port, named after the part when the Service
    // carries the ports of a part beside it too.
    let mut service_ports = Vec::new();
    if !in_ports.is_empty() {
        let mut m = Mapping::new();
        if !beside_ports.is_empty() {
            m.insert(s("name"), s(pn));
        }
        m.insert(s("port"), n(port));
        m.insert(s("targetPort"), n(port));
        service_ports.push(Value::Mapping(m));
    }
    service_ports.extend(beside_ports);
    if service {
        out.push(Manifest {
            file: format!("service-{ns}-{pn}.yaml"),
            doc: map([
                ("apiVersion", s("v1")),
                ("kind", s("Service")),
                ("metadata", meta(pn, Some(ns), pn, prov, None)),
                (
                    "spec",
                    map([("selector", selector), ("ports", list(service_ports))]),
                ),
            ]),
        });
    }
    true
}

/// The system files the binding names for a part. `None` after a refusal.
fn system_files(
    step: &mut Step,
    pp: &str,
    pn: &str,
    p: &Value,
    b: &Value,
    bp: &str,
    base: Option<&Path>,
) -> Option<Files> {
    let obj = format!("{pp}.package");
    let f = b.get("files");
    let dir = f.and_then(|f| str_at(f, &["directory"]));
    let image = f.and_then(|f| str_at(f, &["image"]));
    let one = f.is_some_and(|f| entries(Some(f)).len() == 1);
    match (dir, image, one) {
        (Some(d), None, true) => directory(
            step,
            &obj,
            pn,
            str_at(p, &["package", "domain"]),
            d,
            bp,
            base,
        ),
        (None, Some(i), true) if split_image(i).2.is_some_and(|d| d.starts_with("sha256:")) => {
            Some(Files::Artifact {
                reference: i.to_owned(),
            })
        }
        (None, Some(_), true) => {
            step.refuse(
                &obj,
                "ess_system_files_unbound",
                &format!("ess_system workload {pn}: the artifact of its system files ({bp}.files.image) has no sha256 digest; it is named <ref>@sha256:<hex>"),
            );
            None
        }
        _ => {
            step.refuse(
                &obj,
                "ess_system_files_unbound",
                &format!("ess_system workload {pn}: the binding names its system files in neither form ({bp}.files: {{directory: <path>}} or {{image: <ref>@sha256:<hex>}})"),
            );
            None
        }
    }
}

/// The directory form: the files read, packed into ConfigMaps. `None` after a refusal.
fn directory(
    step: &mut Step,
    obj: &str,
    pn: &str,
    domain: Option<&str>,
    written: &str,
    bp: &str,
    base: Option<&Path>,
) -> Option<Files> {
    let path = if Path::new(written).is_absolute() {
        PathBuf::from(written)
    } else {
        base.unwrap_or(Path::new(".")).join(written)
    };
    let mut read = BTreeMap::new();
    let res = walk(&path, "", &mut read).and_then(|()| {
        if read.is_empty() {
            Err("it holds no file".to_owned())
        } else {
            Ok(())
        }
    });
    if let Err(why) = res {
        step.refuse(
            obj,
            "ess_system_files_unreadable",
            &format!("ess_system workload {pn}: the directory of its system files ({bp}.files.directory: {written}, relative to the binding file) is not read: {why}"),
        );
        return None;
    }
    let total: usize = read.values().map(Vec::len).sum();
    if total > FILES_MAX {
        step.refuse(
            obj,
            "ess_system_files_too_large",
            &format!("ess_system workload {pn}: its system files total {total} bytes; the directory form packs at most {FILES_MAX} bytes into ConfigMaps (the artifact form, an image volume, has no such bound)"),
        );
        return None;
    }
    let mut listing = String::new();
    for (path, data) in &read {
        let d = crate::yaml::sha256(data);
        listing.push_str(&format!("{}  {path}\n", &d["sha256:".len()..]));
    }
    let digest = crate::yaml::sha256(listing.as_bytes());
    let hex = &digest["sha256:".len()..];
    let prefix = format!("{pn}-system-{}", &hex[..12]);
    let mut configmaps: Vec<(String, Mapping, Mapping, usize)> = Vec::new();
    let mut sources: Vec<Vec<Value>> = Vec::new();
    for (i, (path, data)) in read.iter().enumerate() {
        let key = files::key(i, path);
        let (value, utf8) = match std::str::from_utf8(data) {
            Ok(t) => (t.to_owned(), true),
            Err(_) => (crate::yaml::base64_encode(data), false),
        };
        let cost = key.len() + value.len();
        if cost > files::CONFIGMAP_MAX {
            step.refuse(
                obj,
                "ess_system_files_too_large",
                &format!("ess_system workload {pn}: the system file {path} is {} bytes, {cost} with its key; one ConfigMap holds at most {} bytes", data.len(), files::CONFIGMAP_MAX),
            );
            return None;
        }
        let full = configmaps
            .last()
            .is_none_or(|(_, _, _, used)| used + cost > files::CONFIGMAP_MAX);
        if full {
            configmaps.push((
                format!("{prefix}-{}", configmaps.len()),
                Mapping::new(),
                Mapping::new(),
                0,
            ));
            sources.push(Vec::new());
        }
        let last = configmaps.len() - 1;
        let cm = &mut configmaps[last];
        if utf8 {
            cm.1.insert(s(&key), s(&value));
        } else {
            cm.2.insert(s(&key), s(&value));
        }
        cm.3 += cost;
        sources[last].push(map([("key", s(&key)), ("path", s(path))]));
    }
    let volume = map([
        ("name", s(VOLUME)),
        (
            "projected",
            map([(
                "sources",
                list(
                    configmaps
                        .iter()
                        .zip(sources)
                        .map(|((name, ..), items)| {
                            map([(
                                "configMap",
                                map([("name", s(name)), ("items", list(items))]),
                            )])
                        })
                        .collect(),
                ),
            )]),
        ),
    ]);
    let over: Vec<String> = configmaps
        .iter()
        .filter(|(.., used)| *used > CLIENT_APPLY_MAX)
        .map(|(name, .., used)| format!("{name} holds {used} bytes"))
        .collect();
    let apply = if over.is_empty() {
        format!("each ConfigMap holds at most {CLIENT_APPLY_MAX} bytes, so a client-side apply takes it")
    } else {
        format!(
            "{}, over the {CLIENT_APPLY_MAX} bytes of the annotation a client-side apply writes: apply it server-side (kubectl apply --server-side)",
            over.join(", ")
        )
    };
    let note = format!(
        "system files directory {written} ({} files, {total} bytes, {digest}) in {} ConfigMaps of at most {} bytes each, named {pn}-system-<12 hex of the digest>-<n>, immutable, the digest in {DIGEST_KEY}; one projected volume, each file mounted read-only on its own at {MOUNT}/<path> by subPath <path>, so the runtime reads a plain file, not a link into ..data/; a subPath mount does not follow an update of its ConfigMap: new files give ConfigMaps of a new name and a new digest on the pod template, which rolls the pods; {apply}",
        read.len(),
        configmaps.len(),
        files::CONFIGMAP_MAX
    );
    let published = published(&read, domain);
    Some(Files::Directory {
        configmaps,
        volume,
        paths: read.into_keys().collect(),
        published,
        digest,
        note,
    })
}

/// Every regular file below `dir`, by its path relative to the top (`/` between segments).
fn walk(dir: &Path, rel: &str, out: &mut BTreeMap<String, Vec<u8>>) -> Result<(), String> {
    let at = if rel.is_empty() { "." } else { rel };
    let list = std::fs::read_dir(dir).map_err(|e| format!("{at}: {}", e.kind()))?;
    for e in list {
        let e = e.map_err(|e| format!("{at}: {}", e.kind()))?;
        let name = e
            .file_name()
            .into_string()
            .map_err(|_| format!("{at}: a file name that is not UTF-8"))?;
        let path = if rel.is_empty() {
            name.clone()
        } else {
            format!("{rel}/{name}")
        };
        let kind = e.file_type().map_err(|e| format!("{path}: {}", e.kind()))?;
        if kind.is_dir() {
            walk(&e.path(), &path, out)?;
        } else if kind.is_file() {
            let bytes = std::fs::read(e.path()).map_err(|e| format!("{path}: {}", e.kind()))?;
            out.insert(path, bytes);
        } else {
            return Err(format!(
                "{path} is neither a regular file nor a directory (a link is not followed)"
            ));
        }
    }
    Ok(())
}

/// The qualified names of the events the domain files among `read` declare (a YAML file with
/// `domain: <system>.<domain>` and `events: [{name}]`): of the domain `domain` alone when the
/// package names one, else of every domain.
fn published(read: &BTreeMap<String, Vec<u8>>, domain: Option<&str>) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for bytes in read.values() {
        let Ok(v) = serde_norway::from_slice::<Value>(bytes) else {
            continue;
        };
        let Some(q) = str_at(&v, &["domain"]) else {
            continue;
        };
        if domain.is_some_and(|d| q.split_once('.').map(|(_, x)| x) != Some(d)) {
            continue;
        }
        for e in seq(v.get("events")) {
            if let Some(name) = str_at(e, &["name"]) {
                let name = if name.starts_with(&format!("{q}.")) {
                    name.to_owned()
                } else {
                    format!("{q}.{name}")
                };
                out.insert(name);
            }
        }
    }
    out
}

const EVENTS_URL_VAR: &str = "CLOUDSPEC_ESS_EVENTS_URL";
const EVENTS_VAR: &str = "CLOUDSPEC_ESS_EVENTS";
const EVENTS_TIMEOUT_VAR: &str = "CLOUDSPEC_ESS_EVENTS_TIMEOUT_MS";
/// The list form: the consumers' part names as written, in the list's order, joined by commas;
/// each consumer's variables are `CLOUDSPEC_ESS_EVENTS_<NAME>_URL`, `_EVENTS`, `_TIMEOUT_MS`
/// ([`consumer_name`]).
const EVENTS_CONSUMERS_VAR: &str = "CLOUDSPEC_ESS_EVENTS_CONSUMERS";
/// The bounds of `timeout_ms` of an `events` entry, in milliseconds.
const EVENTS_TIMEOUT: std::ops::RangeInclusive<u64> = 1..=30_000;
/// The form of an `events` entry, named in each refusal of one.
const EVENTS_FORM: &str = "{to: {part, port, path?}, events: [<qualified event name>, ...] | \"*\", timeout_ms?: 1 to 30000}: the part beside the runtime that takes the events and its port bound to loopback, an absolute path (default /), the events the runtime delivers, and how long it waits for an answer; events is one such entry, or a list of them, one per consumer part";

/// A consumer of an `events` entry that passed its checks.
struct Consumer<'a> {
    /// The entry: `<binding path>.events`, or `.events[<i>]` in a list.
    at: String,
    part: &'a str,
    url: String,
    /// The names joined by commas, or `*`.
    events: String,
    timeout: Option<u64>,
    /// How the names were judged.
    judged: &'static str,
}

/// An entry refused at `at`, the note naming [`EVENTS_FORM`].
fn refuse_events<T>(step: &mut Step, pn: &str, at: &str, rule: &str, why: String) -> Option<T> {
    step.refuse(
        at,
        rule,
        &format!("ess_system workload {pn}: {why}; {at} is {EVENTS_FORM}"),
    );
    None
}

/// The event delivery the binding names for a part (`ess_runtime.<part>.events`, the form the
/// `ess_runtime` contract states in `events`): a consumer, or a list of them, each a part beside
/// the runtime, one of its ports bound to loopback, and its events. The variables the runtime is
/// given (none without an entry); `None` after a refusal. The single form gives
/// `CLOUDSPEC_ESS_EVENTS_URL`, `_EVENTS` and `_TIMEOUT_MS`; the list form
/// [`EVENTS_CONSUMERS_VAR`] and each consumer's variables, never the single form beside it.
///
/// Refused, the entry named and never a value of another field: `ess_events_form` (another
/// form, an empty list, a timeout outside [`EVENTS_TIMEOUT`]), `ess_events_consumer` (a part
/// not beside the runtime, a port it does not serve or serves on every address; in a list, a
/// consumer whose [`consumer_name`] an earlier one gives, so two on one part),
/// `ess_events_unpublished` (a name the system files declare as no event of the system the part
/// runs; with the artifact form the names are not read) and `ess_events_state_not_durable`:
/// delivery needs the component's state durable, and these manifests keep none (no volume, no
/// claim; a volume of the part is refused) unless the binding gives `state` (`durable`), so
/// without it every entry that passes the rest is refused, its note naming the variables the
/// runtime would be given and the `state` field that would allow them. A consumer of a list is
/// refused at its own index.
fn events(
    step: &mut Step,
    pn: &str,
    b: &Value,
    bp: &str,
    companions: &[(&str, &Value)],
    published: Option<&BTreeSet<String>>,
    durable: bool,
) -> Option<Vec<(String, String)>> {
    let Some(e) = b.get("events") else {
        return Some(Vec::new());
    };
    let ep = format!("{bp}.events");
    let sp = format!("{bp}.state");
    let stated = crate::contracts::packs()
        .get(crate::arch::ess::RUNTIME)
        .is_some_and(|(_, k)| k.events.is_some());
    if !stated {
        return refuse_events(
            step,
            pn,
            &ep,
            "ess_events_form",
            "the ess_runtime contract states no event delivery (events)".into(),
        );
    }
    let Some(list) = e.as_sequence() else {
        let c = consumer(step, pn, e, &ep, companions, published)?;
        let mut vars = vec![
            (EVENTS_URL_VAR.to_owned(), c.url.clone()),
            (EVENTS_VAR.to_owned(), c.events.clone()),
        ];
        if let Some(t) = c.timeout {
            vars.push((EVENTS_TIMEOUT_VAR.to_owned(), t.to_string()));
        }
        return deliver(step, pn, &sp, &c, &vars, None, durable).then_some(vars);
    };
    if list.is_empty() {
        return refuse_events(
            step,
            pn,
            &ep,
            "ess_events_form",
            "the list names no consumer: the runtime would deliver to none; name one entry per consumer, or leave events out".into(),
        );
    }
    let mut consumers = Vec::new();
    let mut ok = true;
    for (i, x) in list.iter().enumerate() {
        match consumer(step, pn, x, &format!("{ep}[{i}]"), companions, published) {
            Some(c) => consumers.push(c),
            None => ok = false,
        }
    }
    if !ok {
        return None;
    }
    let mut seen: BTreeMap<String, (usize, &str)> = BTreeMap::new();
    for (i, c) in consumers.iter().enumerate() {
        let name = consumer_name(c.part);
        if let Some((j, other)) = seen.get(&name) {
            refuse_events::<()>(
                step,
                pn,
                &c.at,
                "ess_events_consumer",
                format!(
                    "{} would be given the variables CLOUDSPEC_ESS_EVENTS_{name}_*, as {other} is at {ep}[{j}]: the runtime tells its consumers apart by these names, so a part takes the events once; name each part in one entry",
                    c.part
                ),
            );
            ok = false;
        } else {
            seen.insert(name, (i, c.part));
        }
    }
    if !ok {
        return None;
    }
    let parts: Vec<&str> = consumers.iter().map(|c| c.part).collect();
    let head = (EVENTS_CONSUMERS_VAR.to_owned(), parts.join(","));
    let mut out = vec![head.clone()];
    for c in &consumers {
        let name = consumer_name(c.part);
        let var = |k: &str| format!("CLOUDSPEC_ESS_EVENTS_{name}_{k}");
        let mut vars = vec![
            (var("URL"), c.url.clone()),
            (var("EVENTS"), c.events.clone()),
        ];
        if let Some(t) = c.timeout {
            vars.push((var("TIMEOUT_MS"), t.to_string()));
        }
        ok &= deliver(step, pn, &sp, c, &vars, Some(&head), durable);
        out.extend(vars);
    }
    if !ok {
        return None;
    }
    step.mapped(
        &ep,
        &format!("env {EVENTS_CONSUMERS_VAR}"),
        &format!(
            "the runtime delivers to each consumer on its own, {}={}: each with its own URL, events and timeout, its own position, its own retry and its own commit order per component, so a consumer that fails holds back only its own delivery; at least once per consumer (the ess_runtime contract, events.consumers); the variables of a consumer are named by its part in upper case with - as _",
            head.0, head.1
        ),
    );
    Some(out)
}

/// One `events` entry at `ep`, checked: its consumer, or `None` after a refusal.
fn consumer<'a>(
    step: &mut Step,
    pn: &str,
    e: &'a Value,
    ep: &str,
    companions: &[(&str, &Value)],
    published: Option<&BTreeSet<String>>,
) -> Option<Consumer<'a>> {
    let refuse = |step: &mut Step, rule: &str, why: String| refuse_events(step, pn, ep, rule, why);
    if !e.is_mapping() {
        return refuse(step, "ess_events_form", "the entry is no map".into());
    }
    let extra: Vec<&str> = entries(Some(e))
        .into_iter()
        .map(|(k, _)| k)
        .filter(|k| !matches!(*k, "to" | "events" | "timeout_ms"))
        .collect();
    if !extra.is_empty() {
        return refuse(
            step,
            "ess_events_form",
            format!("it holds {}, which it does not take", extra.join(", ")),
        );
    }
    let to = e.get("to").filter(|t| t.is_mapping());
    let to_extra = to.is_some_and(|t| {
        entries(Some(t))
            .iter()
            .any(|(k, _)| !matches!(*k, "part" | "port" | "path"))
    });
    let part = to.and_then(|t| str_at(t, &["part"]));
    let port = to.and_then(|t| t.get("port")).filter(|x| {
        x.as_u64().is_some_and(|n| (1..=65535).contains(&n))
            || x.as_str().is_some_and(|s| !s.is_empty())
    });
    let (Some(part), Some(port), false) = (part, port, to_extra) else {
        return refuse(
            step,
            "ess_events_form",
            "to is missing, is no map, names no part or no port, or holds a field other than part, port and path".into(),
        );
    };
    let path = match to.and_then(|t| t.get("path")) {
        None => "/",
        Some(x) => match x.as_str().filter(|p| {
            p.starts_with('/') && !p.chars().any(|c| c.is_whitespace() || c == '?' || c == '#')
        }) {
            Some(p) => p,
            None => {
                return refuse(
                    step,
                    "ess_events_form",
                    "to.path is no absolute path (it starts with /, with no white space, query or fragment)".into(),
                )
            }
        },
    };
    let names: Option<Vec<&str>> = match e.get("events") {
        Some(Value::String(x)) if x == "*" => None,
        Some(Value::Sequence(xs)) if xs.is_empty() => {
            return refuse(
                step,
                "ess_events_form",
                "events is an empty list: the runtime would deliver nothing; name the events, or \"*\" for every event".into(),
            )
        }
        Some(Value::Sequence(xs)) => {
            let list: Vec<&str> = xs.iter().filter_map(Value::as_str).collect();
            let qualified = |x: &&str| {
                x.contains('.') && !x.starts_with('.') && !x.ends_with('.')
                    && !x.chars().any(char::is_whitespace)
            };
            let distinct: BTreeSet<&&str> = list.iter().collect();
            if list.len() != xs.len() || !list.iter().all(qualified) || distinct.len() != list.len()
            {
                return refuse(
                    step,
                    "ess_events_form",
                    "events holds an entry that is no qualified event name (<system>.<domain>.<event>), or one name twice".into(),
                );
            }
            Some(list)
        }
        _ => {
            return refuse(
                step,
                "ess_events_form",
                "events is missing, or neither a list of qualified event names nor \"*\"".into(),
            )
        }
    };
    let timeout = match e.get("timeout_ms") {
        None => None,
        Some(x) => match x.as_u64().filter(|t| EVENTS_TIMEOUT.contains(t)) {
            Some(t) => Some(t),
            None => {
                return refuse(
                    step,
                    "ess_events_form",
                    "timeout_ms is no whole number of milliseconds from 1 to 30000".into(),
                )
            }
        },
    };
    let Some((_, consumer)) = companions.iter().find(|(n, _)| *n == part) else {
        return refuse(
            step,
            "ess_events_consumer",
            format!("{part} is no part beside {pn}: the runtime delivers on loopback, to a container of its own pod"),
        );
    };
    let served = super::served(consumer).unwrap_or_default();
    let entry = seq(consumer.get("ports")).iter().find(|x| match port {
        Value::String(name) => str_at(x, &["name"]) == Some(name.as_str()),
        _ => x.as_u64().or_else(|| super::tcp(x)) == port.as_u64(),
    });
    let number = entry.and_then(|x| x.as_u64().or_else(|| super::tcp(x)));
    let shown = text(port).unwrap_or_default();
    let Some(number) = number else {
        return refuse(
            step,
            "ess_events_consumer",
            format!("{part} serves no TCP port {shown}"),
        );
    };
    if !served.lo.contains(&number) {
        return refuse(
            step,
            "ess_events_consumer",
            format!("{part} serves port {shown} ({number}) on every address, not bound to loopback: the events would be open to every caller of the pod; deliver to a port bound to loopback"),
        );
    }
    let judged = match (&names, published) {
        (Some(list), Some(set)) => {
            let unknown: Vec<&str> = list
                .iter()
                .filter(|x| !set.contains(**x))
                .copied()
                .collect();
            if !unknown.is_empty() {
                step.refuse(
                    ep,
                    "ess_events_unpublished",
                    &format!(
                        "ess_system workload {pn}: {} {} no event the system files of {pn} declare ({} declared); the runtime delivers published events of the system it runs alone",
                        unknown.join(", "),
                        if unknown.len() == 1 { "is" } else { "are" },
                        set.len()
                    ),
                );
                return None;
            }
            "each name is an event the system files declare"
        }
        (Some(_), None) => {
            "the names are not judged: the system files are an artifact this run does not read"
        }
        (None, _) => "every event the system publishes",
    };
    Some(Consumer {
        at: ep.to_owned(),
        part,
        url: format!("http://127.0.0.1:{number}{path}"),
        events: names.as_ref().map_or("*".to_owned(), |l| l.join(",")),
        timeout,
        judged,
    })
}

/// The variable part of a consumer's variables in the list form: its part name in upper case,
/// `-` as `_` (`audit-log` is `AUDIT_LOG`).
fn consumer_name(part: &str) -> String {
    part.to_ascii_uppercase().replace('-', "_")
}

/// The variables `vars` of the consumer `c` mapped at its entry, or with `durable` false the
/// entry refused (`ess_events_state_not_durable`), its note naming `head` (the list form's
/// consumers) and `vars`. Whether it was mapped.
fn deliver(
    step: &mut Step,
    pn: &str,
    sp: &str,
    c: &Consumer,
    vars: &[(String, String)],
    head: Option<&(String, String)>,
    durable: bool,
) -> bool {
    let shown = |head: Option<&(String, String)>| -> String {
        head.into_iter()
            .chain(vars)
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let Consumer {
        at, part, judged, ..
    } = c;
    if !durable {
        step.refuse(
            at,
            "ess_events_state_not_durable",
            &format!(
                "ess_system workload {pn}: the binding asks the runtime to deliver events to {part} ({}; {judged}), and delivery needs the component's state durable (the ess_runtime contract, events.state): without {sp} ({STATE_FORM}) these manifests keep no state of the runtime durable, no volume and no claim (a volume of the part is refused), so a restarted runtime would deliver new events under positions the consumer has seen; give {sp} and the runtime keeps its state on a claim",
                shown(head)
            ),
        );
        return false;
    }
    let names_to: Vec<&str> = vars.iter().map(|(k, _)| k.as_str()).collect();
    step.mapped(
        at,
        &format!("env {}", names_to.join(", ")),
        &format!(
            "the runtime POSTs each event it is told to deliver to {part}, a container of its own pod, one event per request, {}; {judged}; at least once, in commit order per component, retried without end (the ess_runtime contract, events); its state is durable on the claim of {sp}",
            shown(None)
        ),
    );
    true
}

/// The durable state the binding names for a part (`ess_runtime.<part>.state`, the form the
/// `ess_runtime` contract states in `state`): `Some(None)` without an entry, `None` after a
/// refusal. Refused at the entry: `ess_state_form` (the contract states no state, the entry is
/// no map, holds another field or no size), `ess_state_size` (a size that is no Kubernetes
/// quantity above zero), `ess_state_storage_class` (a class that is no DNS subdomain); at the
/// part: `ess_state_replicas` (more than one replica, or a scale rule above one).
fn state(step: &mut Step, pn: &str, p: &Value, b: &Value, bp: &str) -> Option<Option<State>> {
    let Some(v) = b.get("state") else {
        return Some(None);
    };
    let sp = format!("{bp}.state");
    let refuse = |step: &mut Step, rule: &str, why: String| {
        step.refuse(
            &sp,
            rule,
            &format!("ess_system workload {pn}: {why}; {sp} is {STATE_FORM}"),
        );
        None
    };
    let stated = crate::contracts::packs()
        .get(crate::arch::ess::RUNTIME)
        .is_some_and(|(_, k)| k.state);
    if !stated {
        return refuse(
            step,
            "ess_state_form",
            "the ess_runtime contract states no durable state (state)".into(),
        );
    }
    if !v.is_mapping() {
        return refuse(step, "ess_state_form", "the entry is no map".into());
    }
    let extra: Vec<&str> = entries(Some(v))
        .into_iter()
        .map(|(k, _)| k)
        .filter(|k| !matches!(*k, "size" | "storage_class"))
        .collect();
    if !extra.is_empty() {
        return refuse(
            step,
            "ess_state_form",
            format!("it holds {}, which it does not take", extra.join(", ")),
        );
    }
    let Some(size) = v.get("size") else {
        return refuse(step, "ess_state_form", "it names no size".into());
    };
    let Some(size) = text(size).filter(|x| crate::config::quantity(x)) else {
        return refuse(
            step,
            "ess_state_size",
            "the size is no Kubernetes quantity above zero (a number with no sign, then no suffix, Ki, Mi, Gi, Ti, Pi, Ei, n, u, m, k, M, G, T, P, E or an exponent)".into(),
        );
    };
    let class = match v.get("storage_class") {
        None => None,
        Some(c) => match c.as_str().filter(|x| crate::config::dns_name(x)) {
            Some(c) => Some(c.to_owned()),
            None => {
                return refuse(
                    step,
                    "ess_state_storage_class",
                    "the storage class is no DNS subdomain (lower-case letters, digits and -, in labels joined by dots, at most 253 characters)".into(),
                )
            }
        },
    };
    let replicas = at(p, &["replicas"]).and_then(Value::as_u64).unwrap_or(1);
    let scaled = p
        .get("scale")
        .and_then(|sc| at(sc, &["max"]))
        .and_then(Value::as_u64)
        .filter(|m| *m > 1);
    if replicas > 1 || scaled.is_some() {
        let mut why = Vec::new();
        if replicas > 1 {
            why.push(format!("it runs {replicas} replicas"));
        }
        if let Some(m) = scaled {
            why.push(format!("a scale rule runs it up to {m}"));
        }
        let object = if replicas > 1 { "replicas" } else { "scale" };
        step.refuse(
            &format!("parts.{pn}.{object}"),
            "ess_state_replicas",
            &format!("ess_system workload {pn}: with {sp} the runtime keeps its state in one directory on a claim read-write once, and one runtime per directory (the ess_runtime contract, state), but {}: run one replica and no scale rule above one", why.join(" and ")),
        );
        return None;
    }
    Some(Some(State { size, class }))
}

/// Refuse each `ess_system` part whose binding gives `state` and whose `replicas` a search may
/// change (`{value, vary}`) as `ess_state_replicas`: a candidate with more than one replica would
/// put two runtimes on one state directory. `marked` is the architecture before its values are
/// put in place; a value above one is refused by the lowering already.
pub fn varied(step: &mut Step, marked: &Value, binding: Option<&Value>) {
    for (pn, p) in entries(marked.get("parts")) {
        let stated = binding
            .and_then(|b| at(b, &["ess_runtime", pn, "state"]))
            .is_some();
        let Some((value, _)) = p.get("replicas").and_then(crate::marked::parts) else {
            continue;
        };
        if !stated || !crate::arch::ess::is(p) || value.as_u64().is_some_and(|n| n > 1) {
            continue;
        }
        step.refuse(
            &format!("parts.{pn}.replicas"),
            "ess_state_replicas",
            &format!("ess_system workload {pn}: with binding.ess_runtime.{pn}.state the runtime keeps its state in one directory on a claim read-write once, and one runtime per directory (the ess_runtime contract, state), but a search may change its replicas: write one replica, not a value a search varies"),
        );
    }
}

/// An HTTP field name (RFC 9110 token): letters, digits and ``!#$%&'*+-.^_`|~``.
fn token(x: &str) -> bool {
    !x.is_empty()
        && x.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b))
}

/// The trusted caller the binding names: the two headers, the Secret and its key. `None` after
/// a refusal. No note names a value: a field other than the four is named by its key alone.
fn trusted_caller(
    step: &mut Step,
    pn: &str,
    p: &Value,
    b: &Value,
    bp: &str,
    ns: &str,
) -> Option<Caller> {
    let tp = format!("{bp}.trusted_caller");
    let form = "{caller_header, secret_header, secret, key?}: the header the caller reaches the runtime in (one JSON object, the ess_runtime contract's trusted_caller), the header the shared secret reaches it in, two different HTTP field names, and the Secret, one of the part's secrets, whose key holds the shared secret";
    let unbound = |step: &mut Step, why: String| {
        step.refuse(
            &tp,
            "ess_trusted_caller_unbound",
            &format!("ess_system workload {pn}: {why}; {tp} is {form}"),
        );
        None
    };
    let Some(t) = b.get("trusted_caller").filter(|t| t.is_mapping()) else {
        return unbound(step, "the binding names no trusted caller".into());
    };
    let extra: Vec<&str> = entries(Some(t))
        .into_iter()
        .map(|(k, _)| k)
        .filter(|k| {
            !matches!(
                *k,
                "caller_header" | "secret_header" | "secret" | "key" | "header"
            )
        })
        .collect();
    if !extra.is_empty() {
        step.refuse(
            &tp,
            "ess_trusted_caller_value",
            &format!("ess_system workload {pn}: {tp} holds {}, which it does not take: a binding names the headers and the Secret, never a value; the Secret holds the value", extra.join(", ")),
        );
        return None;
    }
    if t.get("header").is_some() {
        return unbound(
            step,
            "it holds header, the earlier form of one header carrying the secret: the runtime takes the caller and the shared secret in two headers, named by caller_header and secret_header".into(),
        );
    }
    let mut headers = Vec::new();
    for field in ["caller_header", "secret_header"] {
        match str_at(t, &[field]).filter(|h| token(h)) {
            Some(h) => headers.push(h),
            None => return unbound(step, format!("{field} is missing or no HTTP field name")),
        }
    }
    let (caller_header, secret_header) = (headers[0], headers[1]);
    if caller_header.eq_ignore_ascii_case(secret_header) {
        return unbound(
            step,
            "caller_header and secret_header name one field (a field name is case-insensitive): the caller and the shared secret are two headers".into(),
        );
    }
    let Some(secret) = str_at(t, &["secret"]).filter(|x| crate::config::secret_name(x)) else {
        return unbound(step, "the Secret is missing or no secret name".into());
    };
    let key = match t.get("key") {
        None => TOKEN_KEY,
        Some(k) => match k.as_str().filter(|k| crate::config::secret_key(k)) {
            Some(k) => k,
            None => return unbound(step, "the key is no key of a secret".into()),
        },
    };
    if !seq(p.get("secrets"))
        .iter()
        .any(|x| x.as_str() == Some(secret))
    {
        return unbound(
            step,
            format!("Secret {ns}/{secret} is not one of the part's secrets: the architecture declares every Secret its manifests name"),
        );
    }
    Some(Caller {
        caller_header: caller_header.to_owned(),
        secret_header: secret_header.to_owned(),
        secret: secret.to_owned(),
        key: key.to_owned(),
    })
}

/// A configuration value as the text of its variable.
fn value_text(v: &Value) -> Option<String> {
    match v {
        Value::String(t) => Some(t.clone()),
        Value::Number(x) => Some(x.to_string()),
        Value::Bool(x) => Some(x.to_string()),
        _ => None,
    }
}

/// The part's configuration as variables, in document order: the binding's value, else the
/// part's; an entry not required and given neither is not written. `None` after a refusal.
fn configuration(
    step: &mut Step,
    pp: &str,
    pn: &str,
    p: &Value,
    b: &Value,
    bp: &str,
) -> Option<Vec<(String, String)>> {
    let given = b.get("configuration");
    let list = seq(p.get("configuration"));
    let mut ok = true;
    let mut out = Vec::new();
    let (mut from_part, mut from_binding, mut unset) = (0, 0, 0);
    for (i, x) in list.iter().enumerate() {
        let name = str_at(x, &["name"]).unwrap_or("");
        let t = str_at(x, &["type"]).unwrap_or("");
        if !crate::config::variable(name) || name.starts_with(RESERVED) {
            step.refuse(
                &format!("{pp}.configuration[{i}].name"),
                "ess_configuration_env_name",
                &format!("ess_system workload {pn}: the configuration entry {name} is written as an environment variable under its name, and the name is no variable name (a letter or _, then letters, digits and _) or starts with {RESERVED}, which the generator writes itself"),
            );
            ok = false;
            continue;
        }
        let bound = given.and_then(|g| g.get(name));
        let value = match bound {
            Some(v) => {
                let text = value_text(v).filter(|_| crate::arch::ess::of_type(t, v));
                if text.is_none() {
                    step.refuse(
                        &format!("{bp}.configuration.{name}"),
                        "ess_configuration_binding_value",
                        &format!("ess_system workload {pn}: the binding's value of the configuration entry {name} is not of its type {t}"),
                    );
                    ok = false;
                    continue;
                }
                from_binding += 1;
                text
            }
            None => x
                .get("value")
                .and_then(value_text)
                .inspect(|_| from_part += 1),
        };
        match value {
            Some(v) => out.push((name.to_owned(), v)),
            None if x.get("required").and_then(Value::as_bool) == Some(true) => {
                step.refuse(
                    &format!("{pp}.configuration[{i}]"),
                    "ess_configuration_unbound",
                    &format!("ess_system workload {pn}: the configuration entry {name} is required and has no value, from the part nor from the binding ({bp}.configuration.{name})"),
                );
                ok = false;
            }
            None => unset += 1,
        }
    }
    let names: Vec<&str> = list.iter().filter_map(|x| str_at(x, &["name"])).collect();
    for (k, _) in entries(given) {
        if !names.contains(&k) {
            step.loss(
                &format!("{bp}.configuration.{k}"),
                None,
                &format!("names no configuration entry of {pn}: not written"),
            );
        }
    }
    if !ok {
        return None;
    }
    if !list.is_empty() {
        step.mapped(
            &format!("{pp}.configuration"),
            "env",
            &format!("each entry as env[].value under its name, in document order: {from_part} from the part, {from_binding} from the binding ({bp}.configuration); {unset} not required and given no value, not written: the runtime's default"),
        );
    }
    Some(out)
}
