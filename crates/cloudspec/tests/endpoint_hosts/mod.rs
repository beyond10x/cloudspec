//! An endpoint names its host (`story:endpoint-host`, the consumer's gap K2): an endpoint part
//! takes `host: <dns name>` (`cloud.edge.Endpoint.host`); without it the host is the part name.
//! The check refuses a host that is no DNS name (`endpoint_host_form`) and two endpoints on one
//! host and path (`endpoint_host_path_twice`); `generate kubernetes` writes the host of each
//! endpoint before a frontend into the frontend's Ingress rule. On
//! `architectures/endpoint-host.yaml` (golden `fixtures/kubernetes/endpoint-host/`): endpoint
//! `www` names `shop.example.test` before frontend `web`, endpoint `backoffice` names none before
//! frontend `admin`.

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{architectures, cloudspec, coverage, fixtures, fx, output, scratch, variant_of};

const ARCH: &str = "architectures/endpoint-host.yaml";
const GOLDEN: &str = "kubernetes/endpoint-host";

fn check(file: &str) -> (Option<i32>, Value) {
    let run = cloudspec(&["check", "--json", file]);
    let out: Value = serde_json::from_slice(&run.stdout).unwrap_or_else(|e| {
        panic!(
            "{e}: {}{}",
            String::from_utf8_lossy(&run.stdout),
            String::from_utf8_lossy(&run.stderr)
        )
    });
    (run.status.code(), out[0].clone())
}

fn violations(r: &Value) -> Vec<(String, String)> {
    r["violations"]
        .as_array()
        .map(|vs| {
            vs.iter()
                .map(|v| {
                    (
                        v["rule"].as_str().unwrap().to_owned(),
                        v["message"].as_str().unwrap().to_owned(),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The architecture with `from` replaced by `to`, written under the scratch directory of `name`.
fn variant(name: &str, from: &str, to: &str) -> String {
    variant_of(ARCH, name, from, to)
}

fn generate(name: &str) -> PathBuf {
    let out = scratch(name).join("manifests");
    let binding = architectures().join("endpoint-host.binding.yaml");
    let run = cloudspec(&[
        "generate",
        "kubernetes",
        "--from",
        &fx(ARCH),
        "--binding",
        binding.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert!(
        run.status.success(),
        "{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    out
}

fn yaml(path: &Path) -> serde_norway::Value {
    serde_norway::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

#[test]
fn an_endpoint_takes_a_host_from_the_format_table_citing_the_endpoint_s_host() {
    let format: Value = serde_json::from_slice(
        &std::fs::read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("format/format.json"))
            .unwrap(),
    )
    .unwrap();
    let host = &format["blocks"]["endpoints"]["fields"]["host"];
    assert_eq!(host["from"], "cloud.edge.Endpoint.host", "{host}");
    let (code, r) = check(&fx(ARCH));
    assert_eq!(code, Some(0), "{r}");
    assert_eq!(r["valid"], true, "{r}");
}

#[test]
fn the_check_refuses_a_host_that_is_no_dns_name() {
    let (code, r) = check(&fx("architectures/broken/endpoint_host_form.yaml"));
    assert_eq!(code, Some(1), "{r}");
    let got = violations(&r);
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, "endpoint_host_form");
    assert!(
        got[0].1.contains("parts.edge.host") && got[0].1.contains("Shop_Front.example.test"),
        "{got:?}"
    );
    for (i, bad) in [
        "shop.example.test.",
        ".example.test",
        "shop..example.test",
        "-shop.example.test",
        "shop-.example.test",
        "'*.example.test'",
        "shop example.test",
        "\"\"",
        "8080",
        &format!("{}.example.test", "a".repeat(64)),
        &format!("{}.test", ["abcdefghi"; 25].join(".")),
    ]
    .into_iter()
    .enumerate()
    {
        let f = variant(
            &format!("bad-{i}"),
            "host: shop.example.test",
            &format!("host: {bad}"),
        );
        let (code, r) = check(&f);
        assert_eq!(code, Some(1), "{bad}: {r}");
        let rules: Vec<String> = violations(&r).into_iter().map(|(r, _)| r).collect();
        assert_eq!(rules, vec!["endpoint_host_form".to_owned()], "{bad}: {r}");
    }
    for (i, good) in [
        "shop",
        "a.b.c.example.test",
        "x1-2y.example.test",
        &format!("{}.example.test", "a".repeat(63)),
    ]
    .into_iter()
    .enumerate()
    {
        let f = variant(
            &format!("good-{i}"),
            "host: shop.example.test",
            &format!("host: {good}"),
        );
        let (code, r) = check(&f);
        assert_eq!(code, Some(0), "{good}: {r}");
    }
}

#[test]
fn the_check_refuses_two_endpoints_on_one_host_and_path() {
    let (code, r) = check(&fx("architectures/broken/endpoint_host_path_twice.yaml"));
    assert_eq!(code, Some(1), "{r}");
    let got = violations(&r);
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].0, "endpoint_host_path_twice");
    for x in ["edge", "edge-b", "shop.example.test", "path /"] {
        assert!(got[0].1.contains(x), "{x} in {got:?}");
    }
    // The part name is the host of an endpoint that names none: a host equal to it collides.
    let f = variant("default", "host: shop.example.test", "host: backoffice");
    let (code, r) = check(&f);
    assert_eq!(code, Some(1), "{r}");
    let got = violations(&r);
    assert_eq!(
        got.iter().map(|(r, _)| r.as_str()).collect::<Vec<_>>(),
        vec!["endpoint_host_path_twice"],
        "{got:?}"
    );
    assert!(
        got[0].1.contains("www") && got[0].1.contains("backoffice"),
        "{got:?}"
    );
    // One host on two paths is two routes.
    let f = variant("two-paths", "host: shop.example.test", "host: backoffice");
    let src = std::fs::read_to_string(&f).unwrap();
    let at = src.find("  admin:").unwrap();
    let (head, tail) = src.split_at(at);
    let tail = tail.replacen("      path: /\n", "      path: /admin\n", 1);
    std::fs::write(&f, format!("{head}{tail}")).unwrap();
    let (code, r) = check(&f);
    assert_eq!(code, Some(0), "{r}");
}

#[test]
fn generate_kubernetes_writes_the_host_into_the_ingress_rule_and_the_part_name_by_default() {
    let out = generate("generate");
    assert_eq!(
        output(&out),
        output(&fixtures().join(GOLDEN)),
        "the golden manifests"
    );
    let web = yaml(&out.join("ingress-shop-web.yaml"));
    let rules = web["spec"]["rules"].as_sequence().unwrap();
    assert_eq!(rules.len(), 1, "{web:?}");
    assert_eq!(rules[0]["host"].as_str(), Some("shop.example.test"));
    assert_eq!(
        rules[0]["http"]["paths"][0]["backend"]["service"]["name"].as_str(),
        Some("web")
    );
    let admin = yaml(&out.join("ingress-shop-admin.yaml"));
    assert_eq!(
        admin["spec"]["rules"][0]["host"].as_str(),
        Some("backoffice"),
        "the part name is the default"
    );
    let cov = coverage(&out.with_file_name("manifests.coverage.json"));
    let entries: Vec<&Value> = cov["steps"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| s["entries"].as_array().unwrap())
        .collect();
    for (object, to) in [
        ("parts.www", "Ingress shop/web spec.rules[0].host"),
        ("parts.backoffice", "Ingress shop/admin spec.rules[0].host"),
    ] {
        let e = entries
            .iter()
            .find(|e| e["object"] == object)
            .unwrap_or_else(|| panic!("{object} is not in the coverage: {cov:#}"));
        assert_eq!(e["status"], "mapped", "{e}");
        assert_eq!(e["to"], to, "{e}");
    }
}

#[test]
fn a_frontend_with_no_endpoint_before_it_keeps_a_rule_with_no_host() {
    let golden = fixtures().join("kubernetes/workload-scratch/ingress-shop-web.yaml");
    let web = yaml(&golden);
    assert!(web["spec"]["rules"][0].get("host").is_none(), "{web:?}");
}
