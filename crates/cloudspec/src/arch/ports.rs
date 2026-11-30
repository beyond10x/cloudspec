//! The rules on a workload's ports (`docs/layers.md` § 5 Workload ports) and on a frontend
//! (§ Frontends). A **contract port** is an entry of a workload's `ports` that is a mapping with
//! `direction`; a number or a mapping without `direction` is a served port (`rules.rs`). Each
//! violation names the port in `port`, beside `subject`, the part.
//!
//! - `port_kind_direction`: an in port of an out-kind or the reverse; on a frontend, any port but
//!   an out `use` port;
//! - `port_name_duplicate`: a port of a workload with the name of an earlier one, served or
//!   contract port;
//! - `port_transport_named`: a contract port with a `transport` field: the binding picks the
//!   transport, never the workload;
//! - `session_block_unknown`: a session port whose `over` (the session block of layer 0 a port
//!   on a service contract runs over) is not one of [`SESSION_BLOCKS`];
//! - `session_block_mismatch`: a session port on a session block whose `over` names another;
//! - `session_block_not_session_port`: an `over` on a port whose kind is not `session`;
//! - `session_control_unknown`: an entry of a session port's `controls` that its session block
//!   does not declare ([`SESSIONS`]), or on a port that names no block (a service contract with
//!   no `over`) that no session block declares;
//! - `frontend_use_not_public`: a frontend's out `use` port linked to a provider that is not on
//!   the border or declares no in port of kind `public_channel`. The frontend's own upstream
//!   route (`exposed_by: forward`) exposes its provider through the frontend's endpoint and is
//!   exempt;
//! - `use_unresolved`: a required out `use` or `usage` port with no link (`from_port`) to an in
//!   port (`to_port`) of a part on the same contract and major version, or to a group that
//!   provides that contract (`groups.rs`, the port its `via` names); a port with
//!   `exposed_by: forward` resolves through a `forward` of its part to the same `to` and `port`;
//! - `public_channel_off_edge`: an in port of kind `public_channel` on a part not on the border;
//! - `contract_not_accepted`: an out `need` port whose contract is not on the published list of
//!   accepted contracts, the contract packs (`contracts/<pack>/`); a contract named nowhere is
//!   `unknown_contract` alone (`contracts.rs`);
//! - `package_digest_missing`: a frontend with no `package.digest` of the form `sha256:<64 hex>`
//!   (or no package), beside `image_digest_missing`;
//! - `unknown_value`: a port `direction` other than `in` or `out`, a port `kind` of neither
//!   direction, and a frontend's `package.kind` other than `web_bundle`.

use std::collections::BTreeSet;

use serde_norway::Value;

use super::Checker;
use crate::arch::format::block_of;
use crate::yaml::{seq, str_at, text};

/// The kinds of an in port.
pub const IN_KINDS: [&str; 4] = ["session", "public_channel", "command", "event"];
/// The kinds of an out port.
pub const OUT_KINDS: [&str; 6] = ["use", "publish", "need", "secret", "usage", "metric"];

/// The control commands of a live media session: `hold` and `resume` (off hold), `record_start`
/// and `record_stop`, `bridge` (to another session), `add_party` and `remove_party`,
/// `set_variable` (a variable of the session), `digits`, `hang_up` and `transfer`.
const MEDIA_CONTROLS: &[&str] = &[
    "add_party",
    "bridge",
    "digits",
    "hang_up",
    "hold",
    "record_start",
    "record_stop",
    "remove_party",
    "resume",
    "set_variable",
    "transfer",
];

/// The control commands of a live text session.
const TEXT_CONTROLS: &[&str] = &["leave", "typing"];

/// The control commands of a request session: none.
const REQUEST_CONTROLS: &[&str] = &[];

/// The session blocks of layer 0, each with the control commands it declares: the one list of
/// them that the check of `controls` (`session_control_unknown`) and the transports of the
/// binding check (`binding.rs`) read.
pub const SESSIONS: [(&str, &[&str]); 3] = [
    ("media_session", MEDIA_CONTROLS),
    ("text_session", TEXT_CONTROLS),
    ("request_session", REQUEST_CONTROLS),
];

/// The session blocks of layer 0: the contract of a session port, or the block a session port
/// on a service contract runs over (`over`).
pub const SESSION_BLOCKS: [&str; 3] = [SESSIONS[0].0, SESSIONS[1].0, SESSIONS[2].0];

/// The session block a session port runs over: its contract when that is a session block, else
/// its `over` when that names one, else none.
pub fn session_block(x: &Value) -> Option<&'static str> {
    let (contract, _) = crate::contracts::reference(str_at(x, &["contract"]).unwrap_or_default());
    let over = x.get("over").and_then(Value::as_str);
    SESSION_BLOCKS
        .into_iter()
        .find(|b| *b == contract)
        .or_else(|| SESSION_BLOCKS.into_iter().find(|b| Some(*b) == over))
}

/// The control commands `block` declares, or none for a name that is no session block.
fn controls_of(block: &str) -> &'static [&'static str] {
    SESSIONS
        .into_iter()
        .find(|(b, _)| *b == block)
        .map_or(&[], |(_, c)| c)
}

/// The control commands of `block` as a message lists them: `the control commands of <block>:
/// <names>`, `none` for an empty list.
fn listed(block: &str) -> String {
    let names = controls_of(block);
    format!(
        "the control commands of {block}: {}",
        if names.is_empty() {
            "none".to_owned()
        } else {
            names.join(", ")
        }
    )
}

/// The package kinds of a frontend: a static web bundle.
const FRONTEND_PACKAGES: [&str; 1] = ["web_bundle"];

/// A contract port: a mapping with `direction`.
pub fn contract_port(x: &Value) -> bool {
    x.as_mapping().is_some() && x.get("direction").is_some()
}

fn workload(p: &Value) -> bool {
    block_of(p) == Some("workloads")
}

fn frontend(p: &Value) -> bool {
    workload(p) && str_at(p, &["kind"]) == Some("frontend")
}

/// The form of a workload part's ports and of a frontend's package.
pub(super) fn part(c: &mut Checker, pn: &str, p: &Value) {
    if !workload(p) {
        return;
    }
    let pp = format!("parts.{pn}");
    if frontend(p) {
        package(c, pn, &pp, p);
    }
    let mut names: Vec<(&str, usize)> = Vec::new();
    for (i, x) in seq(p.get("ports")).iter().enumerate() {
        let xp = format!("{pp}.ports[{i}]");
        if let Some(name) = str_at(x, &["name"]) {
            match names.iter().find(|(n, _)| *n == name) {
                Some((_, j)) => c.add_port(
                    "port_name_duplicate",
                    pn,
                    name,
                    &xp,
                    format!("{xp}: port {name} of {pn} has the name of {pp}.ports[{j}]; a port's name is unique within its workload"),
                ),
                None => names.push((name, i)),
            }
        }
        if contract_port(x) {
            form(c, pn, &xp, x, frontend(p));
        }
    }
}

/// A frontend's package: `package.kind` is `web_bundle`, else `unknown_value` with its path;
/// `package.digest` is `sha256:<64 hex>`, else `package_digest_missing` (beside
/// `image_digest_missing`, `rules.rs`). An external part is never deployed and is left alone.
fn package(c: &mut Checker, pn: &str, pp: &str, p: &Value) {
    if p.get("external").and_then(Value::as_bool) == Some(true) {
        return;
    }
    let pkg = p.get("package");
    let digest = pkg.and_then(|x| x.get("digest")).and_then(text);
    if !digest.as_deref().is_some_and(bundle_digest) {
        let (at, what) = match (pkg, &digest) {
            (None, _) => (format!("{pp}.package"), "no package".to_owned()),
            (Some(_), None) => (format!("{pp}.package.digest"), "no digest".to_owned()),
            (Some(_), Some(d)) => (format!("{pp}.package.digest"), format!("{d} is no digest")),
        };
        c.add(
            "package_digest_missing",
            pn,
            &at,
            format!("{at}: {what}; a frontend's package names its built web bundle by digest, sha256:<64 hex>, the artifact its route serves"),
        );
    }
    let Some(pkg) = pkg else { return };
    let kind = pkg.get("kind").and_then(text);
    if kind
        .as_deref()
        .is_some_and(|k| FRONTEND_PACKAGES.contains(&k))
    {
        return;
    }
    let at = format!("{pp}.package.kind");
    c.add(
        "unknown_value",
        pn,
        &at,
        format!(
            "{at}: {} is not one of {}; a frontend's package is a static web bundle (docs/layers.md § Frontends)",
            kind.as_deref().unwrap_or("(none)"),
            FRONTEND_PACKAGES.join(", ")
        ),
    );
}

/// A digest of a built bundle: `sha256:` and 64 lower-case hex digits.
fn bundle_digest(d: &str) -> bool {
    d.strip_prefix("sha256:").is_some_and(|hex| {
        hex.len() == 64
            && hex
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    })
}

/// The direction, kind and transport of one contract port.
fn form(c: &mut Checker, pn: &str, xp: &str, x: &Value, frontend: bool) {
    let name = str_at(x, &["name"]).unwrap_or("(no name)");
    let dir = x.get("direction").and_then(text).unwrap_or_default();
    let kind = x.get("kind").and_then(text).unwrap_or_default();
    let kinds = format!("in: {}; out: {}", IN_KINDS.join(", "), OUT_KINDS.join(", "));
    if !matches!(dir.as_str(), "in" | "out") {
        c.add_port(
            "unknown_value",
            pn,
            name,
            &format!("{xp}.direction"),
            format!("{xp}.direction: {dir} is not one of in, out"),
        );
    } else if !IN_KINDS.contains(&kind.as_str()) && !OUT_KINDS.contains(&kind.as_str()) {
        c.add_port(
            "unknown_value",
            pn,
            name,
            &format!("{xp}.kind"),
            format!("{xp}.kind: {kind} is no port kind ({kinds})"),
        );
    } else if dir == "in" && OUT_KINDS.contains(&kind.as_str()) {
        c.add_port(
            "port_kind_direction",
            pn,
            name,
            xp,
            format!("{xp}: port {name} of {pn} is an in port, and {kind} is an out-kind ({kinds})"),
        );
    } else if dir == "out" && IN_KINDS.contains(&kind.as_str()) {
        c.add_port(
            "port_kind_direction",
            pn,
            name,
            xp,
            format!("{xp}: port {name} of {pn} is an out port, and {kind} is an in-kind ({kinds})"),
        );
    } else if frontend && (dir != "out" || kind != "use") {
        c.add_port(
            "port_kind_direction",
            pn,
            name,
            xp,
            format!("{xp}: port {name} of {pn} is an {dir} port of kind {kind}, and a frontend takes out use ports only: its route is its only way in, and code in a browser holds no secret and reaches no managed service"),
        );
    }
    if let Some(t) = x.get("transport") {
        let t = text(t).unwrap_or_default();
        c.add_port(
            "port_transport_named",
            pn,
            name,
            &format!("{xp}.transport"),
            format!("{xp}.transport: port {name} of {pn} names the transport {t}; the binding picks a port's transport per deployment, never the workload"),
        );
    }
    if let Some(o) = x.get("over") {
        if kind == "session" {
            over(c, pn, name, xp, x, o);
        } else {
            let v = text(o).unwrap_or_else(|| "a value that is no name".to_owned());
            let at = format!("{xp}.over");
            c.add_port(
                "session_block_not_session_port",
                pn,
                name,
                &at,
                format!("{at}: port {name} of {pn} is of kind {kind} and names {v} as the session block it runs over; only a port of kind session runs over a session block"),
            );
        }
    }
    if kind == "session" {
        controls(c, pn, name, xp, x);
    }
}

/// Each entry of the session port `x`'s `controls` is a control command its session block
/// declares ([`SESSIONS`]); a port that names no block (a service contract with no `over`)
/// takes the control commands of every block.
fn controls(c: &mut Checker, pn: &str, name: &str, xp: &str, x: &Value) {
    let block = session_block(x);
    for (i, k) in seq(x.get("controls")).iter().enumerate() {
        let k = text(k);
        let declared = k.as_deref().is_some_and(|k| match block {
            Some(b) => controls_of(b).contains(&k),
            None => SESSIONS.iter().any(|(_, c)| c.contains(&k)),
        });
        if declared {
            continue;
        }
        let k = k.unwrap_or_else(|| "a value that is no name".to_owned());
        let at = format!("{xp}.controls[{i}]");
        let (which, lists) = match block {
            Some(b) => (format!("which {b} does not declare"), listed(b)),
            None => (
                "which no session block declares".to_owned(),
                SESSION_BLOCKS
                    .into_iter()
                    .map(listed)
                    .collect::<Vec<_>>()
                    .join("; "),
            ),
        };
        c.add_port(
            "session_control_unknown",
            pn,
            name,
            &at,
            format!("{at}: port {name} of {pn} handles the control command {k}, {which} ({lists})"),
        );
    }
}

/// The session block the session port `x` names in `over` (`o`): one of [`SESSION_BLOCKS`], and
/// on a port on a session block that block itself.
fn over(c: &mut Checker, pn: &str, name: &str, xp: &str, x: &Value, o: &Value) {
    let at = format!("{xp}.over");
    let blocks = SESSION_BLOCKS.join(", ");
    let Some(block) = o.as_str().filter(|b| SESSION_BLOCKS.contains(b)) else {
        let v = text(o).unwrap_or_else(|| "a value that is no name".to_owned());
        c.add_port(
            "session_block_unknown",
            pn,
            name,
            &at,
            format!("{at}: port {name} of {pn} runs over {v}, which is no session block of layer 0 ({blocks})"),
        );
        return;
    };
    let contract = str_at(x, &["contract"]).unwrap_or_default();
    let (own, _) = crate::contracts::reference(contract);
    if SESSION_BLOCKS.contains(&own) && own != block {
        c.add_port(
            "session_block_mismatch",
            pn,
            name,
            &at,
            format!("{at}: port {name} of {pn} is on the session block {contract} and names {block} as the block it runs over; a port on a session block runs over that block, and over names the block of a port on a service contract"),
        );
    }
}

/// A required port: `required` is not `false`.
fn required(x: &Value) -> bool {
    x.get("required").and_then(Value::as_bool) != Some(false)
}

/// Two contracts written `<name>/<major>` that are the same contract on the same major.
fn same_contract(a: &str, b: &str) -> bool {
    crate::contracts::reference(a) == crate::contracts::reference(b)
}

/// Why the required `use` or `usage` port `x` of part `pn` does not resolve, or `None` when it
/// does: a link from it (`from_port`) to an in port (`to_port`) of a part on the same contract
/// and major; a port with `exposed_by: forward` resolves through a `forward` of its part to the
/// same `to` and `port`.
fn unresolved(
    pn: &str,
    p: &Value,
    x: &Value,
    links: &[Value],
    parts: &[(&str, &Value)],
) -> Option<String> {
    let name = str_at(x, &["name"]).unwrap_or_default();
    if str_at(x, &["exposed_by"]) == Some("forward") {
        let to = x.get("to").and_then(text);
        let port = x.get("port").and_then(text);
        let forwarded = to.is_some()
            && seq(p.get("forward"))
                .iter()
                .any(|f| f.get("to").and_then(text) == to && f.get("port").and_then(text) == port);
        return (!forwarded).then(|| {
            format!(
                "it is exposed_by forward, and no forward of {pn} goes to {} port {}",
                to.as_deref().unwrap_or("(none)"),
                port.as_deref().unwrap_or("(none)")
            )
        });
    }
    let contract = str_at(x, &["contract"]).unwrap_or_default();
    let mut held_not = Vec::new();
    for (j, l) in links.iter().enumerate() {
        if str_at(l, &["from"]) != Some(pn) || str_at(l, &["from_port"]) != Some(name) {
            continue;
        }
        let to = str_at(l, &["to"]).unwrap_or_default();
        let Some((_, t)) = parts.iter().find(|(n, _)| *n == to) else {
            held_not.push(format!("links[{j}] goes to {to}, which is no part"));
            continue;
        };
        // A link to a group reaches the port the group provides the contract on.
        if super::groups::is_group(t) {
            match super::groups::reaches(parts, to, contract) {
                Ok(_) => return None,
                Err(why) => held_not.push(format!("{why} (links[{j}])")),
            }
            continue;
        }
        let Some(tp) = l.get("to_port").and_then(text) else {
            held_not.push(format!("links[{j}] to {to} names no to_port"));
            continue;
        };
        let q = seq(t.get("ports"))
            .iter()
            .find(|q| contract_port(q) && str_at(q, &["name"]) == Some(tp.as_str()));
        match q {
            None => held_not.push(format!("{to} has no contract port {tp} (links[{j}])")),
            Some(q) if str_at(q, &["direction"]) != Some("in") => {
                held_not.push(format!("{to}.{tp} is no in port (links[{j}])"))
            }
            Some(q) => {
                let theirs = str_at(q, &["contract"]).unwrap_or("(no contract)");
                if same_contract(contract, theirs) {
                    return None;
                }
                held_not.push(format!("{to}.{tp} is on {theirs} (links[{j}])"));
            }
        }
    }
    Some(if held_not.is_empty() {
        format!(
            "it has no link (from_port: {name}) to an in port of a provider in the architecture"
        )
    } else {
        format!(
            "{}; a link holds only when both ports name the same contract and major version",
            held_not.join("; ")
        )
    })
}

/// The rules that read the links, the border and the named contracts: `use_unresolved`,
/// `public_channel_off_edge`, `contract_not_accepted` and `frontend_use_not_public`.
pub(super) fn resolve(c: &mut Checker, doc: &Value, parts: &[(&str, &Value)]) {
    let border: BTreeSet<String> = seq(doc.get("border")).iter().filter_map(text).collect();
    let links = seq(doc.get("links"));
    let named: BTreeSet<&str> = seq(doc.get("contracts"))
        .iter()
        .filter_map(|x| str_at(x, &["name"]))
        .collect();
    for (pn, p) in parts {
        if !workload(p) {
            continue;
        }
        for (i, x) in seq(p.get("ports")).iter().enumerate() {
            if !contract_port(x) {
                continue;
            }
            let xp = format!("parts.{pn}.ports[{i}]");
            let name = str_at(x, &["name"]).unwrap_or("(no name)");
            let contract = str_at(x, &["contract"]).unwrap_or("(no contract)");
            let dir = str_at(x, &["direction"]).unwrap_or_default();
            let kind = str_at(x, &["kind"]).unwrap_or_default();
            match (dir, kind) {
                ("in", "public_channel") if !border.contains(*pn) => c.add_port(
                    "public_channel_off_edge",
                    pn,
                    name,
                    &xp,
                    format!("{xp}: public_channel port {name} of {pn} on {contract}: {pn} is not on the border; a public_channel port is only on an edge part, a part on the border, where it becomes an endpoint on its protocol's listener"),
                ),
                ("out", "use" | "usage") => {
                    if required(x) {
                        if let Some(why) = unresolved(pn, p, x, links, parts) {
                            c.add_port(
                                "use_unresolved",
                                pn,
                                name,
                                &xp,
                                format!("{xp}: required {kind} port {name} of {pn} on {contract}: {why}"),
                            );
                        }
                    }
                    if kind == "use" && frontend(p) && x.get("exposed_by").is_none() {
                        not_public(c, pn, &xp, name, links, parts, &border);
                    }
                }
                ("out", "need") => {
                    let (cn, _) = crate::contracts::reference(contract);
                    let accepted = crate::contracts::packs().contains_key(cn);
                    // A contract named nowhere is `unknown_contract` (`contracts.rs`) alone.
                    if !accepted && named.contains(cn) {
                        let at = format!("{xp}.contract");
                        c.add_port(
                            "contract_not_accepted",
                            pn,
                            name,
                            &at,
                            format!("{at}: need port {name} of {pn} on {contract}: {cn} is not on the published list of accepted contracts, the contract packs (contracts/<pack>/); a need port names a managed service of layer 1, and a contract the architecture names is reached by a use port"),
                        );
                    }
                }
                _ => {}
            }
        }
    }
}

/// `frontend_use_not_public`: each link from the frontend's use port `name` to a part that is
/// not on the border or declares no in port of kind `public_channel`.
fn not_public(
    c: &mut Checker,
    pn: &str,
    xp: &str,
    name: &str,
    links: &[Value],
    parts: &[(&str, &Value)],
    border: &BTreeSet<String>,
) {
    for (j, l) in links.iter().enumerate() {
        if str_at(l, &["from"]) != Some(pn) || str_at(l, &["from_port"]) != Some(name) {
            continue;
        }
        let Some(to) = str_at(l, &["to"]) else {
            continue;
        };
        let Some((_, t)) = parts.iter().find(|(n, _)| *n == to) else {
            continue;
        };
        let channel = seq(t.get("ports")).iter().any(|q| {
            contract_port(q)
                && str_at(q, &["direction"]) == Some("in")
                && str_at(q, &["kind"]) == Some("public_channel")
        });
        let why = match (border.contains(to), channel) {
            (true, true) => continue,
            (false, true) => format!("{to} is not on the border"),
            (true, false) => format!("{to} declares no public_channel port"),
            (false, false) => {
                format!("{to} is not on the border and declares no public_channel port")
            }
        };
        c.add_port(
            "frontend_use_not_public",
            pn,
            name,
            xp,
            format!("{xp}: use port {name} of {pn} reaches {to} (links[{j}]), and no public endpoint does: {why}; code in a browser reaches a provider only through a public_channel port on the border"),
        );
    }
}
