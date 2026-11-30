//! Network rules: Kubernetes NetworkPolicies from the links and egress entries of an
//! architecture, default deny.
//!
//! - Every namespace gets `default-deny`: every pod, no ingress, no egress.
//! - A served port on every address (an `ingress` entry with `bind: all`, or with no bind) is
//!   declared ingress, open to callers outside the unit: an ingress allow from any source on that
//!   port (TCP). A port bound to loopback gets no rule. A UDP port (`udp`, the UDP half of
//!   `tcp_udp`) is open the same way on UDP, and a range of UDP ports whole (`port` and
//!   `endPort`).
//! - A link between two units (both `workloads` parts, neither external) allows ingress on the
//!   target from the source's pods and egress on the source to the target's pods, on the target's
//!   served ports (TCP, UDP, a range whole). A target that serves no port on every address gets
//!   a rule for the whole unit, mapped with loss.
//! - An egress entry with an address (its own `address`, the `reach.address` of the external part
//!   its `to` names, or a destination name that is an address) allows egress to that address: an
//!   IP or a CIDR becomes an `ipBlock`, with its port when one is written; `{namespace, labels}`
//!   becomes a namespaceSelector and a podSelector. A host name has no NetworkPolicy form: the
//!   binding's `network.addresses` ([`addresses`], `story:egress-host-names`) gives its address,
//!   an `ipBlock` with the entry's port, and without one it gets no rule; a destination with no
//!   address (`named: true` or `unresolved: true` without `address`, a reach by name, a bare name)
//!   gets no rule. All three are mapped with loss. No rule is widened to any address.
//! - A unit with any egress entry or egress rule may also reach the cluster's resolver (kube-dns
//!   in kube-system, UDP and TCP 53), so a name always resolves.
//! - A link from outside the cluster is mapped by the target's declared ingress rules; to a
//!   target with none it gets no rule: the default deny blocks it, mapped with loss.
//!
//! Pods are selected by the label every workload carries, `app.kubernetes.io/name: <unit>`. The
//! rules of one unit are one NetworkPolicy, `allow-<unit>`. The binding's
//! `target.network_policy` (`enforced` or `not_enforced`) says whether the target enforces them:
//! with `not_enforced` every rule is still written and mapped with loss, and a part that requires
//! network isolation (`network: isolated`) is refused with `network_isolation_unmet`.

use std::collections::{BTreeMap, BTreeSet};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use serde_norway::{Mapping, Value};

use super::{meta, provenance, served, Manifest};
use crate::arch::format::block_of;
use crate::cover::Step;
use crate::yaml::{at, entries, list, map, n, s, seq, str_at, text};

pub const DENY: &str = "default-deny";
const NOT_ENFORCED: &str = "the target does not enforce network rules";
const LABEL: &str = "app.kubernetes.io/name";
const NS_LABEL: &str = "kubernetes.io/metadata.name";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Enforce {
    Enforced,
    NotEnforced,
}

/// Whether the target enforces network rules, and the object of the input that says so.
pub struct Target {
    pub enforce: Option<Enforce>,
    pub object: String,
    /// The address of each host name the binding gives one ([`addresses`]), as a CIDR.
    pub addresses: BTreeMap<String, String>,
}

/// The binding field that gives a host name its address (`story:egress-host-names`).
pub const ADDRESSES: &str = "network.addresses";

/// An address `network.addresses` may give a host name, as a CIDR: one IP (`/32`, `/128`) or a
/// CIDR, never every address (a prefix length of 0). `None` for any other text.
pub fn address_block(x: &str) -> Option<String> {
    let c = block(x).or_else(|| x.parse::<IpAddr>().ok().map(host))?;
    (!c.ends_with("/0")).then_some(c)
}

/// The addresses the binding's `network.addresses` (`{<host name>: <IP or CIDR>}`) gives host
/// names, by host name, each as a CIDR ([`address_block`]). An entry of another form is left
/// out; the check refuses it first (`binding_address_form`).
pub fn addresses(binding: Option<&Value>) -> BTreeMap<String, String> {
    let given = binding.and_then(|b| at(b, &["network", "addresses"]));
    entries(given)
        .into_iter()
        .filter_map(|(h, v)| Some((h.to_owned(), address_block(&text(v)?)?)))
        .collect()
}

/// The binding's `target.network_policy` of a bundle: `enforced`, `not_enforced`, or none.
pub fn policy(b: &Value) -> Result<Option<Enforce>, String> {
    match at(b, &["binding", "document", "target", "network_policy"]) {
        None => Ok(None),
        Some(v) => match v.as_str() {
            Some("enforced") => Ok(Some(Enforce::Enforced)),
            Some("not_enforced") => Ok(Some(Enforce::NotEnforced)),
            _ => Err("known values: enforced, not_enforced".into()),
        },
    }
}

/// The target of the input file of `generate kubernetes`: a bundle's binding, or nothing for an
/// architecture document.
pub fn target(doc: &Value) -> Result<Target, String> {
    if str_at(doc, &["format"]) != Some(crate::translate::FORMAT) {
        return Ok(Target {
            enforce: None,
            object: "network_policy".into(),
            addresses: BTreeMap::new(),
        });
    }
    let enforce =
        policy(doc).map_err(|e| format!("binding.document.target.network_policy: {e}"))?;
    let object = if enforce.is_some() {
        "binding.document.target.network_policy"
    } else {
        "network_policy"
    };
    Ok(Target {
        enforce,
        object: object.into(),
        addresses: BTreeMap::new(),
    })
}

/// Where an egress entry leads, as far as a NetworkPolicy can say.
#[derive(Debug, PartialEq, Eq)]
pub enum Dest {
    /// An `ipBlock` CIDR, with a port when one is written.
    Block { cidr: String, port: Option<u16> },
    /// Pods inside the cluster: a namespace and labels, sorted by key.
    Pods {
        namespace: String,
        labels: Vec<(String, String)>,
    },
    /// A host name, lower case, with its port when one is written: a NetworkPolicy holds none.
    Host { name: String, port: Option<u16> },
    /// A name only, no address.
    NoAddress,
    /// An `address` that is neither a string nor `{namespace, labels}`.
    Invalid,
}

/// An in-cluster address `{namespace, labels}`, both given, labels a non-empty map of strings.
fn pods(a: &Value) -> Dest {
    let keys: BTreeSet<&str> = entries(Some(a)).into_iter().map(|(k, _)| k).collect();
    let namespace = str_at(a, &["namespace"]).filter(|x| !x.is_empty());
    let labels: Option<Vec<(String, String)>> = entries(a.get("labels"))
        .into_iter()
        .map(|(k, v)| Some((k.to_owned(), v.as_str()?.to_owned())))
        .collect();
    match (namespace, labels) {
        (Some(ns), Some(mut l))
            if !l.is_empty() && keys == BTreeSet::from(["labels", "namespace"]) =>
        {
            l.sort();
            Dest::Pods {
                namespace: ns.into(),
                labels: l,
            }
        }
        _ => Dest::Invalid,
    }
}

/// The destination of an egress entry of a workload: its own `address` (a string, or
/// `{namespace, labels}` inside the cluster); else none for a named destination (`named: true`)
/// or one the binding did not resolve (`unresolved: true`); else the `reach` of the part its `to`
/// names; else its name read as an address (a bare word with no dot, no port and no scheme is a
/// name).
pub fn destination(arch: &Value, e: &Value) -> Dest {
    match e.get("address") {
        Some(Value::String(a)) => return parse(a, true),
        Some(a @ Value::Mapping(_)) => return pods(a),
        Some(_) => return Dest::Invalid,
        None => {}
    }
    let flag = |k: &str| e.get(k).and_then(Value::as_bool) == Some(true);
    if flag("named") || flag("unresolved") {
        return Dest::NoAddress;
    }
    if let Some(r) = str_at(e, &["to"]).and_then(|to| at(arch, &["parts", to, "reach"])) {
        if let Some(a) = str_at(r, &["address"]) {
            return parse(a, true);
        }
        if r.get("name").is_some() {
            return Dest::NoAddress;
        }
    }
    match text(e).or_else(|| str_at(e, &["name"]).map(Into::into)) {
        Some(x) => parse(&x, false),
        None => Dest::NoAddress,
    }
}

/// An address: `[scheme://]host[:port][/path]`, an IP, `ip:port`, a CIDR or `cidr:port`.
/// `explicit`: the text is declared as an address, so a bare word is a host name.
fn parse(x: &str, explicit: bool) -> Dest {
    let x = x.trim();
    if x.is_empty() {
        return Dest::NoAddress;
    }
    let (scheme, rest) = match x.split_once("://") {
        Some((_, r)) => (true, r),
        None => (false, x),
    };
    if let Some(c) = block(rest) {
        return Dest::Block {
            cidr: c,
            port: None,
        };
    }
    if let Some((c, p)) = rest.rsplit_once(':') {
        if let (Some(c), Ok(p)) = (block(c), p.parse::<u16>()) {
            return Dest::Block {
                cidr: c,
                port: Some(p),
            };
        }
    }
    let hostport = if scheme {
        rest.split('/').next().unwrap_or("")
    } else {
        rest
    };
    if let Ok(a) = hostport.parse::<SocketAddr>() {
        return Dest::Block {
            cidr: host(a.ip()),
            port: Some(a.port()),
        };
    }
    let bare = hostport
        .strip_prefix('[')
        .and_then(|h| h.strip_suffix(']'))
        .unwrap_or(hostport);
    if let Ok(ip) = bare.parse::<IpAddr>() {
        return Dest::Block {
            cidr: host(ip),
            port: None,
        };
    }
    let (name, port) = match hostport.rsplit_once(':') {
        Some((h, p)) if p.parse::<u16>().is_ok() => (h, p.parse::<u16>().ok()),
        _ => (hostport, None),
    };
    if explicit || scheme || port.is_some() || hostport.contains('.') {
        let name = name.split('/').next().unwrap_or("").to_lowercase();
        Dest::Host { name, port }
    } else {
        Dest::NoAddress
    }
}

/// One address as a CIDR.
fn host(ip: IpAddr) -> String {
    match ip {
        IpAddr::V4(a) => format!("{a}/32"),
        IpAddr::V6(a) => format!("{a}/128"),
    }
}

/// A CIDR `ip/len`, written with its host bits cleared; `None` when the text is none.
pub fn block(x: &str) -> Option<String> {
    let (ip, len) = x.split_once('/')?;
    let len: u32 = len.parse().ok()?;
    match ip.parse::<IpAddr>().ok()? {
        IpAddr::V4(a) if len <= 32 => {
            let mask = u32::MAX.checked_shl(32 - len).unwrap_or(0);
            Some(format!("{}/{len}", Ipv4Addr::from(u32::from(a) & mask)))
        }
        IpAddr::V6(a) if len <= 128 => {
            let mask = u128::MAX.checked_shl(128 - len).unwrap_or(0);
            Some(format!("{}/{len}", Ipv6Addr::from(u128::from(a) & mask)))
        }
        _ => None,
    }
}

fn is_external(p: &Value) -> bool {
    p.get("external").and_then(Value::as_bool) == Some(true)
}

/// The units of an architecture: deployed `workloads` parts in a scope, with their namespace. A
/// process workload runs on its host, not in a pod: it is no unit.
fn units(arch: &Value) -> BTreeMap<&str, (&str, &Value)> {
    let parts = entries(arch.get("parts"));
    let scope = |x: &str| {
        parts
            .iter()
            .any(|(pn, p)| *pn == x && block_of(p) == Some("scope"))
    };
    parts
        .iter()
        .filter(|(_, p)| {
            block_of(p) == Some("workloads")
                && str_at(p, &["kind"]) != Some("process")
                && !is_external(p)
        })
        .filter_map(|(pn, p)| {
            let ns = str_at(p, &["in"])?;
            scope(ns).then_some((*pn, (ns, *p)))
        })
        .collect()
}

/// Whether both ends of a link are units.
pub fn between_units(arch: &Value, l: &Value) -> bool {
    let units = units(arch);
    [str_at(l, &["from"]), str_at(l, &["to"])]
        .iter()
        .all(|x| x.is_some_and(|x| units.contains_key(x)))
}

/// The egress a declared architecture allows, for one part or for every part: the CIDRs of its
/// addressed destinations (for a host name, the address the binding gives it, [`addresses`]),
/// the units it links to (with their namespace), and whether it may reach the cluster's resolver
/// (when it has any egress entry or any egress rule).
pub struct Allowed {
    pub blocks: BTreeSet<String>,
    pub units: BTreeSet<(String, String)>,
    pub pods: BTreeSet<(String, Vec<(String, String)>)>,
    pub dns: bool,
}

pub fn allowed(arch: &Value, part: Option<&str>, addresses: &BTreeMap<String, String>) -> Allowed {
    let units = units(arch);
    let mut a = Allowed {
        blocks: BTreeSet::new(),
        units: BTreeSet::new(),
        pods: BTreeSet::new(),
        dns: false,
    };
    // A unit beside another runs in that unit's pod: its egress and its links are the pod's.
    let of_part = |u: &str| part.is_none_or(|x| x == u || pod_of(&units, u) == x);
    let mut any_egress = false;
    for (un, (_, p)) in &units {
        if !of_part(un) {
            continue;
        }
        for e in seq(p.get("egress")) {
            any_egress = true;
            match destination(arch, e) {
                Dest::Block { cidr, .. } => {
                    a.blocks.insert(cidr);
                }
                Dest::Pods { namespace, labels } => {
                    a.pods.insert((namespace, labels));
                }
                Dest::Host { name, .. } => {
                    if let Some(c) = addresses.get(&name) {
                        a.blocks.insert(c.clone());
                    }
                }
                _ => {}
            }
        }
    }
    for l in seq(arch.get("links")) {
        let (Some(from), Some(to)) = (str_at(l, &["from"]), str_at(l, &["to"])) else {
            continue;
        };
        if !units.contains_key(from) || !of_part(from) {
            continue;
        }
        if let Some((ns, _)) = units.get(to) {
            a.units
                .insert((pod_of(&units, to).to_owned(), (*ns).to_owned()));
        }
    }
    a.dns = any_egress || !a.blocks.is_empty() || !a.units.is_empty() || !a.pods.is_empty();
    a
}

/// The labels of a selector that holds `matchLabels` and nothing else.
fn labels(v: &Value) -> Option<Vec<(&str, &str)>> {
    let m = v.as_mapping()?;
    if m.len() != 1 {
        return None;
    }
    entries(v.get("matchLabels"))
        .into_iter()
        .map(|(k, x)| Some((k, x.as_str()?)))
        .collect()
}

/// Whether one peer of an egress rule (`to[]` of a NetworkPolicy in namespace `ns`) is a
/// destination the declared architecture allows.
pub fn peer_declared(a: &Allowed, peer: &Value, ns: &str) -> bool {
    let keys: BTreeSet<&str> = entries(Some(peer)).into_iter().map(|(k, _)| k).collect();
    if keys == BTreeSet::from(["ipBlock"]) {
        return str_at(peer, &["ipBlock", "cidr"])
            .and_then(block)
            .is_some_and(|c| a.blocks.contains(&c));
    }
    let pods = peer.get("podSelector").and_then(labels);
    let nss = match peer.get("namespaceSelector") {
        None => Some(None),
        Some(x) => labels(x).map(Some),
    };
    let (Some(pods), Some(nss)) = (pods, nss) else {
        return false;
    };
    if !keys
        .iter()
        .all(|k| matches!(*k, "podSelector" | "namespaceSelector"))
    {
        return false;
    }
    let ns = match nss.as_deref() {
        None => ns,
        Some([(NS_LABEL, other)]) => other,
        Some(_) => return false,
    };
    if pods.as_slice() == [("k8s-app", "kube-dns")] && ns == "kube-system" && a.dns {
        return true;
    }
    if let [(LABEL, unit)] = pods.as_slice() {
        if a.units.contains(&((*unit).into(), ns.into())) {
            return true;
        }
    }
    let mut labels: Vec<(String, String)> = pods
        .iter()
        .map(|(k, v)| ((*k).into(), (*v).into()))
        .collect();
    labels.sort();
    a.pods.contains(&(ns.into(), labels))
}

fn selector(unit: &str) -> Value {
    map([("matchLabels", map([(LABEL, s(unit))]))])
}

/// The pods of a unit in namespace `ns`, seen from a policy in namespace `from_ns`.
fn peer(unit: &str, ns: &str, from_ns: &str) -> Value {
    let mut m = Mapping::new();
    m.insert(s("podSelector"), selector(unit));
    if ns != from_ns {
        m.insert(
            s("namespaceSelector"),
            map([("matchLabels", map([(NS_LABEL, s(ns))]))]),
        );
    }
    Value::Mapping(m)
}

fn ports(proto: &str, ps: &[u64]) -> Value {
    list(
        ps.iter()
            .map(|p| map([("protocol", s(proto)), ("port", n(*p))]))
            .collect(),
    )
}

/// A NetworkPolicy port of a range of UDP ports: `port` its first, `endPort` its last.
fn udp_range_port(a: u64, b: u64) -> Value {
    map([("protocol", s("UDP")), ("port", n(a)), ("endPort", n(b))])
}

fn rule(side: &str, peers: Value, ps: Option<Value>) -> Value {
    let mut m = Mapping::new();
    m.insert(s(side), peers);
    if let Some(p) = ps {
        m.insert(s("ports"), p);
    }
    Value::Mapping(m)
}

fn dns_rule() -> Value {
    let resolver = map([
        (
            "namespaceSelector",
            map([("matchLabels", map([(NS_LABEL, s("kube-system"))]))]),
        ),
        (
            "podSelector",
            map([("matchLabels", map([("k8s-app", s("kube-dns"))]))]),
        ),
    ]);
    let mut ps = Vec::new();
    for proto in ["UDP", "TCP"] {
        ps.push(map([("protocol", s(proto)), ("port", n(53))]));
    }
    rule("to", list(vec![resolver]), Some(list(ps)))
}

#[derive(Default)]
struct Rules {
    ingress: Vec<Value>,
    egress: Vec<Value>,
}

/// A rule written: mapped, or mapped with loss when it has a loss of its own or the target does
/// not enforce network rules.
fn written(step: &mut Step, net: &Target, object: &str, to: &str, note: &str, loss: Option<&str>) {
    let off = net.enforce == Some(Enforce::NotEnforced);
    match (loss, off) {
        (None, false) => step.mapped(object, to, note),
        (Some(l), false) => step.loss(object, Some(to), l),
        (None, true) => step.loss(object, Some(to), &format!("{NOT_ENFORCED}; {note}")),
        (Some(l), true) => step.loss(object, Some(to), &format!("{l}; {NOT_ENFORCED}")),
    }
}

fn policy_name(unit: &str) -> String {
    format!("allow-{unit}")
}

/// The unit whose pod runs unit `u`: the unit `u` is placed beside, else `u` itself.
fn pod_of<'a>(units: &BTreeMap<&'a str, (&'a str, &'a Value)>, u: &'a str) -> &'a str {
    units
        .get(u)
        .and_then(|(_, p)| crate::arch::ess::beside_of(p))
        .and_then(|h| units.get_key_value(h))
        .map_or(u, |(k, _)| *k)
}

/// The units that run in the pod of unit `host`: `host` first, then the units beside it.
fn members<'a>(
    units: &BTreeMap<&'a str, (&'a str, &'a Value)>,
    host: &'a str,
) -> Vec<(&'a str, &'a Value)> {
    let mut m: Vec<(&str, &Value)> = units
        .get(host)
        .map(|(_, p)| (host, *p))
        .into_iter()
        .collect();
    m.extend(
        units
            .iter()
            .filter(|(u, _)| **u != host && pod_of(units, u) == host)
            .map(|(u, (_, p))| (*u, *p)),
    );
    m
}

/// Append the NetworkPolicies of an architecture to `out` and their entries to `step`.
pub fn rules(arch: &Value, digest: &str, net: &Target, step: &mut Step, out: &mut Vec<Manifest>) {
    let note = match net.enforce {
        Some(Enforce::Enforced) => "the target enforces network rules",
        Some(Enforce::NotEnforced) => {
            "the target does not enforce network rules: every rule is written and mapped with loss"
        }
        None => "not declared (no target.network_policy): rules written; whether the target enforces them is not known",
    };
    step.mapped(&net.object, "", note);
    let parts = entries(arch.get("parts"));
    let units = units(arch);

    for (pn, p) in &parts {
        if block_of(p) != Some("scope") || is_external(p) {
            continue;
        }
        let pp = format!("parts.{pn}");
        out.push(Manifest {
            file: format!("networkpolicy-{pn}-{DENY}.yaml"),
            doc: map([
                ("apiVersion", s("networking.k8s.io/v1")),
                ("kind", s("NetworkPolicy")),
                (
                    "metadata",
                    meta(DENY, Some(pn), pn, &provenance(p, digest, &pp), None),
                ),
                (
                    "spec",
                    map([
                        ("podSelector", Value::Mapping(Mapping::new())),
                        ("policyTypes", list(vec![s("Ingress"), s("Egress")])),
                    ]),
                ),
            ]),
        });
        written(
            step,
            net,
            &format!("{pp}.network"),
            &format!("NetworkPolicy {pn}/{DENY}"),
            "default deny: no ingress and no egress for any pod of the namespace but what a rule allows",
            None,
        );
    }

    let mut rules: BTreeMap<&str, Rules> = BTreeMap::new();
    let mut open: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for (un, (ns, p)) in &units {
        let all = served(p).unwrap_or_default().all;
        for (k, port) in all.iter().enumerate() {
            let r = rules.entry(pod_of(&units, un)).or_default();
            r.ingress
                .push(map([("ports", ports("TCP", std::slice::from_ref(port)))]));
            let to = format!(
                "NetworkPolicy {ns}/{} ingress[{}]",
                policy_name(pod_of(&units, un)),
                r.ingress.len() - 1
            );
            written(
                step,
                net,
                &format!("parts.{un}.ports[{k}]"),
                &to,
                &format!("declared ingress: served on every address, open to any source on TCP port {port}"),
                None,
            );
            open.entry(un).or_default().push(to);
        }
        // UDP ports and ranges (`story:l4-media-endpoints`), each open to any source; a range
        // whole, `port` to `endPort`.
        for (i, x) in seq(p.get("ports")).iter().enumerate() {
            let (obj, entry, what) = if let Some((a, b)) = crate::arch::udp_range(x) {
                (
                    format!("parts.{un}.ports[{i}].udp_range"),
                    udp_range_port(a, b),
                    format!("UDP ports {a}-{b}"),
                )
            } else if let Some(u) = crate::arch::udp_port(x) {
                (
                    format!("parts.{un}.ports[{i}].udp"),
                    map([("protocol", s("UDP")), ("port", n(u))]),
                    format!("UDP port {u}"),
                )
            } else {
                continue;
            };
            let r = rules.entry(pod_of(&units, un)).or_default();
            r.ingress.push(map([("ports", list(vec![entry]))]));
            let to = format!(
                "NetworkPolicy {ns}/{} ingress[{}]",
                policy_name(pod_of(&units, un)),
                r.ingress.len() - 1
            );
            written(
                step,
                net,
                &obj,
                &to,
                &format!("declared ingress: served on every address, open to any source on {what}"),
                None,
            );
            open.entry(un).or_default().push(to);
        }
    }
    for (i, l) in seq(arch.get("links")).iter().enumerate() {
        let obj = format!("links[{i}].network");
        let from = str_at(l, &["from"]).unwrap_or("");
        let to = str_at(l, &["to"]).unwrap_or("");
        match (units.get(from), units.get(to)) {
            (Some((fns, _)), Some((tns, tp))) => {
                let sv = served(tp).unwrap_or_default();
                let mut ps: Vec<Value> = sv
                    .all
                    .iter()
                    .map(|p| map([("protocol", s("TCP")), ("port", n(*p))]))
                    .collect();
                ps.extend(
                    sv.udp
                        .iter()
                        .map(|p| map([("protocol", s("UDP")), ("port", n(*p))])),
                );
                ps.extend(sv.ranges.iter().map(|(a, b)| udp_range_port(*a, *b)));
                let ps = (!ps.is_empty()).then(|| list(ps));
                let loss = ps.is_none().then_some(
                    "no served port: the rule allows the whole unit, every port",
                );
                let (fpod, tpod) = (pod_of(&units, from), pod_of(&units, to));
                let r = rules.entry(tpod).or_default();
                r.ingress
                    .push(rule("from", list(vec![peer(fpod, fns, tns)]), ps.clone()));
                let ti = r.ingress.len() - 1;
                let r = rules.entry(fpod).or_default();
                r.egress.push(rule("to", list(vec![peer(tpod, tns, fns)]), ps));
                let fi = r.egress.len() - 1;
                written(
                    step,
                    net,
                    &obj,
                    &format!(
                        "NetworkPolicy {tns}/{} ingress[{ti}], NetworkPolicy {fns}/{} egress[{fi}]",
                        policy_name(tpod),
                        policy_name(fpod)
                    ),
                    "a link between two units: ingress on the target from the source's pods, egress on the source, on the target's served ports",
                    loss,
                );
            }
            (Some(_), None) => step.mapped(
                &obj,
                "",
                "to a part that is no unit: no rule from the link; an egress entry of the source decides",
            ),
            (None, Some(_)) => match open.get(to) {
                Some(tos) => written(
                    step,
                    net,
                    &obj,
                    &tos.join(", "),
                    "from outside the cluster: allowed by the target's declared ingress",
                    None,
                ),
                None => step.loss(
                    &obj,
                    None,
                    "from outside the cluster: the target declares no ingress; no rule written, the default deny blocks it",
                ),
            },
            (None, None) => step.mapped(&obj, "", "neither end is a unit: no network rule"),
        }
    }

    for (host, (ns, _)) in &units {
        if pod_of(&units, host) != *host {
            continue;
        }
        let pod = members(&units, host);
        for (un, p) in &pod {
            let pp = format!("parts.{un}");
            let un = host;
            for (j, e) in seq(p.get("egress")).iter().enumerate() {
                let obj = format!("{pp}.egress[{j}]");
                match destination(arch, e) {
                Dest::Block { cidr, port } => {
                    let peers = list(vec![map([("ipBlock", map([("cidr", s(&cidr))]))])]);
                    let r = rules.entry(un).or_default();
                    r.egress.push(rule(
                        "to",
                        peers,
                        port.map(|x| ports("TCP", &[u64::from(x)])),
                    ));
                    let k = r.egress.len() - 1;
                    let at_port = port.map(|x| format!(", TCP port {x}")).unwrap_or_default();
                    written(
                        step,
                        net,
                        &obj,
                        &format!("NetworkPolicy {ns}/{} egress[{k}]", policy_name(un)),
                        &format!("an address: ipBlock {cidr}{at_port}"),
                        None,
                    );
                }
                Dest::Pods { namespace, labels } => {
                    let shown: Vec<String> =
                        labels.iter().map(|(k, v)| format!("{k}={v}")).collect();
                    let mut sel = Mapping::new();
                    for (k, v) in &labels {
                        sel.insert(s(k), s(v));
                    }
                    let peers = list(vec![map([
                        (
                            "namespaceSelector",
                            map([("matchLabels", map([(NS_LABEL, s(&namespace))]))]),
                        ),
                        ("podSelector", map([("matchLabels", Value::Mapping(sel))])),
                    ])]);
                    let r = rules.entry(un).or_default();
                    r.egress.push(rule("to", peers, None));
                    let k = r.egress.len() - 1;
                    written(
                        step,
                        net,
                        &obj,
                        &format!("NetworkPolicy {ns}/{} egress[{k}]", policy_name(un)),
                        &format!(
                            "an address inside the cluster: namespace {namespace}, pods labelled {}",
                            shown.join(",")
                        ),
                        None,
                    );
                }
                Dest::Invalid => step.refuse(
                    &obj,
                    "egress_address",
                    "an address is a CIDR, an IP, host:port, or {namespace, labels}",
                ),
                Dest::Host { name, port } => match net.addresses.get(&name) {
                    Some(cidr) => {
                        let peers = list(vec![map([("ipBlock", map([("cidr", s(cidr))]))])]);
                        let r = rules.entry(un).or_default();
                        r.egress.push(rule(
                            "to",
                            peers,
                            port.map(|x| ports("TCP", &[u64::from(x)])),
                        ));
                        let k = r.egress.len() - 1;
                        let at_port = port.map(|x| format!(", TCP port {x}")).unwrap_or_default();
                        let loss = format!("address is a host name, {name}: a NetworkPolicy holds no host name; ipBlock {cidr}{at_port}, the address the binding's {ADDRESSES} gives {name}");
                        written(
                            step,
                            net,
                            &obj,
                            &format!("NetworkPolicy {ns}/{} egress[{k}]", policy_name(un)),
                            "",
                            Some(&loss),
                        );
                    }
                    None => step.loss(
                        &obj,
                        None,
                        &format!("address is a host name, {name}: a NetworkPolicy holds no host name; no rule written: the binding's {ADDRESSES} would give {name} its address"),
                    ),
                },
                Dest::NoAddress => {
                    step.loss(&obj, None, "destination has no address: no rule written")
                }
            }
            }
        }
        let (un, pp) = (host, format!("parts.{host}"));
        // Any egress entry of a unit of the pod, whether or not it got a rule, needs a resolver
        // to reach its peer.
        let declared = pod.iter().any(|(_, p)| !seq(p.get("egress")).is_empty());
        if declared || rules.get(un).is_some_and(|r| !r.egress.is_empty()) {
            let r = rules.entry(un).or_default();
            r.egress.push(dns_rule());
            let k = r.egress.len() - 1;
            written(
                step,
                net,
                &format!("{pp}.network.dns"),
                &format!("NetworkPolicy {ns}/{} egress[{k}]", policy_name(un)),
                "the unit has egress: DNS to the cluster's resolver (kube-dns in kube-system), UDP and TCP 53",
                None,
            );
        }
        for (un, p) in &pod {
            let pp = format!("parts.{un}");
            match (p.get("network").map(|v| v.as_str()), net.enforce) {
            // The host network is a placement need, written with the workload.
            (None, _) | (Some(Some("host")), _) => {}
            (Some(Some("isolated")), Some(Enforce::Enforced)) => step.mapped(
                &format!("{pp}.network"),
                "",
                "requires network isolation: the default deny and the allow rules give it",
            ),
            (Some(Some("isolated")), Some(Enforce::NotEnforced)) => step.refuse(
                &format!("{pp}.network"),
                "network_isolation_unmet",
                "requires network isolation; the target does not enforce network rules",
            ),
            (Some(Some("isolated")), None) => step.loss(
                &format!("{pp}.network"),
                None,
                "requires network isolation; the target does not say whether it enforces network rules",
            ),
            (Some(_), _) => step.refuse(&format!("{pp}.network"), "network_form", "known value: isolated"),
        }
        }
    }

    for (un, r) in rules {
        let Some((ns, p)) = units.get(un) else {
            continue;
        };
        let mut types = Vec::new();
        let mut spec = Mapping::new();
        spec.insert(s("podSelector"), selector(un));
        if !r.ingress.is_empty() {
            types.push(s("Ingress"));
        }
        if !r.egress.is_empty() {
            types.push(s("Egress"));
        }
        spec.insert(s("policyTypes"), list(types));
        if !r.ingress.is_empty() {
            spec.insert(s("ingress"), list(r.ingress));
        }
        if !r.egress.is_empty() {
            spec.insert(s("egress"), list(r.egress));
        }
        let name = policy_name(un);
        let pp = format!("parts.{un}");
        out.push(Manifest {
            file: format!("networkpolicy-{ns}-{name}.yaml"),
            doc: map([
                ("apiVersion", s("networking.k8s.io/v1")),
                ("kind", s("NetworkPolicy")),
                (
                    "metadata",
                    meta(&name, Some(ns), un, &provenance(p, digest, &pp), None),
                ),
                ("spec", Value::Mapping(spec)),
            ]),
        });
    }
}
