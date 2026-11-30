//! The Kubernetes form of a workload of kind `ess_system` (`docs/layers/runtimes.md` § ESS
//! systems on Kubernetes): with the binding's `ess_runtime.<part>`, `generate kubernetes` writes a
//! Deployment of the runtime image by digest, the system files from a directory (packed into
//! ConfigMaps of at most 1,000,000 bytes, named by their digest) or from an artifact by digest
//! (an image volume), the part's configuration as its environment, its secrets by name, the
//! trusted-caller headers and Secret the binding names, and the probe paths the `ess_runtime`
//! contract states. Without the binding, or with a part of it missing, it refuses by name.

use std::path::{Path, PathBuf};

use serde_json::Value;
use serde_norway::Value as Y;

use super::{beside, cloudspec, coverage, entry, files, fixtures, fx, ok, output, scratch, G};

const ARCH: &str = "architectures/ess-system.yaml";
const DIRECTORY: &str = "ess/directory.binding.yaml";
const ARTIFACT: &str = "ess/artifact.binding.yaml";
const RUNTIME: &str =
    "registry.example/ess-runtime@sha256:00000000000000000000000000000000000000000000000000000000000000e5";

/// `generate kubernetes` of `arch` with the binding `binding` into a fresh directory: the run
/// and the directory.
fn run(arch: &str, binding: &str, name: &str) -> (std::process::Output, PathBuf) {
    let out = scratch(name).join("out");
    let r = cloudspec(&[
        "generate",
        "kubernetes",
        "--from",
        arch,
        "--binding",
        binding,
        "--out",
        out.to_str().unwrap(),
    ]);
    (r, out)
}

/// The refused entries of the generate step as `(object, rule)`.
fn refused(cov: &Value) -> Vec<(String, String)> {
    cov["steps"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["step"] == G)
        .flat_map(|s| s["entries"].as_array().unwrap())
        .filter(|e| e["status"] == "refused")
        .map(|e| {
            (
                e["object"].as_str().unwrap().to_owned(),
                e["rule"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

fn yaml(path: &Path) -> Y {
    serde_norway::from_slice(&std::fs::read(path).unwrap())
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The one container of a Deployment.
fn container(d: &Y) -> &Y {
    &d["spec"]["template"]["spec"]["containers"][0]
}

/// The environment of a container as `(name, value or the secret reference)`.
fn env(c: &Y) -> Vec<(String, String)> {
    c["env"]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|e| {
            let v = match e.get("value") {
                Some(v) => v.as_str().unwrap().to_owned(),
                None => {
                    let r = &e["valueFrom"]["secretKeyRef"];
                    format!(
                        "secret {} key {}",
                        r["name"].as_str().unwrap(),
                        r["key"].as_str().unwrap()
                    )
                }
            };
            (e["name"].as_str().unwrap().to_owned(), v)
        })
        .collect()
}

/// A binding written into `dir` from the directory-form binding, one text replaced; a system
/// directory the replacement leaves as it was is named by its absolute path under
/// `fixtures/ess/`, so the copy reads the same files.
fn binding_variant(dir: &Path, from: &str, to: &str) -> String {
    variant_of(DIRECTORY, dir, from, to)
}

/// [`binding_variant`] of the binding `base` (`DIRECTORY` or `ARTIFACT`).
fn variant_of(base: &str, dir: &Path, from: &str, to: &str) -> String {
    let text = std::fs::read_to_string(fx(base)).unwrap();
    assert!(text.contains(from), "{from}");
    let mut text = text.replacen(from, to, 1);
    for d in ["pool", "ledger"] {
        let abs = fixtures().join("ess").join(d);
        text = text.replace(
            &format!("{{directory: {d}}}"),
            &format!("{{directory: {}}}", abs.display()),
        );
    }
    let path = dir.join("binding.yaml");
    std::fs::write(&path, text).unwrap();
    path.to_string_lossy().into_owned()
}

/// The probe paths `contracts/core/ess_runtime.yaml` states.
fn contract_probes() -> (String, String) {
    let doc = yaml(&fixtures().join("../contracts/core/ess_runtime.yaml"));
    (
        doc["probes"]["alive"].as_str().unwrap().to_owned(),
        doc["probes"]["ready"].as_str().unwrap().to_owned(),
    )
}

#[test]
fn the_directory_form_matches_the_golden_manifests() {
    let (r, out) = run(&fx(ARCH), &fx(DIRECTORY), "directory");
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        output(&out),
        output(&fixtures().join("kubernetes/ess-directory"))
    );
}

#[test]
fn the_artifact_form_matches_the_golden_manifests() {
    let (r, out) = run(&fx(ARCH), &fx(ARTIFACT), "artifact");
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        output(&out),
        output(&fixtures().join("kubernetes/ess-artifact"))
    );
}

#[test]
fn the_runtime_runs_by_digest_with_its_environment_secrets_and_the_contract_probes() {
    let (r, out) = run(&fx(ARCH), &fx(DIRECTORY), "runtime");
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let d = yaml(&out.join("deployment-ci-pool.yaml"));
    assert_eq!(
        d["spec"]["replicas"],
        Y::from(2u64),
        "replicas as for a service"
    );
    let c = container(&d);
    assert_eq!(c["image"].as_str(), Some(RUNTIME));
    assert_eq!(
        env(c),
        [
            ("CLOUDSPEC_ESS_SYSTEM_DIR", "/etc/cloudspec/ess-system"),
            ("CLOUDSPEC_ESS_DOMAIN", "pool"),
            ("CLOUDSPEC_ESS_PORT", "8080"),
            ("CLOUDSPEC_ESS_CALLER_HEADER", "X-Example-Caller"),
            ("CLOUDSPEC_ESS_SECRET_HEADER", "X-Example-Secret"),
            (
                "CLOUDSPEC_ESS_TRUSTED_CALLER_TOKEN",
                "secret pool-trusted-caller key token"
            ),
            ("queue_limit", "100"),
            ("region", "eu-west"),
            ("drain_after", "30s"),
            ("verbose", "false"),
        ]
        .map(|(a, b)| (a.to_owned(), b.to_owned()))
    );
    // The other secret by name; the trusted-caller Secret only as its one key.
    let from: Vec<&str> = c["envFrom"]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|x| x["secretRef"]["name"].as_str().unwrap())
        .collect();
    assert_eq!(from, ["pool-db-password"]);
    let (alive, ready) = contract_probes();
    for (probe, path) in [("livenessProbe", &alive), ("readinessProbe", &ready)] {
        assert_eq!(
            c[probe]["httpGet"]["path"].as_str(),
            Some(path.as_str()),
            "{probe}"
        );
        assert_eq!(c[probe]["httpGet"]["port"], Y::from(8080u64), "{probe}");
    }
    // The ledger runs a whole system on its own port, its Secret's key named by the binding.
    let l = yaml(&out.join("deployment-ci-ledger.yaml"));
    let le = env(container(&l));
    assert!(
        le.contains(&("CLOUDSPEC_ESS_SYSTEM".into(), "ledger".into())),
        "{le:?}"
    );
    assert!(le.contains(&(
        "CLOUDSPEC_ESS_TRUSTED_CALLER_TOKEN".into(),
        "secret ledger-trusted-caller key caller-token".into()
    )));
    for (k, v) in [
        ("CLOUDSPEC_ESS_CALLER_HEADER", "X-Ledger-Caller"),
        ("CLOUDSPEC_ESS_SECRET_HEADER", "X-Ledger-Secret"),
    ] {
        assert!(le.contains(&(k.into(), v.into())), "{k}: {le:?}");
    }
    assert_eq!(
        container(&l)["livenessProbe"]["httpGet"]["port"],
        Y::from(9090u64)
    );
    // The pool serves its in port: a Service on the runtime's port, which the worker's link reaches.
    let s = yaml(&out.join("service-ci-pool.yaml"));
    assert_eq!(s["spec"]["ports"][0]["port"], Y::from(8080u64));
    assert!(
        !out.join("service-ci-ledger.yaml").exists(),
        "no in port, no Service"
    );
    let cov = coverage(&beside(&out));
    assert_eq!(entry(&cov, G, "links[0]")["to"], "Service pool");
    let scale = entry(&cov, G, "parts.pool.scale");
    assert_eq!(scale["status"], "mapped_with_loss");
    let need = entry(&cov, G, "parts.pool.ports[1]");
    assert!(
        need["note"]
            .as_str()
            .unwrap()
            .contains("ess_runtime contract"),
        "{need:#}"
    );
    // The manifest check accepts the set against the architecture.
    ok(&[
        "check",
        "kubernetes",
        "--dir",
        out.to_str().unwrap(),
        "--declared",
        &fx(ARCH),
    ]);
}

#[test]
fn the_directory_form_mounts_configmaps_named_by_the_digest_of_the_files() {
    let (r, out) = run(&fx(ARCH), &fx(DIRECTORY), "configmaps");
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let names: Vec<String> = files(&out)
        .into_keys()
        .filter(|f| f.starts_with("configmap-ci-pool-system-"))
        .collect();
    assert_eq!(names.len(), 1, "{names:?}");
    let cm = yaml(&out.join(&names[0]));
    assert_eq!(cm["immutable"], Y::Bool(true));
    let digest = cm["metadata"]["annotations"]["cloudspec/system-files-digest"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(digest.starts_with("sha256:"), "{digest}");
    let name = cm["metadata"]["name"].as_str().unwrap();
    assert_eq!(name, format!("pool-system-{}-0", &digest[7..19]));
    let data: Vec<&str> = cm["data"]
        .as_mapping()
        .unwrap()
        .keys()
        .map(|k| k.as_str().unwrap())
        .collect();
    assert_eq!(data, ["0000-domains.pool.yaml", "0001-system.yaml"]);
    let d = yaml(&out.join("deployment-ci-pool.yaml"));
    let pod = &d["spec"]["template"];
    assert_eq!(
        pod["metadata"]["annotations"]["cloudspec/system-files-digest"].as_str(),
        Some(digest.as_str()),
        "a new set of files rolls the Deployment"
    );
    let vol = &pod["spec"]["volumes"][0];
    let items = &vol["projected"]["sources"][0]["configMap"]["items"];
    assert_eq!(items[0]["path"].as_str(), Some("domains/pool.yaml"));
    let mount = &container(&d)["volumeMounts"][0];
    assert_eq!(
        mount["mountPath"].as_str(),
        Some("/etc/cloudspec/ess-system/domains/pool.yaml")
    );
    assert_eq!(mount["readOnly"], Y::Bool(true));
    let cov = coverage(&beside(&out));
    let note = entry(&cov, G, "parts.pool.package")["note"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(note.contains("system files directory"), "{note}");
}

/// A mount as `(mountPath, subPath, readOnly)`.
type Mount = (String, Option<String>, bool);

/// The mounts of the system-files volume in a Deployment and the paths of the volume's items,
/// in order.
fn system_mounts(d: &Y) -> (Vec<Mount>, Vec<String>) {
    let mounts = container(d)["volumeMounts"]
        .as_sequence()
        .unwrap()
        .iter()
        .filter(|m| m["name"].as_str() == Some("ess-system"))
        .map(|m| {
            (
                m["mountPath"].as_str().unwrap().to_owned(),
                m.get("subPath").map(|x| x.as_str().unwrap().to_owned()),
                m.get("readOnly") == Some(&Y::Bool(true)),
            )
        })
        .collect();
    let paths = d["spec"]["template"]["spec"]["volumes"]
        .as_sequence()
        .unwrap()
        .iter()
        .filter(|v| v["name"].as_str() == Some("ess-system"))
        .filter_map(|v| v.get("projected"))
        .flat_map(|v| v["sources"].as_sequence().unwrap())
        .flat_map(|x| x["configMap"]["items"].as_sequence().unwrap())
        .map(|i| i["path"].as_str().unwrap().to_owned())
        .collect();
    (mounts, paths)
}

#[test]
fn each_system_file_is_mounted_on_its_own_with_a_sub_path_and_none_through_the_root() {
    // A projected volume mounted whole is a directory of links into `..data/`; a runtime that
    // refuses a linked input reads each file only through a mount of its own.
    let dir = scratch("sub-path");
    let sys = dir.join("pool");
    std::fs::create_dir_all(sys.join("domains")).unwrap();
    for i in 0..3 {
        std::fs::write(
            sys.join(format!("domains/part-{i}.yaml")),
            "a".repeat(600_000),
        )
        .unwrap();
    }
    std::fs::write(sys.join("system.yaml"), "system: pool\n").unwrap();
    let split = binding_variant(&dir, "{directory: pool}", "{directory: ./pool}");
    for (case, binding, part, files) in [
        ("sub-path-pool", fx(DIRECTORY), "pool", 2),
        ("sub-path-ledger", fx(DIRECTORY), "ledger", 1),
        ("sub-path-split", split, "pool", 4),
    ] {
        let (r, out) = run(&fx(ARCH), &binding, case);
        assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
        let d = yaml(&out.join(format!("deployment-ci-{part}.yaml")));
        let (mounts, paths) = system_mounts(&d);
        assert_eq!(paths.len(), files, "{case}: {paths:?}");
        let want: Vec<Mount> = paths
            .iter()
            .map(|p| {
                (
                    format!("/etc/cloudspec/ess-system/{p}"),
                    Some(p.clone()),
                    true,
                )
            })
            .collect();
        assert_eq!(
            mounts, want,
            "{case}: one read-only mount per system file, its subPath the item's path, in item order; no mount of the whole volume"
        );
        let cov = coverage(&beside(&out));
        let note = entry(&cov, G, &format!("parts.{part}.package"))["note"]
            .as_str()
            .unwrap()
            .to_owned();
        assert!(
            note.contains("subPath") && note.contains("does not follow"),
            "{case}: {note}"
        );
        assert!(
            note.contains("rolls the pods"),
            "{case}: the digest in each ConfigMap's name rolls the pods: {note}"
        );
    }
    // The artifact form is one image volume mounted whole, with no subPath.
    let (r, out) = run(&fx(ARCH), &fx(ARTIFACT), "sub-path-artifact");
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let d = yaml(&out.join("deployment-ci-pool.yaml"));
    let (mounts, _) = system_mounts(&d);
    assert_eq!(
        mounts,
        [("/etc/cloudspec/ess-system".to_owned(), None, true)]
    );
}

#[test]
fn files_over_one_configmap_are_split_and_one_over_256_kib_needs_a_server_side_apply() {
    let dir = scratch("split");
    let sys = dir.join("pool");
    std::fs::create_dir_all(&sys).unwrap();
    for i in 0..3 {
        std::fs::write(sys.join(format!("part-{i}.yaml")), "a".repeat(600_000)).unwrap();
    }
    let b = binding_variant(&dir, "{directory: pool}", "{directory: ./pool}");
    let (r, out) = run(&fx(ARCH), &b, "split-out");
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let cms: Vec<String> = files(&out)
        .into_keys()
        .filter(|f| f.starts_with("configmap-ci-pool-system-"))
        .collect();
    assert_eq!(cms.len(), 3, "{cms:?}");
    for f in &cms {
        let cm = yaml(&out.join(f));
        let size: usize = cm["data"]
            .as_mapping()
            .unwrap()
            .iter()
            .map(|(k, v)| k.as_str().unwrap().len() + v.as_str().unwrap().len())
            .sum();
        assert!(size <= 1_000_000, "{f}: {size}");
    }
    let cov = coverage(&beside(&out));
    let note = entry(&cov, G, "parts.pool.package")["note"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(note.contains("server-side"), "{note}");
    assert!(note.contains("262144"), "{note}");
    // The same files give the same names; one changed byte gives new ones.
    let (_, again) = run(&fx(ARCH), &b, "split-again");
    let same: Vec<String> = files(&again)
        .into_keys()
        .filter(|f| f.starts_with("configmap-ci-pool-system-"))
        .collect();
    assert_eq!(same, cms);
    std::fs::write(sys.join("part-0.yaml"), "b".repeat(600_000)).unwrap();
    let (_, changed) = run(&fx(ARCH), &b, "split-changed");
    let other: Vec<String> = files(&changed)
        .into_keys()
        .filter(|f| f.starts_with("configmap-ci-pool-system-"))
        .collect();
    assert_eq!(other.len(), 3);
    assert!(other.iter().all(|f| !cms.contains(f)), "{other:?}");
}

#[test]
fn system_files_over_the_total_are_refused_by_name() {
    let dir = scratch("large");
    let sys = dir.join("pool");
    std::fs::create_dir_all(&sys).unwrap();
    for i in 0..9 {
        std::fs::write(sys.join(format!("part-{i}.yaml")), "a".repeat(990_000)).unwrap();
    }
    let b = binding_variant(&dir, "{directory: pool}", "{directory: ./pool}");
    let (r, out) = run(&fx(ARCH), &b, "large-out");
    assert_eq!(r.status.code(), Some(1));
    let cov = coverage(&beside(&out));
    assert_eq!(
        refused(&cov),
        [(
            "parts.pool.package".to_owned(),
            "ess_system_files_too_large".to_owned()
        )]
    );
    let note = entry(&cov, G, "parts.pool.package")["note"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(
        note.contains("8910000") && note.contains("8388608"),
        "{note}"
    );
}

#[test]
fn a_missing_directory_is_refused_by_name() {
    let dir = scratch("missing");
    let b = binding_variant(&dir, "{directory: pool}", "{directory: ./nowhere}");
    let (r, out) = run(&fx(ARCH), &b, "missing-out");
    assert_eq!(r.status.code(), Some(1));
    assert_eq!(
        refused(&coverage(&beside(&out))),
        [(
            "parts.pool.package".to_owned(),
            "ess_system_files_unreadable".to_owned()
        )]
    );
}

#[test]
fn the_artifact_form_mounts_an_image_volume_by_digest() {
    let (r, out) = run(&fx(ARCH), &fx(ARTIFACT), "image-volume");
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let d = yaml(&out.join("deployment-ci-pool.yaml"));
    let vol = &d["spec"]["template"]["spec"]["volumes"][0];
    assert_eq!(
        vol["image"]["reference"].as_str(),
        Some("registry.example/pool-system@sha256:00000000000000000000000000000000000000000000000000000000000000f1")
    );
    assert!(
        !files(&out).keys().any(|f| f.starts_with("configmap-")),
        "no ConfigMap in the artifact form"
    );
    // A binding value of a configuration entry wins over the part's.
    assert!(env(container(&d)).contains(&("queue_limit".into(), "250".into())));
    let cov = coverage(&beside(&out));
    let note = entry(&cov, G, "parts.pool.package")["note"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(
        note.contains("system files artifact") && note.contains("image volume"),
        "{note}"
    );
    assert!(note.contains("Kubernetes 1.33"), "{note}");
}

#[test]
fn without_the_runtime_image_by_digest_generate_refuses_by_name() {
    let dir = scratch("no-digest");
    let b = binding_variant(
        &dir,
        "    image: registry.example/ess-runtime@sha256:00000000000000000000000000000000000000000000000000000000000000e5\n    port: 8080",
        "    image: registry.example/ess-runtime:1.0\n    port: 8080",
    );
    let (r, out) = run(&fx(ARCH), &b, "no-digest-out");
    assert_eq!(r.status.code(), Some(1));
    assert_eq!(std::fs::read_dir(&out).map(|d| d.count()).unwrap_or(0), 0);
    assert_eq!(
        refused(&coverage(&beside(&out))),
        [(
            "parts.pool.ports[1]".to_owned(),
            "ess_runtime_unbound".to_owned()
        )]
    );
}

#[test]
fn a_required_configuration_entry_without_a_value_is_refused_by_name() {
    let dir = scratch("unbound-config");
    let b = binding_variant(&dir, "    configuration: {region: eu-west}\n", "");
    let (r, out) = run(&fx(ARCH), &b, "unbound-config-out");
    assert_eq!(r.status.code(), Some(1));
    assert_eq!(
        refused(&coverage(&beside(&out))),
        [(
            "parts.pool.configuration[1]".to_owned(),
            "ess_configuration_unbound".to_owned()
        )]
    );
    let b = binding_variant(&dir, "{region: eu-west}", "{region: 7}");
    let (_, out) = run(&fx(ARCH), &b, "typed-config-out");
    assert_eq!(
        refused(&coverage(&beside(&out))),
        [(
            "binding.ess_runtime.pool.configuration.region".to_owned(),
            "ess_configuration_binding_value".to_owned()
        )]
    );
}

#[test]
fn the_trusted_caller_comes_from_the_binding_by_name_and_never_as_a_value() {
    let dir = scratch("caller");
    // A value in the binding is refused, and the value is written nowhere.
    let secret = "made-up-caller-token-41";
    let b = binding_variant(
        &dir,
        "secret: pool-trusted-caller}",
        &format!("secret: pool-trusted-caller, value: {secret}}}"),
    );
    let (r, out) = run(&fx(ARCH), &b, "value-out");
    assert_eq!(r.status.code(), Some(1));
    let cov_text = std::fs::read_to_string(beside(&out)).unwrap();
    assert!(!cov_text.contains(secret), "the value reaches the coverage");
    assert!(!String::from_utf8_lossy(&r.stderr).contains(secret));
    assert_eq!(
        refused(&coverage(&beside(&out))),
        [(
            "binding.ess_runtime.pool.trusted_caller".to_owned(),
            "ess_trusted_caller_value".to_owned()
        )]
    );
    // A Secret the part does not declare is refused: every Secret a manifest names is declared.
    let b = binding_variant(
        &dir,
        "secret: pool-trusted-caller}",
        "secret: other-caller}",
    );
    let (_, out) = run(&fx(ARCH), &b, "undeclared-out");
    assert_eq!(
        refused(&coverage(&beside(&out))),
        [(
            "binding.ess_runtime.pool.trusted_caller".to_owned(),
            "ess_trusted_caller_unbound".to_owned()
        )]
    );
    // No trusted caller at all is refused.
    let b = binding_variant(
        &dir,
        "    trusted_caller: {caller_header: X-Example-Caller, secret_header: X-Example-Secret, secret: pool-trusted-caller}\n",
        "",
    );
    let (_, out) = run(&fx(ARCH), &b, "none-out");
    assert_eq!(
        refused(&coverage(&beside(&out))),
        [(
            "binding.ess_runtime.pool.trusted_caller".to_owned(),
            "ess_trusted_caller_unbound".to_owned()
        )]
    );
    // The golden sets name each Secret by reference and hold no Secret object.
    for set in ["kubernetes/ess-directory", "kubernetes/ess-artifact"] {
        for (f, bytes) in files(&fixtures().join(set)) {
            let text = String::from_utf8(bytes).unwrap();
            assert!(!text.contains("kind: Secret"), "{set}/{f}");
        }
        ok(&[
            "check",
            "kubernetes",
            "--dir",
            &fx(set),
            "--declared",
            &fx(ARCH),
        ]);
    }
}

/// The refusal of the pool's trusted caller under the binding `b`: its rule and note.
fn caller_refusal(b: &str, name: &str) -> (String, String) {
    let (r, out) = run(&fx(ARCH), b, name);
    assert_eq!(r.status.code(), Some(1), "{name}");
    assert_eq!(
        std::fs::read_dir(&out).map(|d| d.count()).unwrap_or(0),
        0,
        "{name}: nothing written"
    );
    let cov = coverage(&beside(&out));
    let got = refused(&cov);
    assert_eq!(got.len(), 1, "{name}: {got:?}");
    assert_eq!(
        got[0].0, "binding.ess_runtime.pool.trusted_caller",
        "{name}"
    );
    let note = entry(&cov, G, "binding.ess_runtime.pool.trusted_caller")["note"]
        .as_str()
        .unwrap()
        .to_owned();
    (got[0].1.clone(), note)
}

#[test]
fn the_caller_and_the_secret_go_by_two_headers_and_the_secret_by_reference() {
    let (r, out) = run(&fx(ARCH), &fx(DIRECTORY), "two-headers");
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    for part in ["pool", "ledger"] {
        let d = yaml(&out.join(format!("deployment-ci-{part}.yaml")));
        let c = container(&d);
        let names: Vec<String> = env(c).into_iter().map(|(k, _)| k).collect();
        for k in [
            "CLOUDSPEC_ESS_CALLER_HEADER",
            "CLOUDSPEC_ESS_SECRET_HEADER",
            "CLOUDSPEC_ESS_TRUSTED_CALLER_TOKEN",
        ] {
            assert_eq!(
                names.iter().filter(|n| *n == k).count(),
                1,
                "{part}: {k} once: {names:?}"
            );
        }
        assert!(
            !names
                .iter()
                .any(|n| n == "CLOUDSPEC_ESS_TRUSTED_CALLER_HEADER"),
            "{part}: the one-header variable is gone: {names:?}"
        );
        // The secret is a reference, never a value.
        let token = c["env"]
            .as_sequence()
            .unwrap()
            .iter()
            .find(|e| e["name"].as_str() == Some("CLOUDSPEC_ESS_TRUSTED_CALLER_TOKEN"))
            .unwrap();
        assert!(token.get("value").is_none(), "{part}: {token:?}");
        assert!(token["valueFrom"]["secretKeyRef"].is_mapping(), "{part}");
    }
    // The coverage names both headers and says that these manifests hold no proxy: what fronts
    // the runtime strips client-sent copies of both and sets them.
    let cov = coverage(&beside(&out));
    let e = entry(&cov, G, "binding.ess_runtime.pool.trusted_caller");
    let to = e["to"].as_str().unwrap();
    for k in [
        "CLOUDSPEC_ESS_CALLER_HEADER",
        "CLOUDSPEC_ESS_SECRET_HEADER",
        "CLOUDSPEC_ESS_TRUSTED_CALLER_TOKEN",
    ] {
        assert!(to.contains(k), "{to}");
    }
    let note = e["note"].as_str().unwrap();
    for want in [
        "X-Example-Caller",
        "X-Example-Secret",
        "JSON object",
        "actor",
        "no proxy",
        "strip",
        "client",
        "set",
        "403",
    ] {
        assert!(note.contains(want), "{want:?}: {note}");
    }
}

#[test]
fn the_earlier_one_header_field_is_refused_by_name_with_the_new_fields() {
    let dir = scratch("old-header");
    let b = binding_variant(
        &dir,
        "{caller_header: X-Example-Caller, secret_header: X-Example-Secret, secret: pool-trusted-caller}",
        "{header: X-Example-Secret, secret: pool-trusted-caller}",
    );
    let (rule, note) = caller_refusal(&b, "old-header-out");
    assert_eq!(rule, "ess_trusted_caller_unbound");
    for want in ["header", "caller_header", "secret_header"] {
        assert!(note.contains(want), "{want}: {note}");
    }
    // Beside the new fields too.
    let b = binding_variant(
        &dir,
        "secret_header: X-Example-Secret,",
        "secret_header: X-Example-Secret, header: X-Example-Secret,",
    );
    let (rule, _) = caller_refusal(&b, "old-header-beside-out");
    assert_eq!(rule, "ess_trusted_caller_unbound");
}

#[test]
fn both_headers_are_http_field_names_and_differ() {
    let dir = scratch("header-names");
    for (case, from, to) in [
        ("no-caller-header", "caller_header: X-Example-Caller, ", ""),
        ("no-secret-header", "secret_header: X-Example-Secret, ", ""),
        (
            "caller-not-a-field-name",
            "caller_header: X-Example-Caller",
            "caller_header: X Example Caller",
        ),
        (
            "secret-not-a-field-name",
            "secret_header: X-Example-Secret",
            "secret_header: \"X-Example:Secret\"",
        ),
        (
            "same",
            "secret_header: X-Example-Secret",
            "secret_header: X-Example-Caller",
        ),
        (
            "same-but-case",
            "secret_header: X-Example-Secret",
            "secret_header: x-example-caller",
        ),
    ] {
        let b = binding_variant(&dir, from, to);
        let (rule, note) = caller_refusal(&b, &format!("{case}-out"));
        assert_eq!(rule, "ess_trusted_caller_unbound", "{case}: {note}");
        assert!(
            note.contains("caller_header") && note.contains("secret_header"),
            "{case}: {note}"
        );
    }
}

#[test]
fn a_binding_entry_for_no_ess_system_part_is_a_loss() {
    let dir = scratch("stray");
    let b = binding_variant(
        &dir,
        "ess_runtime:\n",
        "ess_runtime:\n  worker: {port: 1}\n",
    );
    let (r, out) = run(&fx(ARCH), &b, "stray-out");
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let cov = coverage(&beside(&out));
    let e = entry(&cov, G, "binding.ess_runtime.worker");
    assert_eq!(e["status"], "mapped_with_loss");
}

const RELAY: &str =
    "registry.example/relay@sha256:6666666666666666666666666666666666666666666666666666666666666666";

#[test]
fn a_part_beside_the_runtime_is_a_further_container_of_its_pod() {
    for (case, binding) in [("beside-dir", DIRECTORY), ("beside-art", ARTIFACT)] {
        let (r, out) = run(&fx(ARCH), &fx(binding), case);
        assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
        let d = yaml(&out.join("deployment-ci-pool.yaml"));
        let cs = d["spec"]["template"]["spec"]["containers"]
            .as_sequence()
            .unwrap();
        let names: Vec<&str> = cs.iter().map(|c| c["name"].as_str().unwrap()).collect();
        assert_eq!(
            names,
            ["pool", "relay", "dialer"],
            "{case}: the runtime, then the parts beside it in their order"
        );
        let c = &cs[1];
        assert_eq!(c["image"].as_str(), Some(RELAY), "{case}");
        let args: Vec<&str> = c["args"]
            .as_sequence()
            .unwrap()
            .iter()
            .map(|a| a.as_str().unwrap())
            .collect();
        assert_eq!(args, ["--inbox", "8091"], "{case}");
        assert_eq!(
            env(c),
            [
                ("RELAY_MODE", "forward"),
                ("RELAY_KEY", "secret relay-key key key"),
            ]
            .map(|(a, b)| (a.to_owned(), b.to_owned())),
            "{case}"
        );
        assert_eq!(
            c["readinessProbe"]["httpGet"]["path"].as_str(),
            Some("/ready"),
            "{case}"
        );
        assert_eq!(c["readinessProbe"]["httpGet"]["port"], Y::from(8081u64));
        let ports: Vec<&Y> = c["ports"]
            .as_sequence()
            .unwrap()
            .iter()
            .map(|p| &p["containerPort"])
            .collect();
        assert_eq!(
            ports,
            [&Y::from(8081u64)],
            "{case}: no containerPort on loopback"
        );
        // The secret file: a pod volume of the part, mounted in its container alone.
        let mount = c["volumeMounts"]
            .as_sequence()
            .unwrap()
            .iter()
            .find(|m| m["mountPath"].as_str() == Some("/etc/relay/tls"))
            .unwrap_or_else(|| panic!("{case}: {c:?}"));
        let vol = mount["name"].as_str().unwrap();
        let pod_vol = d["spec"]["template"]["spec"]["volumes"]
            .as_sequence()
            .unwrap()
            .iter()
            .find(|v| v["name"].as_str() == Some(vol))
            .unwrap_or_else(|| panic!("{case}: no pod volume {vol}"));
        assert_eq!(pod_vol["secret"]["secretName"].as_str(), Some("relay-tls"));
        assert!(
            !container(&d)["volumeMounts"]
                .as_sequence()
                .unwrap()
                .iter()
                .any(|m| m["name"].as_str() == Some(vol)),
            "{case}: the runtime does not mount the relay's secret"
        );
        // No workload or Service of its own.
        for f in ["deployment-ci-relay.yaml", "service-ci-relay.yaml"] {
            assert!(!out.join(f).exists(), "{case}: {f}");
        }
        let cov = coverage(&beside(&out));
        let e = entry(&cov, G, "parts.relay");
        assert_eq!(e["status"], "mapped", "{case}: {e:#}");
        assert_eq!(e["to"], "Deployment ci/pool containers[1]", "{case}");
        // The manifest check accepts the set against the architecture.
        ok(&[
            "check",
            "kubernetes",
            "--dir",
            out.to_str().unwrap(),
            "--declared",
            &fx(ARCH),
        ]);
    }
}

#[test]
fn a_port_the_beside_part_serves_on_every_address_is_a_port_of_the_runtimes_service() {
    let (r, out) = run(&fx(ARCH), &fx(DIRECTORY), "beside-service");
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let s = yaml(&out.join("service-ci-pool.yaml"));
    let ports: Vec<(&str, u64, u64)> = s["spec"]["ports"]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|p| {
            (
                p["name"].as_str().unwrap(),
                p["port"].as_u64().unwrap(),
                p["targetPort"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        ports,
        [("pool", 8080, 8080), ("relay-feed", 8081, 8081)],
        "the runtime's port, then the relay's on every address, named after the part and the port; none for the port on loopback"
    );
    // The worker's link to the relay reaches the pool's Service and is allowed on that port.
    let cov = coverage(&beside(&out));
    assert_eq!(entry(&cov, G, "links[1]")["to"], "Service pool");
    let np = yaml(&out.join("networkpolicy-ci-allow-pool.yaml"));
    let ingress = np["spec"]["ingress"].as_sequence().unwrap();
    let from_worker = ingress
        .iter()
        .find(|r| {
            r["from"][0]["podSelector"]["matchLabels"]["app.kubernetes.io/name"].as_str()
                == Some("worker")
                && r["ports"]
                    .as_sequence()
                    .is_some_and(|ps| ps.iter().any(|p| p["port"].as_u64() == Some(8081)))
        })
        .unwrap_or_else(|| panic!("no rule from worker on 8081: {np:?}"));
    assert_eq!(from_worker["ports"].as_sequence().unwrap().len(), 1);
    let text = std::fs::read_to_string(out.join("networkpolicy-ci-allow-pool.yaml")).unwrap();
    assert!(
        !text.contains("8091"),
        "no rule for the port on loopback: {text}"
    );
    assert!(
        !out.join("networkpolicy-ci-allow-relay.yaml").exists(),
        "the relay's rules are the pool's pod's"
    );
    let w = std::fs::read_to_string(out.join("networkpolicy-ci-allow-worker.yaml")).unwrap();
    let w: Y = serde_norway::from_str(&w).unwrap();
    assert!(
        w["spec"]["egress"]
            .as_sequence()
            .unwrap()
            .iter()
            .any(
                |r| r["to"][0]["podSelector"]["matchLabels"]["app.kubernetes.io/name"].as_str()
                    == Some("pool")
                    && r["ports"][0]["port"].as_u64() == Some(8081)
            ),
        "the worker's egress to the relay goes to the pool's pods: {w:?}"
    );
}

/// The egress rules of a NetworkPolicy as `(cidr, port)`, a rule to no `ipBlock` as `("", 0)`.
fn egress_blocks(np: &Y) -> Vec<(String, u64)> {
    np["spec"]["egress"]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|r| {
            (
                r["to"][0]["ipBlock"]["cidr"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned(),
                r["ports"][0]["port"].as_u64().unwrap_or_default(),
            )
        })
        .collect()
}

#[test]
fn the_egress_of_the_runtime_and_of_a_part_beside_it_are_rules_of_the_runtimes_pod() {
    // The example gives the pool and the relay beside it one egress entry each.
    let (r, out) = run(&fx(ARCH), &fx(DIRECTORY), "beside-egress");
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let np = yaml(&out.join("networkpolicy-ci-allow-pool.yaml"));
    assert_eq!(
        egress_blocks(&np),
        [
            ("198.51.100.0/24".to_owned(), 443),
            ("203.0.113.10/32".to_owned(), 8443),
            (String::new(), 53),
        ],
        "the pool's egress, then the relay's, then DNS, in the one policy of their pod: {np:?}"
    );
    assert!(
        !out.join("networkpolicy-ci-allow-relay.yaml").exists(),
        "the relay has no policy of its own"
    );
    let d = yaml(&out.join("deployment-ci-pool.yaml"));
    assert_eq!(
        d["spec"]["template"]["metadata"]["annotations"]["egress.cloudspec/destinations"].as_str(),
        Some("198.51.100.0/24:443,203.0.113.10:8443"),
        "the pod's egress annotation names both parts' destinations"
    );
    let cov = coverage(&beside(&out));
    assert_eq!(
        entry(&cov, G, "parts.pool.egress[0]")["to"],
        "NetworkPolicy ci/allow-pool egress[0]"
    );
    assert_eq!(
        entry(&cov, G, "parts.relay.egress[0]")["to"],
        "NetworkPolicy ci/allow-pool egress[1]"
    );
    // The declared check of the directory accepts the policy and the annotation.
    ok(&[
        "check",
        "kubernetes",
        "--dir",
        out.to_str().unwrap(),
        "--declared",
        &fx(ARCH),
    ]);

    // A port of the part beside with no bind is served on every address, as `bind: all`.
    let dir = scratch("beside-no-bind");
    let text = std::fs::read_to_string(fx(ARCH)).unwrap();
    let from = "{port: 8081, bind: all, name: feed}";
    assert!(text.contains(from), "{from}");
    std::fs::write(
        dir.join("arch.yaml"),
        text.replacen(from, "{tcp: 8081, name: feed}", 1),
    )
    .unwrap();
    std::fs::copy(
        fx("architectures/job_queue.contract.yaml"),
        dir.join("job_queue.contract.yaml"),
    )
    .unwrap();
    let (r, out) = run(
        dir.join("arch.yaml").to_str().unwrap(),
        &fx(DIRECTORY),
        "beside-no-bind-out",
    );
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let s = yaml(&out.join("service-ci-pool.yaml"));
    assert!(
        s["spec"]["ports"]
            .as_sequence()
            .unwrap()
            .iter()
            .any(|p| p["name"].as_str() == Some("relay-feed")),
        "{s:?}"
    );
    let np = yaml(&out.join("networkpolicy-ci-allow-pool.yaml"));
    assert!(
        np["spec"]["ingress"]
            .as_sequence()
            .unwrap()
            .iter()
            .any(|r| r.get("from").is_none() && r["ports"][0]["port"].as_u64() == Some(8081)),
        "the port with no bind is open as declared ingress of the pool's pod: {np:?}"
    );
}

#[test]
fn an_egress_entry_of_the_runtime_with_no_destination_is_refused_by_name() {
    let dir = scratch("ess-egress-form");
    let text = std::fs::read_to_string(fx(ARCH)).unwrap();
    let from = "'198.51.100.0/24:443'";
    assert!(text.contains(from), "{from}");
    std::fs::write(dir.join("arch.yaml"), text.replacen(from, "{port: 443}", 1)).unwrap();
    std::fs::copy(
        fx("architectures/job_queue.contract.yaml"),
        dir.join("job_queue.contract.yaml"),
    )
    .unwrap();
    let (r, out) = run(
        dir.join("arch.yaml").to_str().unwrap(),
        &fx(DIRECTORY),
        "ess-egress-form-out",
    );
    assert!(!r.status.success());
    let cov = coverage(&beside(&out));
    assert!(
        refused(&cov).contains(&("parts.pool.egress".to_owned(), "egress_form".to_owned())),
        "{:?}",
        refused(&cov)
    );
}

/// The pool's trusted caller in the directory-form binding; an `events` entry goes after it.
const POOL_CALLER: &str = "    trusted_caller: {caller_header: X-Example-Caller, secret_header: X-Example-Secret, secret: pool-trusted-caller}\n";

/// A copy of the directory-form binding with `events` on the pool, the pool's system files
/// those of `pool` (else the fixture's), each other directory by its absolute path.
fn events_binding(dir: &Path, events: &str, pool: Option<&Path>) -> String {
    let text = std::fs::read_to_string(fx(DIRECTORY)).unwrap();
    let mut text = text.replacen(
        POOL_CALLER,
        &format!("{POOL_CALLER}    events: {events}\n"),
        1,
    );
    for d in ["pool", "ledger"] {
        let abs = match (d, pool) {
            ("pool", Some(p)) => p.to_path_buf(),
            _ => fixtures().join("ess").join(d),
        };
        text = text.replace(
            &format!("{{directory: {d}}}"),
            &format!("{{directory: {}}}", abs.display()),
        );
    }
    let path = dir.join("binding.yaml");
    std::fs::write(&path, text).unwrap();
    path.to_string_lossy().into_owned()
}

/// System files of the domain pool that declare the event `example.pool.JobQueued`.
fn system_with_event(dir: &Path) -> PathBuf {
    let sys = dir.join("pool-events");
    std::fs::create_dir_all(sys.join("domains")).unwrap();
    std::fs::copy(
        fixtures().join("ess/pool/system.yaml"),
        sys.join("system.yaml"),
    )
    .unwrap();
    let domain = std::fs::read_to_string(fixtures().join("ess/pool/domains/pool.yaml")).unwrap();
    std::fs::write(
        sys.join("domains/pool.yaml"),
        format!(
            "{domain}\nevents:\n  - name: example.pool.JobQueued\n    summary: A job was queued.\n"
        ),
    )
    .unwrap();
    sys
}

/// The one refusal of a run: its object, rule and note; nothing is written.
fn one_refusal(b: &str, name: &str) -> (String, String, String) {
    one_refusal_in(&fx(ARCH), b, name)
}

/// [`one_refusal`] of the architecture `arch`.
fn one_refusal_in(arch: &str, b: &str, name: &str) -> (String, String, String) {
    let (r, out) = run(arch, b, name);
    assert_eq!(r.status.code(), Some(1), "{name}");
    assert_eq!(
        std::fs::read_dir(&out).map(|d| d.count()).unwrap_or(0),
        0,
        "{name}: nothing written"
    );
    let cov = coverage(&beside(&out));
    let got = refused(&cov);
    assert_eq!(got.len(), 1, "{name}: {got:?}");
    let note = entry(&cov, G, &got[0].0)["note"]
        .as_str()
        .unwrap()
        .to_owned();
    (got[0].0.clone(), got[0].1.clone(), note)
}

#[test]
fn without_state_an_events_entry_is_refused_naming_the_state_field() {
    let dir = scratch("events-durable");
    let sys = system_with_event(&dir);
    for (case, events, list) in [
        (
            "named",
            "{to: {part: relay, port: inbox, path: /inbox}, events: [example.pool.JobQueued], timeout_ms: 2000}",
            "example.pool.JobQueued",
        ),
        (
            "every",
            "{to: {part: relay, port: 8091, path: /inbox}, events: \"*\", timeout_ms: 2000}",
            "*",
        ),
    ] {
        let b = events_binding(&dir, events, Some(&sys));
        let (object, rule, note) = one_refusal(&b, &format!("durable-{case}"));
        assert_eq!(object, "binding.ess_runtime.pool.events", "{case}");
        assert_eq!(rule, "ess_events_state_not_durable", "{case}: {note}");
        // The note names what the runtime would be told, and why it is not.
        for want in [
            "CLOUDSPEC_ESS_EVENTS_URL=http://127.0.0.1:8091/inbox".to_owned(),
            format!("CLOUDSPEC_ESS_EVENTS={list}"),
            "CLOUDSPEC_ESS_EVENTS_TIMEOUT_MS=2000".to_owned(),
            "durable".to_owned(),
            "no volume".to_owned(),
            "binding.ess_runtime.pool.state".to_owned(),
            "{size, storage_class?}".to_owned(),
        ] {
            assert!(note.contains(&want), "{case}: {want:?}: {note}");
        }
    }
    // Without timeout_ms the variable is not named.
    let b = events_binding(
        &dir,
        "{to: {part: relay, port: inbox}, events: \"*\"}",
        Some(&sys),
    );
    let (_, rule, note) = one_refusal(&b, "durable-no-timeout");
    assert_eq!(rule, "ess_events_state_not_durable");
    assert!(
        note.contains("CLOUDSPEC_ESS_EVENTS_URL=http://127.0.0.1:8091/"),
        "the path defaults to /: {note}"
    );
    assert!(!note.contains("CLOUDSPEC_ESS_EVENTS_TIMEOUT_MS"), "{note}");
}

#[test]
fn an_events_entry_is_refused_by_name_for_each_fault() {
    let dir = scratch("events-faults");
    let sys = system_with_event(&dir);
    let good_to = "{part: relay, port: inbox, path: /inbox}";
    for (case, events, want) in [
        (
            "consumer-not-beside",
            "{to: {part: worker, port: inbox}, events: \"*\"}".to_owned(),
            "ess_events_consumer",
        ),
        (
            "consumer-no-part",
            "{to: {part: nowhere, port: inbox}, events: \"*\"}".to_owned(),
            "ess_events_consumer",
        ),
        (
            "port-on-every-address",
            "{to: {part: relay, port: feed}, events: \"*\"}".to_owned(),
            "ess_events_consumer",
        ),
        (
            "port-on-every-address-by-number",
            "{to: {part: relay, port: 8081}, events: \"*\"}".to_owned(),
            "ess_events_consumer",
        ),
        (
            "port-not-served",
            "{to: {part: relay, port: 9999}, events: \"*\"}".to_owned(),
            "ess_events_consumer",
        ),
        (
            "empty-list",
            format!("{{to: {good_to}, events: []}}"),
            "ess_events_form",
        ),
        ("no-events", format!("{{to: {good_to}}}"), "ess_events_form"),
        ("no-to", "{events: \"*\"}".to_owned(), "ess_events_form"),
        (
            "timeout-zero",
            format!("{{to: {good_to}, events: \"*\", timeout_ms: 0}}"),
            "ess_events_form",
        ),
        (
            "timeout-over",
            format!("{{to: {good_to}, events: \"*\", timeout_ms: 30001}}"),
            "ess_events_form",
        ),
        (
            "path-not-absolute",
            "{to: {part: relay, port: inbox, path: inbox}, events: \"*\"}".to_owned(),
            "ess_events_form",
        ),
        (
            "unknown-field",
            format!("{{to: {good_to}, events: \"*\", retries: 3}}"),
            "ess_events_form",
        ),
        (
            "unpublished",
            format!("{{to: {good_to}, events: [example.pool.JobQueued, example.pool.JobLost]}}"),
            "ess_events_unpublished",
        ),
    ] {
        let b = events_binding(&dir, &events, Some(&sys));
        let (object, rule, note) = one_refusal(&b, case);
        assert_eq!(object, "binding.ess_runtime.pool.events", "{case}");
        assert_eq!(rule, want, "{case}: {note}");
        if case == "unpublished" {
            assert!(note.contains("example.pool.JobLost"), "{note}");
            assert!(!note.contains("JobQueued is"), "{note}");
        }
    }
    // Both bounds of the timeout are in range: the next refusal is the state's.
    for t in [1, 30000] {
        let b = events_binding(
            &dir,
            &format!("{{to: {good_to}, events: \"*\", timeout_ms: {t}}}"),
            Some(&sys),
        );
        let (_, rule, _) = one_refusal(&b, &format!("timeout-{t}"));
        assert_eq!(rule, "ess_events_state_not_durable", "{t}");
    }
}

/// The fixed path the runtime's state directory is mounted at.
const STATE_DIR: &str = "/var/lib/cloudspec/state";

/// The container of a Deployment's pod by name.
fn container_named<'a>(d: &'a Y, name: &str) -> &'a Y {
    d["spec"]["template"]["spec"]["containers"]
        .as_sequence()
        .unwrap()
        .iter()
        .find(|c| c["name"].as_str() == Some(name))
        .unwrap_or_else(|| panic!("no container {name}"))
}

/// The mounts of a container as `(volume, mountPath, readOnly)`.
fn mounts(c: &Y) -> Vec<(String, String, bool)> {
    c["volumeMounts"]
        .as_sequence()
        .map(|ms| {
            ms.iter()
                .map(|m| {
                    (
                        m["name"].as_str().unwrap().to_owned(),
                        m["mountPath"].as_str().unwrap().to_owned(),
                        m.get("readOnly") == Some(&Y::Bool(true)),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn with_state_the_runtime_keeps_its_state_on_a_claim_mounted_read_write_in_one_pod() {
    for (case, binding, size, class) in [
        ("state-dir", DIRECTORY, "1Gi", None),
        ("state-art", ARTIFACT, "2Gi", Some("fast-local")),
    ] {
        let (r, out) = run(&fx(ARCH), &fx(binding), case);
        assert!(
            r.status.success(),
            "{case}: {}",
            String::from_utf8_lossy(&r.stderr)
        );
        // One claim of the size (and class when given), read-write once, named after the part.
        let pvc = yaml(&out.join("persistentvolumeclaim-ci-ledger-state.yaml"));
        assert_eq!(
            pvc["kind"].as_str(),
            Some("PersistentVolumeClaim"),
            "{case}"
        );
        assert_eq!(pvc["metadata"]["name"].as_str(), Some("ledger-state"));
        assert_eq!(pvc["metadata"]["namespace"].as_str(), Some("ci"));
        assert_eq!(
            pvc["spec"]["accessModes"],
            Y::Sequence(vec![Y::from("ReadWriteOnce")]),
            "{case}"
        );
        assert_eq!(
            pvc["spec"]["resources"]["requests"]["storage"].as_str(),
            Some(size),
            "{case}"
        );
        assert_eq!(
            pvc["spec"].get("storageClassName").and_then(Y::as_str),
            class,
            "{case}"
        );
        // One replica, replaced and never rolled, so two pods never hold the directory.
        let d = yaml(&out.join("deployment-ci-ledger.yaml"));
        assert_eq!(d["spec"]["replicas"], Y::from(1u64), "{case}");
        assert_eq!(
            d["spec"]["strategy"]["type"].as_str(),
            Some("Recreate"),
            "{case}"
        );
        let vol = d["spec"]["template"]["spec"]["volumes"]
            .as_sequence()
            .unwrap()
            .iter()
            .find(|v| v.get("persistentVolumeClaim").is_some())
            .unwrap_or_else(|| panic!("{case}: no claim volume"));
        assert_eq!(
            vol["persistentVolumeClaim"]["claimName"].as_str(),
            Some("ledger-state"),
            "{case}"
        );
        let vname = vol["name"].as_str().unwrap().to_owned();
        let runtime = container_named(&d, "ledger");
        let at: Vec<_> = mounts(runtime)
            .into_iter()
            .filter(|(n, ..)| *n == vname)
            .collect();
        assert_eq!(
            at,
            [(vname.clone(), STATE_DIR.to_owned(), false)],
            "{case}: mounted read-write at the fixed path"
        );
        assert!(
            env(runtime).contains(&("CLOUDSPEC_ESS_STATE_DIR".into(), STATE_DIR.into())),
            "{case}: {:?}",
            env(runtime)
        );
        // The part beside the runtime does not mount the state.
        assert!(
            !mounts(container_named(&d, "archive"))
                .iter()
                .any(|(n, ..)| *n == vname),
            "{case}"
        );
        // A part without state keeps its replicas and strategy and gets no claim.
        let p = yaml(&out.join("deployment-ci-pool.yaml"));
        assert_eq!(p["spec"]["replicas"], Y::from(2u64), "{case}");
        assert!(p["spec"].get("strategy").is_none(), "{case}");
        assert!(
            !env(container(&p))
                .iter()
                .any(|(k, _)| k == "CLOUDSPEC_ESS_STATE_DIR"),
            "{case}"
        );
        assert!(!out
            .join("persistentvolumeclaim-ci-pool-state.yaml")
            .exists());
        // The coverage names the claim, the mount, the variable and the strategy.
        let cov = coverage(&beside(&out));
        let e = entry(&cov, G, "binding.ess_runtime.ledger.state");
        assert_eq!(e["status"], "mapped", "{case}: {e:#}");
        let to = e["to"].as_str().unwrap();
        for want in [
            "PersistentVolumeClaim ci/ledger-state",
            "CLOUDSPEC_ESS_STATE_DIR",
            "Recreate",
        ] {
            assert!(to.contains(want), "{case}: {want:?}: {to}");
        }
        let note = e["note"].as_str().unwrap();
        for want in [
            STATE_DIR,
            "ReadWriteOnce",
            "one replica",
            size,
            "read-write",
        ] {
            assert!(note.contains(want), "{case}: {want:?}: {note}");
        }
        if let Some(c) = class {
            assert!(note.contains(c), "{case}: {note}");
        }
        // The manifest check accepts the set against the architecture.
        ok(&[
            "check",
            "kubernetes",
            "--dir",
            out.to_str().unwrap(),
            "--declared",
            &fx(ARCH),
        ]);
    }
}

/// The ledger's list of two consumers in the artifact-form binding.
const LEDGER_LIST: &str = "    events:\n    - {to: {part: archive, port: 8095}, events: [ledger.entries.EntryPosted], timeout_ms: 2000}\n    - {to: {part: audit-log, port: inbox, path: /audit}, events: \"*\"}\n";
/// The single form of the ledger's first consumer.
const LEDGER_SINGLE: &str = "    events: {to: {part: archive, port: 8095}, events: [ledger.entries.EntryPosted], timeout_ms: 2000}\n";

#[test]
fn with_state_an_events_entry_gives_the_runtime_its_consumer_and_its_events() {
    let dir = scratch("events-single");
    let art_single = variant_of(ARTIFACT, &dir, LEDGER_LIST, LEDGER_SINGLE);
    for (case, binding, want, absent) in [
        (
            "events-dir",
            fx(DIRECTORY),
            &[
                ("CLOUDSPEC_ESS_EVENTS_URL", "http://127.0.0.1:8095/events"),
                ("CLOUDSPEC_ESS_EVENTS", "*"),
            ][..],
            Some("CLOUDSPEC_ESS_EVENTS_TIMEOUT_MS"),
        ),
        (
            "events-art",
            art_single,
            &[
                ("CLOUDSPEC_ESS_EVENTS_URL", "http://127.0.0.1:8095/"),
                ("CLOUDSPEC_ESS_EVENTS", "ledger.entries.EntryPosted"),
                ("CLOUDSPEC_ESS_EVENTS_TIMEOUT_MS", "2000"),
            ][..],
            None,
        ),
    ] {
        let (r, out) = run(&fx(ARCH), &binding, case);
        assert!(
            r.status.success(),
            "{case}: {}",
            String::from_utf8_lossy(&r.stderr)
        );
        let d = yaml(&out.join("deployment-ci-ledger.yaml"));
        let got = env(container_named(&d, "ledger"));
        for (k, v) in want {
            assert!(
                got.contains(&((*k).to_owned(), (*v).to_owned())),
                "{case}: {k}={v}: {got:?}"
            );
        }
        if let Some(k) = absent {
            assert!(!got.iter().any(|(n, _)| n == k), "{case}: {got:?}");
        }
        let cov = coverage(&beside(&out));
        let e = entry(&cov, G, "binding.ess_runtime.ledger.events");
        assert_eq!(e["status"], "mapped", "{case}: {e:#}");
        let to = e["to"].as_str().unwrap();
        for (k, _) in want {
            assert!(to.contains(k), "{case}: {k}: {to}");
        }
        let note = e["note"].as_str().unwrap();
        for w in [
            "archive",
            "at least once",
            "binding.ess_runtime.ledger.state",
        ] {
            assert!(note.contains(w), "{case}: {w:?}: {note}");
        }
        // The single form writes no variable of the list form.
        assert!(
            !got.iter()
                .any(|(n, _)| n.starts_with("CLOUDSPEC_ESS_EVENTS_")
                    && !matches!(
                        n.as_str(),
                        "CLOUDSPEC_ESS_EVENTS_URL" | "CLOUDSPEC_ESS_EVENTS_TIMEOUT_MS"
                    )),
            "{case}: {got:?}"
        );
    }
}

/// The variables of the event delivery a container is given, in their order.
fn events_env(c: &Y) -> Vec<(String, String)> {
    env(c)
        .into_iter()
        .filter(|(n, _)| n.starts_with("CLOUDSPEC_ESS_EVENTS"))
        .collect()
}

/// What the ledger of the artifact-form binding is given for its two consumers.
const LEDGER_LIST_ENV: [(&str, &str); 6] = [
    ("CLOUDSPEC_ESS_EVENTS_CONSUMERS", "archive,audit-log"),
    ("CLOUDSPEC_ESS_EVENTS_ARCHIVE_URL", "http://127.0.0.1:8095/"),
    (
        "CLOUDSPEC_ESS_EVENTS_ARCHIVE_EVENTS",
        "ledger.entries.EntryPosted",
    ),
    ("CLOUDSPEC_ESS_EVENTS_ARCHIVE_TIMEOUT_MS", "2000"),
    (
        "CLOUDSPEC_ESS_EVENTS_AUDIT_LOG_URL",
        "http://127.0.0.1:8096/audit",
    ),
    ("CLOUDSPEC_ESS_EVENTS_AUDIT_LOG_EVENTS", "*"),
];

#[test]
fn a_list_of_consumers_gives_each_its_own_variables_and_never_the_single_form() {
    let (r, out) = run(&fx(ARCH), &fx(ARTIFACT), "events-list");
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let d = yaml(&out.join("deployment-ci-ledger.yaml"));
    // Exactly these, in this order: the consumers, then each consumer's variables; no variable
    // of the single form, and no timeout for the consumer that gives none.
    assert_eq!(
        events_env(container_named(&d, "ledger")),
        LEDGER_LIST_ENV.map(|(k, v)| (k.to_owned(), v.to_owned())),
    );
    // Both consumers are further containers of the ledger's pod.
    for c in ["archive", "audit-log"] {
        container_named(&d, c);
    }
    let cov = coverage(&beside(&out));
    let e = entry(&cov, G, "binding.ess_runtime.ledger.events");
    assert_eq!(e["status"], "mapped", "{e:#}");
    assert_eq!(e["to"], "env CLOUDSPEC_ESS_EVENTS_CONSUMERS", "{e:#}");
    let note = e["note"].as_str().unwrap();
    for w in [
        "archive,audit-log",
        "on its own",
        "at least once per consumer",
    ] {
        assert!(note.contains(w), "{w:?}: {note}");
    }
    for (i, part, name, vars) in [
        (
            0,
            "archive",
            "ARCHIVE",
            &["URL", "EVENTS", "TIMEOUT_MS"][..],
        ),
        (1, "audit-log", "AUDIT_LOG", &["URL", "EVENTS"][..]),
    ] {
        let e = entry(&cov, G, &format!("binding.ess_runtime.ledger.events[{i}]"));
        assert_eq!(e["status"], "mapped", "{i}: {e:#}");
        let want: Vec<String> = vars
            .iter()
            .map(|v| format!("CLOUDSPEC_ESS_EVENTS_{name}_{v}"))
            .collect();
        assert_eq!(e["to"], format!("env {}", want.join(", ")), "{i}");
        let note = e["note"].as_str().unwrap();
        for w in [part, "at least once", "binding.ess_runtime.ledger.state"] {
            assert!(note.contains(w), "{i}: {w:?}: {note}");
        }
    }
    ok(&[
        "check",
        "kubernetes",
        "--dir",
        out.to_str().unwrap(),
        "--declared",
        &fx(ARCH),
    ]);
}

#[test]
fn a_list_of_consumers_is_refused_by_name_at_the_consumer_for_each_fault() {
    let dir = scratch("events-list-faults");
    let sys = system_with_event(&dir);
    let good = "{to: {part: relay, port: inbox, path: /inbox}, events: \"*\"}";
    // The list itself.
    for (case, events) in [("no-consumer", "[]"), ("not-a-map", "[relay]")] {
        let b = events_binding(&dir, events, Some(&sys));
        let (object, rule, note) = one_refusal(&b, &format!("list-{case}"));
        let want = if case == "no-consumer" {
            "binding.ess_runtime.pool.events"
        } else {
            "binding.ess_runtime.pool.events[0]"
        };
        assert_eq!(object, want, "{case}");
        assert_eq!(rule, "ess_events_form", "{case}: {note}");
    }
    // Each consumer is checked as the single form is, and refused at its own index.
    for (case, second, want) in [
        (
            "consumer-not-beside",
            "{to: {part: worker, port: inbox}, events: \"*\"}",
            "ess_events_consumer",
        ),
        (
            "port-on-every-address",
            "{to: {part: relay, port: feed}, events: \"*\"}",
            "ess_events_consumer",
        ),
        (
            "port-not-served",
            "{to: {part: relay, port: 9999}, events: \"*\"}",
            "ess_events_consumer",
        ),
        (
            "empty-list",
            "{to: {part: relay, port: inbox}, events: []}",
            "ess_events_form",
        ),
        (
            "timeout-zero",
            "{to: {part: relay, port: inbox}, events: \"*\", timeout_ms: 0}",
            "ess_events_form",
        ),
        (
            "timeout-over",
            "{to: {part: relay, port: inbox}, events: \"*\", timeout_ms: 30001}",
            "ess_events_form",
        ),
        (
            "unknown-field",
            "{to: {part: relay, port: inbox}, events: \"*\", retries: 3}",
            "ess_events_form",
        ),
        (
            "unpublished",
            "{to: {part: relay, port: inbox}, events: [example.pool.JobLost]}",
            "ess_events_unpublished",
        ),
        // Two consumers on one part would be given one set of variables.
        (
            "same-part",
            "{to: {part: relay, port: 8091, path: /other}, events: \"*\"}",
            "ess_events_consumer",
        ),
    ] {
        let b = events_binding(&dir, &format!("[{good}, {second}]"), Some(&sys));
        let (object, rule, note) = one_refusal(&b, &format!("list-{case}"));
        assert_eq!(object, "binding.ess_runtime.pool.events[1]", "{case}");
        assert_eq!(rule, want, "{case}: {note}");
        if case == "same-part" {
            for w in ["CLOUDSPEC_ESS_EVENTS_RELAY_", "events[0]"] {
                assert!(note.contains(w), "{case}: {w:?}: {note}");
            }
        }
    }
    // A consumer that passes the rest without state: refused at its index, the note naming its
    // variables in the list form and never the single form.
    let b = events_binding(
        &dir,
        "[{to: {part: relay, port: inbox, path: /inbox}, events: [example.pool.JobQueued], timeout_ms: 2000}]",
        Some(&sys),
    );
    let (object, rule, note) = one_refusal(&b, "list-durable");
    assert_eq!(object, "binding.ess_runtime.pool.events[0]");
    assert_eq!(rule, "ess_events_state_not_durable", "{note}");
    for w in [
        "CLOUDSPEC_ESS_EVENTS_CONSUMERS=relay",
        "CLOUDSPEC_ESS_EVENTS_RELAY_URL=http://127.0.0.1:8091/inbox",
        "CLOUDSPEC_ESS_EVENTS_RELAY_EVENTS=example.pool.JobQueued",
        "CLOUDSPEC_ESS_EVENTS_RELAY_TIMEOUT_MS=2000",
        "binding.ess_runtime.pool.state",
    ] {
        assert!(note.contains(w), "{w:?}: {note}");
    }
    assert!(!note.contains("CLOUDSPEC_ESS_EVENTS_URL"), "{note}");
}

#[test]
fn the_goldens_show_the_claim_the_mount_the_strategy_and_the_variables() {
    for set in ["ess-directory", "ess-artifact"] {
        let dir = fixtures().join("kubernetes").join(set);
        assert!(
            dir.join("persistentvolumeclaim-ci-ledger-state.yaml")
                .exists(),
            "{set}: the claim"
        );
        let d = std::fs::read_to_string(dir.join("deployment-ci-ledger.yaml")).unwrap();
        for want in [
            "type: Recreate",
            "claimName: ledger-state",
            STATE_DIR,
            "CLOUDSPEC_ESS_STATE_DIR",
        ] {
            assert!(d.contains(want), "{set}: {want:?}");
        }
        let cov = coverage(
            &fixtures()
                .join("kubernetes")
                .join(format!("{set}.coverage.json")),
        );
        let st = entry(&cov, G, "binding.ess_runtime.ledger.state");
        let ev = entry(&cov, G, "binding.ess_runtime.ledger.events");
        let mut text = format!("{st} {ev}");
        // The directory form keeps the single consumer; the artifact form names two.
        let events: &[&str] = if set == "ess-directory" {
            &["CLOUDSPEC_ESS_EVENTS_URL", "CLOUDSPEC_ESS_EVENTS="]
        } else {
            for i in 0..2 {
                let e = entry(&cov, G, &format!("binding.ess_runtime.ledger.events[{i}]"));
                text.push_str(&format!(" {e}"));
            }
            &[
                "CLOUDSPEC_ESS_EVENTS_CONSUMERS=archive,audit-log",
                "CLOUDSPEC_ESS_EVENTS_ARCHIVE_URL=",
                "CLOUDSPEC_ESS_EVENTS_AUDIT_LOG_URL=",
            ]
        };
        for want in [
            "PersistentVolumeClaim ci/ledger-state",
            STATE_DIR,
            "Recreate",
            "CLOUDSPEC_ESS_STATE_DIR",
        ]
        .iter()
        .chain(events)
        {
            assert!(
                text.contains(want),
                "{set}: the coverage names {want:?}: {text}"
            );
        }
    }
    let dir = std::fs::read_to_string(
        fixtures().join("kubernetes/ess-directory/deployment-ci-ledger.yaml"),
    )
    .unwrap();
    let names = |d: &str| -> Vec<String> {
        d.lines()
            .filter_map(|l| l.trim().strip_prefix("- name: CLOUDSPEC_ESS_EVENTS"))
            .map(|n| format!("CLOUDSPEC_ESS_EVENTS{n}"))
            .collect()
    };
    assert_eq!(
        names(&dir),
        ["CLOUDSPEC_ESS_EVENTS_URL", "CLOUDSPEC_ESS_EVENTS"],
        "the single form alone"
    );
    // Each of the two consumers, and nothing of the single form.
    let art = std::fs::read_to_string(
        fixtures().join("kubernetes/ess-artifact/deployment-ci-ledger.yaml"),
    )
    .unwrap();
    assert_eq!(
        names(&art),
        LEDGER_LIST_ENV.map(|(k, _)| k.to_owned()),
        "the list form alone"
    );
    for (k, v) in LEDGER_LIST_ENV {
        assert!(
            art.contains(&format!("- name: {k}\n          value: {v}\n"))
                || art.contains(&format!("- name: {k}\n          value: '{v}'\n")),
            "{k}={v}: {art}"
        );
    }
    let pvc = std::fs::read_to_string(
        fixtures().join("kubernetes/ess-artifact/persistentvolumeclaim-ci-ledger-state.yaml"),
    )
    .unwrap();
    assert!(pvc.contains("storageClassName: fast-local"), "{pvc}");
}

/// The directory-form binding with the ledger's `state` written `state`.
fn state_binding(dir: &Path, state: &str) -> String {
    binding_variant(dir, "state: {size: 1Gi}", &format!("state: {state}"))
}

#[test]
fn a_state_entry_is_refused_by_name_for_each_fault() {
    let dir = scratch("state-faults");
    for (case, state, want) in [
        ("size-words", "{size: ten}", "ess_state_size"),
        ("size-unit", "{size: 10GB}", "ess_state_size"),
        ("size-signed", "{size: -1Gi}", "ess_state_size"),
        ("size-zero", "{size: 0Gi}", "ess_state_size"),
        ("size-two-points", "{size: 1.5.0Gi}", "ess_state_size"),
        ("size-space", "{size: 1 Gi}", "ess_state_size"),
        (
            "class-case",
            "{size: 1Gi, storage_class: Fast_Local}",
            "ess_state_storage_class",
        ),
        (
            "class-empty-label",
            "{size: 1Gi, storage_class: fast..local}",
            "ess_state_storage_class",
        ),
        ("no-size", "{storage_class: fast-local}", "ess_state_form"),
        ("unknown-field", "{size: 1Gi, mode: rw}", "ess_state_form"),
        ("not-a-map", "[1Gi]", "ess_state_form"),
    ] {
        let b = state_binding(&dir, state);
        let (object, rule, note) = one_refusal(&b, case);
        assert_eq!(object, "binding.ess_runtime.ledger.state", "{case}");
        assert_eq!(rule, want, "{case}: {note}");
        assert!(note.contains("{size, storage_class?}"), "{case}: {note}");
    }
    // Each Kubernetes quantity form is a size.
    for (case, size) in [
        ("binary", "500Mi"),
        ("fraction", "1.5Gi"),
        ("decimal", "10G"),
        ("exponent", "'1e9'"),
        ("plain", "1073741824"),
    ] {
        let b = state_binding(&dir, &format!("{{size: {size}}}"));
        let (r, out) = run(&fx(ARCH), &b, &format!("size-{case}"));
        assert!(
            r.status.success(),
            "{case}: {}",
            String::from_utf8_lossy(&r.stderr)
        );
        let pvc = yaml(&out.join("persistentvolumeclaim-ci-ledger-state.yaml"));
        assert_eq!(
            pvc["spec"]["resources"]["requests"]["storage"].as_str(),
            Some(size.trim_matches('\'')),
            "{case}"
        );
    }
}

/// `architectures/ess-system.yaml` with one text replaced, written into `dir` beside the
/// contract document it names.
fn arch_variant(dir: &Path, from: &str, to: &str) -> String {
    let text = std::fs::read_to_string(fx(ARCH)).unwrap();
    assert!(text.contains(from), "{from}");
    std::fs::write(dir.join("arch.yaml"), text.replacen(from, to, 1)).unwrap();
    std::fs::copy(
        fx("architectures/job_queue.contract.yaml"),
        dir.join("job_queue.contract.yaml"),
    )
    .unwrap();
    dir.join("arch.yaml").to_string_lossy().into_owned()
}

#[test]
fn a_part_with_state_runs_one_replica_and_never_varies_them() {
    let dir = scratch("state-replicas");
    // The pool runs two replicas and scales: with state it is refused at its replicas.
    let b = binding_variant(
        &dir,
        POOL_CALLER,
        &format!("{POOL_CALLER}    state: {{size: 1Gi}}\n"),
    );
    let (object, rule, note) = one_refusal(&b, "pool-two");
    assert_eq!(object, "parts.pool.replicas");
    assert_eq!(rule, "ess_state_replicas", "{note}");
    for want in ["2", "scale", "one runtime"] {
        assert!(note.contains(want), "{want:?}: {note}");
    }
    let ledger = "    needs:\n    - contract: ess_runtime\n    secrets: [ledger-trusted-caller]\n";
    for (case, add, object) in [
        ("three", "    replicas: 3\n", "parts.ledger.replicas"),
        (
            "varied",
            "    replicas: {value: 1, vary: [1, 2]}\n",
            "parts.ledger.replicas",
        ),
        (
            "scaled",
            "    scale: {min: 1, max: 3, signal: cloud.requests_per_second}\n",
            "parts.ledger.scale",
        ),
    ] {
        let sub = scratch(&format!("state-{case}"));
        let arch = arch_variant(&sub, ledger, &format!("{ledger}{add}"));
        let (got, rule, note) = one_refusal_in(&arch, &fx(DIRECTORY), case);
        assert_eq!(got, object, "{case}");
        assert_eq!(rule, "ess_state_replicas", "{case}: {note}");
    }
    // One replica written out is accepted.
    let sub = scratch("state-one");
    let arch = arch_variant(&sub, ledger, &format!("{ledger}    replicas: 1\n"));
    let (r, out) = run(&arch, &fx(DIRECTORY), "one");
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let d = yaml(&out.join("deployment-ci-ledger.yaml"));
    assert_eq!(d["spec"]["replicas"], Y::from(1u64));
}
