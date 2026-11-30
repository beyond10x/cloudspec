//! The rules of the architecture check that read a binding (`cloudspec check --binding <file>`,
//! `docs/layers.md` § 5 Workload ports, § Bindings in the check). Without a binding they do not
//! run, and the report lists them in `not_run`. These rules are written here once; admission
//! (layer 10) has no implementation of them in this repository.
//!
//! - `session_without_channel`: a required in port of kind `session` of a deployed workload for
//!   which the binding's `sessions` picks no transport, or picks one that does not offer the
//!   port's session block (its contract, or on a service contract the block it names in
//!   `over`), lacks a control command the port handles (`controls`), or serves none of the
//!   codecs the port accepts (`codecs`, against the entry's `codecs`);
//! - `certificate_missing`: a required in port of kind `public_channel` of a deployed workload
//!   reached by a public endpoint of layer l7 (a link from a part of kind `endpoint` with
//!   `visibility: public`, to the part, with no `to_port` or the port's name) whose own
//!   `certificate` (`entry-point` or a certificate's name) is missing or empty and for which the
//!   binding's `certificates` names none;
//! - `binding_address_form`: the binding's `network.addresses` (`{<host name>: <IP, CIDR,
//!   cluster-host or {namespace, labels}>}`, `story:egress-host-names`) that is no map, a key
//!   that is no DNS name or is an IP, or a value that is no IP, no CIDR, not the token
//!   `cluster-host` (`story:binding-address-resolved-at-apply`) and no pods `{namespace, labels}`
//!   of the form a reach names them in (`story:udp-range-peer-by-pods`), or one of every address
//!   (a prefix length of 0): the address or the pods `generate kubernetes` writes a rule to a
//!   host name with. It names no part; its message names the value and the accepted forms;
//! - `binding_unknown_part`: a part the binding names that the architecture lacks (in
//!   `sessions[].part`, `certificates`, `grants.host_network`, `image_build.images`,
//!   `local_images`, `programs`, `ess_runtime`), or a port of `sessions[].port` the part does not
//!   declare. An `ess_runtime` entry of a part that is no `ess_system` part is no unknown part:
//!   `generate kubernetes` reports it as a loss;
//! - `runtime_digest_missing`: an agent workload whose runtime is given by role
//!   (`package.runtime.role`) that the binding maps to an image (`roles.<role>.image`) without its
//!   sha256 digest (`<name>@sha256:<64 hex>`), the rule generation refuses it by
//!   (`story:agent-coverage-follow-ups`); its path is the part's `package.runtime.role` and its
//!   message names the role and the image.
//!
//! The program of a part (`programs: {<part>: {command: [<argv>...], environment?: {<NAME>:
//! <string>}, environment_files?: [<path>...]}}`, `docs/layers/hosts.md` § Programs), each entry
//! of a part the architecture has; a service or an agent takes `environment` alone:
//!
//! - `program_part_kind`: the part is no process, snippet, service or agent the runtime deploys
//!   (another kind, another block, an external part), a snippet given environment files, which it
//!   does not read, or a service or an agent given a `command` or `environment_files`, each
//!   field named;
//! - `program_command_empty`: on a process or a snippet, no command, or one that is no non-empty
//!   list of words with a non-empty first word;
//! - `program_environment_name`: an `environment` that is no map, a variable name outside the
//!   POSIX form `[A-Z_][A-Z0-9_]*`, or a value that is no literal string (a secret never goes in
//!   this map);
//! - `program_file_relative`: an environment file that is no absolute path, nor one under
//!   `${home}/` or `${runtime_dir}/` on a process run as `deployer`;
//! - `program_given_twice`: `command` or `environment_files` given both by the part and by the
//!   binding, or a variable of `environment` the part sets as well.
//!
//! Each violation has `subject` the part (the name the binding gives, for
//! `binding_unknown_part`) and, on a port, `port`.

use std::collections::BTreeSet;

use serde_norway::Value;

use super::ports::{contract_port, session_block, SESSIONS};
use super::Checker;
use crate::arch::format::block_of;
use crate::yaml::{entries, seq, str_at, text};

/// The rules that read a binding, sorted, as `not_run` lists them.
pub const RULES: [&str; 10] = [
    "binding_address_form",
    "binding_unknown_part",
    "certificate_missing",
    "program_command_empty",
    "program_environment_name",
    "program_file_relative",
    "program_given_twice",
    "program_part_kind",
    "runtime_digest_missing",
    "session_without_channel",
];

/// A transport a binding may pick for a session port: the session block of layer 0 it carries,
/// with the control commands that block declares, which the transport carries on a live session
/// (`docs/layers.md` § Media sessions).
struct Transport {
    name: &'static str,
    /// An entry of [`SESSIONS`]: the block and its control commands.
    session: (&'static str, &'static [&'static str]),
}

const MEDIA: (&str, &[&str]) = SESSIONS[0];
const TEXT: (&str, &[&str]) = SESSIONS[1];
const REQUEST: (&str, &[&str]) = SESSIONS[2];

const TRANSPORTS: [Transport; 5] = [
    Transport {
        name: "sip+rtp",
        session: MEDIA,
    },
    Transport {
        name: "media_bridge",
        session: MEDIA,
    },
    Transport {
        name: "websocket",
        session: TEXT,
    },
    Transport {
        name: "http",
        session: REQUEST,
    },
    Transport {
        name: "grpc",
        session: REQUEST,
    },
];

fn workload(p: &Value) -> bool {
    block_of(p) == Some("workloads") && p.get("external").and_then(Value::as_bool) != Some(true)
}

fn required(x: &Value) -> bool {
    x.get("required").and_then(Value::as_bool) != Some(false)
}

/// The names of a list of texts.
fn texts(v: Option<&Value>) -> Vec<String> {
    seq(v).iter().filter_map(text).collect()
}

/// A transport as a binding writes it: a name, or a list of names (`[sip, rtp]`), joined by `+`.
fn transport_name(v: &Value) -> Option<String> {
    match v {
        Value::Sequence(xs) => {
            let names: Vec<String> = xs.iter().filter_map(text).collect();
            (!names.is_empty() && names.len() == xs.len()).then(|| names.join("+"))
        }
        _ => text(v).filter(|t| !t.is_empty()),
    }
}

/// The binding rules on the architecture `doc` with its `parts`.
pub(super) fn check(c: &mut Checker, doc: &Value, parts: &[(&str, &Value)], binding: &Value) {
    unknown_parts(c, parts, binding);
    addresses(c, binding);
    let sessions = seq(binding.get("sessions"));
    for (pn, p) in parts {
        if !workload(p) {
            continue;
        }
        for (i, x) in seq(p.get("ports")).iter().enumerate() {
            if !contract_port(x) || str_at(x, &["direction"]) != Some("in") || !required(x) {
                continue;
            }
            let xp = format!("parts.{pn}.ports[{i}]");
            match str_at(x, &["kind"]) {
                Some("session") => session(c, pn, &xp, x, sessions),
                Some("public_channel") => certificate(c, doc, parts, pn, &xp, x, binding),
                _ => {}
            }
        }
    }
    programs(c, parts, binding);
    for (pn, p) in parts {
        if workload(p) && str_at(p, &["kind"]) == Some("agent") {
            runtime_digest(c, pn, p, binding);
        }
    }
}

/// `runtime_digest_missing`: an agent workload whose runtime is given by role
/// (`package.runtime.role`) that the binding maps to an image (`roles.<role>.image`) without its
/// sha256 digest, the rule generation refuses it by. A role the binding does not map is left to
/// generation (`agent_runtime_unbound`).
fn runtime_digest(c: &mut Checker, pn: &str, p: &Value, binding: &Value) {
    let Some(role) = str_at(p, &["package", "runtime", "role"]) else {
        return;
    };
    let Some(image) = binding
        .get("roles")
        .and_then(|r| r.get(role))
        .and_then(|r| str_at(r, &["image"]))
    else {
        return;
    };
    if super::rules::digested(image) {
        return;
    }
    let at = format!("parts.{pn}.package.runtime.role");
    c.add(
        "runtime_digest_missing",
        pn,
        &at,
        format!("{at}: the binding's runtime for role {role} (binding.roles.{role}.image: {image}) names no digest; a runtime by role is an image <name>@sha256:<64 hex>"),
    );
}

/// The fields of a program the binding may give a part, as the part names them.
const PROGRAM_FIELDS: [&str; 2] = ["command", "environment_files"];

/// The rules on `programs`: each entry of a part the architecture has, in the binding's order
/// (an entry of another part is `binding_unknown_part`).
fn programs(c: &mut Checker, parts: &[(&str, &Value)], binding: &Value) {
    for (pn, prog) in entries(binding.get("programs")) {
        let Some((_, p)) = parts.iter().find(|(n, _)| *n == pn) else {
            continue;
        };
        let at = format!("binding.programs.{pn}");
        let kind = str_at(p, &["kind"]);
        let external = p.get("external").and_then(Value::as_bool) == Some(true);
        let workload = block_of(p) == Some("workloads") && !external;
        let deployed = workload && matches!(kind, Some("process" | "snippet"));
        let container = workload && matches!(kind, Some("service" | "agent"));
        if !deployed && !container {
            let what = if external {
                "an external part, never deployed".to_owned()
            } else {
                format!("a part of kind {}", kind.unwrap_or("(none)"))
            };
            c.add(
                "program_part_kind",
                pn,
                &at,
                format!("{at}: {pn} is {what}; a binding gives a program to a process or a snippet, and an environment to a service or an agent, only"),
            );
            continue;
        }
        if container {
            let kind = kind.unwrap_or_default();
            for field in PROGRAM_FIELDS {
                if prog.get(field).is_some_and(|x| !x.is_null()) {
                    let o = format!("{at}.{field}");
                    c.add(
                        "program_part_kind",
                        pn,
                        &o,
                        format!("{o}: {pn} is a {kind}, which runs in a container and takes no {field} from a binding; a binding gives a service or an agent its environment alone"),
                    );
                }
            }
            let env = prog.get("environment").filter(|e| !e.is_null());
            environment_names(c, pn, &at, env);
            environment_twice(c, pn, &at, p, env);
            continue;
        }
        let snippet = kind == Some("snippet");
        if snippet && prog.get("environment_files").is_some() {
            let o = format!("{at}.environment_files");
            c.add(
                "program_part_kind",
                pn,
                &o,
                format!("{o}: {pn} is a snippet, which reads no environment file; a binding gives a snippet its command alone"),
            );
        }
        let words = seq(prog.get("command"));
        let command = !words.is_empty()
            && words.iter().all(|w| w.as_str().is_some())
            && words[0].as_str().is_some_and(|w| !w.is_empty());
        if !command {
            let o = format!("{at}.command");
            c.add(
                "program_command_empty",
                pn,
                &o,
                format!("{o}: the program of {pn} has no command; a command is a non-empty list of words, the first naming the program"),
            );
        }
        let deployer = str_at(p, &["run_as", "user"]) == Some("deployer");
        for (i, f) in seq(prog.get("environment_files")).iter().enumerate() {
            if snippet {
                break;
            }
            let path = text(f).unwrap_or_default();
            let absolute =
                path.starts_with('/') || deployer && crate::arch::deployer_prefix(&path).is_some();
            if !absolute {
                let o = format!("{at}.environment_files[{i}]");
                c.add(
                    "program_file_relative",
                    pn,
                    &o,
                    format!("{o}: {path:?} is no absolute path; an environment file is an absolute path, or one under ${{home}}/ or ${{runtime_dir}}/ of a process run as deployer"),
                );
            }
        }
        let env = prog.get("environment").filter(|e| !e.is_null());
        environment_names(c, pn, &at, env);
        for field in PROGRAM_FIELDS {
            let given = |v: &Value| v.get(field).is_some_and(|x| !x.is_null());
            if given(prog) && given(p) {
                let o = format!("{at}.{field}");
                c.add(
                    "program_given_twice",
                    pn,
                    &o,
                    format!("{o}: {pn} names its {field} in the architecture (parts.{pn}.{field}) and the binding gives it too; a program's {field} comes from one of them"),
                );
            }
        }
        environment_twice(c, pn, &at, p, env);
    }
}

/// `program_given_twice` on each variable of the binding's `environment` of `pn` that the part
/// `p` sets as well, in the binding's order.
fn environment_twice(c: &mut Checker, pn: &str, at: &str, p: &Value, env: Option<&Value>) {
    for (name, _) in entries(env) {
        if p.get("environment").and_then(|e| e.get(name)).is_some() {
            let o = format!("{at}.environment.{name}");
            c.add(
                "program_given_twice",
                pn,
                &o,
                format!("{o}: {pn} sets {name} in the architecture (parts.{pn}.environment.{name}) and the binding gives it too; a variable comes from one of them"),
            );
        }
    }
}

/// Whether `name` is a variable name of the POSIX form, `[A-Z_][A-Z0-9_]*`.
fn posix_name(name: &str) -> bool {
    name.chars()
        .next()
        .is_some_and(|c| c.is_ascii_uppercase() || c == '_')
        && name
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

/// `program_environment_name` on the `environment` of the program of `pn`: a map from a name of
/// the POSIX form to a literal string, in the binding's order.
fn environment_names(c: &mut Checker, pn: &str, at: &str, env: Option<&Value>) {
    let Some(env) = env else {
        return;
    };
    let Some(m) = env.as_mapping() else {
        let o = format!("{at}.environment");
        c.add(
            "program_environment_name",
            pn,
            &o,
            format!("{o}: the environment of {pn} is no map; a binding gives a map from a variable name ([A-Z_][A-Z0-9_]*) to a literal string"),
        );
        return;
    };
    for (k, v) in m {
        let name = text(k).unwrap_or_else(|| format!("{k:?}"));
        let o = format!("{at}.environment.{name}");
        if !k.as_str().is_some_and(posix_name) {
            c.add(
                "program_environment_name",
                pn,
                &o,
                format!("{o}: {name:?} is no variable name of the POSIX form [A-Z_][A-Z0-9_]*"),
            );
        } else if !v.is_string() {
            c.add(
                "program_environment_name",
                pn,
                &o,
                format!("{o}: the value of {name} is no literal string (quote a number or a bool); a secret never goes in this map, it reaches a process through the secret-store port or an environment file"),
            );
        }
    }
}

/// The architecture with the programs of `binding` applied: each part the binding gives a
/// program gets its `command` and its `environment_files` (each path as `{path}`), where the part
/// names none, and each variable of its `environment` the part does not set, after the part's
/// own, in name order; and the object of each field so given (`parts.<part>.command`,
/// `parts.<part>.environment.<NAME>`, `parts.<part>.environment_files[<i>]`), for the coverage
/// to name the binding as its source. The check (`programs`) has refused every program that
/// would change a field or a variable the part names.
pub fn apply_programs(arch: &Value, binding: Option<&Value>) -> (Value, Vec<String>) {
    let mut out = arch.clone();
    let mut bound = Vec::new();
    let Some(programs) = binding.and_then(|b| b.get("programs")) else {
        return (out, bound);
    };
    for (pn, prog) in entries(Some(programs)) {
        let Some(Value::Mapping(part)) = out.get_mut("parts").and_then(|ps| ps.get_mut(pn)) else {
            continue;
        };
        let key = |k: &str| Value::String(k.to_owned());
        if let Some(c) = prog.get("command").filter(|c| !c.is_null()) {
            if !part.contains_key(key("command")) {
                part.insert(key("command"), c.clone());
                bound.push(format!("parts.{pn}.command"));
            }
        }
        let files = seq(prog.get("environment_files"));
        if !files.is_empty() && !part.contains_key(key("environment_files")) {
            let list: Vec<Value> = files
                .iter()
                .map(|f| {
                    let mut m = serde_norway::Mapping::new();
                    m.insert(key("path"), f.clone());
                    Value::Mapping(m)
                })
                .collect();
            for i in 0..list.len() {
                bound.push(format!("parts.{pn}.environment_files[{i}]"));
            }
            part.insert(key("environment_files"), Value::Sequence(list));
        }
        let mut env = entries(prog.get("environment"));
        env.sort_by(|a, b| a.0.cmp(b.0));
        if !env.is_empty() {
            if !part.contains_key(key("environment")) {
                part.insert(
                    key("environment"),
                    Value::Mapping(serde_norway::Mapping::new()),
                );
            }
            if let Some(Value::Mapping(own)) = part.get_mut(key("environment")) {
                for (name, v) in env {
                    if !own.contains_key(key(name)) {
                        own.insert(key(name), v.clone());
                        bound.push(format!("parts.{pn}.environment.{name}"));
                    }
                }
            }
        }
    }
    (out, bound)
}

/// `session_without_channel` for the required session port `x` of part `pn`.
fn session(c: &mut Checker, pn: &str, xp: &str, x: &Value, sessions: &[Value]) {
    let name = str_at(x, &["name"]).unwrap_or("(no name)");
    let contract = str_at(x, &["contract"]).unwrap_or("(no contract)");
    let entry = sessions
        .iter()
        .find(|s| str_at(s, &["part"]) == Some(pn) && str_at(s, &["port"]) == Some(name));
    let head = format!("{xp}: required session port {name} of {pn} on {contract}");
    let Some(entry) = entry else {
        c.add_port(
            "session_without_channel",
            pn,
            name,
            xp,
            format!("{head}: the binding picks no transport for it (sessions: [{{part: {pn}, port: {name}, transport}}])"),
        );
        return;
    };
    let Some(t) = entry.get("transport").and_then(transport_name) else {
        c.add_port(
            "session_without_channel",
            pn,
            name,
            xp,
            format!("{head}: the binding's sessions entry names no transport"),
        );
        return;
    };
    let known: Vec<&str> = TRANSPORTS.iter().map(|t| t.name).collect();
    let Some(tr) = TRANSPORTS.iter().find(|x| x.name == t) else {
        c.add_port(
            "session_without_channel",
            pn,
            name,
            xp,
            format!(
                "{head}: the binding picks transport {t}, which is no known transport ({})",
                known.join(", ")
            ),
        );
        return;
    };
    let mut lacks = Vec::new();
    // The port's session block: its contract, or the block a port on a service contract names
    // in `over`; a service contract port that names none is carried by every transport.
    if let Some(block) = session_block(x) {
        if tr.session.0 != block {
            let over = if crate::contracts::reference(contract).0 == block {
                String::new()
            } else {
                ", the session block the port runs over".to_owned()
            };
            lacks.push(format!(
                "it does not offer {block}{over} (it carries {})",
                tr.session.0
            ));
        }
    }
    let controls: Vec<String> = texts(x.get("controls"))
        .into_iter()
        .filter(|k| !tr.session.1.contains(&k.as_str()))
        .collect();
    if !controls.is_empty() {
        lacks.push(format!(
            "it lacks the control command{} {} (it carries {})",
            if controls.len() == 1 { "" } else { "s" },
            controls.join(", "),
            if tr.session.1.is_empty() {
                "none".to_owned()
            } else {
                tr.session.1.join(", ")
            }
        ));
    }
    let accepted = texts(x.get("codecs"));
    let served = texts(entry.get("codecs"));
    if !accepted.is_empty() && !accepted.iter().any(|a| served.contains(a)) {
        lacks.push(format!(
            "it serves none of the codecs the port accepts, {} (the binding serves {})",
            accepted.join(", "),
            if served.is_empty() {
                "none".to_owned()
            } else {
                served.join(", ")
            }
        ));
    }
    if !lacks.is_empty() {
        c.add_port(
            "session_without_channel",
            pn,
            name,
            xp,
            format!(
                "{head}: the binding picks transport {t}, and {}",
                lacks.join("; ")
            ),
        );
    }
}

/// The certificate the binding names for the endpoint `ep`: `certificates.<ep>`, `entry-point`
/// or a certificate's name.
fn bound_certificate(binding: &Value, ep: &str) -> Option<String> {
    binding
        .get("certificates")
        .and_then(|m| m.get(ep))
        .and_then(text)
        .filter(|t| !t.trim().is_empty())
}

/// `certificate_missing` for the required public_channel port `x` of part `pn`: each public
/// endpoint of layer l7 that reaches it.
fn certificate(
    c: &mut Checker,
    doc: &Value,
    parts: &[(&str, &Value)],
    pn: &str,
    xp: &str,
    x: &Value,
    binding: &Value,
) {
    let name = str_at(x, &["name"]).unwrap_or("(no name)");
    let contract = str_at(x, &["contract"]).unwrap_or("(no contract)");
    let mut seen = BTreeSet::new();
    for l in seq(doc.get("links")) {
        if str_at(l, &["to"]) != Some(pn) {
            continue;
        }
        if l.get("to_port").and_then(text).is_some_and(|t| t != name) {
            continue;
        }
        let Some(ep) = str_at(l, &["from"]) else {
            continue;
        };
        let Some((_, e)) = parts.iter().find(|(n, _)| *n == ep) else {
            continue;
        };
        let public = block_of(e) == Some("endpoints")
            && str_at(e, &["visibility"]) == Some("public")
            && str_at(e, &["layer"]) != Some("l4");
        let own = e
            .get("certificate")
            .and_then(text)
            .is_some_and(|t| !t.trim().is_empty());
        if !public || !seen.insert(ep) || own || bound_certificate(binding, ep).is_some() {
            continue;
        }
        c.add_port(
            "certificate_missing",
            pn,
            name,
            xp,
            format!("{xp}: public_channel port {name} of {pn} on {contract} is reached by the public endpoint {ep}, and neither the endpoint (certificate: entry-point | <certificate>) nor the binding (certificates: {{{ep}: ...}}) names its entry-point certificate"),
        );
    }
}

/// `binding_address_form`: `network.addresses` is a map of host names, each a DNS name and no IP,
/// to one IP or CIDR that is not every address (`crate::generate::network::address_block`), or to
/// the token of the address of the host the cluster runs on (`network::HOST_TOKEN`), or to pods
/// `{namespace, labels}` (`crate::generate::network::pods_form`).
fn addresses(c: &mut Checker, binding: &Value) {
    use crate::generate::network::{address_value, pods_form, HOST_TOKEN};
    const RULE: &str = "binding_address_form";
    let forms = format!("the accepted forms are an IP, a CIDR with a prefix length above 0, {HOST_TOKEN} (the address of the host the cluster runs on, resolved at apply time), or pods {{namespace, labels}}");
    let Some(given) = binding.get("network").and_then(|n| n.get("addresses")) else {
        return;
    };
    let at = "binding.network.addresses";
    if !given.is_mapping() {
        c.add(
            RULE,
            "network.addresses",
            at,
            format!(
                "{at}: a map {{<host name>: <IP, CIDR or {HOST_TOKEN}> | {{namespace, labels}}}}"
            ),
        );
        return;
    }
    for (k, v) in given.as_mapping().into_iter().flatten() {
        let host = text(k).unwrap_or_default();
        let p = format!("{at}.{host}");
        let name_ok = crate::config::dns_name(&host) && host.parse::<std::net::IpAddr>().is_err();
        let value = text(v).unwrap_or_else(|| serde_json::to_string(v).unwrap_or_default());
        let address_ok = text(v).is_some_and(|x| address_value(&x));
        let pods = v.is_mapping().then(|| pods_form(v));
        if !name_ok {
            c.add(
                RULE,
                &host,
                &p,
                format!("{p}: the key is no DNS name (lower-case labels joined by dots, no IP): an egress entry names a host by it"),
            );
        } else if let Some(Err(why)) = pods {
            c.add(
                RULE,
                &host,
                &p,
                format!("{p}: the value names pods of another form: {why}; {forms}"),
            );
        } else if !address_ok && pods.is_none() {
            c.add(
                RULE,
                &host,
                &p,
                format!("{p}: {value} is no IP, no CIDR, not {HOST_TOKEN} and no pods {{namespace, labels}}, or is every address (a prefix length of 0); {forms}; a rule is never widened to any address"),
            );
        }
    }
}

/// `binding_unknown_part`: each part, and each session port, the binding names that the
/// architecture lacks, in the order of the binding's sections: `sessions`, `certificates`,
/// `grants.host_network`, `image_build.images`, `local_images`, `programs`, `ess_runtime`.
fn unknown_parts(c: &mut Checker, parts: &[(&str, &Value)], binding: &Value) {
    let mut named: Vec<(String, String, Option<String>, String)> = Vec::new();
    for (i, s) in seq(binding.get("sessions")).iter().enumerate() {
        let at = format!("binding.sessions[{i}]");
        let Some(part) = str_at(s, &["part"]) else {
            continue;
        };
        let Some((_, p)) = parts.iter().find(|(n, _)| *n == part) else {
            named.push((
                format!("{at}.part"),
                part.into(),
                None,
                format!("{part} is no part"),
            ));
            continue;
        };
        let Some(port) = str_at(s, &["port"]) else {
            continue;
        };
        let declared = seq(p.get("ports"))
            .iter()
            .any(|x| contract_port(x) && str_at(x, &["name"]) == Some(port));
        if !declared {
            named.push((
                format!("{at}.port"),
                part.into(),
                Some(port.into()),
                format!("{part} declares no port {port}"),
            ));
        }
    }
    let mut keys: Vec<(String, String)> = Vec::new();
    for (k, _) in entries(binding.get("certificates")) {
        keys.push((format!("binding.certificates.{k}"), k.into()));
    }
    let grants = binding.get("grants").and_then(|g| g.get("host_network"));
    for (i, x) in seq(grants).iter().enumerate() {
        if let Some(k) = text(x) {
            keys.push((format!("binding.grants.host_network[{i}]"), k));
        }
    }
    let images = binding.get("image_build").and_then(|b| b.get("images"));
    for (k, _) in entries(images) {
        keys.push((format!("binding.image_build.images.{k}"), k.into()));
    }
    for (k, _) in entries(binding.get("local_images")) {
        keys.push((format!("binding.local_images.{k}"), k.into()));
    }
    for (k, _) in entries(binding.get("programs")) {
        keys.push((format!("binding.programs.{k}"), k.into()));
    }
    for (k, _) in entries(binding.get("ess_runtime")) {
        keys.push((format!("binding.ess_runtime.{k}"), k.into()));
    }
    for (at, part) in keys {
        if !parts.iter().any(|(n, _)| *n == part) {
            let what = format!("{part} is no part");
            named.push((at, part, None, what));
        }
    }
    for (at, part, port, what) in named {
        let message =
            format!("{at}: {what}; a binding names only parts of the architecture it is for");
        match port {
            Some(p) => c.add_port("binding_unknown_part", &part, &p, &at, message),
            None => c.add("binding_unknown_part", &part, &at, message),
        }
    }
}
