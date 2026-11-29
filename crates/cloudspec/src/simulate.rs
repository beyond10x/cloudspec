//! `cloudspec simulate --load <profile> --seed <n> [--json] [--detail] [--batch] <architecture>...`
//! (one architecture, or many with `--batch`): the load model of `epic:load-model`
//! (`story:simulate-load-model`, `docs/layers.md` § Simulate).
//!
//! The architecture and the profile pass `cloudspec check --load` first; a refusal, or a file that
//! cannot be read, answers `{"error": <text>}` with exit 1. A usage error prints nothing on stdout
//! and exits 2. Otherwise the answer is one line of JSON, `{"kpis", "per_part", "per_journey"}`,
//! each with the six KPIs of `kpis/catalogue.yaml`, and `per_route` when a journey of the profile
//! lists `requests`, `per_session` when one declares a `session`; no timing, no path; the same bytes for the same architecture, profile and
//! seed. `--detail` adds `detail.per_part` (calls, mean wait,
//! mean service time), outside the contract, for the known-answer test.
//!
//! `--batch <architecture>...` (`story:simulate-batch`) runs each path under the one profile and
//! seed and prints one line `{"results": [...]}`, one entry per path in argument order, each the
//! bytes a single run of that path prints (an error entry for a refused one; the others are still
//! answered); exit 0 when every entry is an answer, 1 otherwise. The profile and the
//! block-service table are read once for the batch.
//!
//! The model, one seeded discrete-event run on one thread:
//!
//! - Each journey's requests arrive by its rate and shape from 0 to the end of the run and walk
//!   the journey's links in order; a call is a visit of the link's target part. An actor is no
//!   queue. A journey whose load lists `requests` sends, at each arrival, one of them, drawn by
//!   its share (evenly without shares): the link from the journey's actor to the request's entry
//!   part, then the request's `path`; the journey's own path is then not walked.
//! - Each part is one FIFO queue with `replicas x concurrency` servers and the part's service
//!   time; a part over capacity queues without bound. A server is held for the part's own service
//!   time, not while the request goes on downstream (a chain of queues). A part's figures are its
//!   block kind's in `translation/block-service.yaml`, then its own `service:`, then the profile's,
//!   field by field; a part with none serves at once (no time), with any number of servers, and
//!   never fails.
//! - A call fails with the part's `error_rate`, drawn when its service ends. Then the link's
//!   `on_failure`: `retry` (and `queue`, a queue that delivers again) calls the same part again
//!   after `retry.backoff_ms`, up to `retry.attempts` calls in all (default 3, no backoff);
//!   `fallback` calls the named part once instead and goes on along the path when it answers;
//!   `fail`, or a call that still fails, fails the request when the link is `required` (the
//!   default) and ends it as answered when the link is `degraded` or `optional`.
//! - Failure domains are not simulated; the check judges them.
//! - What counts: the requests that arrive after the warm-up and before the end of the run, each
//!   followed to its end (the run drains). Throughput is answered requests (calls, for a part)
//!   per second of the measured window; latency the percentiles (nearest rank) of the time from
//!   arrival to answer of the answered requests (of every call, for a part: wait and service);
//!   failure rate the failed share; saturation a part's busy server time within the window over
//!   its capacity, for a journey and the architecture the largest of the parts they reach.
//!   Numbers are rounded to 6 decimals.
//! - `per_route` (`story:journey-requests-and-route-latency`), only when a journey of the profile
//!   lists `requests`, so an answer of a profile without them keeps its bytes: per part a request
//!   reaches, the percentiles of the time from a request's first call of the part to its answer
//!   (the part and everything behind it, as an edge in front of the part measures it) and the
//!   answered requests through it per second, each request once however often it calls the part.
//!   A journey without `requests` is one route along its path.
//! - Held sessions (`story:held-sessions`): a journey whose load declares `session: {hold_s,
//!   holds}` is a session kind of request. Each of its requests, once answered, holds one session
//!   on each part of `holds` for a time drawn from `hold_s` (seconds), on a stream of its own; a
//!   part holds at most `parts.<part>.sessions` of the profile times its replicas (any number
//!   with `sessions: unlimited`). When any of them holds that many, the session is refused there
//!   and holds nothing; the request stays answered and every other figure is unchanged.
//!   `per_session`, only when a journey declares a
//!   session, so an answer without one keeps its bytes: per held part, the sessions held at once
//!   within the measured window, weighted by time (mean, the 95th percentile over time, the
//!   most), and the refused share of the sessions offered by the requests that arrived in it.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BinaryHeap, VecDeque};
use std::path::Path;
use std::process::ExitCode;

use serde_json::{json, Map, Value as Json};
use serde_norway::Value;

use crate::arch;
use crate::arch::format::block_of;
use crate::yaml::{entries, seq, str_at};

const TABLE: &str = include_str!("../../../translation/block-service.yaml");

/// The 99th percentile of the standard normal distribution.
const Z99: f64 = 2.326_347_874_040_841;

const KPIS: [&str; 6] = [
    "cloud.throughput_rps",
    "cloud.latency_p50_ms",
    "cloud.latency_p95_ms",
    "cloud.latency_p99_ms",
    "cloud.failure_rate",
    "cloud.saturation",
];

/// The figures of a route, `per_route`.
const ROUTE_KPIS: [&str; 4] = [
    "cloud.route_latency_p50_ms",
    "cloud.route_latency_p95_ms",
    "cloud.route_latency_p99_ms",
    "cloud.route_rate_rps",
];

/// The figures of a part a session holds, `per_session`.
pub(crate) const SESSION_KPIS: [&str; 4] = [
    "cloud.sessions_held_mean",
    "cloud.sessions_held_p95",
    "cloud.sessions_held_max",
    "cloud.sessions_refused_share",
];

fn usage(why: &str) -> String {
    format!("simulate: {why}\n{}", crate::USAGE)
}

/// `cloudspec simulate`: the answer, or the error object with exit 1; a usage error is `Err`.
/// With `--batch`: `{"results": [...]}`, one entry per path in argument order, each the line a
/// single run of that path prints; exit 1 when an entry is an error object.
pub fn cmd(args: &[String]) -> Result<ExitCode, String> {
    let (mut load, mut seed, mut detail, mut batch) = (None, None, false, false);
    let mut docs = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--load" => {
                load = Some(args.get(i + 1).ok_or(usage("--load <profile>"))?.as_str());
                i += 2;
            }
            "--seed" => {
                let v = args.get(i + 1).ok_or(usage("--seed <n>"))?;
                seed = Some(
                    v.parse::<u64>()
                        .map_err(|_| usage(&format!("--seed {v}: a whole number")))?,
                );
                i += 2;
            }
            "--json" => i += 1,
            "--detail" => {
                detail = true;
                i += 1;
            }
            "--batch" => {
                batch = true;
                i += 1;
            }
            f if f.starts_with("--") => return Err(usage(&format!("unknown flag {f}"))),
            _ => {
                docs.push(i);
                i += 1;
            }
        }
    }
    let load = load.ok_or(usage("missing --load <profile>"))?;
    let seed = seed.ok_or(usage("missing --seed <n>"))?;
    let paths: Vec<&str> = if batch {
        if docs.is_empty() {
            return Err(usage("--batch: no path"));
        }
        docs.iter().map(|d| args[*d].as_str()).collect()
    } else {
        match docs.as_slice() {
            [d] if *d + 1 == args.len() => vec![args[*d].as_str()],
            [] => return Err(usage("missing the architecture, the last argument")),
            _ => return Err(usage("one architecture, the last argument")),
        }
    };
    // Read once for every path: the profile and the block-service table.
    let profile = crate::yaml::load(Path::new(load)).map(|(p, _)| p);
    let table: Result<Value, String> =
        serde_norway::from_str(TABLE).map_err(|e| format!("translation/block-service.yaml: {e}"));
    let mut all_answered = true;
    let mut lines = Vec::with_capacity(paths.len());
    for path in paths {
        let answer = match run(path, load, &profile, &table, seed, detail) {
            Ok(a) => a,
            Err(e) => {
                all_answered = false;
                json!({ "error": e })
            }
        };
        lines.push(serde_json::to_string(&answer).map_err(|e| e.to_string())?);
    }
    if batch {
        println!("{{\"results\":[{}]}}", lines.join(","));
    } else {
        println!("{}", lines[0]);
    }
    Ok(if all_answered {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

/// The answer of one architecture under one profile and seed, or the text of its refusal.
fn run(
    arch_path: &str,
    load: &str,
    profile: &Result<Value, String>,
    table: &Result<Value, String>,
    seed: u64,
    detail: bool,
) -> Result<Json, String> {
    let profile = profile.as_ref().map_err(Clone::clone)?;
    let (doc, _) = crate::yaml::load(Path::new(arch_path))?;
    // A retired version goes on to the check, which refuses it by its rule (`format_retired`).
    if !matches!(
        str_at(&doc, &["format"]),
        Some(arch::DOCUMENT | arch::RETIRED)
    ) {
        return Err(format!(
            "the document is no {} architecture",
            arch::DOCUMENT
        ));
    }
    let report = arch::report_load(arch_path, &doc, false, Some((load, profile)));
    if let Some(e) = report.error {
        return Err(e);
    }
    if !report.valid {
        let found: Vec<String> = report
            .violations()
            .iter()
            .map(|v| format!("{} [{}]: {}", v.subject, v.rule, v.message))
            .collect();
        return Err(format!("refused by the check: {}", found.join("; ")));
    }
    let doc = crate::marked::unmark(&doc);
    let model = Model::build(table.as_ref().map_err(Clone::clone)?, &doc, profile)?;
    Ok(model.run(seed).answer(&model, detail))
}

/// A service time distribution, in milliseconds.
#[derive(Clone, Copy)]
enum Time {
    Zero,
    Fixed(f64),
    Exponential(f64),
    LogNormal { mu: f64, sigma: f64 },
}

/// The figures of one part as the model reads them.
struct Part {
    name: String,
    time: Time,
    /// `replicas x concurrency`; `None`: any number.
    servers: Option<u64>,
    error_rate: f64,
}

#[derive(Clone, Copy)]
enum OnFailure {
    Fail,
    Retry { attempts: u32, backoff_ms: f64 },
    Fallback(usize),
}

/// One link of a journey: the part it calls and what the caller does on a failure.
struct Step {
    target: usize,
    on_failure: OnFailure,
    required: bool,
}

/// How requests arrive: the rate per millisecond from a time on, in order.
enum Shape {
    Constant(f64),
    Poisson(Vec<(f64, f64)>),
}

/// One request a journey's actor sends: the links it walks, from the actor to its entry part and
/// on, and the share of the journey's arrivals that are this request.
struct Send {
    share: f64,
    steps: Vec<Step>,
    /// The session the request holds once it is answered, when its journey declares one.
    session: Option<Session>,
}

/// A session kind of request (`story:held-sessions`): once answered, the request holds one
/// session on each of `holders` (indexes of [`Model::holders`]) for a time drawn from `hold`.
#[derive(Clone)]
struct Session {
    hold: Time,
    holders: Vec<usize>,
}

/// A part a session holds: its name and the sessions it holds at once, `sessions` of the
/// profile times its replicas; `u64::MAX` for `sessions: unlimited`, a capacity no run reaches.
struct Holder {
    name: String,
    capacity: u64,
}

struct Journey {
    name: String,
    /// One per request of the profile's `requests`, in order; without them one, the journey's
    /// path with share 1.
    sends: Vec<Send>,
    shape: Shape,
    /// The parts it can call, its steps' targets and fallbacks.
    parts: Vec<usize>,
}

struct Model {
    parts: Vec<Part>,
    journeys: Vec<Journey>,
    length_ms: f64,
    warm_ms: f64,
    /// A journey of the profile lists `requests`: the answer holds `per_route`.
    routes: bool,
    /// The parts a session of the profile holds, in the order the sessions name them; not empty:
    /// the answer holds `per_session`.
    holders: Vec<Holder>,
}

/// The step of one link, with the parts it can call added to `reach`: its target, then its
/// fallback.
fn step_of(
    l: &Value,
    part_of: &mut impl FnMut(&str) -> Result<usize, String>,
    reach: &mut Vec<usize>,
) -> Result<Step, String> {
    let target = part_of(str_at(l, &["to"]).unwrap_or_default())?;
    reach.push(target);
    let policy = l.get("retry");
    let attempts = policy
        .and_then(|p| p.get("attempts"))
        .and_then(Value::as_u64)
        .unwrap_or(3) as u32;
    let backoff_ms = policy
        .and_then(|p| p.get("backoff_ms"))
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let on_failure = match str_at(l, &["on_failure"]) {
        Some("retry" | "queue") => OnFailure::Retry {
            attempts,
            backoff_ms,
        },
        Some("fallback") => {
            let f = part_of(str_at(l, &["fallback"]).unwrap_or_default())?;
            reach.push(f);
            OnFailure::Fallback(f)
        }
        _ => OnFailure::Fail,
    };
    Ok(Step {
        target,
        on_failure,
        required: str_at(l, &["criticality"]).unwrap_or("required") == "required",
    })
}

/// A time distribution of the profile or a service figure, its numbers times `scale` (1 for
/// milliseconds, 1000 for seconds), as the model's milliseconds.
fn time_of(t: &Value, scale: f64) -> Option<Time> {
    let (d, x) = *entries(Some(t)).first()?;
    Some(match d {
        "fixed" => Time::Fixed(x.as_f64()? * scale),
        "exponential" => Time::Exponential(x.as_f64()? * scale),
        "lognormal" => {
            let median = x.get("median")?.as_f64()? * scale;
            let p99 = x.get("p99")?.as_f64()? * scale;
            Time::LogNormal {
                mu: median.ln(),
                sigma: (p99.ln() - median.ln()) / Z99,
            }
        }
        _ => return None,
    })
}

/// The fields of a service figure given at one level; `None`: not given there.
#[derive(Default, Clone)]
struct Figure {
    time: Option<Time>,
    concurrency: Option<u64>,
    error_rate: Option<f64>,
}

impl Figure {
    fn read(v: Option<&Value>) -> Figure {
        let Some(v) = v else {
            return Figure::default();
        };
        Figure {
            time: v.get("time_ms").and_then(|t| time_of(t, 1.0)),
            concurrency: v.get("concurrency").and_then(Value::as_u64),
            error_rate: v.get("error_rate").and_then(Value::as_f64),
        }
    }

    /// This figure with the fields `over` gives replaced.
    fn under(self, over: Figure) -> Figure {
        Figure {
            time: over.time.or(self.time),
            concurrency: over.concurrency.or(self.concurrency),
            error_rate: over.error_rate.or(self.error_rate),
        }
    }
}

/// The default figure of a part's block and kind in the block-service table.
fn default_of<'a>(table: &'a Value, part: &Value) -> Option<&'a Value> {
    let entry = table.get("blocks")?.get(block_of(part)?)?;
    match entry.get("kinds") {
        Some(kinds) => kinds.get(str_at(part, &["kind"])?),
        None => Some(entry),
    }
}

impl Model {
    /// The model of a checked architecture and profile, with the parsed block-service table.
    fn build(table: &Value, doc: &Value, profile: &Value) -> Result<Model, String> {
        let arch_parts = entries(doc.get("parts"));
        let links = seq(doc.get("links"));
        let mut parts: Vec<Part> = Vec::new();
        let mut index: BTreeMap<String, usize> = BTreeMap::new();
        let mut part_of = |name: &str| -> Result<usize, String> {
            if let Some(i) = index.get(name) {
                return Ok(*i);
            }
            let p = arch_parts
                .iter()
                .find(|(n, _)| *n == name)
                .map(|(_, p)| *p)
                .ok_or(format!("{name} is no part"))?;
            let fig = Figure::read(default_of(table, p))
                .under(Figure::read(p.get("service")))
                .under(Figure::read(
                    profile
                        .get("parts")
                        .and_then(|x| x.get(name))
                        .and_then(|x| x.get("service")),
                ));
            parts.push(Part {
                name: name.to_owned(),
                time: fig.time.unwrap_or(Time::Zero),
                servers: fig
                    .concurrency
                    .map(|c| c.saturating_mul(arch::instances(p))),
                error_rate: fig.error_rate.unwrap_or(0.0),
            });
            index.insert(name.to_owned(), parts.len() - 1);
            Ok(parts.len() - 1)
        };
        let mut holders: Vec<Holder> = Vec::new();
        let holder_of = |name: &str, holders: &mut Vec<Holder>| -> Result<usize, String> {
            if let Some(i) = holders.iter().position(|h| h.name == name) {
                return Ok(i);
            }
            let p = arch_parts
                .iter()
                .find(|(n, _)| *n == name)
                .map(|(_, p)| *p)
                .ok_or(format!("{name} is no part"))?;
            let sessions = profile
                .get("parts")
                .and_then(|x| x.get(name))
                .and_then(|x| x.get("sessions"));
            let capacity = match sessions {
                Some(s) if s.as_str() == Some(arch::UNLIMITED) => u64::MAX,
                _ => sessions
                    .and_then(Value::as_u64)
                    .ok_or(format!("{name} has no session capacity"))?
                    .saturating_mul(arch::instances(p)),
            };
            holders.push(Holder {
                name: name.to_owned(),
                capacity,
            });
            Ok(holders.len() - 1)
        };
        let run = profile.get("run");
        let length_s = run
            .and_then(|r| r.get("length_s"))
            .and_then(Value::as_f64)
            .unwrap_or(arch::DEFAULT_LENGTH_S);
        let warm_s = run
            .and_then(|r| r.get("warm_up_s"))
            .and_then(Value::as_f64)
            .unwrap_or(arch::DEFAULT_WARM_UP_S);
        let mut journeys = Vec::new();
        for j in seq(doc.get("journeys")) {
            let name = str_at(j, &["name"]).unwrap_or_default();
            let Some(load) = profile.get("journeys").and_then(|x| x.get(name)) else {
                continue;
            };
            let link = |r: &str| {
                arch::link_named(links, r).ok_or(format!("journey {name}: {r:?} names no one link"))
            };
            let session = match load.get("session") {
                None => None,
                Some(s) => Some(Session {
                    hold: s
                        .get("hold_s")
                        .and_then(|t| time_of(t, 1000.0))
                        .ok_or(format!("journey {name}: a session of no hold time"))?,
                    holders: seq(s.get("holds"))
                        .iter()
                        .map(|h| holder_of(h.as_str().unwrap_or_default(), &mut holders))
                        .collect::<Result<_, _>>()?,
                }),
            };
            let mut reach = Vec::new();
            let mut sends = Vec::new();
            match load.get("requests") {
                None => {
                    let mut steps = Vec::new();
                    for r in seq(j.get("path")) {
                        let l = link(r.as_str().unwrap_or_default())?;
                        steps.push(step_of(l, &mut part_of, &mut reach)?);
                    }
                    sends.push(Send {
                        share: 1.0,
                        steps,
                        session: session.clone(),
                    });
                }
                Some(requests) => {
                    let actor = str_at(j, &["from"]).unwrap_or_default();
                    let list = seq(Some(requests));
                    let even = 1.0 / list.len().max(1) as f64;
                    for rq in list {
                        let entry = str_at(rq, &["entry"]).unwrap_or_default();
                        let mut steps = vec![step_of(
                            link(&format!("{actor}->{entry}"))?,
                            &mut part_of,
                            &mut reach,
                        )?];
                        for r in seq(rq.get("path")) {
                            let l = link(r.as_str().unwrap_or_default())?;
                            steps.push(step_of(l, &mut part_of, &mut reach)?);
                        }
                        let share = rq.get("share").and_then(Value::as_f64).unwrap_or(even);
                        sends.push(Send {
                            share,
                            steps,
                            session: session.clone(),
                        });
                    }
                }
            }
            reach.sort_unstable();
            reach.dedup();
            let rate = load.get("rate").and_then(Value::as_f64).unwrap_or(0.0) / 1000.0;
            let shape = match load.get("shape") {
                Some(s) if s.as_str() == Some("constant") => Shape::Constant(rate),
                Some(s) => {
                    let mut pieces = vec![(0.0, rate)];
                    for st in seq(s.get("steps")) {
                        let at = st.get("at_s").and_then(Value::as_f64).unwrap_or(0.0) * 1000.0;
                        let r = st.get("rate").and_then(Value::as_f64).unwrap_or(0.0) / 1000.0;
                        pieces.push((at, r));
                    }
                    Shape::Poisson(pieces)
                }
                None => Shape::Poisson(vec![(0.0, rate)]),
            };
            journeys.push(Journey {
                name: name.to_owned(),
                sends,
                shape,
                parts: reach,
            });
        }
        let routes = entries(profile.get("journeys"))
            .iter()
            .any(|(_, j)| j.get("requests").is_some());
        Ok(Model {
            parts,
            journeys,
            length_ms: length_s * 1000.0,
            warm_ms: warm_s * 1000.0,
            routes,
            holders,
        })
    }
}

/// SplitMix64: one stream of pseudo-random numbers per seed and purpose.
struct Rng(u64);

fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

impl Rng {
    fn new(seed: u64, stream: u64) -> Rng {
        Rng(mix(seed.wrapping_add(0x9E37_79B9_7F4A_7C15)) ^ mix(stream.wrapping_add(1)))
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        mix(self.0)
    }

    /// A number in (0, 1).
    fn open(&mut self) -> f64 {
        ((self.next() >> 11) as f64 + 0.5) / (1u64 << 53) as f64
    }

    fn exponential(&mut self, mean: f64) -> f64 {
        -mean * self.open().ln()
    }

    fn sample(&mut self, t: Time) -> f64 {
        match t {
            Time::Zero => 0.0,
            Time::Fixed(x) => x,
            Time::Exponential(mean) => self.exponential(mean),
            Time::LogNormal { mu, sigma } => {
                let (u, v) = (self.open(), self.open());
                let z = (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos();
                (mu + sigma * z).exp()
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Kind {
    Arrive(usize),
    Call(usize),
    Done(usize, usize),
    /// The end of the hold of a session of journey `j`'s send `k`: `Release(j, k)`.
    Release(usize, usize),
}

struct Event {
    t: f64,
    seq: u64,
    kind: Kind,
}

impl PartialEq for Event {
    fn eq(&self, o: &Self) -> bool {
        self.cmp(o) == Ordering::Equal
    }
}
impl Eq for Event {}
impl PartialOrd for Event {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Event {
    /// The earliest first in a max-heap; at the same time, the first scheduled.
    fn cmp(&self, o: &Self) -> Ordering {
        o.t.total_cmp(&self.t).then(o.seq.cmp(&self.seq))
    }
}

/// One request on its way along its journey.
#[derive(Clone, Copy)]
struct Request {
    journey: usize,
    /// Which of the journey's sends it is.
    send: usize,
    arrived: f64,
    step: usize,
    attempt: u32,
    on_fallback: bool,
    at_part: f64,
    started: f64,
    measured: bool,
}

#[derive(Default)]
struct PartStats {
    busy: u64,
    queue: VecDeque<usize>,
    busy_ms: f64,
    calls: u64,
    failed: u64,
    latencies: Vec<f64>,
    wait_ms: f64,
    service_ms: f64,
    /// Of each answered request that reached the part: the time from its first call of the part
    /// to its answer, the part's route.
    route: Vec<f64>,
}

#[derive(Default)]
struct JourneyStats {
    failed: u64,
    latencies: Vec<f64>,
}

/// The sessions of a part a session holds.
#[derive(Default)]
struct HolderStats {
    /// Held now.
    held: u64,
    /// The time `held` last changed.
    since: f64,
    /// Per number held, the time within the measured window the part held that many.
    time_at: Vec<f64>,
    /// The most held for any time within the window.
    max: u64,
    /// Of the requests that arrived within the window: the sessions offered to the part and
    /// those refused because it held its capacity.
    offered: u64,
    refused: u64,
}

struct Run {
    parts: Vec<PartStats>,
    journeys: Vec<JourneyStats>,
    holders: Vec<HolderStats>,
    window_ms: f64,
}

struct Sim<'a> {
    m: &'a Model,
    heap: BinaryHeap<Event>,
    seq: u64,
    requests: Vec<Request>,
    /// Per request, with routes: each part it called and the time of its first call there.
    reached: Vec<Vec<(usize, f64)>>,
    free: Vec<usize>,
    arrivals: Vec<Rng>,
    service: Vec<Rng>,
    errors: Vec<Rng>,
    /// Per journey, which send an arrival is; drawn only for a journey of several sends.
    picks: Vec<Rng>,
    /// Per journey, the hold time of a session; drawn only for a journey with a session.
    holds: Vec<Rng>,
    out: Run,
}

impl<'a> Sim<'a> {
    fn at(&mut self, t: f64, kind: Kind) {
        self.seq += 1;
        self.heap.push(Event {
            t,
            seq: self.seq,
            kind,
        });
    }

    /// The time of the arrival after one at `t` of journey `j`; `None` past the end of the run.
    fn next_arrival(&mut self, j: usize, t: f64) -> Option<f64> {
        let next = match &self.m.journeys[j].shape {
            Shape::Constant(rate) => (*rate > 0.0).then(|| t + 1.0 / rate),
            Shape::Poisson(pieces) => {
                // A Poisson stream piecewise in its rate: memoryless, so a gap that crosses the
                // start of the next piece starts again there at the new rate.
                let mut t = t;
                let mut k = pieces.iter().rposition(|(at, _)| *at <= t).unwrap_or(0);
                loop {
                    let (_, rate) = pieces[k];
                    let end = pieces.get(k + 1).map_or(f64::INFINITY, |p| p.0);
                    let cand = if rate > 0.0 {
                        t + self.arrivals[j].exponential(1.0 / rate)
                    } else {
                        f64::INFINITY
                    };
                    if cand < end {
                        break Some(cand);
                    }
                    if end.is_infinite() {
                        break None;
                    }
                    t = end;
                    k += 1;
                }
            }
        };
        next.filter(|n| *n < self.m.length_ms)
    }

    /// The send of an arrival of journey `j`, by the sends' shares.
    fn pick(&mut self, j: usize) -> usize {
        let sends = &self.m.journeys[j].sends;
        if sends.len() < 2 {
            return 0;
        }
        let u = self.picks[j].open();
        let mut sum = 0.0;
        for (k, s) in sends.iter().enumerate() {
            sum += s.share;
            if u < sum {
                return k;
            }
        }
        sends.len() - 1
    }

    fn arrive(&mut self, j: usize, t: f64) {
        let send = self.pick(j);
        let r = Request {
            journey: j,
            send,
            arrived: t,
            step: 0,
            attempt: 1,
            on_fallback: false,
            at_part: t,
            started: t,
            measured: t >= self.m.warm_ms,
        };
        let id = match self.free.pop() {
            Some(id) => {
                self.requests[id] = r;
                id
            }
            None => {
                self.requests.push(r);
                self.requests.len() - 1
            }
        };
        if self.m.routes {
            match self.reached.get_mut(id) {
                Some(v) => v.clear(),
                None => self.reached.push(Vec::new()),
            }
        }
        if self.m.journeys[j].sends[send].steps.is_empty() {
            self.finish(id, true, t);
        } else {
            self.call(id, t);
        }
        if let Some(n) = self.next_arrival(j, t) {
            self.at(n, Kind::Arrive(j));
        }
    }

    fn target(&self, id: usize) -> usize {
        let step = self.step(id);
        match (self.requests[id].on_fallback, step.on_failure) {
            (true, OnFailure::Fallback(f)) => f,
            _ => step.target,
        }
    }

    /// The step request `id` is at.
    fn step(&self, id: usize) -> &'a Step {
        let (m, r) = (self.m, &self.requests[id]);
        &m.journeys[r.journey].sends[r.send].steps[r.step]
    }

    fn call(&mut self, id: usize, t: f64) {
        let p = self.target(id);
        self.requests[id].at_part = t;
        if self.m.routes && !self.reached[id].iter().any(|(q, _)| *q == p) {
            self.reached[id].push((p, t));
        }
        let free = self.m.parts[p]
            .servers
            .is_none_or(|s| self.out.parts[p].busy < s);
        if free {
            self.start(p, id, t);
        } else {
            self.out.parts[p].queue.push_back(id);
        }
    }

    fn start(&mut self, p: usize, id: usize, t: f64) {
        self.out.parts[p].busy += 1;
        self.requests[id].started = t;
        let s = self.service[p].sample(self.m.parts[p].time);
        self.at(t + s, Kind::Done(p, id));
    }

    fn done(&mut self, p: usize, id: usize, t: f64) {
        let (lo, hi) = (self.m.warm_ms, self.m.length_ms);
        let r = self.requests[id];
        let stats = &mut self.out.parts[p];
        stats.busy -= 1;
        stats.busy_ms += (t.min(hi) - r.started.max(lo)).max(0.0);
        let failed = self.errors[p].open() < self.m.parts[p].error_rate;
        if r.measured {
            stats.calls += 1;
            stats.failed += u64::from(failed);
            stats.latencies.push(t - r.at_part);
            stats.wait_ms += r.started - r.at_part;
            stats.service_ms += t - r.started;
        }
        if let Some(next) = self.out.parts[p].queue.pop_front() {
            self.start(p, next, t);
        }
        if !failed {
            self.advance(id, t);
            return;
        }
        let step = self.step(id);
        match step.on_failure {
            OnFailure::Retry {
                attempts,
                backoff_ms,
            } if r.attempt < attempts => {
                self.requests[id].attempt += 1;
                self.at(t + backoff_ms, Kind::Call(id));
            }
            OnFailure::Fallback(_) if !r.on_fallback => {
                self.requests[id].on_fallback = true;
                self.call(id, t);
            }
            _ => {
                let required = step.required;
                self.finish(id, !required, t);
            }
        }
    }

    fn advance(&mut self, id: usize, t: f64) {
        let r = &mut self.requests[id];
        r.step += 1;
        r.attempt = 1;
        r.on_fallback = false;
        if r.step == self.m.journeys[r.journey].sends[r.send].steps.len() {
            self.finish(id, true, t);
        } else {
            self.call(id, t);
        }
    }

    fn finish(&mut self, id: usize, answered: bool, t: f64) {
        let r = self.requests[id];
        if r.measured {
            let s = &mut self.out.journeys[r.journey];
            if answered {
                s.latencies.push(t - r.arrived);
            } else {
                s.failed += 1;
            }
            if answered && self.m.routes {
                for (p, first) in &self.reached[id] {
                    self.out.parts[*p].route.push(t - first);
                }
            }
        }
        if answered {
            self.offer(r.journey, r.send, r.measured, t);
        }
        self.free.push(id);
    }

    /// An answered request of journey `j`'s send `k` at `t`: when the send is a session kind, one
    /// session on each of its holders for its hold time, or none when any of them holds its
    /// capacity (refused there).
    fn offer(&mut self, j: usize, k: usize, measured: bool, t: f64) {
        let m = self.m;
        let Some(session) = &m.journeys[j].sends[k].session else {
            return;
        };
        let mut refused = false;
        for h in &session.holders {
            let s = &mut self.out.holders[*h];
            let full = s.held >= m.holders[*h].capacity;
            refused |= full;
            if measured {
                s.offered += 1;
                s.refused += u64::from(full);
            }
        }
        if refused {
            return;
        }
        for h in &session.holders {
            self.count(*h, t);
            self.out.holders[*h].held += 1;
        }
        let hold = self.holds[j].sample(session.hold);
        self.at(t + hold, Kind::Release(j, k));
    }

    /// The end of a hold of journey `j`'s send `k` at `t`.
    fn release(&mut self, j: usize, k: usize, t: f64) {
        let m = self.m;
        if let Some(session) = &m.journeys[j].sends[k].session {
            for h in &session.holders {
                self.count(*h, t);
                self.out.holders[*h].held -= 1;
            }
        }
    }

    /// Adds the time since holder `h` last changed, within the measured window, to the number it
    /// held; `t` the time of the change.
    fn count(&mut self, h: usize, t: f64) {
        let (lo, hi) = (self.m.warm_ms, self.m.length_ms);
        let s = &mut self.out.holders[h];
        let span = t.min(hi) - s.since.max(lo);
        if span > 0.0 {
            let n = s.held as usize;
            if s.time_at.len() <= n {
                s.time_at.resize(n + 1, 0.0);
            }
            s.time_at[n] += span;
            s.max = s.max.max(s.held);
        }
        s.since = t;
    }
}

impl Model {
    fn run(&self, seed: u64) -> Run {
        let np = self.parts.len() as u64;
        let mut sim = Sim {
            m: self,
            heap: BinaryHeap::new(),
            seq: 0,
            requests: Vec::new(),
            reached: Vec::new(),
            free: Vec::new(),
            arrivals: (0..self.journeys.len() as u64)
                .map(|j| Rng::new(seed, j))
                .collect(),
            service: (0..np).map(|p| Rng::new(seed, 1 << 32 | p)).collect(),
            errors: (0..np).map(|p| Rng::new(seed, 2 << 32 | p)).collect(),
            picks: (0..self.journeys.len() as u64)
                .map(|j| Rng::new(seed, 3 << 32 | j))
                .collect(),
            holds: (0..self.journeys.len() as u64)
                .map(|j| Rng::new(seed, 4 << 32 | j))
                .collect(),
            out: Run {
                parts: (0..np).map(|_| PartStats::default()).collect(),
                journeys: self
                    .journeys
                    .iter()
                    .map(|_| JourneyStats::default())
                    .collect(),
                holders: self
                    .holders
                    .iter()
                    .map(|_| HolderStats::default())
                    .collect(),
                window_ms: self.length_ms - self.warm_ms,
            },
        };
        for j in 0..self.journeys.len() {
            let first = match self.journeys[j].shape {
                Shape::Constant(_) => Some(0.0),
                Shape::Poisson(_) => sim.next_arrival(j, 0.0),
            };
            if let Some(t) = first {
                sim.at(t, Kind::Arrive(j));
            }
        }
        while let Some(e) = sim.heap.pop() {
            match e.kind {
                Kind::Arrive(j) => sim.arrive(j, e.t),
                Kind::Call(id) => sim.call(id, e.t),
                Kind::Done(p, id) => sim.done(p, id, e.t),
                Kind::Release(j, k) => sim.release(j, k, e.t),
            }
        }
        // The time from each holder's last change to the end of the window.
        for h in 0..self.holders.len() {
            sim.count(h, self.length_ms);
        }
        sim.out
    }
}

/// The nearest-rank percentile of sorted values; 0 when there are none.
fn percentile(sorted: &[f64], q: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let rank = (q * sorted.len() as f64).ceil() as usize;
    sorted[rank.clamp(1, sorted.len()) - 1]
}

fn round(x: f64) -> Json {
    json!((x * 1e6).round() / 1e6)
}

/// The six KPIs of answered latencies, answered and failed counts and a saturation.
fn kpis(latencies: &mut [f64], failed: u64, saturation: f64, window_s: f64) -> Json {
    latencies.sort_unstable_by(f64::total_cmp);
    let answered = latencies.len() as u64;
    let all = answered + failed;
    let values = [
        answered as f64 / window_s,
        percentile(latencies, 0.50),
        percentile(latencies, 0.95),
        percentile(latencies, 0.99),
        if all == 0 {
            0.0
        } else {
            failed as f64 / all as f64
        },
        saturation,
    ];
    let m: Map<String, Json> = KPIS
        .iter()
        .zip(values)
        .map(|(k, v)| ((*k).to_owned(), round(v)))
        .collect();
    Json::Object(m)
}

impl Run {
    fn answer(mut self, m: &Model, detail: bool) -> Json {
        let window_s = self.window_ms / 1000.0;
        let saturation: Vec<f64> = m
            .parts
            .iter()
            .zip(&self.parts)
            .map(|(p, s)| match p.servers {
                Some(n) if n > 0 => s.busy_ms / (n as f64 * self.window_ms),
                _ => 0.0,
            })
            .collect();
        let mut per_part = Map::new();
        let mut details = Map::new();
        for (i, p) in m.parts.iter().enumerate() {
            // Latency counts every call, answered or failed; throughput the answered ones, the
            // failure rate the failed share of the calls.
            let s = &mut self.parts[i];
            let answered = s.calls - s.failed;
            let mut k = kpis(&mut s.latencies, 0, saturation[i], window_s);
            k["cloud.throughput_rps"] = round(answered as f64 / window_s);
            let share = if s.calls == 0 {
                0.0
            } else {
                s.failed as f64 / s.calls as f64
            };
            k["cloud.failure_rate"] = round(share);
            per_part.insert(p.name.clone(), k);
            if detail {
                let n = s.calls.max(1) as f64;
                details.insert(
                    p.name.clone(),
                    json!({
                        "calls": s.calls,
                        "mean_wait_ms": (s.wait_ms / n * 1e6).round() / 1e6,
                        "mean_service_ms": (s.service_ms / n * 1e6).round() / 1e6,
                    }),
                );
            }
        }
        let mut per_journey = Map::new();
        let mut all_latencies = Vec::new();
        let mut all_failed = 0;
        for (j, journey) in m.journeys.iter().enumerate() {
            let s = &mut self.journeys[j];
            all_latencies.extend_from_slice(&s.latencies);
            all_failed += s.failed;
            let sat = journey
                .parts
                .iter()
                .map(|p| saturation[*p])
                .fold(0.0, f64::max);
            per_journey.insert(
                journey.name.clone(),
                kpis(&mut s.latencies, s.failed, sat, window_s),
            );
        }
        let busiest = saturation.iter().copied().fold(0.0, f64::max);
        let mut answer = json!({
            "kpis": kpis(&mut all_latencies, all_failed, busiest, window_s),
            "per_part": Json::Object(per_part),
            "per_journey": Json::Object(per_journey),
        });
        if m.routes {
            answer["per_route"] = self.per_route(m, window_s);
        }
        if !m.holders.is_empty() {
            answer["per_session"] = self.per_session(m);
        }
        if detail {
            answer["detail"] = json!({ "per_part": Json::Object(details) });
        }
        answer
    }

    /// Per part a request reaches: the percentiles of the time from a request's first call of the
    /// part to its answer, and the answered requests through it per second.
    fn per_route(&mut self, m: &Model, window_s: f64) -> Json {
        let mut per_route = Map::new();
        for (i, p) in m.parts.iter().enumerate() {
            let route = &mut self.parts[i].route;
            route.sort_unstable_by(f64::total_cmp);
            let values = [
                percentile(route, 0.50),
                percentile(route, 0.95),
                percentile(route, 0.99),
                route.len() as f64 / window_s,
            ];
            let k: Map<String, Json> = ROUTE_KPIS
                .iter()
                .zip(values)
                .map(|(k, v)| ((*k).to_owned(), round(v)))
                .collect();
            per_route.insert(p.name.clone(), Json::Object(k));
        }
        Json::Object(per_route)
    }

    /// Per part a session holds: the sessions it held at once over the measured window (the
    /// time-weighted mean, the 95th percentile over time and the most) and the refused share of
    /// the sessions offered to it.
    fn per_session(&self, m: &Model) -> Json {
        let mut per_session = Map::new();
        for (h, s) in m.holders.iter().zip(&self.holders) {
            let total: f64 = s.time_at.iter().sum();
            let mean = if total > 0.0 {
                s.time_at
                    .iter()
                    .enumerate()
                    .map(|(n, t)| n as f64 * t)
                    .sum::<f64>()
                    / total
            } else {
                0.0
            };
            let mut below = 0.0;
            let p95 = s
                .time_at
                .iter()
                .position(|t| {
                    below += t;
                    below >= 0.95 * total
                })
                .unwrap_or(0);
            let refused = if s.offered == 0 {
                0.0
            } else {
                s.refused as f64 / s.offered as f64
            };
            let values = [mean, p95 as f64, s.max as f64, refused];
            let k: Map<String, Json> = SESSION_KPIS
                .iter()
                .zip(values)
                .map(|(k, v)| ((*k).to_owned(), round(v)))
                .collect();
            per_session.insert(h.name.clone(), Json::Object(k));
        }
        Json::Object(per_session)
    }
}
