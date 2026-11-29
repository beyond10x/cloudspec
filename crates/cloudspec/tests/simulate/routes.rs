//! Per-route figures and requests of a journey (`story:journey-requests-and-route-latency`,
//! `docs/layers.md` § Simulate): a journey of the profile may list the requests its actor sends,
//! each with its entry part and its share of the journey's arrivals; `per_route` answers, per
//! part, the latency of that part plus everything behind it and the rate of the requests through
//! it, as an edge in front of the part measures them. An answer of a profile without `requests`
//! is byte for byte the answer before per-route figures existed (`fixtures/simulate/golden/`).

use serde_json::Value;

use super::{answer, keys, num, simulate, JOURNEYS, PROFILE};
use crate::{fixtures, fx, scratch};

const ROUTES: &str = "simulate/routes.yaml";
const ROUTES_LOAD: &str = "simulate/routes.load.yaml";

/// The four figures of a route.
const ROUTE_KPIS: [&str; 4] = [
    "cloud.route_latency_p50_ms",
    "cloud.route_latency_p95_ms",
    "cloud.route_latency_p99_ms",
    "cloud.route_rate_rps",
];

fn within(got: f64, want: f64, share: f64, what: &str) {
    assert!(
        (got - want).abs() <= share * want,
        "{what}: {got}, want {want} within {} %",
        share * 100.0
    );
}

#[test]
fn per_route_answers_each_part_a_request_reaches_beside_per_part_and_per_journey() {
    let a = answer(&fx(ROUTES_LOAD), "1", &fx(ROUTES));
    assert_eq!(keys(&a), ["kpis", "per_journey", "per_part", "per_route"]);
    assert_eq!(keys(&a["per_route"]), ["api", "backend", "web-app"]);
    assert_eq!(
        keys(&a["per_route"]),
        keys(&a["per_part"]),
        "a route per part a request reaches; an actor is no route"
    );
    for r in a["per_route"].as_object().unwrap().values() {
        assert_eq!(keys(r), ROUTE_KPIS);
    }
    assert_eq!(keys(&a["per_journey"]), ["visit"]);
}

#[test]
fn two_requests_that_share_a_route_give_it_the_sum_of_their_rates_not_twice_the_journeys() {
    let a = answer(&fx(ROUTES_LOAD), "1", &fx(ROUTES));
    let rate = |p: &str| num(&a["per_route"][p], "cloud.route_rate_rps");
    let journey = num(&a["per_journey"]["visit"], "cloud.throughput_rps");
    // 20 requests per second, a quarter page loads at web-app, three quarters API calls at api;
    // a Poisson count over the 270 s window is within 2 % of its mean, at 5 % here.
    within(journey, 20.0, 0.05, "visit");
    within(rate("web-app"), 5.0, 0.05, "the web-app route");
    within(rate("api"), 15.0, 0.05, "the api route");
    within(
        rate("backend"),
        rate("web-app") + rate("api"),
        1e-9,
        "the backend route, the sum of both requests' rates",
    );
    within(
        rate("backend"),
        journey,
        1e-9,
        "the backend route, the journey's rate once",
    );
    assert!(
        rate("backend") < 1.5 * journey,
        "not twice the journey's rate: {} against {journey}",
        rate("backend")
    );
    let served = num(&a["per_part"]["backend"], "cloud.throughput_rps");
    within(
        served,
        rate("backend"),
        1e-9,
        "backend serves each request once",
    );
}

#[test]
fn a_chain_of_two_parts_gives_a_route_latency_of_the_sum_of_their_times() {
    let a = answer(&fx(ROUTES_LOAD), "1", &fx(ROUTES));
    // Fixed times, servers to spare: no request waits. The stated tolerance: 1 %.
    for (route, want) in [
        ("web-app", 5.0 + 10.0),
        ("api", 3.0 + 10.0),
        ("backend", 10.0),
    ] {
        for k in &ROUTE_KPIS[..3] {
            within(
                num(&a["per_route"][route], k),
                want,
                0.01,
                &format!("{route} {k}"),
            );
        }
    }
    // The part's own time stays the part's figure.
    within(
        num(&a["per_part"]["web-app"], "cloud.latency_p50_ms"),
        5.0,
        0.01,
        "web-app's own time",
    );
}

#[test]
fn requests_without_shares_split_the_journeys_rate_evenly() {
    let text = std::fs::read_to_string(fx(ROUTES_LOAD)).unwrap();
    let even = text
        .replacen(", share: 0.25", "", 1)
        .replacen(", share: 0.75", "", 1);
    assert_ne!(even, text);
    let path = scratch("routes-even").join("routes.load.yaml");
    std::fs::write(&path, even).unwrap();
    let a = answer(path.to_str().unwrap(), "1", &fx(ROUTES));
    for p in ["web-app", "api"] {
        within(
            num(&a["per_route"][p], "cloud.route_rate_rps"),
            10.0,
            0.06,
            &format!("the {p} route"),
        );
    }
}

#[test]
fn a_journey_without_requests_is_one_route_along_its_path_in_a_run_with_routes() {
    // The profile gets a second journey of the architecture, `browse`, the path user -> api ->
    // backend, without requests, at 10 per second: its requests enter at api.
    let arch = std::fs::read_to_string(fx(ROUTES)).unwrap().replacen(
        "journeys:\n",
        "journeys:\n- {name: browse, from: user, path: [user->api, api->backend]}\n",
        1,
    );
    let load = std::fs::read_to_string(fx(ROUTES_LOAD)).unwrap().replacen(
        "journeys:\n",
        "journeys:\n  browse: {rate: 10, shape: poisson}\n",
        1,
    );
    let dir = scratch("routes-browse");
    std::fs::write(dir.join("routes.yaml"), arch).unwrap();
    std::fs::write(dir.join("routes.load.yaml"), load).unwrap();
    let a = answer(
        dir.join("routes.load.yaml").to_str().unwrap(),
        "1",
        dir.join("routes.yaml").to_str().unwrap(),
    );
    let rate = |p: &str| num(&a["per_route"][p], "cloud.route_rate_rps");
    within(
        rate("api"),
        25.0,
        0.05,
        "api: 15 from visit and 10 from browse",
    );
    within(rate("backend"), 30.0, 0.05, "backend: both journeys once");
    within(
        num(&a["per_route"]["api"], "cloud.route_latency_p99_ms"),
        13.0,
        0.01,
        "api and backend",
    );
}

#[test]
fn a_request_that_calls_a_part_again_counts_once_on_its_route() {
    // failures.yaml with its retry journey as one request: b-retry fails half its calls and is
    // called up to three times, 5 ms apart; 50 requests per second, an eighth of them failed.
    let load = std::fs::read_to_string(fx("simulate/failures.load.yaml"))
        .unwrap()
        .replacen(
            "retry: {rate: 50, shape: poisson}",
            "retry: {rate: 50, shape: poisson, requests: [{entry: front, path: [front->b-retry]}]}",
            1,
        );
    let path = scratch("routes-retry").join("failures.load.yaml");
    std::fs::write(&path, load).unwrap();
    let a = answer(path.to_str().unwrap(), "1", &fx("simulate/failures.yaml"));
    let answered = |j: &str| num(&a["per_journey"][j], "cloud.throughput_rps");
    let rate = |p: &str| num(&a["per_route"][p], "cloud.route_rate_rps");
    within(
        answered("retry"),
        50.0 * 7.0 / 8.0,
        0.05,
        "the retry journey",
    );
    within(
        rate("b-retry"),
        answered("retry"),
        1e-9,
        "the b-retry route, each answered request once",
    );
    // The journeys without requests are one route each, along their path through front.
    let all: f64 = ["fail", "retry", "fallback", "optional"]
        .iter()
        .map(|j| answered(j))
        .sum();
    within(
        rate("front"),
        all,
        1e-6,
        "the front route, every journey once",
    );
    // A request answered at its second or third call waited a backoff of 5 ms on the route.
    assert!(
        num(&a["per_route"]["b-retry"], "cloud.route_latency_p99_ms")
            > num(&a["per_part"]["b-retry"], "cloud.latency_p99_ms") + 5.0,
        "{}",
        a["per_route"]["b-retry"]
    );
}

#[test]
fn the_answers_of_profiles_without_requests_are_the_bytes_before_routes() {
    // Written by `task fixtures` (`fixtures/simulate/golden/`), first by the binary before the
    // per-route figures existed: a profile without `requests` answers the same bytes.
    for (golden, load, arch, detail) in [
        ("journeys", PROFILE, JOURNEYS, false),
        ("mmc", "simulate/mmc.load.yaml", "simulate/mmc.yaml", true),
        (
            "failures",
            "simulate/failures.load.yaml",
            "simulate/failures.yaml",
            false,
        ),
        (
            "mid-size",
            "simulate/mid-size.load.yaml",
            "simulate/mid-size.yaml",
            false,
        ),
    ] {
        let (l, a) = (fx(load), fx(arch));
        let mut args = vec!["--load", l.as_str(), "--seed", "1"];
        if detail {
            args.push("--detail");
        }
        args.push(a.as_str());
        let (code, out, err) = simulate(&args);
        assert_eq!(code, Some(0), "{golden}: {out}{err}");
        let want =
            std::fs::read_to_string(fixtures().join(format!("simulate/golden/{golden}.json")))
                .unwrap();
        assert_eq!(out, want, "{golden}: the answer changed");
        let v: Value = serde_json::from_str(&out).unwrap();
        assert!(v.get("per_route").is_none(), "{golden}: no per_route");
        assert!(v.get("per_session").is_none(), "{golden}: no per_session");
    }
}
