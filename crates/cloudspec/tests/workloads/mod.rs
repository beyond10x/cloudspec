//! The fields of a workload that every kind running a container shares, each accepted or refused
//! by the architecture check by name and written by the generators: `limits` on kinds `service`
//! and `agent` (`story:workload-limits-every-kind`); an image names its digest
//! (`story:image-digest-required`); a check of kind `tcp` (`story:check-kind-tcp`).

use serde_json::Value;

use super::{cloudspec, coverage, entry, files, fixtures, fx, scratch, yaml_file, G, T};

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

/// A service `api` in `shop` whose image is `image`.
fn imaged(name: &str, image: &str) -> String {
    arch(
        name,
        &format!(
            "  api:
    block: workloads
    kind: service
    in: shop
    replicas: 1
    image: {image}
    isolation: container
"
        ),
    )
}

#[test]
fn a_workload_image_without_a_sha256_digest_is_refused_by_name() {
    for (case, image) in [
        ("tag", "registry.example/api:1.0"),
        ("name", "registry.example/api"),
        ("short", "registry.example/api@sha256:1111"),
        (
            "upper",
            &format!("registry.example/api@sha256:{}", "A".repeat(64)),
        ),
        (
            "sha512",
            &format!("registry.example/api@sha512:{}", "1".repeat(128)),
        ),
        ("no-name", DIGEST),
    ] {
        refused(
            &imaged(&format!("digest-{case}"), image),
            "image_digest_missing",
            "api",
            "parts.api.image",
        );
    }
    valid(&imaged(
        "digest-tag-and-digest",
        &format!("registry.example/api:1.0@{DIGEST}"),
    ));
    // The runtime image an agent names in its package is a workload image too.
    refused(
        &arch(
            "digest-agent-runtime",
            "  helper:
    block: workloads
    kind: agent
    shape: job
    in: shop
    package: {runtime: {image: registry.example/agent-runtime:1.4}}
",
        ),
        "image_digest_missing",
        "helper",
        "parts.helper.package.runtime.image",
    );
    // The message says where a local tag goes.
    let run = cloudspec(&[
        "check",
        &imaged("digest-message", "registry.example/api:1.0"),
    ]);
    let text = String::from_utf8_lossy(&run.stdout);
    assert!(
        text.contains("target.images: local") && text.contains("--image-tag"),
        "{text}"
    );
}

#[test]
fn a_local_image_named_by_tag_alone_stays_in_the_binding() {
    // The jobs bundle runs its core unit on a local image by name:tag, with no digest: the
    // translation writes no image for it, and generate reads it from the bundle's binding.
    let dir = fixtures().join("cloudspec/jobs");
    let arch = yaml_file(&dir.join("scheduled-loops.jobs.yaml"));
    assert!(
        arch["parts"]["core"].get("image").is_none(),
        "{:?}",
        arch["parts"]["core"]
    );
    let cov = coverage(&dir.join("scheduled-loops.jobs.coverage.json"));
    let e = entry(&cov, T, "units.core.code.runtime");
    assert_eq!(status_rule(e), ("mapped_with_loss", None));
    assert!(e.get("to").is_none(), "{e}");
    let note = e["note"].as_str().unwrap();
    assert!(
        note.contains("binding") && note.contains("image_digest_missing"),
        "{note}"
    );

    let gen = coverage(&fixtures().join("kubernetes/jobs/coverage.json"));
    let e = entry(&gen, G, "parts.core.image");
    assert_eq!(status_rule(e), ("mapped_with_loss", None));
    assert!(
        e["note"].as_str().unwrap().contains("local_images.core"),
        "{e}"
    );

    // --image-tag names the tag of that local image.
    let out = scratch("digest-local-tag").join("out");
    let run = cloudspec(&[
        "generate",
        "kubernetes",
        "--from",
        &fx("agenticspec/jobs/scheduled-loops.jobs.yaml"),
        "--binding",
        &fx("cloudspec/jobs.binding.yaml"),
        "--image-tag",
        "core=ci-7",
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let d = deployment(&out);
    let c = &d["spec"]["template"]["spec"]["containers"][0];
    assert_eq!(c["image"].as_str(), Some("agenticspec-core:ci-7"));
    assert_eq!(c["imagePullPolicy"].as_str(), Some("Never"));

    // Pulled from a registry, an image by tag alone is refused.
    let out = scratch("digest-local-pulled").join("out");
    let run = cloudspec(&[
        "generate",
        "kubernetes",
        "--from",
        &fx("agenticspec/jobs/scheduled-loops.jobs.yaml"),
        "--binding",
        &fx("cloudspec/jobs.binding.yaml"),
        "--image-pull",
        "always",
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(1));
    let gen = coverage(&out.join("coverage.json"));
    let e = entry(&gen, G, "parts.core.image");
    assert_eq!(status_rule(e), ("refused", Some("image_missing")));
}

#[test]
fn a_tcp_check_names_a_port_and_no_path_and_an_unknown_kind_is_refused() {
    valid(&arch(
        "check-tcp",
        &api(
            "    ports: [8080]\n    checks: {ready: {kind: tcp, port: 8080}, alive: {kind: tcp}}\n",
        ),
    ));
    for (case, check, rule, path) in [
        (
            "tcp-path",
            "{kind: tcp, port: 8080, path: /ready}",
            "check_form",
            "parts.api.checks.ready",
        ),
        (
            "tcp-command",
            "{kind: tcp, port: 8080, command: [true]}",
            "check_form",
            "parts.api.checks.ready",
        ),
        (
            "http-command",
            "{kind: http, path: /ready, command: [true]}",
            "check_form",
            "parts.api.checks.ready",
        ),
        (
            "grpc",
            "{kind: grpc, port: 8080}",
            "unknown_value",
            "parts.api.checks.ready.kind",
        ),
        (
            "unknown",
            "{kind: ping, port: 8080}",
            "unknown_value",
            "parts.api.checks.ready.kind",
        ),
    ] {
        refused(
            &arch(
                &format!("check-{case}"),
                &api(&format!(
                    "    ports: [8080]\n    checks: {{ready: {check}}}\n"
                )),
            ),
            rule,
            "api",
            path,
        );
    }
}

#[test]
fn generate_kubernetes_writes_a_tcp_check_as_a_tcp_socket_probe() {
    let f = arch(
        "check-tcp-k8s",
        &api("    ports: [8080, 9090]\n    checks: {ready: {kind: tcp, port: 9090}, alive: {kind: http, path: /alive, port: 8080}}\n"),
    );
    let (code, cov, out) = generate("kubernetes", &f, "check-tcp-k8s-out", &[]);
    assert_eq!(code, Some(0), "{cov:#}");
    let d = deployment(&out);
    let c = &d["spec"]["template"]["spec"]["containers"][0];
    assert_eq!(
        c["readinessProbe"],
        serde_norway::from_str::<serde_norway::Value>("tcpSocket: {port: 9090}").unwrap()
    );
    assert_eq!(
        c["livenessProbe"]["httpGet"]["path"].as_str(),
        Some("/alive")
    );
    let e = entry(&cov, G, "parts.api.checks.ready");
    assert_eq!(status_rule(e), ("mapped", None));
    assert_eq!(e["to"], "readinessProbe");
}

#[test]
fn systemd_lists_a_tcp_check_with_loss_and_weft_carries_it_unchanged() {
    let f = arch(
        "check-tcp-host",
        "  poold:
    block: workloads
    kind: process
    shape: daemon
    in: shop
    command: [poold, serve]
    isolation: none
    run_as: {user: builder}
    ports: [{tcp: 9090}]
    checks: {ready: {kind: tcp, port: 9090}}
",
    );
    let (code, cov, _) = generate("systemd", &f, "check-tcp-systemd", &["--scope", "shop"]);
    assert_eq!(code, Some(0), "{cov:#}");
    let e = entry(&cov, "generate systemd", "parts.poold.checks.ready");
    assert_eq!(status_rule(e), ("mapped_with_loss", None));
    assert!(
        e["note"]
            .as_str()
            .unwrap()
            .contains("a TCP connect to port 9090"),
        "{e}"
    );
    let out = scratch("check-tcp-weft").join("submission.json");
    cloudspec(&[
        "generate",
        "weft",
        "--from",
        &f,
        "--out",
        out.to_str().unwrap(),
    ]);
    let sub: Value = serde_json::from_slice(&std::fs::read(&out).unwrap()).unwrap();
    assert_eq!(
        sub["architecture"]["parts"]["poold"]["checks"]["ready"],
        serde_json::json!({"kind": "tcp", "port": 9090})
    );
}
