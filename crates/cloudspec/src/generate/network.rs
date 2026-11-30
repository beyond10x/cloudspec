//! Network rules: Kubernetes NetworkPolicies from the links and egress entries of an
//! architecture, default deny.
//!
//! - Every namespace gets `default-deny`: every pod, no ingress, no egress.
//! - A served port on every address (an `ingress` entry with `bind: all`, or with no bind) is
//!   declared ingress, open to callers outside the unit: an ingress allow from any source on that
//!   port (TCP). A port bound to loopback gets no rule. A UDP port (`udp`, the UDP half of
//!   `tcp_udp`) is open the same way on UDP, and a range of UDP ports whole (`port` and
//!   `endPort`).
//! - A range of UDP ports of a part beside a runtime (`story:beside-udp-range`) is one rule of
//!   the runtime pod's policy, never open to any source by default: open to the peers of the
//!   links that reach it (a unit's pods; an external part's `reach.pods`, or the pods
//!   `network.addresses` gives its host name, as a namespaceSelector and a podSelector; its
//!   `reach.address`, an IP or a CIDR, or the address `network.addresses` gives its host name,
//!   as an `ipBlock`; an external part with none is no peer, with loss), to any source when the
//!   port says `from: any` (with loss), and refused when no link reaches it
//!   (`udp_range_unlinked`). A link's own ingress rule leaves that range out.
//! - A link from an external part reached as pods (`story:udp-range-peer-by-pods`) allows
//!   ingress on the target from those pods on the target's served ports, as a link from a unit.
//! - A link between two units (both `workloads` parts, neither external) allows ingress on the
//!   target from the source's pods and egress on the source to the target's pods, on the target's
//!   served ports (TCP, UDP, a range whole). A target that serves no port on every address gets
//!   a rule for the whole unit, mapped with loss.
//! - A link from a unit that names its out port (`from_port`) to an external part stands for the
//!   egress entry `{to: <part>}` of the unit (`story:contract-port-addresses`, [`link_egress`]),
//!   unless the unit has that entry; its rule is the coverage entry `links[<i>].network`.
//! - An egress entry with an address (its own `address`, the `reach.address` or `reach.pods` of
//!   the external part its `to` names, or a destination name that is an address) allows egress
//!   to that address: an IP or a CIDR becomes an `ipBlock`, with its port when one is written;
//!   `{namespace, labels}` becomes a namespaceSelector and a podSelector. A host name has no
//!   NetworkPolicy form: the binding's `network.addresses` ([`addresses`],
//!   `story:egress-host-names`) gives its address, an `ipBlock` with the entry's port, mapped
//!   with loss, or its pods ([`host_pods`]), a namespaceSelector and a podSelector with the
//!   entry's port, mapped; with neither it gets no rule, and neither does a destination with no
//!   address (`named: true` or `unresolved: true` without `address`, a reach by name, a bare
//!   name), both mapped with loss. No rule is widened to any address.
//! - A host name the binding gives the token `cluster-host` ([`HOST_TOKEN`],
//!   `story:binding-address-resolved-at-apply`), the address of the host the cluster runs on,
//!   gets the placeholder `<cluster-host:<host name>>` ([`placeholder`]) where its address goes:
//!   no CIDR, so a cluster refuses a rule that still holds it, and never every address. The apply
//!   step puts the address in its place (`docs/cli.md` § An address resolved at apply time);
//!   [`placeholder_list`] lists each placeholder written with its host, and the rule is mapped
//!   with loss, "address resolved at apply time".
//! - A unit with any egress entry or egress rule may also reach the cluster's resolver (kube-dns
//!   in kube-system, UDP and TCP 53), so a name always resolves.
//! - A forward a frontend's static-file server carries, on a cluster that serves no Ingress
//!   ([`Forward`]), is a rule as a link between the frontend and the unit, on the forward's port.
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
    /// The pods the binding gives host names ([`host_pods`]).
    pub pods: BTreeMap<String, PodSet>,
    /// The port the runtime of each `ess_system` part serves its in ports on, as the binding
    /// gives it ([`ess_ports`]).
    pub ess_ports: BTreeMap<String, u64>,
}

/// The binding field that gives a host name its address (`story:egress-host-names`).
pub const ADDRESSES: &str = "network.addresses";

/// An address `network.addresses` may give a host name, as a CIDR: one IP (`/32`, `/128`) or a
/// CIDR, never every address (a prefix length of 0). `None` for any other text.
pub fn address_block(x: &str) -> Option<String> {
    let c = block(x).or_else(|| x.parse::<IpAddr>().ok().map(host))?;
    (!c.ends_with("/0")).then_some(c)
}

/// The token `network.addresses` may give a host name instead of an address: the address of the
/// host the cluster runs on, put in place when the manifests are applied.
pub const HOST_TOKEN: &str = "cluster-host";

/// What the apply step resolves, in the loss of a rule that holds a placeholder.
pub const AT_APPLY: &str = "address resolved at apply time";

/// The placeholder of the address of the host a cluster runs on, where a rule to `host` needs an
/// address: `<cluster-host:<host>>`. It is no CIDR, so a cluster refuses a rule that holds it.
pub fn placeholder(host: &str) -> String {
    format!("<{HOST_TOKEN}:{host}>")
}

/// The host name of a placeholder ([`placeholder`]); `None` for any other text.
pub fn placeholder_host(x: &str) -> Option<&str> {
    x.strip_prefix('<')?
        .strip_prefix(HOST_TOKEN)?
        .strip_prefix(':')?
        .strip_suffix('>')
}

/// Whether `x` is a value `network.addresses` accepts: an IP or CIDR ([`address_block`]) or the
/// token ([`HOST_TOKEN`]).
pub fn address_value(x: &str) -> bool {
    x == HOST_TOKEN || address_block(x).is_some()
}

/// The addresses the binding's `network.addresses` (`{<host name>: <IP, CIDR or
/// cluster-host>}`) gives host names, by host name, each as a CIDR ([`address_block`]), or for
/// the token its placeholder ([`placeholder`]). An entry of another form is left out; the check
/// refuses it first (`binding_address_form`).
pub fn addresses(binding: Option<&Value>) -> BTreeMap<String, String> {
    let given = binding.and_then(|b| at(b, &["network", "addresses"]));
    entries(given)
        .into_iter()
        .filter_map(|(h, v)| {
            let v = text(v)?;
            let a = if v == HOST_TOKEN {
                placeholder(h)
            } else {
                address_block(&v)?
            };
            Some((h.to_owned(), a))
        })
        .collect()
}

/// The addresses after the apply step put `cidr` in place of each placeholder.
pub fn resolved(addresses: &BTreeMap<String, String>, cidr: &str) -> BTreeMap<String, String> {
    addresses
        .iter()
        .map(|(h, a)| {
            let a = if placeholder_host(a).is_some() {
                cidr.to_owned()
            } else {
                a.clone()
            };
            (h.clone(), a)
        })
        .collect()
}

/// The list of the placeholders the manifests `texts` hold (`cloudspec-placeholders/1`), each
/// `{placeholder, host, token}` in host order; `None` when they hold none.
pub fn placeholder_list<'a>(
    addresses: &BTreeMap<String, String>,
    texts: impl Iterator<Item = &'a str> + Clone,
) -> Option<serde_json::Value> {
    let listed: Vec<serde_json::Value> = addresses
        .iter()
        .filter(|(_, a)| placeholder_host(a).is_some())
        .filter(|(_, a)| texts.clone().any(|t| t.contains(a.as_str())))
        .map(|(h, a)| serde_json::json!({"placeholder": a, "host": h, "token": HOST_TOKEN}))
        .collect();
    (!listed.is_empty())
        .then(|| serde_json::json!({"format": "cloudspec-placeholders/1", "placeholders": listed}))
}

/// The loss of a rule whose peer is the address `cidr` the binding gives the host name `name`:
/// a placeholder is resolved at apply time.
fn given_address(name: &str, cidr: &str) -> String {
    if placeholder_host(cidr).is_some() {
        format!("{AT_APPLY}: the binding's {ADDRESSES} gives {name} the token {HOST_TOKEN}, the address of the host the cluster runs on; the apply step puts it in place of {cidr}")
    } else {
        format!("the address the binding's {ADDRESSES} gives {name}")
    }
}

/// The port the runtime of each `ess_system` part serves its in ports on: the binding's
/// `ess_runtime.<part>.port`, when it is one of 1 to 65535.
pub fn ess_ports(binding: Option<&Value>) -> BTreeMap<String, u64> {
    entries(binding.and_then(|b| b.get("ess_runtime")))
        .into_iter()
        .filter_map(|(k, v)| {
            let p = at(v, &["port"]).and_then(Value::as_u64)?;
            (1..=65535).contains(&p).then(|| (k.to_owned(), p))
        })
        .collect()
}

/// The served ports of a unit as the rules of its links reach them: an `ess_system` with its
/// runtime's port is served there, every in port on it ([`ess_ports`]); any other unit on its
/// own served ports.
fn served_at(net: &Target, unit: &str, p: &Value) -> super::Served {
    match net.ess_ports.get(unit) {
        Some(port) if crate::arch::ess::is(p) => super::Served {
            all: vec![*port],
            ..Default::default()
        },
        _ => served(p).unwrap_or_default(),
    }
}

/// The numbers the contract in ports of a part are served on, with each port's index
/// (`story:contract-port-addresses`).
fn contract_numbers(p: &Value) -> Vec<(usize, u64)> {
    seq(p.get("ports"))
        .iter()
        .enumerate()
        .filter(|(_, x)| str_at(x, &["direction"]) == Some("in"))
        .filter_map(|(i, x)| {
            let n = x
                .get("tcp")
                .or_else(|| x.get("port"))
                .and_then(Value::as_u64)?;
            Some((i, n))
        })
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
            pods: BTreeMap::new(),
            ess_ports: BTreeMap::new(),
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
        pods: BTreeMap::new(),
        ess_ports: BTreeMap::new(),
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

/// Pods of the cluster outside the architecture: a namespace and labels, sorted by key.
pub type PodSet = (String, Vec<(String, String)>);

/// The name part of a label key, and a label value that is not empty: 1 to 63 letters, digits,
/// `-`, `_` and `.`, a letter or a digit at either end.
fn label_name(x: &str) -> bool {
    let b = x.as_bytes();
    (1..=63).contains(&b.len())
        && b.iter()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.'))
        && b[0].is_ascii_alphanumeric()
        && b[b.len() - 1].is_ascii_alphanumeric()
}

/// A label key: a name ([`label_name`]), after a DNS subdomain prefix and `/` or not.
fn label_key(x: &str) -> bool {
    match x.split_once('/') {
        Some((prefix, name)) => crate::config::dns_name(prefix) && label_name(name),
        None => label_name(x),
    }
}

/// Pods named by a reach or by the binding's `network.addresses`
/// (`story:udp-range-peer-by-pods`): `{namespace, labels}` and nothing else, the namespace an
/// RFC 1123 label, the labels a map of at least one label, each key a label key and each value a
/// label value (empty, or a name of [`label_name`]). `Err` names what is not.
pub fn pods_form(v: &Value) -> Result<PodSet, String> {
    let Some(m) = v.as_mapping() else {
        return Err("pods are {namespace, labels: {<key>: <value>}}".into());
    };
    if let Some(k) = m
        .keys()
        .map(|k| text(k).unwrap_or_default())
        .find(|k| k != "namespace" && k != "labels")
    {
        return Err(format!(
            "{k} is no field of pods, which take namespace and labels"
        ));
    }
    let ns = match v.get("namespace").map(Value::as_str) {
        Some(Some(ns)) if crate::config::rfc1123_label(ns) => ns,
        Some(_) => return Err(format!(
            "the namespace {} is no namespace name, an RFC 1123 label (1 to 63 lower-case letters, digits and -)",
            v.get("namespace").and_then(text).unwrap_or_default()
        )),
        None => return Err("pods name their namespace".into()),
    };
    let Some(labels) = v.get("labels").and_then(Value::as_mapping) else {
        return Err("pods name their labels, a map {<key>: <value>}".into());
    };
    if labels.is_empty() {
        return Err(
            "the labels are empty, which would select every pod of the namespace; name at least one"
                .into(),
        );
    }
    let mut out = Vec::new();
    for (k, x) in labels {
        let key = text(k).unwrap_or_default();
        if !label_key(&key) {
            return Err(format!("the label key {key} is no label key ([<DNS subdomain>/]<name>, the name 1 to 63 letters, digits, -, _ and ., a letter or a digit at either end)"));
        }
        match x.as_str() {
            Some(val) if val.is_empty() || label_name(val) => {
                out.push((key, val.to_owned()));
            }
            _ => return Err(format!("the value of the label {key}, {}, is no label value (empty, or 1 to 63 letters, digits, -, _ and ., a letter or a digit at either end)", text(x).unwrap_or_default())),
        }
    }
    out.sort();
    Ok((ns.to_owned(), out))
}

/// The pods the binding's `network.addresses` gives host names (`{<host name>: {namespace,
/// labels}}`), by host name. An entry of another form is left out; the check refuses it first
/// (`binding_address_form`).
pub fn host_pods(binding: Option<&Value>) -> BTreeMap<String, PodSet> {
    let given = binding.and_then(|b| at(b, &["network", "addresses"]));
    entries(given)
        .into_iter()
        .filter(|(_, v)| v.is_mapping())
        .filter_map(|(h, v)| Some((h.to_owned(), pods_form(v).ok()?)))
        .collect()
}

/// The peer or destination of pods: their namespace by its name label and the pods by their
/// labels, both always written.
fn pods_selector((ns, labels): &PodSet) -> Value {
    let mut sel = Mapping::new();
    for (k, v) in labels {
        sel.insert(s(k), s(v));
    }
    map([
        (
            "namespaceSelector",
            map([("matchLabels", map([(NS_LABEL, s(ns))]))]),
        ),
        ("podSelector", map([("matchLabels", Value::Mapping(sel))])),
    ])
}

/// Pods as a coverage note shows them: `namespace <ns>, pods labelled <k>=<v>,...`.
fn pods_shown((ns, labels): &PodSet) -> String {
    let shown: Vec<String> = labels.iter().map(|(k, v)| format!("{k}={v}")).collect();
    format!("namespace {ns}, pods labelled {}", shown.join(","))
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
        if let Some(p) = r.get("pods") {
            return match pods_form(p) {
                Ok((namespace, labels)) => Dest::Pods { namespace, labels },
                Err(_) => Dest::Invalid,
            };
        }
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

/// The egress entries the links of an architecture stand for (`story:contract-port-addresses`):
/// each link from a unit that names its out port (`from_port`) to an external part, as the entry
/// `{to: <part>}` (its destination the part's reach, [`destination`]), with the link's index and
/// the unit; none where the unit has an egress entry to that part already, which is the rule.
fn link_egress(
    arch: &Value,
    units: &BTreeMap<&str, (&str, &Value)>,
) -> Vec<(usize, String, Value)> {
    seq(arch.get("links"))
        .iter()
        .enumerate()
        .filter_map(|(i, l)| {
            let (from, to) = (str_at(l, &["from"])?, str_at(l, &["to"])?);
            str_at(l, &["from_port"])?;
            let (_, p) = units.get(from)?;
            let tp = at(arch, &["parts", to])?;
            if !is_external(tp)
                || seq(p.get("egress"))
                    .iter()
                    .any(|e| str_at(e, &["to"]) == Some(to))
            {
                return None;
            }
            Some((i, from.to_owned(), map([("to", s(to))])))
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
/// the units it links to or, for a frontend whose static-file server carries its forwards
/// (`forwarded`), forwards to (with their namespace), and whether it may reach the cluster's
/// resolver (when it has any egress entry or any egress rule).
pub struct Allowed {
    pub blocks: BTreeSet<String>,
    pub units: BTreeSet<(String, String)>,
    pub pods: BTreeSet<(String, Vec<(String, String)>)>,
    pub dns: bool,
}

pub fn allowed(
    arch: &Value,
    part: Option<&str>,
    addresses: &BTreeMap<String, String>,
    host_pods: &BTreeMap<String, PodSet>,
    forwarded: bool,
) -> Allowed {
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
        // Its egress entries, and the links from it to external parts that name an out port.
        let by_link: Vec<Value> = link_egress(arch, &units)
            .into_iter()
            .filter(|(_, f, _)| f.as_str() == *un)
            .map(|(_, _, e)| e)
            .collect();
        for e in seq(p.get("egress")).iter().chain(by_link.iter()) {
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
                    } else if let Some(p) = host_pods.get(&name) {
                        a.pods.insert(p.clone());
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
    // A frontend's pods reach the units its forwards name only when its static-file server
    // carries them (`forwarded`, [`super::files::carried`]); in every other mode such a rule
    // stays undeclared (default deny).
    for (un, (_, p)) in &units {
        if !forwarded || !of_part(un) || str_at(p, &["kind"]) != Some("frontend") {
            continue;
        }
        for f in seq(p.get("forward")) {
            if let Some((to, (ns, _))) = str_at(f, &["to"]).and_then(|t| units.get_key_value(t)) {
                a.units
                    .insert((pod_of(&units, to).to_owned(), (*ns).to_owned()));
            }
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
            .and_then(|c| block(c).or_else(|| placeholder_host(c).map(|_| c.to_owned())))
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

/// What the rules of the ranges of UDP ports beside a runtime gave each link, by its index: the
/// rules it reaches the range by, and why its source is no peer of one.
#[derive(Default)]
struct Ranged {
    rules: BTreeMap<usize, Vec<String>>,
    none: BTreeMap<usize, String>,
}

/// Whether the link `l` reaches the range `(a, b)` of the port `x`: it names no `to_port` (it
/// reaches the whole part), or names that port or a number inside the range.
fn reaches_range(x: &Value, (a, b): (u64, u64), l: &Value) -> bool {
    match l.get("to_port") {
        None => true,
        Some(Value::String(name)) => str_at(x, &["name"]) == Some(name.as_str()),
        Some(v) => v.as_u64().is_some_and(|n| (a..=b).contains(&n)),
    }
}

/// How a rule names an external part as its peer.
enum Peer {
    /// An `ipBlock` CIDR, with the host name the binding gave it for.
    Block { cidr: String, host: Option<String> },
    /// Pods by namespace and labels (`story:udp-range-peer-by-pods`), with the host name the
    /// binding gave them for.
    Pods { pods: PodSet, host: Option<String> },
}

impl Peer {
    fn value(&self) -> Value {
        match self {
            Peer::Block { cidr, .. } => map([("ipBlock", map([("cidr", s(cidr))]))]),
            Peer::Pods { pods, .. } => pods_selector(pods),
        }
    }
}

/// How an external part is reached, as the peer of a rule: its `reach.pods` as pods; its
/// `reach.address` as an `ipBlock` when that is an IP or a CIDR; else what the binding's
/// `network.addresses` gives its host name, an address or pods (with that name). `Err` with why
/// it has none: a reach by name, no reach, a host name the binding gives nothing, every address.
fn external_peer(arch: &Value, part: &str, net: &Target) -> Result<Peer, String> {
    let p = at(arch, &["parts", part]);
    if !p.is_some_and(is_external) {
        return Err(format!(
            "{part} is no unit and no external part: it has no address"
        ));
    }
    if let Some(v) = p.and_then(|p| at(p, &["reach", "pods"])) {
        return pods_form(v)
            .map(|pods| Peer::Pods { pods, host: None })
            .map_err(|e| format!("{part} has reach.pods of another form: {e}"));
    }
    let Some(a) = p.and_then(|p| str_at(p, &["reach", "address"])) else {
        return Err(format!("{part} has no reach.address and no reach.pods"));
    };
    let (cidr, host) = match parse(a, true) {
        Dest::Block { cidr, .. } => (cidr, None),
        Dest::Host { name, .. } => match (net.addresses.get(&name), net.pods.get(&name)) {
            (Some(c), _) => (c.clone(), Some(name)),
            (None, Some(pods)) => {
                return Ok(Peer::Pods {
                    pods: pods.clone(),
                    host: Some(name),
                })
            }
            (None, None) => {
                return Err(format!(
                    "{part} is reached at a host name, {name}, that the binding's {ADDRESSES} gives no address"
                ))
            }
        },
        _ => return Err(format!("{part} has no address in reach.address ({a})")),
    };
    if cidr.ends_with("/0") {
        return Err(format!(
            "{part} is reached at every address ({cidr}), which opens the range to any source"
        ));
    }
    Ok(Peer::Block { cidr, host })
}

/// The ingress rule of the range of UDP ports `(a, b)` at `ports[i]` (`x`) of the unit `un`,
/// which runs beside a runtime in that runtime's pod (`story:beside-udp-range`): open to the
/// peers of the links that reach it, to any source with `from: any`, and refused when no link
/// reaches it. Each link it gives a rule to, or no peer for, lands in `ranged`.
#[allow(clippy::too_many_arguments)]
fn beside_range<'a>(
    arch: &Value,
    units: &BTreeMap<&'a str, (&'a str, &'a Value)>,
    net: &Target,
    step: &mut Step,
    rules: &mut BTreeMap<&'a str, Rules>,
    ranged: &mut Ranged,
    un: &'a str,
    i: usize,
    x: &Value,
    (a, b): (u64, u64),
) {
    let (Some(ns), pod) = (units.get(un).map(|(ns, _)| *ns), pod_of(units, un)) else {
        return;
    };
    let obj = format!("parts.{un}.ports[{i}].udp_range");
    let port = str_at(x, &["name"]).map_or(format!("{a}-{b}"), |n| format!("{n} ({a}-{b})"));
    let reaching: Vec<(usize, &Value)> = seq(arch.get("links"))
        .iter()
        .enumerate()
        .filter(|(_, l)| str_at(l, &["to"]) == Some(un) && reaches_range(x, (a, b), l))
        .collect();
    let any = str_at(x, &["from"]) == Some("any");
    if reaching.is_empty() && !any {
        step.refuse(
            &obj,
            "udp_range_unlinked",
            &format!("port {port} of {un}, which runs beside {pod} in its pod: a range of UDP ports beside the runtime is open only to the peers of the links that reach it, and no link reaches it; a link to it, or from: any on the port, is missing"),
        );
        return;
    }
    let mut peers: Vec<Value> = Vec::new();
    let mut names: Vec<&str> = Vec::new();
    let mut losses: Vec<String> = Vec::new();
    let mut shown: Vec<String> = Vec::new();
    let mut given: Vec<usize> = Vec::new();
    if !any {
        for (li, l) in &reaching {
            let from = str_at(l, &["from"]).unwrap_or("");
            let p = if let Some((fns, _)) = units.get(from) {
                peer(pod_of(units, from), fns, ns)
            } else {
                match external_peer(arch, from, net) {
                    Ok(p) => {
                        match &p {
                            Peer::Block {
                                cidr,
                                host: Some(h),
                            } => losses.push(format!("{from} is reached at a host name, {h}: a NetworkPolicy holds no host name; ipBlock {cidr}, {}", given_address(h, cidr))),
                            Peer::Pods { pods, host } => shown.push(match host {
                                None => format!("{from}: {}", pods_shown(pods)),
                                Some(h) => format!("{from}, reached at {h}: {}, the pods the binding's {ADDRESSES} gives {h}", pods_shown(pods)),
                            }),
                            Peer::Block { host: None, .. } => {}
                        }
                        p.value()
                    }
                    Err(why) => {
                        let why = format!("no peer for links[{li}]: {why}");
                        losses.push(why.clone());
                        ranged.none.insert(*li, why);
                        continue;
                    }
                }
            };
            given.push(*li);
            if !names.contains(&from) {
                names.push(from);
            }
            if !peers.contains(&p) {
                peers.push(p);
            }
        }
        if peers.is_empty() {
            step.loss(
                &obj,
                None,
                &format!("UDP ports {a}-{b} of {un}: no link that reaches the range has a peer a rule can name; no rule written, the default deny blocks it; {}", losses.join("; ")),
            );
            return;
        }
    }
    let entry = list(vec![udp_range_port(a, b)]);
    let r = rules.entry(pod).or_default();
    r.ingress.push(if any {
        map([("ports", entry)])
    } else {
        rule("from", list(peers), Some(entry))
    });
    let to = format!(
        "NetworkPolicy {ns}/{} ingress[{}]",
        policy_name(pod),
        r.ingress.len() - 1
    );
    let reached = if any {
        reaching.iter().map(|(li, _)| *li).collect()
    } else {
        given
    };
    for li in reached {
        ranged.rules.entry(li).or_default().push(to.clone());
    }
    if any {
        written(
            step,
            net,
            &obj,
            &to,
            "",
            Some(&format!("open to any source by the author's from: any: UDP ports {a}-{b} of {un}, which runs beside {pod} in its pod")),
        );
        return;
    }
    let by_pods = if shown.is_empty() {
        String::new()
    } else {
        format!("; by pods: {}", shown.join("; "))
    };
    let note = format!("a range of UDP ports beside the runtime, in the pod of {pod}: open to the peers of the links that reach it ({}) on UDP ports {a}-{b}, never to any source{by_pods}", names.join(", "));
    let loss = (!losses.is_empty()).then(|| format!("{note}; {}", losses.join("; ")));
    written(step, net, &obj, &to, &note, loss.as_deref());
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
/// A forward a frontend's own pods carry: its static-file server forwards it, on a cluster that
/// serves no Ingress (`story:frontend-forward-without-ingress`).
pub struct Forward {
    pub frontend: String,
    /// Its index in the frontend's `forward`.
    pub index: usize,
    pub path: String,
    /// The unit it reaches, in the frontend's namespace, and the port.
    pub to: String,
    pub port: u64,
}

pub fn rules(
    arch: &Value,
    digest: &str,
    net: &Target,
    forwards: &[Forward],
    step: &mut Step,
    out: &mut Vec<Manifest>,
) {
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
    let mut ranged = Ranged::default();
    let by_link = link_egress(arch, &units);
    let border: BTreeSet<&str> = seq(arch.get("border"))
        .iter()
        .filter_map(Value::as_str)
        .collect();
    for (un, (ns, p)) in &units {
        let mut all = served(p).unwrap_or_default().all;
        // A contract in port is reached by the peers of its links alone, unless its part faces
        // outside (`story:contract-port-addresses`): no rule open to any source.
        if !border.contains(un) {
            let other: BTreeSet<u64> = seq(p.get("ports"))
                .iter()
                .filter(|x| x.get("direction").is_none())
                .filter_map(super::tcp)
                .collect();
            for (i, q) in contract_numbers(p) {
                if other.contains(&q) {
                    continue;
                }
                all.retain(|x| *x != q);
                step.mapped(
                    &format!("parts.{un}.ports[{i}]"),
                    "",
                    &format!("contract in port on TCP port {q}: open only to the peers of its links (default deny), never to any source; the part is not on the border"),
                );
            }
        }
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
        // whole, `port` to `endPort`. A range beside a runtime is open to the peers of the links
        // that reach it ([`beside_range`]).
        for (i, x) in seq(p.get("ports")).iter().enumerate() {
            let (obj, entry, what) = if let Some((a, b)) = crate::arch::udp_range(x) {
                if pod_of(&units, un) != *un {
                    beside_range(
                        arch,
                        &units,
                        net,
                        step,
                        &mut rules,
                        &mut ranged,
                        un,
                        i,
                        x,
                        (a, b),
                    );
                    continue;
                }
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
        let from_pods = (!units.contains_key(from) && units.contains_key(to))
            .then(|| external_peer(arch, from, net).ok())
            .flatten();
        match (units.get(from), units.get(to)) {
            (Some((fns, _)), Some((tns, tp))) => {
                let sv = served_at(net, to, tp);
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
                // A range of a part beside a runtime has its own rule, open to the peers of the
                // links that reach it ([`beside_range`]): the link's ingress rule leaves it out.
                let beside_to = pod_of(&units, to) != to && !sv.ranges.is_empty();
                let ips = (!beside_to || !ps.is_empty()).then(|| ps.clone());
                ps.extend(sv.ranges.iter().map(|(a, b)| udp_range_port(*a, *b)));
                let ps = (!ps.is_empty()).then(|| list(ps));
                let loss = ps.is_none().then_some(
                    "no served port: the rule allows the whole unit, every port",
                );
                let (fpod, tpod) = (pod_of(&units, from), pod_of(&units, to));
                let mut ins = Vec::new();
                if let Some(ips) = ips {
                    let ips = if beside_to { Some(list(ips)) } else { ps.clone() };
                    let r = rules.entry(tpod).or_default();
                    r.ingress
                        .push(rule("from", list(vec![peer(fpod, fns, tns)]), ips));
                    ins.push(format!(
                        "NetworkPolicy {tns}/{} ingress[{}]",
                        policy_name(tpod),
                        r.ingress.len() - 1
                    ));
                }
                ins.extend(ranged.rules.get(&i).cloned().unwrap_or_default());
                let r = rules.entry(fpod).or_default();
                r.egress.push(rule("to", list(vec![peer(tpod, tns, fns)]), ps));
                ins.push(format!(
                    "NetworkPolicy {fns}/{} egress[{}]",
                    policy_name(fpod),
                    r.egress.len() - 1
                ));
                written(
                    step,
                    net,
                    &obj,
                    &ins.join(", "),
                    if beside_to {
                        "a link between two units: ingress on the target from the source's pods, egress on the source, on the target's served ports; the target's range of UDP ports by the rule of the range"
                    } else {
                        "a link between two units: ingress on the target from the source's pods, egress on the source, on the target's served ports"
                    },
                    loss,
                );
            }
            // An out port to an external part: the egress of its reach, written with the egress
            // entries of the source below.
            (Some(_), None) if by_link.iter().any(|(k, _, _)| *k == i) => {}
            (Some(_), None) => step.mapped(
                &obj,
                "",
                "to a part that is no unit: no rule from the link; an egress entry of the source decides",
            ),
            (None, Some((tns, tp))) if matches!(from_pods, Some(Peer::Pods { .. })) => {
                // Pods outside the architecture (`story:udp-range-peer-by-pods`): an ingress
                // rule on the target from them, on its served ports, as from a unit; a range
                // beside a runtime by the rule of the range.
                let Some(p @ Peer::Pods { pods, host }) = &from_pods else {
                    continue;
                };
                let sv = served_at(net, to, tp);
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
                let beside_to = pod_of(&units, to) != to && !sv.ranges.is_empty();
                if !beside_to {
                    ps.extend(sv.ranges.iter().map(|(a, b)| udp_range_port(*a, *b)));
                }
                let tpod = pod_of(&units, to);
                let mut tos = Vec::new();
                let mut loss = None;
                if !(beside_to && ps.is_empty()) {
                    if ps.is_empty() {
                        loss = Some("no served port: the rule allows the whole unit, every port");
                    }
                    let r = rules.entry(tpod).or_default();
                    let ports = (!ps.is_empty()).then(|| list(ps));
                    r.ingress
                        .push(rule("from", list(vec![p.value()]), ports));
                    tos.push(format!(
                        "NetworkPolicy {tns}/{} ingress[{}]",
                        policy_name(tpod),
                        r.ingress.len() - 1
                    ));
                }
                tos.extend(ranged.rules.get(&i).cloned().unwrap_or_default());
                let at_host = host
                    .as_ref()
                    .map(|h| format!(", the pods the binding's {ADDRESSES} gives {h}"))
                    .unwrap_or_default();
                written(
                    step,
                    net,
                    &obj,
                    &tos.join(", "),
                    &format!("from pods outside the architecture ({}{at_host}): ingress on the target from those pods on the target's served ports", pods_shown(pods)),
                    loss,
                );
            }
            (None, Some(_)) => {
                // A range beside a runtime admits the link by its own rule, from the source's
                // address, or names why the source is no peer of it ([`beside_range`]).
                let mut tos = open.get(to).cloned().unwrap_or_default();
                let by_range = ranged.rules.get(&i);
                tos.extend(by_range.into_iter().flatten().cloned());
                let note = match (open.contains_key(to), by_range.is_some()) {
                    (true, true) => "from outside the cluster: allowed by the target's declared ingress and by the rule of its range of UDP ports",
                    (false, true) => "from outside the cluster: allowed by the rule of the target's range of UDP ports",
                    _ => "from outside the cluster: allowed by the target's declared ingress",
                };
                match (tos.is_empty(), ranged.none.get(&i)) {
                    (false, None) => written(step, net, &obj, &tos.join(", "), note, None),
                    (false, Some(why)) => written(
                        step,
                        net,
                        &obj,
                        &tos.join(", "),
                        "",
                        Some(&format!("{note}; the range of UDP ports is not: {why}")),
                    ),
                    (true, Some(why)) => step.loss(
                        &obj,
                        None,
                        &format!("from outside the cluster: {why}; no rule written, the default deny blocks it"),
                    ),
                    (true, None) => step.loss(
                        &obj,
                        None,
                        "from outside the cluster: the target declares no ingress; no rule written, the default deny blocks it",
                    ),
                }
            }
            (None, None) => step.mapped(&obj, "", "neither end is a unit: no network rule"),
        }
    }
    // A forward the frontend's static-file server carries: its pods reach the unit's, like a
    // link between the two units, on the forward's port.
    for f in forwards {
        let (Some((fk, (fns, _))), Some((tk, (tns, _)))) = (
            units.get_key_value(f.frontend.as_str()),
            units.get_key_value(f.to.as_str()),
        ) else {
            continue;
        };
        let (fpod, tpod) = (pod_of(&units, fk), pod_of(&units, tk));
        let ps = Some(ports("TCP", &[f.port]));
        let r = rules.entry(tpod).or_default();
        r.ingress
            .push(rule("from", list(vec![peer(fpod, fns, tns)]), ps.clone()));
        let ingress = format!(
            "NetworkPolicy {tns}/{} ingress[{}]",
            policy_name(tpod),
            r.ingress.len() - 1
        );
        let r = rules.entry(fpod).or_default();
        r.egress
            .push(rule("to", list(vec![peer(tpod, tns, fns)]), ps));
        let egress = format!(
            "NetworkPolicy {fns}/{} egress[{}]",
            policy_name(fpod),
            r.egress.len() - 1
        );
        written(
            step,
            net,
            &format!("parts.{}.forward[{}].network", f.frontend, f.index),
            &format!("{ingress}, {egress}"),
            &format!(
                "the static-file server forwards {} to {}: ingress on {} from the frontend's pods, egress on the frontend, on TCP port {}",
                f.path, f.to, f.to, f.port
            ),
            None,
        );
    }

    for (host, (ns, _)) in &units {
        if pod_of(&units, host) != *host {
            continue;
        }
        let pod = members(&units, host);
        for (member, p) in &pod {
            let pp = format!("parts.{member}");
            let un = host;
            // The egress entries of the unit, then the links from it that name an out port to an
            // external part (`story:contract-port-addresses`), each as the entry `{to: <part>}`.
            let mut items: Vec<(String, Value)> = seq(p.get("egress"))
                .iter()
                .enumerate()
                .map(|(j, e)| (format!("{pp}.egress[{j}]"), e.clone()))
                .collect();
            items.extend(
                by_link
                    .iter()
                    .filter(|(_, f, _)| f.as_str() == *member)
                    .map(|(i, _, e)| (format!("links[{i}].network"), e.clone())),
            );
            for (obj, e) in &items {
                let obj = obj.clone();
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
                        let loss = format!("address is a host name, {name}: a NetworkPolicy holds no host name; ipBlock {cidr}{at_port}, {}", given_address(&name, cidr));
                        written(
                            step,
                            net,
                            &obj,
                            &format!("NetworkPolicy {ns}/{} egress[{k}]", policy_name(un)),
                            "",
                            Some(&loss),
                        );
                    }
                    None => match net.pods.get(&name) {
                        Some(pods) => {
                            let r = rules.entry(un).or_default();
                            r.egress.push(rule(
                                "to",
                                list(vec![pods_selector(pods)]),
                                port.map(|x| ports("TCP", &[u64::from(x)])),
                            ));
                            let k = r.egress.len() - 1;
                            let at_port = port.map(|x| format!(", TCP port {x}")).unwrap_or_default();
                            written(
                                step,
                                net,
                                &obj,
                                &format!("NetworkPolicy {ns}/{} egress[{k}]", policy_name(un)),
                                &format!("address is a host name, {name}: {}{at_port}, the pods the binding's {ADDRESSES} gives {name}", pods_shown(pods)),
                                None,
                            );
                        }
                        None => step.loss(
                            &obj,
                            None,
                            &format!("address is a host name, {name}: a NetworkPolicy holds no host name; no rule written: the binding's {ADDRESSES} would give {name} its address"),
                        ),
                    },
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
