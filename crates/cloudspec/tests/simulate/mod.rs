//! `cloudspec simulate --load <profile> --seed <n> <architecture>` (`story:simulate-load-model`):
//! the answer of the contract of `epic:load-model`, deterministic per seed; the known answer of an
//! M/M/c queue; more replicas of the busiest part lower the tail latency and the saturation; a
//! failed call follows the link's `on_failure`; refusals and usage errors. The run is
//! single-threaded, so the same bytes over two runs is the determinism test.

use serde_json::{Map, Value};

use super::{cloudspec, fixtures, fx, scratch};

mod batch;
mod routes;
mod sessions;

const JOURNEYS: &str = "architectures/journeys.yaml";
const PROFILE: &str = "architectures/journeys.load.yaml";

const KPIS: [&str; 6] = [
    "cloud.failure_rate",
    "cloud.latency_p50_ms",
    "cloud.latency_p95_ms",
    "cloud.latency_p99_ms",
    "cloud.saturation",
    "cloud.throughput_rps",
];

/// `cloudspec simulate` with the arguments: exit code, stdout, stderr.
fn simulate(args: &[&str]) -> (Option<i32>, String, String) {
    let mut all = vec!["simulate"];
    all.extend_from_slice(args);
    let out = cloudspec(&all);
    (
        out.status.code(),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

/// The answer of a run that must succeed.
fn answer(profile: &str, seed: &str, arch: &str) -> Value {
    let (code, out, err) = simulate(&["--load", profile, "--seed", seed, arch]);
    assert_eq!(code, Some(0), "{out}{err}");
    serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out}"))
}

fn num(v: &Value, k: &str) -> f64 {
    v[k].as_f64().unwrap_or_else(|| panic!("{k} in {v}"))
}

fn keys(v: &Value) -> Vec<&str> {
    v.as_object().unwrap().keys().map(String::as_str).collect()
}

#[test]
fn the_answer_holds_the_six_kpis_overall_per_part_and_per_journey_and_no_path() {
    let (code, out, _) = simulate(&["--load", &fx(PROFILE), "--seed", "1", &fx(JOURNEYS)]);
    assert_eq!(code, Some(0), "{out}");
    assert_eq!(out.lines().count(), 1, "one line: {out}");
    assert!(
        !out.contains(".yaml") && !out.contains("architectures"),
        "no path in the answer: {out}"
    );
    let a: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(keys(&a), ["kpis", "per_journey", "per_part"]);
    assert_eq!(keys(&a["kpis"]), KPIS);
    assert_eq!(keys(&a["per_journey"]), ["browse", "checkout"]);
    let parts = keys(&a["per_part"]);
    for p in [
        "gateway", "search", "reviews", "cart", "orders", "payments", "ledger",
    ] {
        assert!(parts.contains(&p), "{p} in {parts:?}");
    }
    assert!(!parts.contains(&"customer"), "an actor is no queue");
    for scope in a["per_journey"]
        .as_object()
        .unwrap()
        .values()
        .chain(a["per_part"].as_object().unwrap().values())
    {
        assert_eq!(keys(scope), KPIS);
    }
    let k = &a["kpis"];
    let tp = num(k, "cloud.throughput_rps");
    assert!(
        tp > 40.0 && tp < 48.0,
        "browse 40 and checkout 2 to 8 per second: {tp}"
    );
    assert!(num(k, "cloud.latency_p50_ms") <= num(k, "cloud.latency_p95_ms"));
    assert!(num(k, "cloud.latency_p95_ms") <= num(k, "cloud.latency_p99_ms"));
    let sat = num(k, "cloud.saturation");
    let busiest = a["per_part"]
        .as_object()
        .unwrap()
        .values()
        .map(|p| num(p, "cloud.saturation"))
        .fold(0.0, f64::max);
    assert_eq!(sat, busiest, "the saturation is the busiest part's");
}

#[test]
fn the_same_seed_gives_the_same_bytes_and_another_seed_figures_within_tolerance() {
    let run = |seed: &str| simulate(&["--load", &fx(PROFILE), "--seed", seed, &fx(JOURNEYS)]).1;
    let (a, b, c) = (run("7"), run("7"), run("8"));
    assert_eq!(
        a, b,
        "the same architecture, profile and seed give the same bytes"
    );
    assert_ne!(a, c, "another seed draws other figures");
    let (a, c): (Value, Value) = (
        serde_json::from_str(&a).unwrap(),
        serde_json::from_str(&c).unwrap(),
    );
    // The stated tolerance (docs/layers.md § Simulate): 10 % for throughput and the 50th and
    // 95th percentile, 15 % for the 99th, 0.02 for a share.
    for k in KPIS {
        let (x, y) = (num(&a["kpis"], k), num(&c["kpis"], k));
        if k.ends_with("_rate") || k.ends_with("saturation") {
            assert!((x - y).abs() <= 0.02, "{k}: {x} and {y}");
        } else {
            let share = if k.contains("p99") { 0.15 } else { 0.1 };
            assert!((x - y).abs() <= share * x.max(y), "{k}: {x} and {y}");
        }
    }
}

/// The Erlang C mean wait of an M/M/c queue, in the unit of `1 / mu`.
fn erlang_c_wait(lambda: f64, mu: f64, c: u32) -> f64 {
    let a = lambda / mu;
    let rho = a / f64::from(c);
    let mut term = 1.0;
    let mut sum = 0.0;
    for k in 0..c {
        if k > 0 {
            term *= a / f64::from(k);
        }
        sum += term;
    }
    let last = term * a / f64::from(c) / (1.0 - rho);
    let wait_probability = last / (sum + last);
    wait_probability / (f64::from(c) * mu - lambda)
}

#[test]
fn an_mmc_queue_waits_the_closed_form_mean_within_5_percent() {
    let (code, out, err) = simulate(&[
        "--load",
        &fx("simulate/mmc.load.yaml"),
        "--seed",
        "1",
        "--detail",
        &fx("simulate/mmc.yaml"),
    ]);
    assert_eq!(code, Some(0), "{out}{err}");
    let a: Value = serde_json::from_str(&out).unwrap();
    let d = &a["detail"]["per_part"]["server"];
    // Poisson arrivals of 1500 per second (1.5 per ms), exponential service of mean 2 ms (0.5
    // per ms), 4 servers.
    let want = erlang_c_wait(1.5, 0.5, 4);
    let got = num(d, "mean_wait_ms");
    assert!(
        (got - want).abs() <= 0.05 * want,
        "mean wait {got} ms, closed form {want} ms"
    );
    let service = num(d, "mean_service_ms");
    assert!(
        (service - 2.0).abs() <= 0.02 * 2.0,
        "mean service {service} ms"
    );
    let sat = num(&a["per_part"]["server"], "cloud.saturation");
    assert!((sat - 0.75).abs() <= 0.01, "utilisation {sat}");
}

#[test]
fn doubling_the_replicas_of_the_busiest_part_lowers_p95_and_saturation() {
    let before = answer(&fx(PROFILE), "3", &fx(JOURNEYS));
    let (busiest, _) = before["per_part"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(p, v)| (p.clone(), num(v, "cloud.saturation")))
        .fold((String::new(), -1.0), |m, x| if x.1 > m.1 { x } else { m });
    let mut doc: serde_norway::Value =
        serde_norway::from_str(&std::fs::read_to_string(fx(JOURNEYS)).unwrap()).unwrap();
    let part = &mut doc["parts"][busiest.as_str()];
    // A value a search may change (`{value, vary}`) counts by its `value`.
    let at = &part["replicas"];
    let replicas = at
        .as_u64()
        .or_else(|| at.get("value").and_then(serde_norway::Value::as_u64))
        .unwrap_or(1);
    part["replicas"] = serde_norway::Value::from(replicas * 2);
    let path = scratch("simulate-doubled").join("journeys.yaml");
    std::fs::write(&path, serde_norway::to_string(&doc).unwrap()).unwrap();
    let after = answer(&fx(PROFILE), "3", path.to_str().unwrap());
    for k in ["cloud.latency_p95_ms", "cloud.saturation"] {
        let (b, a) = (num(&before["kpis"], k), num(&after["kpis"], k));
        assert!(
            a < b,
            "{busiest} doubled to {}: {k} {b} -> {a}",
            replicas * 2
        );
    }
}

#[test]
fn a_failed_call_follows_on_failure() {
    let a = answer(
        &fx("simulate/failures.load.yaml"),
        "1",
        &fx("simulate/failures.yaml"),
    );
    // Each part behind the front fails half its calls.
    for (journey, want) in [
        ("fail", 0.5),
        ("retry", 0.125),
        ("fallback", 0.0),
        ("optional", 0.0),
    ] {
        let got = num(&a["per_journey"][journey], "cloud.failure_rate");
        assert!(
            (got - want).abs() <= 0.02,
            "{journey}: failure rate {got}, want {want}"
        );
    }
    // The fallback is called for the failed half of the calls of its journey.
    let spare = num(&a["per_part"]["spare"], "cloud.throughput_rps");
    assert!(
        (spare - 25.0).abs() <= 2.0,
        "spare serves {spare} per second"
    );
    let retried = num(&a["per_part"]["b-retry"], "cloud.failure_rate");
    assert!(
        (retried - 0.5).abs() <= 0.02,
        "each attempt fails half: {retried}"
    );
    // A retry waits its backoff: the retry journey is slower than the one that fails at once.
    let p99 = |j: &str| num(&a["per_journey"][j], "cloud.latency_p99_ms");
    assert!(
        p99("retry") > p99("fail"),
        "{} {}",
        p99("retry"),
        p99("fail")
    );
}

#[test]
fn the_mid_size_architecture_simulates_at_the_default_run_length() {
    let arch: serde_norway::Value = serde_norway::from_str(
        &std::fs::read_to_string(fixtures().join("simulate/mid-size.yaml")).unwrap(),
    )
    .unwrap();
    assert_eq!(arch["parts"].as_mapping().unwrap().len(), 30);
    assert_eq!(arch["journeys"].as_sequence().unwrap().len(), 3);
    let a = answer(
        &fx("simulate/mid-size.load.yaml"),
        "1",
        &fx("simulate/mid-size.yaml"),
    );
    assert_eq!(keys(&a["per_journey"]), ["account", "browse", "checkout"]);
    assert_eq!(
        a["per_part"].as_object().unwrap().len(),
        28,
        "every part but the scope and the actor"
    );
}

/// The answer of a refusal: the error object alone, exit 1.
fn refused(args: &[&str]) -> String {
    let (code, out, err) = simulate(args);
    assert_eq!(code, Some(1), "{args:?}: {out}{err}");
    let v: Value = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out}"));
    let m: &Map<String, Value> = v.as_object().unwrap();
    assert_eq!(m.keys().collect::<Vec<_>>(), ["error"], "{v}");
    m["error"].as_str().unwrap().to_owned()
}

#[test]
fn a_refused_architecture_or_profile_answers_the_error_object() {
    let broken = scratch("simulate-broken").join("journeys.yaml");
    let text = std::fs::read_to_string(fx(JOURNEYS)).unwrap();
    std::fs::write(
        &broken,
        text.replacen("protocol: http}", "protocol: carrier-pigeon}", 1),
    )
    .unwrap();
    let e = refused(&[
        "--load",
        &fx(PROFILE),
        "--seed",
        "1",
        broken.to_str().unwrap(),
    ]);
    assert!(e.contains("unknown_protocol"), "{e}");
    let e = refused(&[
        "--load",
        &fx("architectures/broken/load_unknown_journey.load.yaml"),
        "--seed",
        "1",
        &fx(JOURNEYS),
    ]);
    assert!(e.contains("load_unknown_journey"), "{e}");
    let missing = scratch("simulate-missing").join("absent.load.yaml");
    refused(&[
        "--load",
        missing.to_str().unwrap(),
        "--seed",
        "1",
        &fx(JOURNEYS),
    ]);
    let e = refused(&[
        "--load",
        &fx(PROFILE),
        "--seed",
        "1",
        &fx("architectures/minimal.yaml"),
    ]);
    assert!(
        e.contains("load_unknown_journey"),
        "an architecture without journeys: {e}"
    );
}

#[test]
fn a_usage_error_exits_2_without_an_answer() {
    let (p, a) = (fx(PROFILE), fx(JOURNEYS));
    for args in [
        vec!["--seed", "1", a.as_str()],
        vec!["--load", p.as_str(), a.as_str()],
        vec!["--load", p.as_str(), "--seed", "x", a.as_str()],
        vec!["--load", p.as_str(), "--seed", "1"],
        vec!["--load", p.as_str(), "--seed", "1", "--fast", a.as_str()],
        vec!["--load", p.as_str(), "--seed", "1", a.as_str(), a.as_str()],
    ] {
        let (code, out, err) = simulate(&args);
        assert_eq!(code, Some(2), "{args:?}: {out}{err}");
        assert!(out.is_empty(), "{args:?}: no answer: {out}");
    }
    let (code, out, _) = simulate(&["--load", &p, "--seed", "1", "--json", &a]);
    assert_eq!(code, Some(0), "--json is the default form: {out}");
}
