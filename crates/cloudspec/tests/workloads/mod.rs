//! The fields of a workload that every kind running a container shares, each accepted or refused
//! by the architecture check by name and written by the generators: `limits` on kinds `service`
//! and `agent` (`story:workload-limits-every-kind`).

use serde_json::Value;

use super::{cloudspec, coverage, entry, files, fx, scratch, G};

/// The head of every architecture of these tests: one scope `shop`.
const HEAD: &str = "format: cloudspec-architecture/1
architecture: workloads
parts:
  shop:
    block: scope
";

const DIGEST: &str = "sha256:1111111111111111111111111111111111111111111111111111111111111111";

/// A service `api` in `shop` with claims of 100 millicores and 64 MiB; `extra` is appended to its
/// fields (four spaces in).
fn api(extra: &str) -> String {
    format!(
        "  api:
    block: workloads
    kind: service
    in: shop
    replicas: 1
    image: registry.example/api@{DIGEST}
    claims:
      cpu_millis: 100
      memory_mib: 64
    isolation: container
{extra}"
    )
}

/// An architecture file under the scratch directory of `name`.
fn arch(name: &str, body: &str) -> String {
    let path = scratch(name).join("arch.yaml");
    std::fs::write(&path, format!("{HEAD}{body}")).unwrap();
    path.to_string_lossy().into_owned()
}

/// `cloudspec check --json` on one file: the exit code and each violation as (rule, subject,
/// the path of its message).
fn violations(file: &str) -> (Option<i32>, Vec<(String, String, String)>) {
    let run = cloudspec(&["check", "--json", file]);
    let out: Value = serde_json::from_slice(&run.stdout).unwrap();
    let v = out[0]["violations"]
        .as_array()
        .unwrap_or_else(|| panic!("{out:#}"))
        .iter()
        .map(|v| {
            let m = v["message"].as_str().unwrap();
            (
                v["rule"].as_str().unwrap().to_owned(),
                v["subject"].as_str().unwrap().to_owned(),
                m.split(':').next().unwrap().to_owned(),
            )
        })
        .collect();
    (run.status.code(), v)
}

fn valid(file: &str) {
    let (code, v) = violations(file);
    assert_eq!((code, v), (Some(0), vec![]), "{file}");
}

fn refused(file: &str, rule: &str, subject: &str, path: &str) {
    let (code, v) = violations(file);
    assert_eq!(code, Some(1), "{file}");
    assert_eq!(
        v,
        vec![(rule.to_owned(), subject.to_owned(), path.to_owned())],
        "{file}"
    );
}

/// `generate <target>` on one file (`kubernetes` and `systemd` write a directory, `weft` a file):
/// the exit code, the coverage report and the output directory.
fn generate(
    target: &str,
    file: &str,
    name: &str,
    extra: &[&str],
) -> (Option<i32>, Value, std::path::PathBuf) {
    let dir = scratch(name);
    let out = if target == "weft" {
        dir.join("submission.json")
    } else {
        dir.join("out")
    };
    let mut args = vec![
        "generate",
        target,
        "--from",
        file,
        "--out",
        out.to_str().unwrap(),
    ];
    args.extend(extra);
    let run = cloudspec(&args);
    let cov = if target == "weft" {
        let sub: Value = serde_json::from_slice(&std::fs::read(&out).unwrap()).unwrap();
        sub["coverage"].clone()
    } else {
        coverage(&out.join("coverage.json"))
    };
    (run.status.code(), cov, out)
}

/// The one Deployment file of a generated set, parsed.
fn deployment(out: &std::path::Path) -> serde_norway::Value {
    let (_, bytes) = files(out)
        .into_iter()
        .find(|(n, _)| n.starts_with("deployment-"))
        .expect("a Deployment is written");
    serde_norway::from_slice(&bytes).unwrap()
}

fn status_rule(e: &Value) -> (&str, Option<&str>) {
    (e["status"].as_str().unwrap(), e["rule"].as_str())
}

#[test]
fn limits_are_declared_on_a_service_and_an_agent_and_a_malformed_one_is_refused() {
    valid(&arch(
        "limits-service",
        &api("    limits: {cpu_millis: 500, memory_mib: 256, open_files: 1024}\n"),
    ));
    valid(&arch(
        "limits-agent",
        "  helper:
    block: workloads
    kind: agent
    shape: job
    in: shop
    package: {runtime: {role: agent-runtime}}
    limits: {memory_mib: 512}
",
    ));
    for (name, limits) in [
        ("zero", "{cpu_millis: 0}"),
        ("empty", "{}"),
        ("unknown-key", "{gpus: 1}"),
        ("scalar", "512"),
    ] {
        refused(
            &arch(
                &format!("limits-bad-{name}"),
                &api(&format!("    limits: {limits}\n")),
            ),
            "unknown_value",
            "api",
            "parts.api.limits",
        );
    }
    // The broken fixture of unknown_value shows a malformed limits on its service.
    let (_, v) = violations(&fx("cloudspec/broken/unknown_value.yaml"));
    assert!(
        v.contains(&(
            "unknown_value".to_owned(),
            "api".to_owned(),
            "parts.api.limits".to_owned()
        )),
        "{v:?}"
    );
}

#[test]
fn generate_kubernetes_writes_limits_as_the_ceiling_and_claims_as_the_request() {
    let f = arch(
        "limits-k8s",
        &api("    limits: {cpu_millis: 500, memory_mib: 256, open_files: 1024}\n"),
    );
    let (code, cov, out) = generate("kubernetes", &f, "limits-k8s-out", &[]);
    assert_eq!(code, Some(0), "{cov:#}");
    let d = deployment(&out);
    let res = &d["spec"]["template"]["spec"]["containers"][0]["resources"];
    assert_eq!(res["requests"]["cpu"].as_str(), Some("100m"));
    assert_eq!(res["requests"]["memory"].as_str(), Some("64Mi"));
    assert_eq!(res["limits"]["cpu"].as_str(), Some("500m"));
    assert_eq!(res["limits"]["memory"].as_str(), Some("256Mi"));
    let e = entry(&cov, G, "parts.api.limits");
    assert_eq!(status_rule(e), ("mapped", None));
    assert_eq!(e["to"], "resources.limits");
    let e = entry(&cov, G, "parts.api.limits.open_files");
    assert_eq!(status_rule(e), ("mapped_with_loss", None));

    // A ceiling the limits leave out stays the claim; without limits both are the claims.
    let f = arch("limits-k8s-memory", &api("    limits: {memory_mib: 256}\n"));
    let (code, cov, out) = generate("kubernetes", &f, "limits-k8s-memory-out", &[]);
    assert_eq!(code, Some(0), "{cov:#}");
    let d = deployment(&out);
    let res = &d["spec"]["template"]["spec"]["containers"][0]["resources"];
    assert_eq!(res["limits"]["cpu"].as_str(), Some("100m"));
    assert_eq!(res["limits"]["memory"].as_str(), Some("256Mi"));
    let f = arch("limits-k8s-none", &api(""));
    let (_, _, out) = generate("kubernetes", &f, "limits-k8s-none-out", &[]);
    let d = deployment(&out);
    let res = &d["spec"]["template"]["spec"]["containers"][0]["resources"];
    assert_eq!(res["limits"], res["requests"]);
}

#[test]
fn systemd_and_weft_treat_a_service_with_limits_as_before() {
    let f = arch(
        "limits-others",
        &api("    limits: {cpu_millis: 500, memory_mib: 256}\n"),
    );
    let (code, cov, _) = generate("systemd", &f, "limits-systemd", &["--scope", "shop"]);
    assert_eq!(code, Some(1));
    let e = entry(&cov, "generate systemd", "parts.api");
    assert_eq!(
        status_rule(e),
        ("refused", Some("container_no_systemd_form"))
    );
    let (code, cov, _) = generate("weft", &f, "limits-weft", &[]);
    assert_eq!(code, Some(1));
    let objects: Vec<&str> = cov["steps"][0]["entries"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|e| e["object"].as_str())
        .collect();
    assert!(objects.contains(&"parts.api"), "{objects:?}");
    assert!(!objects.iter().any(|o| o.contains("limits")), "{objects:?}");
}
