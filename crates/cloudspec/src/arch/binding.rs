//! The rules of the architecture check that read a binding (`cloudspec check --binding <file>`,
//! `docs/layers.md` § 5 Workload ports, § Bindings in the check). Without a binding they do not
//! run, and the report lists them in `not_run`. These rules are written here once; admission
//! (layer 10) has no implementation of them in this repository.
//!
//! - `session_without_channel`: a required in port of kind `session` of a deployed workload for
//!   which the binding's `sessions` picks no transport, or picks one that does not offer the
//!   port's contract, lacks a control command the port handles (`controls`), or serves none of
//!   the codecs the port accepts (`codecs`, against the entry's `codecs`);
//! - `certificate_missing`: a required in port of kind `public_channel` of a deployed workload
//!   reached by a public endpoint of layer l7 (a link from a part of kind `endpoint` with
//!   `visibility: public`, to the part, with no `to_port` or the port's name) whose own
//!   `certificate` (`entry-point` or a certificate's name) is missing or empty and for which the
//!   binding's `certificates` names none;
//! - `binding_unknown_part`: a part the binding names that the architecture lacks (in
//!   `sessions[].part`, `certificates`, `grants.host_network`, `image_build.images`,
//!   `local_images`), or a port of `sessions[].port` the part does not declare.
//!
//! Each violation has `subject` the part (the name the binding gives, for
//! `binding_unknown_part`) and, on a port, `port`.

use std::collections::BTreeSet;

use serde_norway::Value;

use super::ports::contract_port;
use super::Checker;
use crate::arch::format::block_of;
use crate::yaml::{entries, seq, str_at, text};

/// The rules that read a binding, sorted, as `not_run` lists them.
pub const RULES: [&str; 3] = [
    "binding_unknown_part",
    "certificate_missing",
    "session_without_channel",
];

/// A transport a binding may pick for a session port: the session blocks of layer 0 it carries
/// and the control commands it carries on a live session (`docs/layers.md` § Media sessions).
struct Transport {
    name: &'static str,
    sessions: &'static [&'static str],
    controls: &'static [&'static str],
}

const TRANSPORTS: [Transport; 5] = [
    Transport {
        name: "sip+rtp",
        sessions: &["media_session"],
        controls: &["digits", "hang_up", "hold", "transfer"],
    },
    Transport {
        name: "media_bridge",
        sessions: &["media_session"],
        controls: &["digits", "hang_up", "hold", "transfer"],
    },
    Transport {
        name: "websocket",
        sessions: &["text_session"],
        controls: &["leave"],
    },
    Transport {
        name: "http",
        sessions: &["request_session"],
        controls: &[],
    },
    Transport {
        name: "grpc",
        sessions: &["request_session"],
        controls: &[],
    },
];

/// The session blocks of layer 0. A session port on another contract is a service contract
/// over one of them, which one is not declared yet, so every transport offers it.
const SESSION_BLOCKS: [&str; 3] = ["media_session", "text_session", "request_session"];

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
    let (block, _) = crate::contracts::reference(contract);
    let mut lacks = Vec::new();
    if SESSION_BLOCKS.contains(&block) && !tr.sessions.contains(&block) {
        lacks.push(format!(
            "it does not offer {block} (it carries {})",
            tr.sessions.join(", ")
        ));
    }
    let controls: Vec<String> = texts(x.get("controls"))
        .into_iter()
        .filter(|k| !tr.controls.contains(&k.as_str()))
        .collect();
    if !controls.is_empty() {
        lacks.push(format!(
            "it lacks the control command{} {} (it carries {})",
            if controls.len() == 1 { "" } else { "s" },
            controls.join(", "),
            if tr.controls.is_empty() {
                "none".to_owned()
            } else {
                tr.controls.join(", ")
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

/// `binding_unknown_part`: each part, and each session port, the binding names that the
/// architecture lacks, in the order of the binding's sections: `sessions`, `certificates`,
/// `grants.host_network`, `image_build.images`, `local_images`.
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
