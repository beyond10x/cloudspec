//! The rules of the architecture check on the constructs of a host and its scopes, beside the
//! field rules of `mod.rs`:
//!
//! - `run_as_missing`: a workload of kind `process` under isolation `none` with no
//!   `run_as: {user}` (`story:workload-process-daemon`);
//! - `placement_form`: a scope `placement` that is not `{host: <name>}`, `{pool: <name>,
//!   lease: {max_hours: <n >= 1>}}` (lease optional) (`story:scope-placement`) or `{pools:
//!   [<name>, ...], lease?}`, distinct names, the first the default (`story:scope-node-pools`);
//!   `pool` and `pools` on one scope are refused;
//! - `host_path_relative`: a workload `volumes` entry whose `host_path` is not absolute, or whose
//!   `mount` is neither `same` nor absolute (`story:host-path-volume`);
//! - `socket_cross_scope`: a link whose `to_port` names a `unix` or `fifo` port of its target,
//!   from a part outside the target's scope (`story:socket-ports`); such a link needs no
//!   `protocol`;
//! - `data_protocol`: a link with `data` (push, pull or both) on a protocol that moves no data
//!   set, or on none (`story:data-links`);
//! - `unknown_parity_scope`: a `parity` naming a scope no scope part declares, and `parity_form`:
//!   a parity with fewer than two scopes, no fact, or another form (`story:scope-parity`);
//! - `deployer_path_without_deployer`: a path relative to the deploying user (`${runtime_dir}/…`,
//!   `${home}/…`; a socket path, a `host_path` or a `mount`), or a word of `command` or an
//!   `environment` value naming `${runtime_dir}` or `${home}` anywhere, on a workload whose
//!   `run_as.user` is not `deployer` (`story:generate-out-systemd`,
//!   `story:systemd-unit-fidelity`); such a path counts as absolute otherwise;
//! - `activation_form`: `activation` on a port that is no unix or fifo port;
//! - `image_digest_missing`: a workload's `image` or its package's `runtime.image` that does not
//!   end in `@sha256:<64 hex>` (`story:image-digest-required`); a local image by tag is a matter
//!   of the binding (`target.images: local`) or of the command line (`--image-tag`);
//! - `agent_digest_missing`: an agent workload with no `package.agent.digest` of the form
//!   `sha256:<64 hex>`, or with a `package.runtime` that names neither `image` nor `role`, one
//!   finding per setting, named in its path (`story:agent-workload-kind`);
//! - `check_form`: a check with a field its kind does not take: a `path` or a `command` on a
//!   `tcp` check (`story:check-kind-tcp`); a kind outside `http`, `tcp`, `exec` and `role` is
//!   `unknown_value`;
//! - `port_published_twice`: two TCP ports of one workload that callers reach on one number
//!   (`published`, else the served number), one of them published (`story:port-published`);
//! - `instance_without_per`: `${instance}` in a word of a workload that has no `per`
//!   (`story:systemd-unit-fidelity`);
//! - `unknown_value` also for an `upgrade` that is neither `restart` nor `{reload: {signal,
//!   new_pid?}}`, for `limits`, `priority`, `stop`, `prestart`, `restart` or `environment_files`
//!   of another form (`limits` also on a service or an agent) and a `per` on a process that
//!   names no scope part,
//!   and for a `volumes` entry that is no `{host_path, mount, mode: ro | rw}`, and
//!   for a served port with no single address (`tcp`, `port`, `unix`, `fifo`), a relative
//!   socket path, a `bind` on a socket or an `activation` other than `none` or `socket`, a
//!   `published` on a socket or a loopback port or outside 1-65535, a link `to_port` naming the
//!   served number of a port published on another, and
//!   for an `environment` that is no map from a variable name to a scalar or `{secret, key?}`
//!   (on a service, an agent or a process), an `args` that is no list of strings and a
//!   `secret_files` entry that is no `{secret, key?, path}`, and for a group whose `in` names a
//!   part that is neither a scope nor a group (`story:subsystem-groups`);
//! - `secret_file_relative`: a `secret_files` path that is not absolute, and
//!   `secret_file_path_twice`: two secret files of one workload on one path
//!   (`story:workload-config-env-args`), and `secret_file_path_not_admitted`: an absolute path
//!   outside the admitted paths of `cloud.secrets.DeliveryTarget`;
//! - `secret_name_form`: a secret a workload names (in `secrets`, an `environment` variable or a
//!   secret file) that is no DNS label, and `secret_key_form`: a `key` that is no file name
//!   (`story:secrets-refined`);
//! - `scratch_path_form`: a `scratch` that is no list of `{path, size?, medium?: disk | memory}`
//!   or an entry with a path that is not absolute, `scratch_path_twice`: two scratch directories
//!   of one workload on one path, and `scratch_path_overlaps`: a scratch path equal to, inside or
//!   holding a secret file, a host directory or the mount of a volume per instance of the
//!   workload or `in` it (`story:workload-scratch-directories`); a scratch path relative to the deploying
//!   user is `deployer_path_without_deployer` as the other paths are;
//! - `spread_single_instance`: a required `spread` on a service, an agent or a frontend of one
//!   instance; a spread that is no `{over: node | zone, required?: <bool>}` is `unknown_value`
//!   (`story:workload-spread`);
//! - `node_pool_outside_scope`: a `node.pool` on a service, an agent or a frontend that its scope
//!   does not allow: any pool in a scope placed on a host, another pool in a scope placed on a
//!   pool, a pool not among a scope's `pools`; a node requirement that is no `{arch?: amd64 | arm64, pool?: <name>}` (at least one) is
//!   `unknown_value` (`story:workload-node-requirements`), and so is a `node.apart` that is no
//!   list of distinct classes (`apart.rs`, `story:workload-node-separation`);
//! - `unknown_value` also for a port below HTTP (`udp`, `tcp_udp`, `udp_range`) with a number
//!   outside 1-65535, a range that is no `[first, last]` with `first <= last`, or a `bind` or a
//!   `published`, for a `from` other than `any` or on a port that is no `udp_range`
//!   (`story:beside-udp-range`), and for an endpoint `layer` other than `l4` or `l7` or a `dedicated` that is no
//!   bool (`story:l4-media-endpoints`), and for a `node_address` endpoint whose `layer`
//!   is not `l4` or that is `dedicated`;
//! - `node_address_without_host_network`: a `node_address` endpoint (callers reach the
//!   workload it leads to at the address of the node that runs it) with a link to a part that is
//!   no workload on the host network (`network: host`), or with no link from it at all
//!   (`story:node-address-endpoint`);
//! - `endpoint_host_form`: an endpoint `host` that is no DNS name, and
//!   `endpoint_host_path_twice`: two endpoints of layer l7 on one host (the `host`, else the part
//!   name) and one path (the route `path` of a part its links reach, else `/`)
//!   (`story:endpoint-host`);
//! - `reach_pods_form`: a `reach.pods` that is no `{namespace, labels}` with a namespace name and
//!   at least one label of a valid key and value, one beside another way of reaching the part
//!   (`address`, `name`), or one on a part that is not external
//!   (`story:udp-range-peer-by-pods`).

use serde_norway::Value;

use super::Checker;
use crate::arch::format::block_of;
use crate::yaml::{entries, seq, str_at, text};

/// A value as written, or the `value` of a `{value, vary}`.
fn given(v: &Value) -> &Value {
    v.get("value").unwrap_or(v)
}

/// A signal's name without the SIG prefix: upper-case letters and digits (`HUP`, `USR2`).
fn signal(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with("SIG")
        && s.chars()
            .all(|ch| ch.is_ascii_uppercase() || ch.is_ascii_digit())
}

/// `reach_pods_form`: an external part reached as pods of the cluster outside the architecture
/// names them as [`crate::generate::network::pods_form`] takes them, and in no other way beside.
pub(super) fn reach(c: &mut Checker, pn: &str, p: &Value) {
    const RULE: &str = "reach_pods_form";
    let Some(pods) = p.get("reach").and_then(|r| r.get("pods")) else {
        return;
    };
    let at = format!("parts.{pn}.reach.pods");
    let external = p.get("external").and_then(Value::as_bool) == Some(true);
    let others: Vec<&str> = entries(p.get("reach"))
        .into_iter()
        .map(|(k, _)| k)
        .filter(|k| *k != "pods")
        .collect();
    let why = if !external {
        Some(format!(
            "{pn} is no external part; pods outside the architecture reach an external part"
        ))
    } else if !others.is_empty() {
        Some(format!(
            "pods together with {} on one part; an external part is reached as pods or at an address, never both",
            others.join(" and ")
        ))
    } else {
        crate::generate::network::pods_form(pods).err()
    };
    if let Some(why) = why {
        c.add(RULE, pn, &at, format!("{at}: {why}"));
    }
}

/// The rules on one part whose block and kind the format knows.
pub(super) fn part(c: &mut Checker, pn: &str, p: &Value, parts: &[(&str, &Value)]) {
    let pp = format!("parts.{pn}");
    if block_of(p) == Some("workloads") && str_at(p, &["kind"]) == Some("process") {
        process(c, pn, &pp, p);
        if let Some(s) = str_at(p, &["per"]) {
            let scope = parts
                .iter()
                .any(|(n, x)| *n == s && block_of(x) == Some("scope"));
            let known = parts.iter().any(|(n, _)| *n == s);
            if known && !scope {
                c.add(
                    "unknown_value",
                    pn,
                    &format!("{pp}.per"),
                    format!("{pp}.per: {s} is no scope part; a process runs once per instance of a scope"),
                );
            }
        }
    }
    if block_of(p) == Some("workloads") && matches!(str_at(p, &["kind"]), Some("service" | "agent"))
    {
        fidelity(c, pn, &pp, p, &["limits"]);
    }
    if block_of(p) == Some("workloads")
        && matches!(str_at(p, &["kind"]), Some("service" | "agent" | "frontend"))
        && p.get("spread").is_some()
    {
        spread_rule(c, pn, &pp, p);
    }
    if block_of(p) == Some("workloads")
        && matches!(str_at(p, &["kind"]), Some("service" | "agent" | "frontend"))
        && p.get("node").is_some()
    {
        node_rule(c, pn, &pp, p, parts);
    }
    if block_of(p) == Some("workloads") && p.get("external").and_then(Value::as_bool) != Some(true)
    {
        images(c, pn, &pp, p);
        if str_at(p, &["kind"]) == Some("agent") {
            agent_digests(c, pn, &pp, p);
        }
    }
    if block_of(p) == Some("workloads") {
        if let Some(v) = p.get("volumes") {
            volumes(c, pn, &pp, v);
        }
        secret_refs(c, pn, &pp, p);
        if matches!(str_at(p, &["kind"]), Some("service" | "agent" | "process")) {
            config(c, pn, &pp, p);
        }
        if p.get("scratch").is_some() {
            scratch(c, pn, &pp, p, parts);
        }
        ports(c, pn, &pp, p);
        checks(c, pn, &pp, p);
        deployer_paths(c, pn, &pp, p);
        if p.get("per").is_none() {
            for (path, v) in instance_words(&pp, p) {
                c.add(
                    "instance_without_per",
                    pn,
                    &path,
                    format!("{path}: {v} names ${{instance}}, the instance of the scope a workload runs per; this workload declares no per"),
                );
            }
        }
    }
    if block_of(p) == Some("scope") {
        if let Some(v) = p.get("placement") {
            placement(c, pn, &pp, v);
        }
    }
    if block_of(p) == Some("endpoints") {
        endpoint(c, pn, &pp, p);
    }
    if super::groups::is_group(p) {
        if let Some(i) = str_at(p, &["in"]) {
            let holder = parts.iter().find(|(n, _)| *n == i).map(|(_, x)| *x);
            if let Some(h) = holder {
                if block_of(h) != Some("scope") && !super::groups::is_group(h) {
                    c.add(
                        "unknown_value",
                        pn,
                        &format!("{pp}.in"),
                        format!("{pp}.in: {i} is no scope and no group; a group sits in a scope, in another group or at the top"),
                    );
                }
            }
        }
    }
}

/// The layers of an endpoint's listener (`story:l4-media-endpoints`): `l4`, a transport that
/// forwards its packets; `l7`, an application protocol (the default).
pub const ENDPOINT_LAYERS: [&str; 2] = ["l4", "l7"];

/// An endpoint's `layer` is one of [`ENDPOINT_LAYERS`] and its `dedicated` a bool
/// (`unknown_value` otherwise).
fn endpoint(c: &mut Checker, pn: &str, pp: &str, p: &Value) {
    if let Some(v) = p.get("layer") {
        if !v.as_str().is_some_and(|l| ENDPOINT_LAYERS.contains(&l)) {
            c.add(
                "unknown_value",
                pn,
                &format!("{pp}.layer"),
                format!("{pp}.layer: l4 (a transport listener that forwards packets) or l7 (an application protocol)"),
            );
        }
    }
    if p.get("dedicated").is_some_and(|v| !v.is_bool()) {
        c.add(
            "unknown_value",
            pn,
            &format!("{pp}.dedicated"),
            format!("{pp}.dedicated: true (a load balancer of its own) or false"),
        );
    }
}

/// Whether a part is a `node_address` endpoint: callers reach the workload it leads to
/// at the address of the node that runs it (`story:node-address-endpoint`).
pub fn node_address(p: &Value) -> bool {
    block_of(p) == Some("endpoints") && str_at(p, &["visibility"]) == Some("node_address")
}

/// `node_address_without_host_network`: a `node_address` endpoint with a link to a part
/// that is no workload on the host network, or with no link from it; `unknown_value` for its
/// `layer` other than `l4` and for `dedicated: true`.
pub(super) fn node_addresses(c: &mut Checker, doc: &Value, parts: &[(&str, &Value)]) {
    let links = seq(doc.get("links"));
    for (pn, p) in parts.iter().filter(|(_, p)| node_address(p)) {
        let pp = format!("parts.{pn}");
        if str_at(p, &["layer"]) != Some("l4") {
            c.add(
                "unknown_value",
                pn,
                &format!("{pp}.layer"),
                format!("{pp}.layer: a node_address endpoint is reached at a node's address on a transport port: layer l4"),
            );
        }
        if p.get("dedicated").and_then(Value::as_bool) == Some(true) {
            c.add(
                "unknown_value",
                pn,
                &format!("{pp}.dedicated"),
                format!("{pp}.dedicated: a node_address endpoint has no load balancer of its own"),
            );
        }
        let targets: Vec<(usize, &str)> = links
            .iter()
            .enumerate()
            .filter(|(_, l)| str_at(l, &["from"]) == Some(pn))
            .filter_map(|(i, l)| str_at(l, &["to"]).map(|t| (i, t)))
            .collect();
        if targets.is_empty() {
            c.add(
                "node_address_without_host_network",
                pn,
                &pp,
                format!("{pp}: a node_address endpoint leads to a workload on the host network; no link starts at {pn}"),
            );
        }
        for (i, t) in targets {
            let host = parts.iter().any(|(n, x)| {
                *n == t
                    && block_of(x) == Some("workloads")
                    && str_at(x, &["network"]) == Some("host")
            });
            if !host {
                c.add(
                    "node_address_without_host_network",
                    pn,
                    &format!("links[{i}]"),
                    format!("links[{i}]: {pn} is reached at a node's address, and {t} does not run on its node's network (network: host): no node address reaches it"),
                );
            }
        }
    }
}

/// The host of an endpoint (`story:endpoint-host`): its `host`, else its part name. `None` when
/// the part is no endpoint or its `host` is no text.
pub fn endpoint_host<'a>(pn: &'a str, p: &'a Value) -> Option<&'a str> {
    if block_of(p) != Some("endpoints") {
        return None;
    }
    match p.get("host") {
        None => Some(pn),
        Some(h) => h.as_str(),
    }
}

/// Whether an endpoint is a listener of an application protocol (`layer: l7`, the default) that
/// is not reached at a node's address: the endpoints a host and path route to.
pub fn routed(p: &Value) -> bool {
    block_of(p) == Some("endpoints")
        && !node_address(p)
        && str_at(p, &["layer"]).unwrap_or("l7") == "l7"
}

/// The paths an endpoint routes: the route `path` of each part its links reach, `/` for a part
/// without one, and `/` for an endpoint no link leaves.
fn endpoint_paths<'a>(links: &'a [Value], parts: &[(&str, &'a Value)], pn: &str) -> Vec<&'a str> {
    let mut paths: Vec<&str> = links
        .iter()
        .filter(|l| str_at(l, &["from"]) == Some(pn))
        .filter_map(|l| str_at(l, &["to"]))
        .map(|t| {
            parts
                .iter()
                .find(|(n, _)| *n == t)
                .and_then(|(_, x)| x.get("route"))
                .and_then(|r| str_at(r, &["path"]))
                .unwrap_or("/")
        })
        .collect();
    if paths.is_empty() {
        paths.push("/");
    }
    paths.sort_unstable();
    paths.dedup();
    paths
}

/// `endpoint_host_form`: an endpoint `host` that is no DNS name (`cloud.edge.Host`); and
/// `endpoint_host_path_twice`: two endpoints of layer l7 on one host (its `host`, else its part
/// name) and one path (`story:endpoint-host`). The later endpoint is the subject.
pub(super) fn endpoint_hosts(c: &mut Checker, doc: &Value, parts: &[(&str, &Value)]) {
    let links = seq(doc.get("links"));
    let mut taken: Vec<(&str, &str, &str)> = Vec::new();
    for (pn, p) in parts
        .iter()
        .filter(|(_, p)| block_of(p) == Some("endpoints"))
    {
        let pp = format!("parts.{pn}");
        if let Some(h) = p.get("host") {
            if !h.as_str().is_some_and(crate::config::dns_name) {
                c.add(
                    "endpoint_host_form",
                    pn,
                    &format!("{pp}.host"),
                    format!(
                        "{pp}.host: {} is no DNS name: labels of 1 to 63 lower-case letters, digits and `-`, each beginning and ending with a letter or a digit, joined by dots, 253 characters at most, with no dot at the end (cloud.edge.Host)",
                        text(h).unwrap_or_default()
                    ),
                );
                continue;
            }
        }
        let (Some(host), true) = (endpoint_host(pn, p), routed(p)) else {
            continue;
        };
        for path in endpoint_paths(links, parts, pn) {
            match taken.iter().find(|(h, x, _)| *h == host && *x == path) {
                Some((_, _, other)) => {
                    let at = if p.get("host").is_some() {
                        format!("{pp}.host")
                    } else {
                        pp.clone()
                    };
                    c.add(
                        "endpoint_host_path_twice",
                        pn,
                        &at,
                        format!(
                            "{at}: endpoints {other} and {pn} are both on host {host}, path {path}: a host and path route to one place (an endpoint with no host is on its part name)"
                        ),
                    );
                }
                None => taken.push((host, path, pn)),
            }
        }
    }
}

/// Whether an endpoint has a load balancer of its own (`dedicated: true`).
pub fn dedicated(p: &Value) -> bool {
    block_of(p) == Some("endpoints") && p.get("dedicated").and_then(Value::as_bool) == Some(true)
}

/// Whether a workload runs on its node's network (`network: host`) and serves a port there: two
/// of its instances would bind the same port, so no two share a node.
pub fn host_apart(p: &Value) -> bool {
    str_at(p, &["network"]) == Some("host")
        && seq(p.get("ports"))
            .iter()
            .any(|x| tcp_port(x).is_some() || udp_port(x).is_some() || udp_range(x).is_some())
}

/// A workload's spread (`story:workload-spread`): the failure domain its instances are spread
/// over and whether the spread is required.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Spread<'a> {
    pub over: &'a str,
    pub required: bool,
}

/// The spread of a part: `{over: node | zone, required?: <bool>}`; `None` when absent or of
/// another form.
pub fn spread(p: &Value) -> Option<Spread<'_>> {
    let v = p.get("spread")?;
    let ok = keys(v).is_some_and(|k| k.iter().all(|k| matches!(*k, "over" | "required")));
    let over = str_at(v, &["over"]).filter(|o| matches!(*o, "node" | "zone"));
    let required = match v.get("required") {
        None => Some(false),
        Some(r) => r.as_bool(),
    };
    match (ok, over, required) {
        (true, Some(over), Some(required)) => Some(Spread { over, required }),
        _ => None,
    }
}

/// The instances a workload runs: its `replicas` (the `value` of a `{value, vary}`), else one.
pub fn instances(p: &Value) -> u64 {
    p.get("replicas")
        .map(given)
        .and_then(Value::as_u64)
        .unwrap_or(1)
}

/// `unknown_value` for a spread of another form; `spread_single_instance` for a required spread
/// on a workload of one instance.
fn spread_rule(c: &mut Checker, pn: &str, pp: &str, p: &Value) {
    let sp = format!("{pp}.spread");
    match spread(p) {
        None => c.add(
            "unknown_value",
            pn,
            &sp,
            format!("{sp}: {{over: node | zone, required?: <bool>}} and nothing else"),
        ),
        Some(s) if s.required && instances(p) < 2 => c.add(
            "spread_single_instance",
            pn,
            &sp,
            format!(
                "{sp}: a required spread over {} needs at least two instances; {pn} runs {}",
                s.over,
                instances(p)
            ),
        ),
        Some(_) => {}
    }
}

/// The instruction sets of a node's processor (`cloud.shared.CpuArch`), as the architecture writes
/// them and Kubernetes labels a node (`kubernetes.io/arch`).
pub const ARCHES: [&str; 2] = ["amd64", "arm64"];

/// A workload's node requirement (`story:workload-node-requirements`): the processor's
/// instruction set and the node pool its instances run on, each optional.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Node<'a> {
    pub arch: Option<&'a str>,
    pub pool: Option<&'a str>,
}

/// The node requirement of a part: `{arch?: amd64 | arm64, pool?: <name>, apart?: [<class>,
/// ...]}`, at least one; `None` when absent or of another form. Its classes are
/// [`super::apart::classes`].
pub fn node(p: &Value) -> Option<Node<'_>> {
    let v = p.get("node")?;
    super::apart::form(v.get("apart")).ok()?;
    requirement(v)
}

/// The form of a node requirement but for its classes: the keys, `arch` and `pool`.
fn requirement(v: &Value) -> Option<Node<'_>> {
    let k = keys(v)?;
    if k.is_empty() || !k.iter().all(|k| matches!(*k, "arch" | "pool" | "apart")) {
        return None;
    }
    let arch = match v.get("arch") {
        None => None,
        Some(a) => Some(a.as_str().filter(|a| ARCHES.contains(a))?),
    };
    let pool = match v.get("pool") {
        None => None,
        Some(x) => Some(x.as_str().filter(|x| !x.trim().is_empty())?),
    };
    Some(Node { arch, pool })
}

/// The placement of the scope a part is in, when it has one of a valid form.
pub fn scope_placement<'a>(parts: &[(&'a str, &'a Value)], pn: &'a str) -> Option<&'a Value> {
    let scope = scope_of(parts, pn)?;
    parts
        .iter()
        .find(|(n, _)| *n == scope)
        .and_then(|(_, s)| s.get("placement"))
        .filter(|v| placement_fault(v).is_none())
}

/// `unknown_value` for a node requirement of another form (at `node.apart` for its classes);
/// `node_pool_outside_scope` for a pool the workload's scope does not allow: any pool under a host
/// placement, another pool under a pool placement, a pool not among the scope's `pools`.
fn node_rule(c: &mut Checker, pn: &str, pp: &str, p: &Value, parts: &[(&str, &Value)]) {
    let np = format!("{pp}.node");
    let v = p.get("node");
    if let Err(why) = super::apart::form(v.and_then(|v| v.get("apart"))) {
        c.add(
            "unknown_value",
            pn,
            &format!("{np}.apart"),
            format!("{np}.apart: {why}"),
        );
    }
    let Some(n) = v.and_then(requirement) else {
        c.add(
            "unknown_value",
            pn,
            &np,
            format!(
                "{np}: {{arch?: amd64 | arm64, pool?: <name>, apart?: [<class>, ...]}}, at least one, and nothing else"
            ),
        );
        return;
    };
    let (Some(pool), Some(scope), Some(pl)) =
        (n.pool, scope_of(parts, pn), scope_placement(parts, pn))
    else {
        return;
    };
    let allowed = super::pools::allowed(pl);
    let why = match (str_at(pl, &["host"]), str_at(pl, &["pool"])) {
        (Some(h), _) => Some(format!(
            "scope {scope} is placed on host {h}, and a host placement allows no pool"
        )),
        (None, Some(sp)) if sp != pool => Some(format!(
            "scope {scope} is placed on pool {sp}, the one pool its workloads run on"
        )),
        (None, None) if !allowed.contains(&pool) => Some(format!(
            "scope {scope} allows pools {}, the first its default",
            allowed.join(", ")
        )),
        _ => None,
    };
    if let Some(why) = why {
        c.add(
            "node_pool_outside_scope",
            pn,
            &format!("{np}.pool"),
            format!("{np}.pool: {pool} is a pool scope {scope} does not allow: {why}"),
        );
    }
}

/// An image reference that ends in its digest: a name, then `@sha256:` and 64 lower-case hex
/// digits (a tag may stand between them).
pub fn digested(r: &str) -> bool {
    r.rsplit_once("@sha256:").is_some_and(|(name, hex)| {
        !name.is_empty()
            && hex.len() == 64
            && hex
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    })
}

/// `image_digest_missing`: a workload's `image`, or the runtime image its package names
/// (`package.runtime.image`), without its sha256 digest (`story:image-digest-required`).
fn images(c: &mut Checker, pn: &str, pp: &str, p: &Value) {
    for (path, v) in [
        ("image", p.get("image")),
        (
            "package.runtime.image",
            crate::yaml::at(p, &["package", "runtime", "image"]),
        ),
    ] {
        let Some(r) = v.map(given).and_then(text) else {
            continue;
        };
        if !digested(&r) {
            c.add(
                "image_digest_missing",
                pn,
                &format!("{pp}.{path}"),
                format!("{pp}.{path}: {r} names no digest; a workload image is <name>@sha256:<64 hex>, and a local image by tag is the binding's (target.images: local) or the command line's (--image-tag)"),
            );
        }
    }
}

/// `agent_digest_missing` (`story:agent-workload-kind`): an agent workload names its agent
/// document by its sha256 digest (`package.agent.digest`, `sha256:<64 hex>`) and its runtime
/// (`package.runtime`) by an image with its digest or by a role whose runtime the binding names by
/// digest. One finding per missing setting, its path the setting. A runtime image by tag is
/// `image_digest_missing` of [`images`].
fn agent_digests(c: &mut Checker, pn: &str, pp: &str, p: &Value) {
    const RULE: &str = "agent_digest_missing";
    let at = format!("{pp}.package.agent.digest");
    match crate::yaml::at(p, &["package", "agent", "digest"])
        .map(given)
        .and_then(text)
    {
        Some(d) if sha256_digest(&d) => {}
        Some(d) => c.add(
            RULE,
            pn,
            &at,
            format!("{at}: {d} is no sha256 digest; an agent workload names its agent document as sha256:<64 hex>"),
        ),
        None => c.add(
            RULE,
            pn,
            &at,
            format!("{at}: not given; an agent workload names its agent document by its digest, sha256:<64 hex>"),
        ),
    }
    let runtime = crate::yaml::at(p, &["package", "runtime"]);
    let named = |k: &str| runtime.and_then(|r| r.get(k)).is_some();
    if !named("image") && !named("role") {
        let at = format!("{pp}.package.runtime");
        c.add(
            RULE,
            pn,
            &at,
            format!("{at}: names neither image nor role; an agent workload names its runtime by an image with its digest (<name>@sha256:<64 hex>) or by a role whose runtime the binding names by digest"),
        );
    }
}

/// `sha256:` and 64 lower-case hex digits.
fn sha256_digest(d: &str) -> bool {
    d.strip_prefix("sha256:").is_some_and(|hex| {
        hex.len() == 64
            && hex
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    })
}

/// The kinds of a check and the fields each takes beside `kind` (`story:check-kind-tcp`): `http`
/// a request path and a port, `tcp` a port it connects to, `exec` a command and a port, `role`
/// the check the runtime bound to a role declares for a step.
pub const CHECK_KINDS: [(&str, &[&str]); 4] = [
    ("http", &["path", "port"]),
    ("tcp", &["port"]),
    ("exec", &["command", "port"]),
    ("role", &["role", "step"]),
];

/// Each check of a workload: a kind outside [`CHECK_KINDS`] is `unknown_value`; a field its kind
/// does not take (a path on a tcp check) is `check_form`. A check with no kind is an http check.
fn checks(c: &mut Checker, pn: &str, pp: &str, p: &Value) {
    for (cn, x) in entries(p.get("checks")) {
        let cp = format!("{pp}.checks.{cn}");
        let kind = str_at(x, &["kind"]).unwrap_or("http");
        let Some((_, takes)) = CHECK_KINDS.iter().find(|(k, _)| *k == kind) else {
            let kinds: Vec<&str> = CHECK_KINDS.iter().map(|(k, _)| *k).collect();
            c.add(
                "unknown_value",
                pn,
                &format!("{cp}.kind"),
                format!("{cp}.kind: {kind} is not one of {}", kinds.join(", ")),
            );
            continue;
        };
        let other: Vec<&str> = entries(Some(x))
            .into_iter()
            .map(|(k, _)| k)
            .filter(|k| *k != "kind" && !takes.contains(k))
            .collect();
        if !other.is_empty() {
            c.add(
                "check_form",
                pn,
                &cp,
                format!(
                    "{cp}: a {kind} check takes {}; it does not take {}",
                    takes.join(" and "),
                    other.join(", ")
                ),
            );
        }
    }
}

/// A process workload: isolation `none` names the host user it runs as; `upgrade` is `restart`
/// or `{reload: {signal}}`.
fn process(c: &mut Checker, pn: &str, pp: &str, p: &Value) {
    let none = p.get("isolation").map(given).and_then(text).as_deref() == Some("none");
    let user = str_at(p, &["run_as", "user"]).filter(|u| !u.trim().is_empty());
    if none && user.is_none() {
        c.add(
            "run_as_missing",
            pn,
            &format!("{pp}.run_as"),
            format!("{pp}.run_as: isolation none runs as a named host user; run_as: {{user: <name> | deployer}} is missing"),
        );
    }
    if let Some(u) = p.get("upgrade") {
        let ok = match u {
            Value::String(x) => x == "restart",
            Value::Mapping(_) => match entries(Some(u)).as_slice() {
                [("reload", r)] => {
                    let keys: Vec<&str> = entries(Some(r)).iter().map(|(k, _)| *k).collect();
                    keys.iter().all(|k| matches!(*k, "signal" | "new_pid"))
                        && str_at(r, &["signal"]).is_some_and(signal)
                        && r.get("new_pid").is_none_or(Value::is_bool)
                }
                _ => false,
            },
            _ => false,
        };
        if !ok {
            c.add(
                "unknown_value",
                pn,
                &format!("{pp}.upgrade"),
                format!("{pp}.upgrade: restart, or {{reload: {{signal: <NAME>, new_pid?: <bool>}}}} with the signal's name without SIG (HUP, USR2)"),
            );
        }
    }
    fidelity(c, pn, pp, p, &[]);
}

/// A duration of the format: a whole number and a unit, `s`, `m` or `h` (`90s`, `2h`).
pub fn duration(v: &Value) -> Option<u64> {
    let x = v.as_str()?;
    let (n, unit) = x.split_at(x.find(|c: char| !c.is_ascii_digit())?);
    let n: u64 = (!n.is_empty() && (n == "0" || !n.starts_with('0')))
        .then(|| n.parse().ok())
        .flatten()?;
    match unit {
        "s" => Some(n),
        "m" => n.checked_mul(60),
        "h" => n.checked_mul(3600),
        _ => None,
    }
}

/// The keys of a mapping, or `None` for a value that is no mapping.
fn keys(v: &Value) -> Option<Vec<&str>> {
    v.as_mapping()?;
    Some(entries(Some(v)).iter().map(|(k, _)| *k).collect())
}

/// A mapping with at least one key, each of them in `allowed`.
fn form(v: &Value, allowed: &[&str]) -> bool {
    keys(v).is_some_and(|k| !k.is_empty() && k.iter().all(|k| allowed.contains(k)))
}

/// A whole number of at least 1.
fn positive(v: Option<&Value>) -> bool {
    v.is_none_or(|v| v.as_u64().is_some_and(|n| n >= 1))
}

/// A non-empty list of strings.
fn argv(v: Option<&Value>) -> bool {
    v.and_then(Value::as_sequence)
        .is_some_and(|a| !a.is_empty() && a.iter().all(Value::is_string))
}

/// An optional bool.
fn flag(v: Option<&Value>) -> bool {
    v.is_none_or(Value::is_bool)
}

/// A field, the form it takes in words, and the test of that form.
type Form = (&'static str, &'static str, fn(&Value) -> bool);

/// The forms of the host settings of a process (`story:systemd-unit-fidelity`): `limits`,
/// `priority`, `stop`, `prestart`, `restart` and `environment_files`; each fault is
/// `unknown_value`, named with the field and the form it takes. `only` names the fields to
/// check, all when empty: a service or an agent declares `limits` alone
/// (`story:workload-limits-every-kind`).
fn fidelity(c: &mut Checker, pn: &str, pp: &str, p: &Value, only: &[&str]) {
    let checks: [Form; 6] = [
        (
            "limits",
            "{cpu_millis?, memory_mib?, open_files?}, at least one, each a whole number of at least 1",
            |v| {
                form(v, &["cpu_millis", "memory_mib", "open_files"])
                    && ["cpu_millis", "memory_mib", "open_files"]
                        .iter()
                        .all(|k| positive(v.get(k)))
            },
        ),
        ("priority", "{cpu: background | normal | interactive}", |v| {
            form(v, &["cpu"])
                && v.get("cpu")
                    .and_then(Value::as_str)
                    .is_some_and(|x| matches!(x, "background" | "normal" | "interactive"))
        }),
        (
            "stop",
            "{grace?: <n>s | <n>m | <n>h, kill?: main | group | mixed}, at least one",
            |v| {
                form(v, &["grace", "kill"])
                    && v.get("grace").is_none_or(|g| duration(g).is_some())
                    && v.get("kill")
                        .is_none_or(|k| matches!(k.as_str(), Some("main" | "group" | "mixed")))
            },
        ),
        (
            "prestart",
            "a list of {command: [<word>...], privileged?: <bool>}",
            |v| {
                v.as_sequence().is_some_and(|l| {
                    l.iter().all(|s| {
                        keys(s).is_some_and(|k| {
                            k.iter().all(|k| matches!(*k, "command" | "privileged"))
                        }) && argv(s.get("command"))
                            && flag(s.get("privileged"))
                    })
                })
            },
        ),
        (
            "restart",
            "{policy: always | on_failure | never, delay?: <n>s | <n>m | <n>h, keep_down_on_exit?: [<exit code 0-255>...]}",
            |v| {
                form(v, &["policy", "delay", "keep_down_on_exit"])
                    && v.get("policy")
                        .and_then(Value::as_str)
                        .is_some_and(|x| matches!(x, "always" | "on_failure" | "never"))
                    && v.get("delay").is_none_or(|d| duration(d).is_some())
                    && v.get("keep_down_on_exit").is_none_or(|k| {
                        k.as_sequence().is_some_and(|l| {
                            !l.is_empty() && l.iter().all(|x| x.as_u64().is_some_and(|n| n <= 255))
                        })
                    })
            },
        ),
        (
            "environment_files",
            "a list of {path: <absolute path>, optional?: <bool>}; a path may start with ${runtime_dir}/ or ${home}/",
            |v| {
                v.as_sequence().is_some_and(|l| {
                    l.iter().all(|f| {
                        keys(f).is_some_and(|k| k.iter().all(|k| matches!(*k, "path" | "optional")))
                            && absolute(f.get("path"))
                            && flag(f.get("optional"))
                    })
                })
            },
        ),
    ];
    for (field, want, ok) in checks {
        if !only.is_empty() && !only.contains(&field) {
            continue;
        }
        if let Some(v) = p.get(field) {
            if !ok(v) {
                c.add(
                    "unknown_value",
                    pn,
                    &format!("{pp}.{field}"),
                    format!("{pp}.{field}: {want}"),
                );
            }
        }
    }
}

/// The starts of a path relative to the deploying user: its runtime directory and its home.
pub const DEPLOYER_PREFIXES: [&str; 2] = ["${runtime_dir}/", "${home}/"];

/// The deploying user's directory a path starts with (`runtime_dir` or `home`) and the rest of
/// the path from its slash on; `None` for any other path.
pub fn deployer_prefix(x: &str) -> Option<(&'static str, &str)> {
    DEPLOYER_PREFIXES.into_iter().find_map(|p| {
        x.strip_prefix(p)
            .map(|_| (&p[2..p.len() - 2], &x[p.len() - 1..]))
    })
}

/// An absolute path, or one relative to the deploying user.
pub fn absolute(v: Option<&Value>) -> bool {
    v.and_then(Value::as_str)
        .is_some_and(|x| x.starts_with('/') || deployer_prefix(x).is_some())
}

/// The paths of a workload relative to the deploying user (socket paths, `host_path`, a `mount`
/// other than `same`) are allowed only when it runs as the deploying user.
fn deployer_paths(c: &mut Checker, pn: &str, pp: &str, p: &Value) {
    if str_at(p, &["run_as", "user"]) == Some("deployer") {
        return;
    }
    let mut found = Vec::new();
    for (i, x) in crate::yaml::seq(p.get("volumes")).iter().enumerate() {
        for k in ["host_path", "mount"] {
            if let Some(v) = str_at(x, &[k]) {
                found.push((format!("{pp}.volumes[{i}].{k}"), v));
            }
        }
    }
    for (i, x) in crate::yaml::seq(p.get("ports")).iter().enumerate() {
        if let Some(k) = socket(x) {
            if let Some(v) = str_at(x, &[k]) {
                found.push((format!("{pp}.ports[{i}].{k}"), v));
            }
        }
    }
    for (i, s) in crate::config::scratch(p) {
        found.push((format!("{pp}.scratch[{i}].path"), s.path));
    }
    for (path, v) in found {
        if deployer_prefix(v).is_some() {
            c.add(
                "deployer_path_without_deployer",
                pn,
                &path,
                format!("{path}: {v} is relative to the deploying user; it needs run_as: {{user: deployer}}"),
            );
        }
    }
    for (path, v) in deployer_words(pp, p) {
        c.add(
            "deployer_path_without_deployer",
            pn,
            &path,
            format!("{path}: {v} names ${{home}} or ${{runtime_dir}} of the deploying user; it needs run_as: {{user: deployer}}"),
        );
    }
}

/// Whether a word names a placeholder of the deploying user (`${runtime_dir}`, `${home}`)
/// anywhere in it.
pub fn deployer_word(x: &str) -> bool {
    DEPLOYER_PREFIXES
        .iter()
        .any(|p| x.contains(&p[..p.len() - 1]))
}

/// The words a placeholder may stand in, each with its path: the words of `command`
/// (`<pp>.command[<i>]`) and of each `prestart` command (`<pp>.prestart[<j>].command[<i>]`), the
/// values of `environment` (`<pp>.environment.<name>`) and the paths of `environment_files`
/// (`<pp>.environment_files[<i>].path`).
fn words<'a>(pp: &str, p: &'a Value) -> Vec<(String, &'a str)> {
    let mut found = Vec::new();
    for (i, w) in seq(p.get("command")).iter().enumerate() {
        if let Some(w) = w.as_str() {
            found.push((format!("{pp}.command[{i}]"), w));
        }
    }
    for (j, s) in seq(p.get("prestart")).iter().enumerate() {
        for (i, w) in seq(s.get("command")).iter().enumerate() {
            if let Some(w) = w.as_str() {
                found.push((format!("{pp}.prestart[{j}].command[{i}]"), w));
            }
        }
    }
    for (k, v) in entries(p.get("environment")) {
        if let Some(v) = v.as_str() {
            found.push((format!("{pp}.environment.{k}"), v));
        }
    }
    for (i, f) in seq(p.get("environment_files")).iter().enumerate() {
        if let Some(v) = str_at(f, &["path"]) {
            found.push((format!("{pp}.environment_files[{i}].path"), v));
        }
    }
    found
}

/// The words of [`words`] that name a placeholder of the deploying user.
pub fn deployer_words<'a>(pp: &str, p: &'a Value) -> Vec<(String, &'a str)> {
    words(pp, p)
        .into_iter()
        .filter(|(_, w)| deployer_word(w))
        .collect()
}

/// The placeholder of the instance of the scope a workload runs `per`.
pub const INSTANCE: &str = "${instance}";

/// The words of [`words`] that name `${instance}`.
pub fn instance_words<'a>(pp: &str, p: &'a Value) -> Vec<(String, &'a str)> {
    words(pp, p)
        .into_iter()
        .filter(|(_, w)| w.contains(INSTANCE))
        .collect()
}

/// The environment, arguments and secret files of a service, an agent or a process
/// (`story:workload-config-env-args`): `environment` a map from a variable name to a text or
/// `{secret, key?}`, `args` a list of texts, each `secret_files` entry `{secret, key?, path}`
/// (`unknown_value` otherwise), its path absolute (`secret_file_relative`) and no two on one path
/// (`secret_file_path_twice`). The format admits `args` on a service or an agent only.
fn config(c: &mut Checker, pn: &str, pp: &str, p: &Value) {
    if let Some(env) = p.get("environment") {
        if !crate::config::environment_form(env) {
            c.add(
                "unknown_value",
                pn,
                &format!("{pp}.environment"),
                format!("{pp}.environment: a map from a variable name (a letter or _, then letters, digits and _) to a string, a number, a bool or {{secret: <name>, key?: <key>}}, a secret by name and never its value"),
            );
        }
    }
    if let Some(a) = p.get("args") {
        if !crate::config::args_form(a) {
            c.add(
                "unknown_value",
                pn,
                &format!("{pp}.args"),
                format!("{pp}.args: a list of strings, the arguments of the program"),
            );
        }
    }
    if let Some(v) = p.get("secret_files") {
        if v.as_sequence().is_none() {
            c.add(
                "unknown_value",
                pn,
                &format!("{pp}.secret_files"),
                format!(
                    "{pp}.secret_files: a list of {{secret: <name>, key?: <key>, path: <abs>}}"
                ),
            );
        }
    }
    let mut seen: Vec<&str> = Vec::new();
    for (i, x) in seq(p.get("secret_files")).iter().enumerate() {
        let fp = format!("{pp}.secret_files[{i}]");
        let Some(f) = crate::config::secret_file(x) else {
            c.add(
                "unknown_value",
                pn,
                &fp,
                format!("{fp}: {{secret: <name>, key?: <key>, path: <abs>}}, a secret by name mounted read-only at an absolute path"),
            );
            continue;
        };
        if !f.path.starts_with('/') {
            c.add(
                "secret_file_relative",
                pn,
                &format!("{fp}.path"),
                format!(
                    "{fp}.path: {} is not absolute; a secret file is mounted at an absolute path",
                    f.path
                ),
            );
        } else if !crate::config::admitted_path(f.path) {
            c.add(
                "secret_file_path_not_admitted",
                pn,
                &format!("{fp}.path"),
                format!("{fp}.path: {} is no admitted path of a secret file: at most 4095 bytes, each segment letters, digits, `.`, `_` and `-` other than `.` and `..`, no empty segment, and neither `/` nor in {} (cloud.secrets.DeliveryTarget)", f.path, crate::config::RESERVED.join(", ")),
            );
        }
        let path = f.path.trim_end_matches('/');
        if seen.contains(&path) {
            c.add(
                "secret_file_path_twice",
                pn,
                &format!("{fp}.path"),
                format!("{fp}.path: {} is the path of an earlier secret file of {pn}; one path holds one secret file", f.path),
            );
        } else {
            seen.push(path);
        }
    }
}

/// The names and keys of the secrets a workload names (`story:secrets-refined`): each entry of
/// `secrets`, each variable from a secret and each secret file names a DNS label
/// (`secret_name_form`, `cloud.secrets.SecretName`), and each `key` given is one file name
/// (`secret_key_form`, `cloud.secrets.SecretKey`). An entry of another form is the other rules'.
fn secret_refs(c: &mut Checker, pn: &str, pp: &str, p: &Value) {
    let name_rule = "a DNS label, 1 to 63 lower-case letters, digits and `-`, beginning and ending with a letter or a digit (cloud.secrets.SecretName)";
    let key_rule = "one file name, 1 to 253 letters, digits, `-`, `_` and `.`, and neither `.` nor `..` (cloud.secrets.SecretKey)";
    let name = |c: &mut Checker, at: String, s: &str| {
        if !crate::config::secret_name(s) {
            c.add(
                "secret_name_form",
                pn,
                &at,
                format!("{at}: secret {s} is no DNS label; a secret is named by {name_rule}"),
            );
        }
    };
    for (i, x) in seq(p.get("secrets")).iter().enumerate() {
        if let Some(s) = text(x) {
            name(c, format!("{pp}.secrets[{i}]"), &s);
        }
    }
    let key = |c: &mut Checker, at: String, k: &str| {
        if !crate::config::secret_key(k) {
            c.add(
                "secret_key_form",
                pn,
                &at,
                format!("{at}: key {k} is no file name; the key of a secret is {key_rule}"),
            );
        }
    };
    for (k, v) in entries(p.get("environment")) {
        if let Some((s, given)) = crate::config::secret_ref(v) {
            let at = format!("{pp}.environment.{k}");
            name(c, at.clone(), s);
            if let Some(g) = given {
                key(c, at, g);
            }
        }
    }
    for (i, f) in crate::config::secret_files(p) {
        name(c, format!("{pp}.secret_files[{i}].secret"), f.secret);
        if let Some(g) = f.key {
            key(c, format!("{pp}.secret_files[{i}].key"), g);
        }
    }
}

/// The paths mounted into a workload part other than its scratch directories, each with the
/// object path that names it: its secret files, its host directories (`mount`, or `host_path`
/// when the mount is `same`) and the `mount` of each volume per instance of it or `in` it.
fn mounted<'a>(
    pn: &str,
    pp: &str,
    p: &'a Value,
    parts: &[(&str, &'a Value)],
) -> Vec<(String, &'a str)> {
    let mut out: Vec<(String, &str)> = crate::config::secret_files(p)
        .into_iter()
        .map(|(i, f)| (format!("{pp}.secret_files[{i}].path"), f.path))
        .collect();
    for (i, x) in seq(p.get("volumes")).iter().enumerate() {
        let at = match str_at(x, &["mount"]) {
            Some("same") | None => str_at(x, &["host_path"]).map(|h| ("host_path", h)),
            Some(m) => Some(("mount", m)),
        };
        if let Some((k, v)) = at {
            out.push((format!("{pp}.volumes[{i}].{k}"), v));
        }
    }
    for (vn, v) in parts {
        let per = block_of(v) == Some("resources") && str_at(v, &["per"]) == Some(pn);
        if per || crate::generate::shared_in(v) == Some(pn) {
            if let Some(m) = str_at(v, &["mount"]) {
                out.push((format!("parts.{vn}.mount"), m));
            }
        }
    }
    out
}

/// A path of a scratch directory: absolute (or relative to the deploying user), not the root,
/// with no empty, `.` or `..` segment between its slashes.
fn scratch_path(x: &str) -> bool {
    let rest = match deployer_prefix(x) {
        Some((_, r)) => r,
        None if x.starts_with('/') => x,
        None => return false,
    };
    let rest = crate::config::trimmed(rest);
    !rest.is_empty()
        && rest[1..]
            .split('/')
            .all(|s| !s.is_empty() && s != "." && s != "..")
}

/// The scratch directories of a workload (`story:workload-scratch-directories`): a list of
/// `{path, size?, medium?: disk | memory}` with an absolute path (`scratch_path_form`), no path
/// given twice (`scratch_path_twice`), and none equal to, inside or holding a secret file or a
/// volume mount of the part (`scratch_path_overlaps`). The format admits `scratch` on a service,
/// an agent, a frontend and a process.
fn scratch(c: &mut Checker, pn: &str, pp: &str, p: &Value, parts: &[(&str, &Value)]) {
    let form = "{path: <abs>, size?: <n>Ki | Mi | Gi | Ti, medium?: disk | memory}";
    if p.get("scratch").and_then(Value::as_sequence).is_none() {
        c.add(
            "scratch_path_form",
            pn,
            &format!("{pp}.scratch"),
            format!("{pp}.scratch: a list of {form}"),
        );
        return;
    }
    let others = mounted(pn, pp, p, parts);
    let mut seen: Vec<&str> = Vec::new();
    for (i, x) in seq(p.get("scratch")).iter().enumerate() {
        let sp = format!("{pp}.scratch[{i}]");
        let Some(s) = crate::config::scratch_entry(x) else {
            c.add(
                "scratch_path_form",
                pn,
                &sp,
                format!("{sp}: {form}, a writable directory of each instance"),
            );
            continue;
        };
        let path = format!("{sp}.path");
        if !scratch_path(s.path) {
            c.add(
                "scratch_path_form",
                pn,
                &path,
                format!(
                    "{path}: {} is no absolute path below the root (no empty, . or .. segment); a scratch directory is mounted at one",
                    s.path
                ),
            );
            continue;
        }
        let t = crate::config::trimmed(s.path);
        if seen.contains(&t) {
            c.add(
                "scratch_path_twice",
                pn,
                &path,
                format!("{path}: {} is the path of an earlier scratch directory of {pn}; one path holds one directory", s.path),
            );
            continue;
        }
        seen.push(t);
        for (o, v) in &others {
            if crate::config::within(s.path, v) || crate::config::within(v, s.path) {
                c.add(
                    "scratch_path_overlaps",
                    pn,
                    &path,
                    format!("{path}: {} overlaps {o} ({v}); a scratch directory is neither inside nor around another mount", s.path),
                );
            }
        }
    }
}

/// Host directories: each `{host_path: <abs>, mount: same | <abs>, mode: ro | rw}`.
fn volumes(c: &mut Checker, pn: &str, pp: &str, v: &Value) {
    let Some(list) = v.as_sequence() else {
        c.add(
            "unknown_value",
            pn,
            &format!("{pp}.volumes"),
            format!("{pp}.volumes: a list of {{host_path, mount, mode}}"),
        );
        return;
    };
    for (i, x) in list.iter().enumerate() {
        let vp = format!("{pp}.volumes[{i}]");
        let keys: Vec<&str> = entries(Some(x)).iter().map(|(k, _)| *k).collect();
        let form = x.as_mapping().is_some()
            && keys
                .iter()
                .all(|k| matches!(*k, "host_path" | "mount" | "mode"))
            && matches!(str_at(x, &["mode"]), Some("ro" | "rw"));
        if !form {
            c.add(
                "unknown_value",
                pn,
                &vp,
                format!("{vp}: a host directory is {{host_path, mount, mode: ro | rw}}"),
            );
            continue;
        }
        let mount = x.get("mount");
        let mount_ok = mount.and_then(Value::as_str) == Some("same") || absolute(mount);
        if !absolute(x.get("host_path")) || !mount_ok {
            c.add(
                "host_path_relative",
                pn,
                &vp,
                format!(
                    "{vp}: host_path is an absolute path (or starts with ${{runtime_dir}}/ or ${{home}}/), and mount is same or such a path"
                ),
            );
        }
    }
}

/// The address keys of a served port; exactly one per port.
const ADDRESS: [&str; 7] = ["tcp", "port", "unix", "fifo", "udp", "tcp_udp", "udp_range"];

/// The addresses of a port below HTTP (`story:l4-media-endpoints`): a UDP port, one port on TCP
/// and UDP, a range of UDP ports.
pub const L4_ADDRESS: [&str; 3] = ["udp", "tcp_udp", "udp_range"];

/// A port number: a whole number from 1 to 65535.
fn port_number(v: Option<&Value>) -> Option<u64> {
    v.and_then(Value::as_u64)
        .filter(|n| (1..=65535).contains(n))
}

/// The UDP range of a served port: `udp_range: [first, last]`, two port numbers, first <= last;
/// `None` when absent or of another form.
pub fn udp_range(x: &Value) -> Option<(u64, u64)> {
    match x.get("udp_range")?.as_sequence()?.as_slice() {
        [a, b] => {
            let (a, b) = (port_number(Some(a))?, port_number(Some(b))?);
            (a <= b).then_some((a, b))
        }
        _ => None,
    }
}

/// The UDP port of a served port: `udp` or `tcp_udp`; `None` for any other port.
pub fn udp_port(x: &Value) -> Option<u64> {
    if x.get("direction").is_some() {
        return None;
    }
    x.get("udp")
        .or_else(|| x.get("tcp_udp"))
        .and_then(Value::as_u64)
}

/// What is wrong with a port below HTTP (`udp`, `tcp_udp`, `udp_range`), if anything.
fn l4_fault(x: &Value, k: &str) -> Option<String> {
    let form = if k == "udp_range" {
        udp_range(x).is_some()
    } else {
        port_number(x.get(k)).is_some()
    };
    if !form {
        return Some(if k == "udp_range" {
            "udp_range is [first, last], two port numbers from 1 to 65535, first <= last".into()
        } else {
            format!("{k} is a port number from 1 to 65535")
        });
    }
    for f in ["bind", "published"] {
        if x.get(f).is_some() {
            return Some(format!(
                "a {k} port is served on every address and reached on its own number; {f} applies to a tcp port"
            ));
        }
    }
    None
}

/// The socket kind of a served port: `unix` or `fifo`, else `None` (a TCP port or a contract
/// port).
pub fn socket(x: &Value) -> Option<&'static str> {
    ["unix", "fifo"].into_iter().find(|k| x.get(k).is_some())
}

/// Served ports: a number, or a mapping with exactly one address; a unix or fifo path is
/// absolute. A contract port (with `direction`) is not a served port and is left alone.
fn ports(c: &mut Checker, pn: &str, pp: &str, p: &Value) {
    for (i, x) in crate::yaml::seq(p.get("ports")).iter().enumerate() {
        if x.as_mapping().is_none() || x.get("direction").is_some() {
            continue;
        }
        let xp = format!("{pp}.ports[{i}]");
        let given: Vec<&str> = ADDRESS.into_iter().filter(|k| x.get(k).is_some()).collect();
        let fault = match (given.as_slice(), socket(x)) {
            ([_], Some(k)) if !absolute(x.get(k)) => Some(format!(
                "a {k} port is an absolute path, or starts with ${{runtime_dir}}/ or ${{home}}/"
            )),
            ([_], Some(k)) if x.get("bind").is_some() => Some(format!(
                "a {k} port has no bind: it is reached on its host's file system"
            )),
            ([k], _) if L4_ADDRESS.contains(k) => l4_fault(x, k),
            ([_], _) => None,
            _ => Some("a port names one of tcp, udp, tcp_udp, udp_range, unix and fifo (or port, the TCP form)".into()),
        };
        let fault = fault.or_else(|| {
            let v = x.get("published")?;
            if socket(x).is_some() {
                Some(
                    "published applies to a TCP port; a unix or fifo port is reached by its path"
                        .into(),
                )
            } else if str_at(x, &["bind"]) == Some("loopback") {
                Some(
                    "a port bound to loopback is reached on its host alone and is not published"
                        .into(),
                )
            } else if !v.as_u64().is_some_and(|n| (1..=65535).contains(&n)) {
                Some(
                    "published is the TCP port callers name, a whole number from 1 to 65535".into(),
                )
            } else {
                None
            }
        });
        // story:beside-udp-range: `from: any` opens a range of UDP ports to any source.
        let fault = fault.or_else(|| {
            let v = x.get("from")?;
            if x.get("udp_range").is_none() {
                Some(
                    "from applies to a udp_range port: from: any opens the range to any source"
                        .into(),
                )
            } else if v.as_str() != Some("any") {
                Some("from takes one value, any: the range is open to any source".into())
            } else {
                None
            }
        });
        if let Some(why) = fault {
            c.add("unknown_value", pn, &xp, format!("{xp}: {why}"));
        }
        if let Some(a) = x.get("activation") {
            if socket(x).is_none() {
                c.add(
                    "activation_form",
                    pn,
                    &format!("{xp}.activation"),
                    format!("{xp}.activation: activation applies to a unix or fifo port; a TCP port is bound by the process"),
                );
            } else if !matches!(a.as_str(), Some("none" | "socket")) {
                c.add(
                    "unknown_value",
                    pn,
                    &format!("{xp}.activation"),
                    format!("{xp}.activation: none (the process creates the path) or socket (the service manager creates it and hands it over)"),
                );
            }
        }
    }
    published_twice(c, pn, pp, p);
}

/// The TCP port of a served port: a bare number, `tcp`, `port` or `tcp_udp`; `None` for a
/// socket, a UDP port or a contract port.
pub fn tcp_port(x: &Value) -> Option<u64> {
    if x.get("direction").is_some() || socket(x).is_some() {
        return None;
    }
    x.as_u64()
        .or_else(|| x.get("tcp").and_then(Value::as_u64))
        .or_else(|| x.get("port").and_then(Value::as_u64))
        .or_else(|| x.get("tcp_udp").and_then(Value::as_u64))
}

/// The number callers name for a served TCP port (`story:port-published`): its `published`
/// number, else the number it is served on.
pub fn published_port(x: &Value) -> Option<u64> {
    let served = tcp_port(x)?;
    Some(x.get("published").and_then(Value::as_u64).unwrap_or(served))
}

/// `port_published_twice`: two TCP ports of one workload that callers reach on one number, where
/// at least one of them declares `published`.
fn published_twice(c: &mut Checker, pn: &str, pp: &str, p: &Value) {
    let mut seen: Vec<(u64, usize, bool)> = Vec::new();
    for (i, x) in crate::yaml::seq(p.get("ports")).iter().enumerate() {
        if str_at(x, &["bind"]) == Some("loopback") {
            continue;
        }
        let Some(n) = published_port(x) else { continue };
        let declared = x.get("published").is_some();
        match seen.iter().find(|(m, _, _)| *m == n) {
            Some((_, j, other)) if declared || *other => {
                let xp = format!("{pp}.ports[{i}]");
                c.add(
                    "port_published_twice",
                    pn,
                    &xp,
                    format!("{xp}: callers reach it on {n}, the number {pp}.ports[{j}] is reached on; each port is published on a number of its own"),
                );
            }
            _ => seen.push((n, i, declared)),
        }
    }
}

/// The scope part a part is in, following `in` past every group and other container: its
/// innermost scope; `None` outside every scope (or on a cycle of `in`, which the check refuses).
pub fn scope_of<'a>(parts: &[(&'a str, &'a Value)], name: &'a str) -> Option<&'a str> {
    let mut at = name;
    for _ in 0..=parts.len() {
        let (_, p) = parts.iter().find(|(n, _)| *n == at)?;
        if block_of(p) == Some("scope") {
            return Some(at);
        }
        at = str_at(p, &["in"])?;
    }
    None
}

/// The protocols that move a data set: a stream of bytes both ways. udp, a2a and schedule do not.
const DATA_PROTOCOLS: [&str; 4] = ["ssh", "tcp", "http", "grpc"];

/// The rules on one link: `data` only on a protocol that moves data; a link to a unix or fifo port
/// comes from a part in the target's scope.
pub(super) fn link(c: &mut Checker, lp: &str, subject: &str, l: &Value, parts: &[(&str, &Value)]) {
    if l.get("data").is_some() {
        let protocol = str_at(l, &["protocol"]);
        if !protocol.is_some_and(|x| DATA_PROTOCOLS.contains(&x)) {
            c.add(
                "data_protocol",
                subject,
                &format!("{lp}.data"),
                format!(
                    "{lp}.data: {} moves no data set; data needs one of {}",
                    protocol.map_or("a link with no protocol".to_owned(), |x| format!(
                        "protocol {x}"
                    )),
                    DATA_PROTOCOLS.join(", ")
                ),
            );
        }
    }
    let (Some(from), Some(to)) = (str_at(l, &["from"]), str_at(l, &["to"])) else {
        return;
    };
    let target = parts.iter().find(|(n, _)| *n == to).map(|(_, p)| *p);
    if let (Some(t), Some(n)) = (target, l.get("to_port").and_then(Value::as_u64)) {
        let ports = crate::yaml::seq(t.get("ports"));
        let named = ports.iter().any(|x| published_port(x) == Some(n));
        let moved = ports
            .iter()
            .find(|x| tcp_port(x) == Some(n))
            .and_then(|x| published_port(x).filter(|m| *m != n));
        if let (false, Some(m)) = (named, moved) {
            c.add(
                "unknown_value",
                subject,
                &format!("{lp}.to_port"),
                format!("{lp}.to_port: {to} serves {n} published on {m}; a caller names the published port"),
            );
        }
    }
    if let (Some(t), Some(port)) = (target, str_at(l, &["to_port"])) {
        let served = crate::yaml::seq(t.get("ports"))
            .iter()
            .find(|x| str_at(x, &["name"]) == Some(port));
        if let Some(kind) = served.and_then(socket) {
            let (a, b) = (scope_of(parts, from), scope_of(parts, to));
            if a.is_none() || a != b {
                c.add(
                    "socket_cross_scope",
                    subject,
                    &format!("{lp}.to_port"),
                    format!(
                        "{lp}.to_port: {port} is a {kind} port of {to} in scope {}; {from} is in {}: a {kind} port is reached only from its own scope",
                        b.unwrap_or("(none)"),
                        a.map_or("no scope".to_owned(), |s| format!("scope {s}"))
                    ),
                );
            }
        }
    }
}

/// The parities of a document with the path of each: one mapping (`parity`) or a list of them
/// (`parity[<i>]`).
pub fn parities(doc: &Value) -> Vec<(String, &Value)> {
    match doc.get("parity") {
        Some(Value::Sequence(xs)) => xs
            .iter()
            .enumerate()
            .map(|(i, x)| (format!("parity[{i}]"), x))
            .collect(),
        Some(x) => vec![("parity".into(), x)],
        None => Vec::new(),
    }
}

/// Each parity: `{scopes: [<scope part>, ...] (at least two, distinct), facts: [<name>, ...]
/// (at least one)}`. A scope that is no scope part is `unknown_parity_scope`; any other fault
/// is `parity_form`.
pub(super) fn parity(c: &mut Checker, arch: &str, doc: &Value, parts: &[(&str, &Value)]) {
    let subject = if arch.is_empty() { "parity" } else { arch };
    for (pp, x) in parities(doc) {
        let keys: Vec<&str> = entries(Some(x)).iter().map(|(k, _)| *k).collect();
        let scopes = x.get("scopes").and_then(Value::as_sequence);
        let facts = x.get("facts").and_then(Value::as_sequence);
        let mut faults = Vec::new();
        if x.as_mapping().is_none() || keys.iter().any(|k| !matches!(*k, "scopes" | "facts")) {
            faults.push("a parity is {scopes, facts} and nothing else".to_owned());
        }
        let names: Vec<Option<&str>> = scopes
            .into_iter()
            .flatten()
            .map(|s| s.as_str().filter(|n| !n.is_empty()))
            .collect();
        let distinct: std::collections::BTreeSet<&str> = names.iter().flatten().copied().collect();
        if names.len() < 2 || distinct.len() != names.len() {
            faults.push("a parity names at least two distinct scopes".to_owned());
        }
        if facts.is_none_or(|f| f.is_empty() || !f.iter().all(|v| name(Some(v)))) {
            faults.push("a parity names at least one fact, each a name".to_owned());
        }
        for why in faults {
            c.add("parity_form", subject, &pp, format!("{pp}: {why}"));
        }
        for (j, n) in names.iter().enumerate() {
            let Some(n) = n else { continue };
            let scope = parts
                .iter()
                .any(|(pn, p)| pn == n && block_of(p) == Some("scope"));
            if !scope {
                let sp = format!("{pp}.scopes[{j}]");
                c.add(
                    "unknown_parity_scope",
                    n,
                    &sp,
                    format!("{sp}: {n} is no scope part of the architecture"),
                );
            }
        }
    }
}

/// A non-empty string.
fn name(v: Option<&Value>) -> bool {
    v.and_then(Value::as_str)
        .is_some_and(|x| !x.trim().is_empty())
}

/// What is wrong with a scope's placement, if anything.
pub fn placement_fault(v: &Value) -> Option<&'static str> {
    if v.as_mapping().is_none() {
        return Some("a placement is a mapping");
    }
    let keys: Vec<&str> = entries(Some(v)).iter().map(|(k, _)| *k).collect();
    if keys
        .iter()
        .any(|k| !matches!(*k, "host" | "pool" | "pools" | "lease"))
    {
        return Some(
            "a placement holds host, or pool or pools with an optional lease, and nothing else",
        );
    }
    let pools = v.get("pools");
    if v.get("pool").is_some() && pools.is_some() {
        return Some(
            "a placement gives pool and pools: it names one pool or a list of pools, not both",
        );
    }
    match (v.get("host"), v.get("pool").or(pools)) {
        (Some(_), Some(_)) => return Some("a placement names a host or a pool, not both"),
        (None, None) => return Some("a placement names a host, a pool or pools"),
        (Some(h), None) if !name(Some(h)) => return Some("host is a name"),
        (None, Some(p)) if pools.is_none() && !name(Some(p)) => return Some("pool is a name"),
        _ => {}
    }
    if let Some(list) = pools {
        let names = list.as_sequence().filter(|l| {
            !l.is_empty()
                && l.iter()
                    .enumerate()
                    .all(|(i, x)| name(Some(x)) && !l[..i].iter().any(|y| y.as_str() == x.as_str()))
        });
        if names.is_none() {
            return Some("pools is a non-empty list of distinct pool names, the first the default");
        }
    }
    if let Some(l) = v.get("lease") {
        if v.get("pool").is_none() && pools.is_none() {
            return Some("a lease is of a pool's machine; a host placement has none");
        }
        let keys: Vec<&str> = entries(Some(l)).iter().map(|(k, _)| *k).collect();
        let hours = l.get("max_hours").and_then(Value::as_u64);
        if keys != ["max_hours"] || hours.is_none_or(|h| h < 1) {
            return Some("a lease is {max_hours: <whole hours, at least 1>}");
        }
    }
    None
}

/// `placement_form` for a placement that is neither `{host}`, `{pool, lease?}` nor `{pools,
/// lease?}`.
fn placement(c: &mut Checker, pn: &str, pp: &str, v: &Value) {
    if let Some(why) = placement_fault(v) {
        c.add(
            "placement_form",
            pn,
            &format!("{pp}.placement"),
            format!("{pp}.placement: {why}"),
        );
    }
}
