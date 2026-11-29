//! Held sessions (`story:held-sessions`, `docs/layers.md` § Simulate): a journey of the profile
//! may be a session kind of request, `session: {hold_s, holds}`; each of its arrivals, once
//! answered, holds one session on each part of `holds` for its hold time, and a part holds at
//! most `parts.<part>.sessions` per instance at once. `per_session` answers, per held part, the
//! sessions held at once (time-weighted mean, 95th percentile, maximum) and the refused share.
//! The known answers: with capacity to spare the mean held is λ·h (an M/G/∞ system, Poisson in
//! the number held); with capacity c the refused share is Erlang B of λ·h and c.

use serde_json::Value;

use super::{answer, keys, num, simulate};
use crate::{fx, scratch};

const SESSIONS: &str = "simulate/sessions.yaml";
const SESSIONS_LOAD: &str = "simulate/sessions.load.yaml";

/// The figures of a held part, in key order.
const SESSION_KPIS: [&str; 4] = [
    "cloud.sessions_held_max",
    "cloud.sessions_held_mean",
    "cloud.sessions_held_p95",
    "cloud.sessions_refused_share",
];

/// The fixture's calls per second and mean hold in seconds: λ·h = 20 sessions offered at once.
const LAMBDA: f64 = 20.0;
const HOLD_S: f64 = 1.0;

/// The stated tolerances (`docs/layers/evaluation.md` § Simulate): the mean held within 3 % of
/// its closed form, the refused share within 0.015 of Erlang B, the 95th percentile within one
/// session of the Poisson quantile.
const MEAN_SHARE: f64 = 0.03;
const REFUSED_ABS: f64 = 0.015;

/// Erlang B: the share of Poisson arrivals of `a` erlangs offered to `c` servers without a queue
/// that find every server busy.
fn erlang_b(a: f64, c: u32) -> f64 {
    let mut b = 1.0;
    for k in 1..=c {
        b = a * b / (f64::from(k) + a * b);
    }
    b
}

/// The smallest n with P(N <= n) >= q for N Poisson of mean `a`.
fn poisson_quantile(a: f64, q: f64) -> f64 {
    let (mut p, mut sum, mut n) = ((-a).exp(), 0.0, 0.0);
    loop {
        sum += p;
        if sum >= q {
            return n;
        }
        n += 1.0;
        p *= a / n;
    }
}

/// The fixture's profile with replacements made in order, written under the test's scratch
/// directory.
fn profile(case: &str, pairs: &[(&str, &str)]) -> String {
    let mut text = std::fs::read_to_string(fx(SESSIONS_LOAD)).unwrap();
    for (from, to) in pairs {
        assert!(text.contains(from), "{SESSIONS_LOAD}: {from}");
        text = text.replacen(from, to, 1);
    }
    let path = scratch(case).join("sessions.load.yaml");
    std::fs::write(&path, text).unwrap();
    path.to_string_lossy().into_owned()
}

fn held(a: &Value, part: &str) -> (f64, f64, f64, f64) {
    let s = &a["per_session"][part];
    (
        num(s, "cloud.sessions_held_mean"),
        num(s, "cloud.sessions_held_p95"),
        num(s, "cloud.sessions_held_max"),
        num(s, "cloud.sessions_refused_share"),
    )
}

#[test]
fn per_session_answers_each_held_part_beside_per_part_and_per_journey() {
    let a = answer(&fx(SESSIONS_LOAD), "1", &fx(SESSIONS));
    assert_eq!(keys(&a), ["kpis", "per_journey", "per_part", "per_session"]);
    assert_eq!(
        keys(&a["per_session"]),
        ["media"],
        "the parts a session holds"
    );
    assert_eq!(keys(&a["per_session"]["media"]), SESSION_KPIS);
    assert_eq!(keys(&a["per_part"]), ["media", "signalling"]);
    assert_eq!(keys(&a["per_journey"]), ["call"]);
}

#[test]
fn with_capacity_to_spare_the_mean_held_is_rate_times_hold() {
    // 100000 sessions at media, against 20 offered: Erlang B of it is below 1e-300, so nothing
    // is refused and the number held is Poisson of mean λ·h.
    let p = profile(
        "sessions-unbounded",
        &[("sessions: 20", "sessions: 100000")],
    );
    let a = answer(&p, "1", &fx(SESSIONS));
    let (mean, p95, max, refused) = held(&a, "media");
    let want = LAMBDA * HOLD_S;
    assert!(
        (mean - want).abs() <= MEAN_SHARE * want,
        "mean held {mean}, λ·h {want}"
    );
    assert_eq!(refused, 0.0, "nothing refused");
    let q = poisson_quantile(want, 0.95);
    assert!((p95 - q).abs() <= 1.0, "p95 held {p95}, Poisson {q}");
    assert!(max > q && max < 100000.0, "max held {max}");
}

#[test]
fn an_unlimited_part_holds_rate_times_hold_and_refuses_none() {
    let p = profile(
        "sessions-unlimited",
        &[("sessions: 20", "sessions: unlimited")],
    );
    let a = answer(&p, "1", &fx(SESSIONS));
    assert_eq!(keys(&a["per_session"]), ["media"]);
    assert_eq!(keys(&a["per_session"]["media"]), SESSION_KPIS);
    let (mean, p95, max, refused) = held(&a, "media");
    let want = LAMBDA * HOLD_S;
    assert!(
        (mean - want).abs() <= MEAN_SHARE * want,
        "mean held {mean}, λ·h {want}"
    );
    assert_eq!(refused, 0.0, "an unlimited part refuses no session");
    let q = poisson_quantile(want, 0.95);
    assert!((p95 - q).abs() <= 1.0, "p95 held {p95}, Poisson {q}");
    assert!(max > q, "max held {max}");
    // Nothing is refused at a capacity no run reaches either: the same draws, the same bytes.
    let big = profile(
        "sessions-unlimited-big",
        &[("sessions: 20", "sessions: 100000")],
    );
    assert_eq!(a, answer(&big, "1", &fx(SESSIONS)));
    let page =
        std::fs::read_to_string(crate::fixtures().join("../docs/layers/evaluation.md")).unwrap();
    assert!(
        page.contains("`sessions: unlimited`"),
        "docs/layers/evaluation.md states the unlimited capacity"
    );
}

#[test]
fn the_answer_of_a_profile_with_a_session_capacity_keeps_its_bytes() {
    // `fixtures/simulate/golden/sessions.json`, written first by the binary before a part could
    // hold sessions without a limit, then by `task fixtures`.
    let (code, out, err) = simulate(&["--load", &fx(SESSIONS_LOAD), "--seed", "1", &fx(SESSIONS)]);
    assert_eq!(code, Some(0), "{out}{err}");
    let want =
        std::fs::read_to_string(crate::fixtures().join("simulate/golden/sessions.json")).unwrap();
    assert_eq!(out, want, "sessions: the answer changed");
}

#[test]
fn with_capacity_c_the_refused_share_is_erlang_b() {
    let a = answer(&fx(SESSIONS_LOAD), "1", &fx(SESSIONS));
    let (mean, p95, max, refused) = held(&a, "media");
    let b = erlang_b(LAMBDA * HOLD_S, 20);
    assert!((b - 0.158_9).abs() < 1e-4, "Erlang B(20, 20) = {b}");
    assert!(
        (refused - b).abs() <= REFUSED_ABS,
        "refused share {refused}, Erlang B {b}"
    );
    assert_eq!(max, 20.0, "media holds at most its capacity");
    assert!(p95 <= 20.0, "p95 held {p95}");
    // What media carries: the offered sessions less the refused ones.
    let carried = LAMBDA * HOLD_S * (1.0 - b);
    assert!(
        (mean - carried).abs() <= MEAN_SHARE * carried,
        "mean held {mean}, λ·h·(1 - B) {carried}"
    );
}

#[test]
fn the_capacity_of_a_part_is_its_sessions_per_instance_times_its_replicas() {
    let arch = std::fs::read_to_string(fx(SESSIONS)).unwrap();
    assert_eq!(arch.matches("replicas: 1").count(), 1, "media alone");
    let dir = scratch("sessions-replicas");
    std::fs::write(
        dir.join("sessions.yaml"),
        arch.replacen("replicas: 1", "replicas: 2", 1),
    )
    .unwrap();
    let p = profile(
        "sessions-replicas-load",
        &[("sessions: 20", "sessions: 10")],
    );
    let a = answer(&p, "1", dir.join("sessions.yaml").to_str().unwrap());
    let (_, _, max, refused) = held(&a, "media");
    assert_eq!(max, 20.0, "two instances of 10");
    let b = erlang_b(LAMBDA * HOLD_S, 20);
    assert!((refused - b).abs() <= REFUSED_ABS, "{refused} against {b}");
}

#[test]
fn a_session_leaves_the_other_figures_of_the_answer_as_they_were() {
    let with = answer(&fx(SESSIONS_LOAD), "1", &fx(SESSIONS));
    let p = profile(
        "sessions-none",
        &[(
            "\n    session: {hold_s: {exponential: 1}, holds: [media]}",
            "",
        )],
    );
    let without = answer(&p, "1", &fx(SESSIONS));
    assert!(without.get("per_session").is_none(), "{without}");
    for k in ["kpis", "per_part", "per_journey"] {
        assert_eq!(with[k], without[k], "{k}");
    }
}

#[test]
fn the_answer_of_a_profile_with_requests_and_without_sessions_is_the_bytes_before_sessions() {
    // `fixtures/simulate/golden/routes.json`, written first by the binary before held sessions
    // existed, then by `task fixtures`; the answers without `requests` are compared by
    // `routes::the_answers_of_profiles_without_requests_are_the_bytes_before_routes`.
    let (l, a) = (fx("simulate/routes.load.yaml"), fx("simulate/routes.yaml"));
    let (code, out, err) = simulate(&["--load", &l, "--seed", "1", &a]);
    assert_eq!(code, Some(0), "{out}{err}");
    let want =
        std::fs::read_to_string(crate::fixtures().join("simulate/golden/routes.json")).unwrap();
    assert_eq!(out, want, "routes: the answer changed");
    let v: Value = serde_json::from_str(&out).unwrap();
    assert!(v.get("per_session").is_none(), "no per_session");
}

#[test]
fn the_same_seed_gives_the_same_bytes_with_sessions() {
    let run =
        |seed: &str| simulate(&["--load", &fx(SESSIONS_LOAD), "--seed", seed, &fx(SESSIONS)]).1;
    let (a, b, c) = (run("5"), run("5"), run("6"));
    assert_eq!(a, b);
    assert_ne!(a, c, "another seed draws other hold times");
}
