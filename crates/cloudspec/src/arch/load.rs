//! The load profile, `cloudspec-load/1` (`story:load-profile-format`, `docs/layers.md` § Load
//! profiles and service figures), checked against the architecture it is given with:
//! `cloudspec check --load <profile> <architecture>...`. The rules:
//!
//! - `load_unknown_field`: a field the profile, its `run`, a journey, a step, a payload, a
//!   request, a session or a part does not declare, named with its path;
//! - `load_unknown_journey`: a journey the architecture does not declare;
//! - `load_unknown_part`: a part, the entry of a request or a part a session holds, the
//!   architecture does not declare;
//! - `load_rate_not_positive`: a rate of a journey or of a step that is 0 or below;
//! - `load_form`: every other fault of form: a `format` other than `cloudspec-load/1`, a missing
//!   or malformed `journeys`, rate, shape or payload, a malformed `run`, steps out of order or
//!   past the run, a warm-up not shorter than the run, an override on a part whose block takes no
//!   service figures; of a journey's `requests`: an empty list, a request with no entry part or
//!   one no link from the journey's actor reaches, a share outside (0, 1], shares given to some
//!   requests only or not summing to 1, a path whose links name no one link or do not chain from
//!   the entry; of a journey's `session`: a missing hold time or one of another form or not above
//!   0, an empty `holds`, a part held twice, a held part with no session capacity
//!   (`parts.<part>.sessions`); a session capacity that is neither a whole number of at least 1
//!   nor `unlimited`;
//! - `service_form`: an override of a part's service figures of another form (`service.rs`).
//!
//! The subject is the journey or the part, else the profile's name (`load`); the path and the
//! message start with `load.` and the path in the profile (`mod.rs`, `check`). `run` is optional:
//! without it the run is [`DEFAULT_LENGTH_S`] long with a warm-up of [`DEFAULT_WARM_UP_S`]. The
//! model that runs the profile is `cloudspec simulate` (`src/simulate.rs`).

use std::collections::BTreeSet;

use serde_norway::Value;

use super::{service, Checker};
use crate::arch::format::block_of;
use crate::yaml::{entries, seq, str_at};

pub const FORMAT: &str = "cloudspec-load/1";
pub const FORM: &str = "load_form";
pub const UNKNOWN_FIELD: &str = "load_unknown_field";
pub const UNKNOWN_JOURNEY: &str = "load_unknown_journey";
pub const UNKNOWN_PART: &str = "load_unknown_part";
pub const RATE: &str = "load_rate_not_positive";

/// The run of a profile without `run`, in seconds: its length and its warm-up.
pub const DEFAULT_LENGTH_S: f64 = 300.0;
pub const DEFAULT_WARM_UP_S: f64 = 30.0;

/// `parts.<part>.sessions: unlimited`: the part holds every session offered to it.
pub const UNLIMITED: &str = "unlimited";

const SHAPE: &str = "constant, poisson or {steps: [{at_s, rate}...]}";

/// How far the shares of a journey's requests may sum away from 1.
const SHARE_SUM: f64 = 1e-6;

/// A finite number.
fn number(v: &Value) -> Option<f64> {
    v.as_f64().filter(|x| x.is_finite())
}

/// `load_unknown_field` for each key of `v` outside `known`, at `<path>.<key>`.
fn fields(c: &mut Checker, subject: &str, path: &str, v: &Value, known: &[&str], what: &str) {
    for (k, _) in entries(Some(v)) {
        if !known.contains(&k) {
            let fp = if path.is_empty() {
                k.to_owned()
            } else {
                format!("{path}.{k}")
            };
            c.add(
                UNKNOWN_FIELD,
                subject,
                &fp,
                format!(
                    "{fp}: a field {what} does not declare ({})",
                    known.join(", ")
                ),
            );
        }
    }
}

/// The violations of the profile `p` against the architecture `arch`.
pub(super) fn check(c: &mut Checker, p: &Value, arch: &Value) {
    let name = str_at(p, &["load"])
        .filter(|n| !n.trim().is_empty())
        .unwrap_or("load");
    if p.as_mapping().is_none() {
        c.add(FORM, name, "", "the load profile is not a mapping".into());
        return;
    }
    let top = ["format", "load", "summary", "run", "journeys", "parts"];
    fields(c, name, "", p, &top, "a load profile");
    match p.get("format").and_then(Value::as_str) {
        Some(FORMAT) => {}
        other => c.add(
            FORM,
            name,
            "format",
            format!("format: {} is not {FORMAT}", other.unwrap_or("(none)")),
        ),
    }
    for k in ["load", "summary"] {
        if p.get(k).is_some_and(|v| !v.is_string()) {
            c.add(FORM, name, k, format!("{k}: a text"));
        }
    }
    let length = run(c, name, p.get("run"));
    journeys(c, name, p.get("journeys"), arch, length, p.get("parts"));
    parts(c, name, p.get("parts"), arch);
}

/// `run: {length_s, warm_up_s}`: the run length, a number of seconds above 0, and the warm-up,
/// from 0 up to the run length; without `run`, the default run. The run length when it is valid.
fn run(c: &mut Checker, name: &str, v: Option<&Value>) -> Option<f64> {
    let Some(v) = v else {
        return Some(DEFAULT_LENGTH_S);
    };
    if !v.is_mapping() {
        c.add(
            FORM,
            name,
            "run",
            "run: {length_s, warm_up_s}, the run length and the warm-up in seconds".into(),
        );
        return None;
    }
    fields(c, name, "run", v, &["length_s", "warm_up_s"], "run");
    let length = v.get("length_s").and_then(number).filter(|l| *l > 0.0);
    if length.is_none() {
        c.add(
            FORM,
            name,
            "run.length_s",
            "run.length_s: the run length, a number of seconds above 0".into(),
        );
    }
    let warm = v.get("warm_up_s").and_then(number).filter(|w| *w >= 0.0);
    match (warm, length) {
        (None, _) => c.add(
            FORM,
            name,
            "run.warm_up_s",
            "run.warm_up_s: the warm-up, a number of seconds of at least 0".into(),
        ),
        (Some(w), Some(l)) if w >= l => c.add(
            FORM,
            name,
            "run.warm_up_s",
            format!("run.warm_up_s: {w} s is not shorter than the run of {l} s"),
        ),
        _ => {}
    }
    length
}

/// A rate in requests per second: `load_form` when it is no number, `load_rate_not_positive`
/// when it is 0 or below.
fn rate(c: &mut Checker, subject: &str, path: &str, v: Option<&Value>) {
    match v.map(|v| (v, number(v))) {
        None => c.add(
            FORM,
            subject,
            path,
            format!("{path}: the arrival rate in requests per second is missing"),
        ),
        Some((v, None)) => c.add(
            FORM,
            subject,
            path,
            format!("{path}: {v:?} is no number of requests per second"),
        ),
        Some((_, Some(r))) if r <= 0.0 => c.add(
            RATE,
            subject,
            path,
            format!("{path}: {r} requests per second; a rate lies above 0"),
        ),
        Some(_) => {}
    }
}

/// `journeys: {<journey>: {rate, shape, payload?}}`, at least one, each a journey of the
/// architecture.
fn journeys(
    c: &mut Checker,
    name: &str,
    v: Option<&Value>,
    arch: &Value,
    length: Option<f64>,
    overrides: Option<&Value>,
) {
    let list = entries(v);
    if v.is_none_or(|v| !v.is_mapping()) || list.is_empty() {
        c.add(
            FORM,
            name,
            "journeys",
            "journeys: a map from a journey of the architecture to {rate, shape, payload?}, at least one".into(),
        );
        return;
    }
    let declared: Vec<&str> = seq(arch.get("journeys"))
        .iter()
        .filter_map(|j| str_at(j, &["name"]))
        .collect();
    let arch_name = str_at(arch, &["architecture"]).unwrap_or("(unnamed)");
    for (jn, j) in list {
        let jp = format!("journeys.{jn}");
        if !declared.contains(&jn) {
            let known = if declared.is_empty() {
                "it declares none".to_owned()
            } else {
                format!("journeys: {}", declared.join(", "))
            };
            c.add(
                UNKNOWN_JOURNEY,
                jn,
                &jp,
                format!("{jp}: {jn} is no journey of architecture {arch_name} ({known})"),
            );
        }
        if !j.is_mapping() {
            c.add(FORM, jn, &jp, format!("{jp}: {{rate, shape, payload?}}"));
            continue;
        }
        fields(
            c,
            jn,
            &jp,
            j,
            &["rate", "shape", "payload", "requests", "session"],
            "a journey's load",
        );
        rate(c, jn, &format!("{jp}.rate"), j.get("rate"));
        shape(c, jn, &format!("{jp}.shape"), j.get("shape"), length);
        if let Some(pl) = j.get("payload") {
            payload(c, jn, &format!("{jp}.payload"), pl);
        }
        if let Some(rq) = j.get("requests") {
            let actor = seq(arch.get("journeys"))
                .iter()
                .find(|d| str_at(d, &["name"]) == Some(jn))
                .and_then(|d| str_at(d, &["from"]));
            requests(c, jn, &format!("{jp}.requests"), rq, arch, actor);
        }
        if let Some(s) = j.get("session") {
            session(c, jn, &format!("{jp}.session"), s, arch, overrides);
        }
    }
}

/// `session: {hold_s, holds}`: each answered arrival of the journey holds one session on each
/// part of `holds` for a time drawn from `hold_s`, a distribution in seconds of the forms of a
/// service time, each number above 0. `holds` lists parts of the architecture, at least one, each
/// once, each with a session capacity in the profile (`parts.<part>.sessions`, `overrides` the
/// profile's `parts`). An unknown part is `load_unknown_part`; every other fault `load_form`.
fn session(
    c: &mut Checker,
    subject: &str,
    path: &str,
    v: &Value,
    arch: &Value,
    overrides: Option<&Value>,
) {
    if !v.is_mapping() {
        c.add(
            FORM,
            subject,
            path,
            format!("{path}: {{hold_s, holds}}, the hold time and the parts a session holds"),
        );
        return;
    }
    fields(c, subject, path, v, &["hold_s", "holds"], "a session");
    let hp = format!("{path}.hold_s");
    let why = match v.get("hold_s") {
        None => Some(format!(
            "the hold time of a session is missing ({})",
            service::forms("s")
        )),
        Some(h) => service::distribution(h, "s", "seconds").err(),
    };
    if let Some(why) = why {
        c.add(FORM, subject, &hp, format!("{hp}: {why}"));
    }
    let lp = format!("{path}.holds");
    let list = v
        .get("holds")
        .and_then(Value::as_sequence)
        .filter(|l| !l.is_empty());
    let Some(list) = list else {
        c.add(
            FORM,
            subject,
            &lp,
            format!("{lp}: a list of the parts a session holds, at least one"),
        );
        return;
    };
    let arch_parts = entries(arch.get("parts"));
    let mut seen = BTreeSet::new();
    for (i, x) in list.iter().enumerate() {
        let xp = format!("{lp}[{i}]");
        let Some(pn) = x.as_str() else {
            c.add(FORM, subject, &xp, format!("{xp}: {x:?} is no part's name"));
            continue;
        };
        if !seen.insert(pn) {
            c.add(
                FORM,
                subject,
                &xp,
                format!("{xp}: {pn} is held twice; a session holds a part once"),
            );
            continue;
        }
        if !arch_parts.iter().any(|(n, _)| *n == pn) {
            let arch_name = str_at(arch, &["architecture"]).unwrap_or("(unnamed)");
            c.add(
                UNKNOWN_PART,
                subject,
                &xp,
                format!("{xp}: {pn} is no part of architecture {arch_name}"),
            );
            continue;
        }
        let capacity = overrides
            .and_then(|o| o.get(pn))
            .and_then(|o| o.get("sessions"));
        if capacity.is_none() {
            c.add(
                FORM,
                subject,
                &xp,
                format!(
                    "{xp}: {pn} has no session capacity; give parts.{pn}.sessions, the sessions one instance holds at once"
                ),
            );
        }
    }
}

/// `requests: [{entry, share?, path?}...]`, at least one: the requests the journey's actor sends,
/// each to its entry part over the one link from the actor (`actor` the journey's `from`; `None`
/// when the journey is unknown, then no link is judged), then along `path`, links that chain from
/// the entry. Shares lie in (0, 1] and sum to 1; without any share the requests split the rate
/// evenly. A request of no entry, a share or a path of another form are `load_form`; an entry the
/// architecture does not declare `load_unknown_part`.
fn requests(
    c: &mut Checker,
    subject: &str,
    path: &str,
    v: &Value,
    arch: &Value,
    actor: Option<&str>,
) {
    let list = v.as_sequence().filter(|l| !l.is_empty());
    let Some(list) = list else {
        c.add(
            FORM,
            subject,
            path,
            format!("{path}: a list of {{entry, share?, path?}}, at least one"),
        );
        return;
    };
    let links = seq(arch.get("links"));
    let arch_parts = entries(arch.get("parts"));
    let mut shares = Vec::new();
    for (i, r) in list.iter().enumerate() {
        let rp = format!("{path}[{i}]");
        if !r.is_mapping() {
            c.add(
                FORM,
                subject,
                &rp,
                format!("{rp}: {{entry, share?, path?}}"),
            );
            continue;
        }
        fields(c, subject, &rp, r, &["entry", "share", "path"], "a request");
        match r.get("share") {
            None => shares.push(None),
            Some(s) => match number(s).filter(|x| *x > 0.0 && *x <= 1.0) {
                Some(x) => shares.push(Some(x)),
                None => {
                    c.add(
                        FORM,
                        subject,
                        &format!("{rp}.share"),
                        format!("{rp}.share: {s:?} is no share of the journey's rate in (0, 1]"),
                    );
                    shares.push(Some(f64::NAN));
                }
            },
        }
        let ep = format!("{rp}.entry");
        let Some(entry) = r.get("entry").and_then(Value::as_str) else {
            c.add(
                FORM,
                subject,
                &ep,
                format!("{ep}: the part the request enters at is missing"),
            );
            continue;
        };
        if !arch_parts.iter().any(|(n, _)| *n == entry) {
            let arch_name = str_at(arch, &["architecture"]).unwrap_or("(unnamed)");
            c.add(
                UNKNOWN_PART,
                subject,
                &ep,
                format!("{ep}: {entry} is no part of architecture {arch_name}"),
            );
            continue;
        }
        if let Some(actor) = actor {
            if super::link_named(links, &format!("{actor}->{entry}")).is_none() {
                c.add(
                    FORM,
                    subject,
                    &ep,
                    format!("{ep}: no one link leads from the journey's actor {actor} to {entry}"),
                );
            }
        }
        let pp = format!("{rp}.path");
        let Some(p) = r.get("path") else { continue };
        let Some(refs) = p.as_sequence() else {
            c.add(
                FORM,
                subject,
                &pp,
                format!("{pp}: a list of links from the entry on"),
            );
            continue;
        };
        let mut at = entry;
        for (k, x) in refs.iter().enumerate() {
            let kp = format!("{pp}[{k}]");
            let link = x.as_str().and_then(|s| super::link_named(links, s));
            let Some(link) = link else {
                c.add(
                    FORM,
                    subject,
                    &kp,
                    format!("{kp}: {x:?} names no one link of the architecture"),
                );
                break;
            };
            if str_at(link, &["from"]) != Some(at) {
                c.add(
                    FORM,
                    subject,
                    &kp,
                    format!("{kp}: the link does not start at {at}, where the path is"),
                );
                break;
            }
            at = str_at(link, &["to"]).unwrap_or_default();
        }
    }
    let given: Vec<f64> = shares.iter().flatten().copied().collect();
    if given.is_empty() || given.iter().any(|x| x.is_nan()) {
        return;
    }
    if given.len() != shares.len() {
        c.add(
            FORM,
            subject,
            path,
            format!(
                "{path}: {} of {} requests name a share; either each names one or none does",
                given.len(),
                shares.len()
            ),
        );
    } else if (given.iter().sum::<f64>() - 1.0).abs() > SHARE_SUM {
        c.add(
            FORM,
            subject,
            path,
            format!(
                "{path}: the shares sum to {}, not 1",
                given.iter().sum::<f64>()
            ),
        );
    }
}

/// `constant`, `poisson`, or `{steps: [{at_s, rate}...]}`: from each step's `at_s` on the rate is
/// the step's; before the first, the journey's. Steps start above 0, in order, before the end of
/// the run.
fn shape(c: &mut Checker, subject: &str, path: &str, v: Option<&Value>, length: Option<f64>) {
    let Some(v) = v else {
        c.add(
            FORM,
            subject,
            path,
            format!("{path}: the arrival shape is missing ({SHAPE})"),
        );
        return;
    };
    match v.as_str() {
        Some("constant" | "poisson") => return,
        Some(other) => {
            c.add(
                FORM,
                subject,
                path,
                format!("{path}: {other} is no arrival shape ({SHAPE})"),
            );
            return;
        }
        None => {}
    }
    let steps = v.get("steps").and_then(Value::as_sequence);
    if entries(Some(v)).len() != 1 || steps.is_none_or(Vec::is_empty) {
        c.add(
            FORM,
            subject,
            path,
            format!("{path}: no arrival shape ({SHAPE}, at least one step)"),
        );
        return;
    }
    let mut before = 0.0;
    for (i, s) in steps.into_iter().flatten().enumerate() {
        let sp = format!("{path}.steps[{i}]");
        if !s.is_mapping() {
            c.add(FORM, subject, &sp, format!("{sp}: {{at_s, rate}}"));
            continue;
        }
        fields(c, subject, &sp, s, &["at_s", "rate"], "a step");
        rate(c, subject, &format!("{sp}.rate"), s.get("rate"));
        let ap = format!("{sp}.at_s");
        match s.get("at_s").and_then(number) {
            None => c.add(
                FORM,
                subject,
                &ap,
                format!("{ap}: the second the step starts at, a number"),
            ),
            Some(at) if at <= before => {
                c.add(
                    FORM,
                    subject,
                    &ap,
                    format!(
                        "{ap}: {at} s does not lie after {before} s; steps start above 0, in order"
                    ),
                );
            }
            Some(at) if length.is_some_and(|l| at >= l) => {
                c.add(
                    FORM,
                    subject,
                    &ap,
                    format!("{ap}: {at} s is not before the end of the run"),
                );
                before = at;
            }
            Some(at) => before = at,
        }
    }
}

/// `payload: {request_bytes?, response_bytes?}`, at least one, each a whole number of at least 1.
fn payload(c: &mut Checker, subject: &str, path: &str, v: &Value) {
    let known = ["request_bytes", "response_bytes"];
    if !v.is_mapping() || entries(Some(v)).is_empty() {
        c.add(
            FORM,
            subject,
            path,
            format!("{path}: {{request_bytes?, response_bytes?}}, at least one"),
        );
        return;
    }
    fields(c, subject, path, v, &known, "a payload");
    for k in known {
        if v.get(k)
            .is_some_and(|x| !x.as_u64().is_some_and(|n| n >= 1))
        {
            c.add(
                FORM,
                subject,
                &format!("{path}.{k}"),
                format!("{path}.{k}: a whole number of bytes of at least 1"),
            );
        }
    }
}

/// `parts: {<part>: {service?: <figure>, sessions?: <n>}}`, at least one of the two: each a part
/// of the architecture whose block takes service figures. `sessions` is the sessions one
/// instance of the part holds at once, a whole number of at least 1; times the part's replicas,
/// its capacity for held sessions. `sessions: unlimited` ([`UNLIMITED`]) holds every session
/// offered, refusing none.
fn parts(c: &mut Checker, name: &str, v: Option<&Value>, arch: &Value) {
    let Some(v) = v else { return };
    if !v.is_mapping() {
        c.add(
            FORM,
            name,
            "parts",
            "parts: a map from a part of the architecture to {service?, sessions?}".into(),
        );
        return;
    }
    let fmt = c.format;
    let arch_parts = entries(arch.get("parts"));
    let names: BTreeSet<&str> = arch_parts.iter().map(|(n, _)| *n).collect();
    for (pn, x) in entries(Some(v)) {
        let pp = format!("parts.{pn}");
        let Some((_, part)) = arch_parts.iter().find(|(n, _)| *n == pn) else {
            let arch_name = str_at(arch, &["architecture"]).unwrap_or("(unnamed)");
            c.add(
                UNKNOWN_PART,
                pn,
                &pp,
                format!(
                    "{pp}: {pn} is no part of architecture {arch_name} ({} parts)",
                    names.len()
                ),
            );
            continue;
        };
        let block = block_of(part);
        let takes = block
            .and_then(|b| fmt.blocks.get(b))
            .and_then(|d| d.part.as_ref())
            .unwrap_or(&fmt.part)
            .iter()
            .any(|f| f == "service");
        if !takes {
            c.add(
                FORM,
                pn,
                &pp,
                format!(
                    "{pp}: a part of block {} takes no service figures and holds no sessions",
                    block.unwrap_or("(none)")
                ),
            );
            continue;
        }
        if !x.is_mapping() || (x.get("service").is_none() && x.get("sessions").is_none()) {
            c.add(
                FORM,
                pn,
                &pp,
                format!("{pp}: {{service?: <figure>, sessions?: <n>}}, at least one"),
            );
            continue;
        }
        fields(c, pn, &pp, x, &["service", "sessions"], "a part's override");
        if let Some(s) = x.get("service") {
            service::figure(c, pn, &format!("{pp}.service"), s);
        }
        if x.get("sessions")
            .is_some_and(|n| !(n.as_u64().is_some_and(|n| n >= 1) || n.as_str() == Some(UNLIMITED)))
        {
            c.add(
                FORM,
                pn,
                &format!("{pp}.sessions"),
                format!(
                    "{pp}.sessions: the sessions one instance holds at once, a whole number of at least 1, or {UNLIMITED}"
                ),
            );
        }
    }
}
