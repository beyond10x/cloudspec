//! Contract documents (`cloudspec-contract/1`, `docs/layers.md` § Contract documents) and the
//! contract packs: every `contracts/<pack>/<contract>.yaml` of the repository, embedded at build
//! time (`build.rs`). The packs are the built-in contracts: a need or a `provides` names one of
//! them, or a contract the architecture names in `contracts` (`arch/contracts.rs`).
//!
//! A document is `{format, contract, version, summary, operations, refusals?, guarantees?,
//! kpis?, probes?, trusted_caller?, events?, state?}`. `operations` names an ESS domain of the hosting repository by reference
//! (`{system, domain, commands?, events?, views?}`), or lists the operations inline (`[{name,
//! summary, refusals?, events?}]`) while no such domain exists. `guarantees` is a map from a
//! setting to its values, weakest first; `kpis` a list of `{id, event, measure, unit}`, each
//! `event` an event or an operation the document declares; `probes` a map from a check
//! ([`PROBES`]) to the absolute HTTP path a player answers it on without a caller;
//! `trusted_caller` the protocol a player accepts every other call by, `{caller: {required,
//! optional?, form}, secret, refusal: {status, summary}, proxy}`: the members of the one JSON
//! object the caller header holds (each named once) and its form, what the secret header holds,
//! the answer to a call without both (a 4xx status) and what the proxy in front of the player
//! does with both headers. The header names are the binding's. `events` the delivery of
//! published events to consumers on loopback, `{request, body: {members, form}, success,
//! retry, delivery, state, consumers?}`: how each event is sent, the members of the one JSON
//! object of its body (each named once) and its form, what counts as success, what is retried
//! and in what order, the delivery promise, what delivery needs of the state, and how each of
//! several consumers is delivered to (optional). The URLs and the events are the binding's. `state` the durable state a player keeps, `{directory, one_runtime, components}`,
//! each a sentence: what it keeps in the state directory it is given, that one player holds one
//! directory, and who decides which components are durable. The directory is the deployment's.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use serde_norway::Value;

use crate::yaml::{entries, seq, str_at, text};

pub const FORMAT: &str = "cloudspec-contract/1";

mod packs {
    include!(concat!(env!("OUT_DIR"), "/packs.rs"));
}

const FIELDS: [&str; 12] = [
    "format",
    "contract",
    "version",
    "summary",
    "operations",
    "refusals",
    "guarantees",
    "kpis",
    "probes",
    "trusted_caller",
    "events",
    "state",
];
const TRUSTED_CALLER: [&str; 4] = ["caller", "secret", "refusal", "proxy"];
const CALLER: [&str; 3] = ["required", "optional", "form"];
const REFUSAL: [&str; 2] = ["status", "summary"];
const EVENTS: [&str; 7] = [
    "request",
    "body",
    "success",
    "retry",
    "delivery",
    "state",
    "consumers",
];
const BODY: [&str; 2] = ["members", "form"];
const STATE: [&str; 3] = ["directory", "one_runtime", "components"];
/// The checks a contract's `probes` may name: liveness, readiness, startup.
pub const PROBES: [&str; 3] = ["alive", "ready", "startup"];
const REFERENCE: [&str; 5] = ["system", "domain", "commands", "events", "views"];
const INLINE: [&str; 4] = ["name", "summary", "refusals", "events"];
const KPI: [&str; 4] = ["id", "event", "measure", "unit"];

/// A contract document that passed its form.
pub struct Contract {
    pub name: String,
    /// The version as written (`1`, `1.2`).
    pub version: String,
    pub major: u64,
    /// Each setting with its values, weakest first.
    pub guarantees: BTreeMap<String, Vec<String>>,
    /// Each check of [`PROBES`] the document states, with the path a player answers it on
    /// without a caller.
    pub probes: BTreeMap<String, String>,
    /// The members of the body of a delivered event, when the document states `events`.
    pub events: Option<Vec<String>>,
    /// Whether the document states durable state (`state`).
    pub state: bool,
}

/// A fault of a contract document: the field, as a path in the document, and why.
pub struct Fault {
    pub field: String,
    pub why: String,
}

/// A snake-case name: a lower-case letter, then lower-case letters, digits and `_`.
pub fn snake(x: &str) -> bool {
    x.chars().next().is_some_and(|c| c.is_ascii_lowercase())
        && x.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// A name of an ESS domain, command, event or view: a letter, then letters, digits and `_`.
fn ident(x: &str) -> bool {
    x.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
        && x.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// The major of a version written `<major>[.<minor>[.<patch>]]`.
pub fn major(v: &Value) -> Option<u64> {
    let t = text(v)?;
    let parts: Vec<&str> = t.split('.').collect();
    if parts.len() > 3
        || parts
            .iter()
            .any(|p| p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit()))
    {
        return None;
    }
    parts[0].parse().ok()
}

/// A contract as a need, a `provides` or a port names it: `<name>` or `<name>/<major>`.
pub fn reference(x: &str) -> (&str, Option<u64>) {
    match x.split_once('/') {
        Some((name, m)) if !m.is_empty() && m.bytes().all(|b| b.is_ascii_digit()) => {
            (name, m.parse().ok())
        }
        _ => (x, None),
    }
}

/// `from` in the reserved form `<repository>@<revision>:<path>`.
pub fn remote(from: &str) -> bool {
    from.split_once('@').is_some_and(|(repo, rest)| {
        !repo.is_empty()
            && rest
                .split_once(':')
                .is_some_and(|(rev, path)| !rev.is_empty() && !path.is_empty())
    })
}

struct Form {
    faults: Vec<Fault>,
}

impl Form {
    fn add(&mut self, field: &str, why: impl Into<String>) {
        self.faults.push(Fault {
            field: field.into(),
            why: why.into(),
        });
    }

    /// A list of names each passing `ok`; the names, and a fault for the field otherwise.
    fn names(
        &mut self,
        field: &str,
        v: Option<&Value>,
        ok: fn(&str) -> bool,
        what: &str,
    ) -> Vec<String> {
        let Some(v) = v else { return Vec::new() };
        let Some(xs) = v.as_sequence() else {
            self.add(field, format!("a list, each a {what}"));
            return Vec::new();
        };
        let mut out = Vec::new();
        for (i, x) in xs.iter().enumerate() {
            match x.as_str().filter(|s| ok(s)) {
                Some(s) => out.push(s.to_owned()),
                None => self.add(&format!("{field}[{i}]"), format!("a {what}")),
            }
        }
        out
    }

    fn keys(&mut self, at: &str, v: &Value, allowed: &[&str], what: &str) {
        for (k, _) in entries(Some(v)) {
            if !allowed.contains(&k) {
                let field = if at.is_empty() {
                    k.to_owned()
                } else {
                    format!("{at}.{k}")
                };
                self.add(&field, format!("a field {what} does not declare"));
            }
        }
    }

    /// A field that is a sentence, required.
    fn sentence(&mut self, field: &str, v: Option<&Value>) {
        if !v
            .and_then(Value::as_str)
            .is_some_and(|s| !s.trim().is_empty())
        {
            self.add(field, "required, a sentence");
        }
    }

    /// The trusted-caller protocol: `{caller: {required, optional?, form}, secret, refusal:
    /// {status, summary}, proxy}`.
    fn trusted_caller(&mut self, v: Option<&Value>) {
        let Some(v) = v else { return };
        if v.as_mapping().is_none() {
            self.add(
                "trusted_caller",
                "{caller: {required, optional?, form}, secret, refusal: {status, summary}, proxy}: the caller header's members and form, what the secret header holds, the refusal of a call without both, and what the proxy in front does",
            );
            return;
        }
        self.keys(
            "trusted_caller",
            v,
            &TRUSTED_CALLER,
            "the trusted-caller form",
        );
        match v.get("caller") {
            Some(c @ Value::Mapping(_)) => {
                self.keys("trusted_caller.caller", c, &CALLER, "the caller form");
                let at = "trusted_caller.caller.required";
                let required = self.names(at, c.get("required"), snake, "snake-case member name");
                if c.get("required")
                    .is_none_or(|r| r.as_sequence().is_some_and(Vec::is_empty))
                {
                    self.add(at, "required, a non-empty list of member names");
                }
                let optional = self.names(
                    "trusted_caller.caller.optional",
                    c.get("optional"),
                    snake,
                    "snake-case member name",
                );
                let mut seen = BTreeSet::new();
                for m in required.iter().chain(&optional) {
                    if !seen.insert(m) {
                        self.add(
                            "trusted_caller.caller.optional",
                            format!("{m} is named before: a member is named once"),
                        );
                    }
                }
                self.sentence("trusted_caller.caller.form", c.get("form"));
            }
            _ => self.add(
                "trusted_caller.caller",
                "required, {required, optional?, form}: the members of the caller header's object and its form",
            ),
        }
        self.sentence("trusted_caller.secret", v.get("secret"));
        match v.get("refusal") {
            Some(r @ Value::Mapping(_)) => {
                self.keys("trusted_caller.refusal", r, &REFUSAL, "the refusal form");
                if !r
                    .get("status")
                    .and_then(Value::as_u64)
                    .is_some_and(|s| (400..500).contains(&s))
                {
                    self.add(
                        "trusted_caller.refusal.status",
                        "required, an HTTP status of a refused request (400 to 499)",
                    );
                }
                self.sentence("trusted_caller.refusal.summary", r.get("summary"));
            }
            _ => self.add(
                "trusted_caller.refusal",
                "required, {status, summary}: the answer to a call without a valid caller and the secret",
            ),
        }
        self.sentence("trusted_caller.proxy", v.get("proxy"));
    }

    /// The delivery of published events: `{request, body: {members, form}, success, retry,
    /// delivery, state, consumers?}`. The members of the body when the field is given.
    fn events(&mut self, v: Option<&Value>) -> Option<Vec<String>> {
        let v = v?;
        if v.as_mapping().is_none() {
            self.add(
                "events",
                "{request, body: {members, form}, success, retry, delivery, state}: how each event is sent, the members of the body's JSON object and its form, what counts as success, what is retried and in what order, the delivery promise and what delivery needs of the state",
            );
            return None;
        }
        self.keys("events", v, &EVENTS, "the event-delivery form");
        let mut members = Vec::new();
        match v.get("body") {
            Some(b @ Value::Mapping(_)) => {
                self.keys("events.body", b, &BODY, "the body form");
                let at = "events.body.members";
                members = self.names(at, b.get("members"), snake, "snake-case member name");
                if b.get("members")
                    .is_none_or(|m| m.as_sequence().is_some_and(Vec::is_empty))
                {
                    self.add(at, "required, a non-empty list of member names");
                }
                let mut seen = BTreeSet::new();
                for m in &members {
                    if !seen.insert(m) {
                        self.add(at, format!("{m} is named before: a member is named once"));
                    }
                }
                self.sentence("events.body.form", b.get("form"));
            }
            _ => self.add(
                "events.body",
                "required, {members, form}: the members of the body's one JSON object and its form",
            ),
        }
        for k in ["request", "success", "retry", "delivery", "state"] {
            self.sentence(&format!("events.{k}"), v.get(k));
        }
        if let Some(c) = v.get("consumers") {
            self.sentence("events.consumers", Some(c));
        }
        Some(members)
    }

    /// The durable state: `{directory, one_runtime, components}`, each a sentence. Whether the
    /// field is given.
    fn state(&mut self, v: Option<&Value>) -> bool {
        let Some(v) = v else { return false };
        if v.as_mapping().is_none() {
            self.add(
                "state",
                "{directory, one_runtime, components}: what the player keeps in the state directory it is given, that one player holds one directory, and who decides which components are durable",
            );
            return false;
        }
        self.keys("state", v, &STATE, "the durable-state form");
        for k in STATE {
            self.sentence(&format!("state.{k}"), v.get(k));
        }
        true
    }

    /// The operations; the names a KPI's `event` may take (`None`: any name).
    fn operations(&mut self, v: Option<&Value>) -> Option<BTreeSet<String>> {
        let required = "required: {system, domain, commands?, events?, views?}, an ESS domain of the hosting repository, or a list of {name, summary, refusals?, events?}";
        match v {
            Some(v @ Value::Mapping(_)) => {
                self.keys(
                    "operations",
                    v,
                    &REFERENCE,
                    "the reference form of operations",
                );
                for k in ["system", "domain"] {
                    if !str_at(v, &[k]).is_some_and(ident) {
                        self.add(&format!("operations.{k}"), "required, a name");
                    }
                }
                let mut any = false;
                let mut events = BTreeSet::new();
                for k in ["commands", "events", "views"] {
                    let names = self.names(
                        &format!("operations.{k}"),
                        v.get(k),
                        ident,
                        "name of the domain",
                    );
                    any |= !names.is_empty();
                    if k == "events" {
                        events.extend(names);
                    }
                }
                if !any {
                    self.add("operations", "names at least one command, event or view");
                }
                (!events.is_empty()).then_some(events)
            }
            Some(Value::Sequence(xs)) if !xs.is_empty() => {
                let mut names = BTreeSet::new();
                for (i, x) in xs.iter().enumerate() {
                    let at = format!("operations[{i}]");
                    if x.as_mapping().is_none() {
                        self.add(&at, "an operation is {name, summary, refusals?, events?}");
                        continue;
                    }
                    self.keys(&at, x, &INLINE, "an inline operation");
                    match str_at(x, &["name"]).filter(|n| snake(n)) {
                        Some(n) if !names.insert(n.to_owned()) => {
                            self.add(&format!("{at}.name"), format!("{n} is declared before"));
                        }
                        Some(_) => {}
                        None => self.add(&format!("{at}.name"), "required, a snake-case name"),
                    }
                    if !str_at(x, &["summary"]).is_some_and(|s| !s.trim().is_empty()) {
                        self.add(&format!("{at}.summary"), "required, a sentence");
                    }
                    self.names(
                        &format!("{at}.refusals"),
                        x.get("refusals"),
                        snake,
                        "snake-case refusal name",
                    );
                    let events = self.names(
                        &format!("{at}.events"),
                        x.get("events"),
                        snake,
                        "snake-case event name",
                    );
                    names.extend(events);
                }
                Some(names)
            }
            _ => {
                self.add("operations", required);
                Some(BTreeSet::new())
            }
        }
    }
}

/// The form of a contract document: the contract, or every fault, each naming its field.
pub fn form(doc: &Value) -> Result<Contract, Vec<Fault>> {
    let mut f = Form { faults: Vec::new() };
    if doc.as_mapping().is_none() {
        f.add("(document)", "a contract document is a mapping");
        return Err(f.faults);
    }
    f.keys("", doc, &FIELDS, "the contract document form");
    if str_at(doc, &["format"]) != Some(FORMAT) {
        f.add("format", format!("required, {FORMAT}"));
    }
    let name = str_at(doc, &["contract"]).filter(|n| snake(n));
    if name.is_none() {
        f.add("contract", "required, a snake-case name");
    }
    let version = doc.get("version").and_then(|v| Some((text(v)?, major(v)?)));
    if version.is_none() {
        f.add("version", "required, <major>[.<minor>[.<patch>]] (1, 1.2)");
    }
    if !str_at(doc, &["summary"]).is_some_and(|s| !s.trim().is_empty()) {
        f.add("summary", "required, a sentence");
    }
    let events = f.operations(doc.get("operations"));
    f.names(
        "refusals",
        doc.get("refusals"),
        snake,
        "snake-case refusal name",
    );
    let mut guarantees = BTreeMap::new();
    match doc.get("guarantees") {
        None => {}
        Some(g @ Value::Mapping(_)) => {
            for (k, v) in entries(Some(g)) {
                let at = format!("guarantees.{k}");
                if !snake(k) {
                    f.add(&at, "a setting is a snake-case name");
                    continue;
                }
                let values = f.names(&at, Some(v), snake, "snake-case value");
                let distinct: BTreeSet<&String> = values.iter().collect();
                if v.is_sequence() && (values.is_empty() || distinct.len() != values.len()) {
                    f.add(&at, "a non-empty list of distinct values, weakest first");
                }
                guarantees.insert(k.to_owned(), values);
            }
        }
        Some(_) => f.add(
            "guarantees",
            "a map from a setting to its values, weakest first",
        ),
    }
    let mut ids = BTreeSet::new();
    match doc.get("kpis") {
        None => {}
        Some(Value::Sequence(xs)) => {
            for (i, x) in xs.iter().enumerate() {
                let at = format!("kpis[{i}]");
                if x.as_mapping().is_none() {
                    f.add(&at, "a KPI is {id, event, measure, unit}");
                    continue;
                }
                f.keys(&at, x, &KPI, "a KPI");
                for k in KPI {
                    if !str_at(x, &[k]).is_some_and(|s| !s.trim().is_empty()) {
                        f.add(&format!("{at}.{k}"), "required, a name");
                    }
                }
                if let Some(id) = str_at(x, &["id"]) {
                    if !ids.insert(id) {
                        f.add(&format!("{at}.id"), format!("{id} is declared before"));
                    }
                }
                if let (Some(e), Some(known)) = (str_at(x, &["event"]), &events) {
                    if !known.contains(e) {
                        f.add(
                            &format!("{at}.event"),
                            format!("{e} is no event or operation the document declares"),
                        );
                    }
                }
            }
        }
        Some(_) => f.add("kpis", "a list of {id, event, measure, unit}"),
    }
    let mut probes = BTreeMap::new();
    match doc.get("probes") {
        None => {}
        Some(p @ Value::Mapping(_)) => {
            for (k, v) in entries(Some(p)) {
                let at = format!("probes.{k}");
                if !PROBES.contains(&k) {
                    f.add(&at, format!("a check, one of {}", PROBES.join(", ")));
                    continue;
                }
                match v.as_str().filter(|x| {
                    x.starts_with('/') && !x.chars().any(|c| c.is_whitespace() || c == '?')
                }) {
                    Some(x) => {
                        probes.insert(k.to_owned(), x.to_owned());
                    }
                    None => f.add(&at, "an absolute path, no white space and no query"),
                }
            }
        }
        Some(_) => f.add(
            "probes",
            "a map from a check (alive, ready, startup) to the path a player answers it on without a caller",
        ),
    }
    f.trusted_caller(doc.get("trusted_caller"));
    let events = f.events(doc.get("events"));
    let state = f.state(doc.get("state"));
    match (name, version) {
        (Some(n), Some((v, m))) if f.faults.is_empty() => Ok(Contract {
            name: n.to_owned(),
            version: v,
            major: m,
            guarantees,
            probes,
            events,
            state,
        }),
        _ => Err(f.faults),
    }
}

/// The built-in contracts: every document of every pack, by contract name, with its pack.
pub fn packs() -> &'static BTreeMap<String, (&'static str, Contract)> {
    static P: OnceLock<BTreeMap<String, (&'static str, Contract)>> = OnceLock::new();
    P.get_or_init(|| {
        let mut out = BTreeMap::new();
        for (pack, stem, src) in packs::PACKS {
            let at = format!("contracts/{pack}/{stem}.yaml");
            let doc: Value = serde_norway::from_str(src).unwrap_or_else(|e| panic!("{at}: {e}"));
            let k = form(&doc).unwrap_or_else(|faults| {
                let list: Vec<String> = faults
                    .iter()
                    .map(|f| format!("{}: {}", f.field, f.why))
                    .collect();
                panic!("{at}: {}", list.join("; "))
            });
            assert_eq!(k.name, *stem, "{at}: the file is named after its contract");
            if let Some((other, _)) = out.insert(k.name.clone(), (*pack, k)) {
                panic!("{at}: contract {stem} is in pack {other} too");
            }
        }
        out
    })
}

/// A part that provides a contract: its name, the `provides` entry's index and port.
pub struct Provider<'a> {
    pub part: &'a str,
    pub index: usize,
    pub port: Option<&'a str>,
}

/// The parts of an architecture other than `needer` that provide `contract` (by name, any
/// major); when `needer` links to some of them, those alone.
pub fn providers<'a>(
    parts: &[(&'a str, &'a Value)],
    links: &'a [Value],
    needer: &str,
    contract: &str,
) -> Vec<Provider<'a>> {
    let all: Vec<Provider<'a>> = parts
        .iter()
        .filter(|(pn, _)| *pn != needer)
        .flat_map(|(pn, p)| {
            seq(p.get("provides"))
                .iter()
                .enumerate()
                .filter(|(_, x)| str_at(x, &["contract"]).map(|c| reference(c).0) == Some(contract))
                .map(|(i, x)| Provider {
                    part: pn,
                    index: i,
                    port: str_at(x, &["port"]),
                })
        })
        .collect();
    let linked = |to: &str| {
        links
            .iter()
            .any(|l| str_at(l, &["from"]) == Some(needer) && str_at(l, &["to"]) == Some(to))
    };
    if all.iter().any(|x| linked(x.part)) {
        all.into_iter().filter(|x| linked(x.part)).collect()
    } else {
        all
    }
}
