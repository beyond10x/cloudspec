//! `story:coverage-not-expressed`: an object the source holds and cloudspec does not express yet
//! is listed as `not_expressed` (with its `reason`, and a `gap` id when one is known), counted
//! apart, and never fails a step: the translation writes the rest, `generate kubernetes` goes on,
//! and `check kubernetes` reads such an entry as left out, never as a refusal
//! (`docs/layers.md` § Layout). `translate agenticspec` lists so a unit's `claims.accelerators`
//! on a workload of a kind that holds no devices (an agent, a frontend), its reason naming the kind.

use serde_json::{json, Value};

use super::{beside, cloudspec, coverage, fx, ok, scratch, translate_variant, variant_of, REFS};

const AGENT: &str = "agenticspec/agent/agent.bundle.yaml";
const WEB: &str = "agenticspec/web-bundle/web-bundle.bundle.yaml";

/// The agent bundle with one accelerator claimed by its agent unit `assistant`.
fn agent_with_accelerator(name: &str) -> String {
    variant_of(
        AGENT,
        name,
        "claims: {accelerators: 0, cpu_millis: 500",
        "claims: {accelerators: 1, cpu_millis: 500",
    )
}

#[test]
fn a_translation_leaves_out_what_it_does_not_express_and_writes_the_rest() {
    let web = variant_of(
        WEB,
        "accelerator-frontend",
        "claims: {accelerators: 0, cpu_millis: 100",
        "claims: {accelerators: 1, cpu_millis: 100",
    );
    for (bundle, unit, kind) in [
        (
            agent_with_accelerator("accelerator-agent"),
            "assistant",
            "agent",
        ),
        (web, "web", "frontend"),
    ] {
        let object = format!("units.{unit}.claims.accelerators");
        let (code, cov, arch) = translate_variant(&bundle);
        assert_eq!(code, Some(0), "{kind}: {cov:#}");
        let step = &cov["steps"][0];
        assert_eq!(step["status"], "mapped_with_loss", "a loss, not a refusal");
        assert_eq!(step["counts"]["refused"], 0, "{:#}", step["counts"]);
        assert_eq!(step["counts"]["not_expressed"], 1, "{:#}", step["counts"]);
        let e: Vec<&Value> = step["entries"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["object"] == object.as_str())
            .collect();
        assert_eq!(e.len(), 1, "{cov:#}");
        assert_eq!(e[0]["status"], "not_expressed", "{:#}", e[0]);
        assert!(
            e[0]["reason"]
                .as_str()
                .is_some_and(|r| r.contains(&format!("kind {kind}"))),
            "a reason naming the part kind {kind}: {:#}",
            e[0]
        );
        assert!(e[0].get("rule").is_none(), "no rule: {:#}", e[0]);
        let arch = arch.expect("the architecture is written");
        assert!(
            !arch.contains("accelerator") && !arch.contains("devices"),
            "the claim is left out: {arch}"
        );
        let entries = step["entries"].as_array().unwrap().len();
        let counted: u64 = ["mapped", "mapped_with_loss", "refused", "not_expressed"]
            .iter()
            .map(|k| step["counts"][k].as_u64().unwrap_or(0))
            .sum();
        assert_eq!(counted as usize, entries, "every entry counted once");
    }
}

#[test]
fn generate_kubernetes_goes_on_and_check_kubernetes_reads_it_as_left_out() {
    let bundle = agent_with_accelerator("accelerator-generate");
    let out = scratch("accelerator-out").join("out");
    ok(&[
        "generate",
        "kubernetes",
        "--from",
        &bundle,
        "--out",
        out.to_str().unwrap(),
    ]);
    let cov = coverage(&beside(&out));
    let listed = cov["steps"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| s["entries"].as_array().unwrap())
        .filter(|e| e["status"] == "not_expressed")
        .count();
    assert_eq!(listed, 1, "{cov:#}");
    let run = cloudspec(&[
        "check",
        "kubernetes",
        "--dir",
        out.to_str().unwrap(),
        "--declared",
        &bundle,
    ]);
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stdout)
    );
}

/// A step a consumer's own translator wrote, every entry `not_expressed`.
fn consumer_step(statuses: &[&str]) -> Value {
    let entries: Vec<Value> = statuses
        .iter()
        .enumerate()
        .map(|(i, s)| match *s {
            "refused" => json!({
                "object": format!("hosts[{i}]"),
                "status": "refused",
                "rule": "host_form",
                "note": "a host without an address",
            }),
            _ => json!({
                "object": format!("hosts[{i}]"),
                "status": "not_expressed",
                "reason": "an external host the architecture does not express yet",
                "gap": "K3",
                "note": "left out; the rest is written",
            }),
        })
        .collect();
    let refused = statuses.iter().filter(|s| **s == "refused").count();
    json!({
        "step": "translate example",
        "status": if refused > 0 { "refused" } else { "mapped_with_loss" },
        "source": {"format": "example/1", "digest": format!("sha256:{}", "a".repeat(64))},
        "counts": {
            "mapped": 0,
            "mapped_with_loss": 0,
            "refused": refused,
            "not_expressed": statuses.len() - refused,
        },
        "entries": entries,
    })
}

/// `generate kubernetes` of the refs architecture, its coverage with `step` added; the report of
/// `check kubernetes` on it, and its exit code.
fn check_with(name: &str, step: Value) -> (Option<i32>, Value) {
    let out = scratch(name).join("out");
    ok(&[
        "generate",
        "kubernetes",
        "--from",
        &fx(REFS),
        "--out",
        out.to_str().unwrap(),
    ]);
    let mut cov = coverage(&beside(&out));
    cov["steps"].as_array_mut().unwrap().push(step);
    std::fs::write(beside(&out), serde_json::to_vec_pretty(&cov).unwrap()).unwrap();
    let run = cloudspec(&[
        "check",
        "kubernetes",
        "--dir",
        out.to_str().unwrap(),
        "--declared",
        &fx(REFS),
    ]);
    (
        run.status.code(),
        serde_json::from_slice(&run.stdout).unwrap_or_else(|e| {
            panic!("{e}: {}", String::from_utf8_lossy(&run.stdout));
        }),
    )
}

#[test]
fn a_step_with_only_not_expressed_entries_is_not_refused() {
    let (code, report) = check_with("only", consumer_step(&["not_expressed", "not_expressed"]));
    assert_eq!(code, Some(0), "{report:#}");
    assert_eq!(report["valid"], true, "{report:#}");

    // The same step with one refused entry: the check reads the step, and names that entry alone.
    let (code, report) = check_with(
        "one-refused",
        consumer_step(&["not_expressed", "refused", "not_expressed"]),
    );
    assert_eq!(code, Some(1), "{report:#}");
    let objects: Vec<&str> = report["violations"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|v| v["rule"] == "generated_with_refusal")
        .filter_map(|v| v["object"].as_str())
        .collect();
    assert_eq!(objects, ["hosts[1]"], "{report:#}");
}
