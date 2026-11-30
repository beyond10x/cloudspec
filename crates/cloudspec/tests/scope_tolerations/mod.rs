//! Tolerations a scope gives every workload in it (`story:scope-tolerations`), on
//! `architectures/node-pools.yaml` with the pool `general` tainted `env=prod:no_schedule`: a
//! scope's `tolerations` count as each of its workloads' own for `node_taint_unmet`; `generate
//! kubernetes` writes them into each pod template, or leaves them to the cluster's admission under
//! the binding's `scope_tolerations: admission`; `translate kubernetes` reads a toleration every
//! workload of a namespace carries back to the scope, or with `--scope-tolerations admission`
//! takes the scope's tolerations from the scopes of `--pools`. A part name given twice is refused
//! naming both declarations.

use std::path::Path;

use serde_json::{json, Value};

use super::{beside, cloudspec, coverage, entry, generate, scratch, variant_many, yaml_file, G};

const POOLS: &str = "architectures/node-pools.yaml";

/// The taint of the pool `general`.
const TAINT: (&str, &str) = (
    "    zones: [zone-a, zone-b, zone-c]\n  arm:",
    "    zones: [zone-a, zone-b, zone-c]\n    taints:\n    - {key: env, value: prod, effect: no_schedule}\n  arm:",
);

/// The scope `shop` tolerates the taint of `general`.
const SHOP_TOLERATES: (&str, &str) = (
    "  shop:\n    kind: scope\n",
    "  shop:\n    kind: scope\n    tolerations:\n    - {key: env, value: prod, effect: no_schedule}\n",
);

/// The example with `general` tainted and `shop` tolerating the taint.
fn tolerated(name: &str) -> String {
    variant_many(POOLS, name, &[TAINT, SHOP_TOLERATES])
}

fn y(text: &str) -> serde_norway::Value {
    serde_norway::from_str(text).unwrap()
}

/// `cloudspec check --json` on one file: the exit code and the file's report.
fn check(file: &str, flags: &[&str]) -> (Option<i32>, Value) {
    let mut args = vec!["check", "--json"];
    args.extend_from_slice(flags);
    args.push(file);
    let run = cloudspec(&args);
    let out: Value = serde_json::from_slice(&run.stdout).unwrap_or_else(|e| {
        panic!(
            "{e}: {}{}",
            String::from_utf8_lossy(&run.stdout),
            String::from_utf8_lossy(&run.stderr)
        )
    });
    (run.status.code(), out[0].clone())
}

/// Each violation of a report as (rule, path), the path the start of its message.
fn violations(r: &Value) -> Vec<(String, String)> {
    r["violations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| {
            (
                v["rule"].as_str().unwrap().to_owned(),
                v["message"]
                    .as_str()
                    .unwrap()
                    .split(": ")
                    .next()
                    .unwrap()
                    .to_owned(),
            )
        })
        .collect()
}

fn v(rule: &str, path: &str) -> (String, String) {
    (rule.into(), path.into())
}

#[test]
fn the_scope_block_cites_the_tolerations_of_the_scope_entity() {
    let format: Value = serde_json::from_slice(
        &std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("format/format.json")).unwrap(),
    )
    .unwrap();
    let field = &format["blocks"]["scope"]["fields"]["tolerations"];
    assert_eq!(field["from"], "cloud.scope.Scope.tolerations", "{field:#}");
}

#[test]
fn a_scope_toleration_meets_the_taint_of_each_workload_in_the_scope() {
    let (code, r) = check(&tolerated("scope-tolerates"), &[]);
    assert_eq!(code, Some(0), "{r:#}");
    assert_eq!(r["violations"], json!([]));

    // Without it, the gateway, which runs on general, does not tolerate the taint.
    let arch = variant_many(POOLS, "scope-tolerates-not", &[TAINT]);
    let (code, r) = check(&arch, &[]);
    assert_eq!(code, Some(1), "{r:#}");
    assert_eq!(
        violations(&r),
        vec![v("node_taint_unmet", "parts.gateway.tolerations")]
    );

    // The toleration of shop does not reach the ledger of books, on the tainted pool fixed.
    let arch = variant_many(
        POOLS,
        "scope-tolerates-other-scope",
        &[
            SHOP_TOLERATES,
            (
                "    zones: [zone-a]\n  shop:",
                "    zones: [zone-a]\n    taints:\n    - {key: env, value: prod, effect: no_schedule}\n  shop:",
            ),
        ],
    );
    let (code, r) = check(&arch, &[]);
    assert_eq!(code, Some(1), "{r:#}");
    assert_eq!(
        violations(&r),
        vec![v("node_taint_unmet", "parts.ledger.tolerations")]
    );
    let m = r["violations"][0]["message"].as_str().unwrap();
    assert!(m.contains("env=prod:no_schedule"), "{m}");
}

#[test]
fn scope_tolerations_of_another_form_are_unknown_value() {
    let arch = variant_many(
        POOLS,
        "scope-tolerations-form",
        &[(
            "  shop:\n    kind: scope\n",
            "  shop:\n    kind: scope\n    tolerations:\n    - {value: prod}\n",
        )],
    );
    let (code, r) = check(&arch, &[]);
    assert_eq!(code, Some(1), "{r:#}");
    assert_eq!(
        violations(&r),
        vec![v("unknown_value", "parts.shop.tolerations")]
    );
}

/// The pod spec of the object of a file of a generated directory.
fn pod(dir: &Path, file: &str) -> serde_norway::Value {
    yaml_file(&dir.join(file))["spec"]["template"]["spec"].clone()
}

const ENV: &str = "{key: env, operator: Equal, value: prod, effect: NoSchedule}";
const ARCH: &str = "{key: cloudspec/arch, operator: Equal, value: arm64, effect: NoSchedule}";

#[test]
fn generate_writes_the_scope_tolerations_into_each_pod_template_of_the_scope() {
    let out = generate(&tolerated("generate-scope"), "generate-scope-out");
    assert_eq!(
        pod(&out, "deployment-shop-gateway.yaml")["tolerations"],
        y(&format!("[{ENV}]"))
    );
    // A workload's own first, then the scope's.
    assert_eq!(
        pod(&out, "deployment-shop-search.yaml")["tolerations"],
        y(&format!("[{ARCH}, {ENV}]"))
    );
    assert!(pod(&out, "deployment-books-ledger.yaml")
        .get("tolerations")
        .is_none());
    let cov = coverage(&beside(&out));
    let e = entry(&cov, G, "parts.shop.tolerations");
    assert_eq!(e["status"], "mapped", "{e}");
    assert!(e.get("source").is_none(), "{e}");
}

/// A binding of the example with `scope_tolerations: <value>`.
fn binding(name: &str, value: &str) -> String {
    let path = scratch(name).join("node-pools.binding.yaml");
    std::fs::write(
        &path,
        format!("binding: node-pools-a\narchitecture: node-pools\nscope_tolerations: {value}\n"),
    )
    .unwrap();
    path.to_string_lossy().into_owned()
}

/// `generate kubernetes` of `from` with `--binding <binding>` into a scratch directory.
fn generate_bound(
    from: &str,
    binding: &str,
    name: &str,
) -> (std::process::Output, std::path::PathBuf) {
    let out = scratch(name).join("out");
    let run = cloudspec(&[
        "generate",
        "kubernetes",
        "--from",
        from,
        "--binding",
        binding,
        "--out",
        out.to_str().unwrap(),
    ]);
    (run, out)
}

#[test]
fn under_admission_generate_leaves_the_scope_tolerations_to_the_cluster() {
    let arch = tolerated("admission");
    let bound = binding("admission-binding", "admission");
    let (code, r) = check(&arch, &["--binding", &bound]);
    assert_eq!(code, Some(0), "{r:#}");
    let (run, out) = generate_bound(&arch, &bound, "admission-out");
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(pod(&out, "deployment-shop-gateway.yaml")
        .get("tolerations")
        .is_none());
    assert_eq!(
        pod(&out, "deployment-shop-search.yaml")["tolerations"],
        y(&format!("[{ARCH}]"))
    );
    let cov = coverage(&beside(&out));
    let e = entry(&cov, G, "parts.shop.tolerations");
    assert_eq!(e["status"], "mapped", "{e}");
    assert_eq!(e["source"], "binding", "{e}");
    assert!(
        e["note"]
            .as_str()
            .unwrap()
            .contains("scope_tolerations: admission"),
        "{e}"
    );

    // `pods` is the default said aloud; any other value is refused, naming the field.
    let (run, out) = generate_bound(&arch, &binding("pods-binding", "pods"), "pods-out");
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(
        pod(&out, "deployment-shop-gateway.yaml")["tolerations"],
        y(&format!("[{ENV}]"))
    );
    let (run, _) = generate_bound(&arch, &binding("other-binding", "sometimes"), "other-out");
    assert!(!run.status.success());
    let err = String::from_utf8_lossy(&run.stderr);
    assert!(err.contains("binding.scope_tolerations"), "{err}");
}

/// `translate kubernetes --from <dir>` with flags; the run, the architecture and the coverage.
fn translate(
    from: &Path,
    flags: &[&str],
    name: &str,
) -> (
    std::process::Output,
    Option<serde_norway::Value>,
    Option<Value>,
) {
    let out = scratch(name).join("arch.yaml");
    let mut args = vec![
        "translate",
        "kubernetes",
        "--from",
        from.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ];
    args.extend_from_slice(flags);
    let run = cloudspec(&args);
    let arch = std::fs::read(&out)
        .ok()
        .map(|b| serde_norway::from_slice(&b).unwrap());
    let cov = std::fs::read(out.with_file_name("arch.coverage.json"))
        .ok()
        .map(|b| serde_json::from_slice(&b).unwrap());
    (run, arch, cov)
}

const T: &str = "translate kubernetes";

#[test]
fn translate_reads_a_toleration_every_workload_of_a_namespace_carries_back_to_the_scope() {
    let out = generate(&tolerated("round"), "round-out");
    let (run, arch, cov) = translate(&out, &[], "round-back");
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let (a, cov) = (arch.unwrap(), cov.unwrap());
    assert_eq!(
        a["parts"]["shop"]["tolerations"],
        y("[{key: env, value: prod, effect: no_schedule}]")
    );
    assert!(a["parts"]["gateway"].get("tolerations").is_none(), "{a:?}");
    assert_eq!(
        a["parts"]["search"]["tolerations"],
        y("[{key: cloudspec/arch, value: arm64, effect: no_schedule}]")
    );
    assert!(a["parts"]["books"].get("tolerations").is_none());
    let e = entry(&cov, T, "Deployment shop/gateway: tolerations[0]");
    assert_eq!(e["to"], "parts.shop.tolerations[0]", "{e}");
    let e = entry(&cov, T, "Deployment shop/search: tolerations[0]");
    assert_eq!(e["to"], "parts.search.tolerations[0]", "{e}");
    let e = entry(&cov, T, "Deployment shop/search: tolerations[1]");
    assert_eq!(e["to"], "parts.shop.tolerations[0]", "{e}");
}

#[test]
fn under_admission_translate_takes_the_scope_tolerations_from_the_site_file() {
    let arch = tolerated("site");
    let (run, out) = generate_bound(&arch, &binding("site-binding", "admission"), "site-out");
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );

    // Read from the pods alone, no scope toleration comes back: no pod carries one.
    let (run, a, _) = translate(&out, &[], "site-pods");
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(a.unwrap()["parts"]["shop"].get("tolerations").is_none());

    // The site file's scope shop gives them.
    let (run, a, cov) = translate(
        &out,
        &["--pools", &arch, "--scope-tolerations", "admission"],
        "site-back",
    );
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let (a, cov) = (a.unwrap(), cov.unwrap());
    assert_eq!(
        a["parts"]["shop"]["tolerations"],
        y("[{key: env, value: prod, effect: no_schedule}]")
    );
    assert!(a["parts"]["gateway"].get("tolerations").is_none());
    assert_eq!(
        a["parts"]["search"]["tolerations"],
        y("[{key: cloudspec/arch, value: arm64, effect: no_schedule}]")
    );
    assert!(a["parts"]["books"].get("tolerations").is_none());
    let e = entry(&cov, T, "Namespace shop");
    assert!(
        e["note"]
            .as_str()
            .unwrap()
            .contains("--scope-tolerations admission"),
        "{e}"
    );

    // admission needs the site file; another value is a usage error.
    for (flags, want) in [
        (vec!["--scope-tolerations", "admission"], "--pools"),
        (
            vec!["--pools", arch.as_str(), "--scope-tolerations", "sometimes"],
            "--scope-tolerations",
        ),
    ] {
        let (run, _, _) = translate(&out, &flags, "site-usage");
        assert_eq!(run.status.code(), Some(2), "{flags:?}");
        let err = String::from_utf8_lossy(&run.stderr);
        assert!(err.contains(want), "{flags:?}: {err}");
    }
}

#[test]
fn a_part_name_given_twice_is_refused_naming_both_declarations() {
    let arch = variant_many(POOLS, "twice", &[("  books:\n", "  fixed:\n")]);
    let text = std::fs::read_to_string(&arch).unwrap();
    let lines: Vec<usize> = text
        .lines()
        .enumerate()
        .filter(|(_, l)| *l == "  fixed:")
        .map(|(i, _)| i + 1)
        .collect();
    assert_eq!(lines.len(), 2);
    let (code, r) = check(&arch, &[]);
    assert_eq!(code, Some(1), "{r:#}");
    let m = r["error"].as_str().unwrap();
    for want in [
        "part fixed".to_owned(),
        format!("line {}", lines[0]),
        format!("line {}", lines[1]),
        "kind node_pool".into(),
        "kind scope".into(),
    ] {
        assert!(m.contains(&want), "{want}: {m}");
    }
}
