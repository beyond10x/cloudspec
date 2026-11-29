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
    let text = std::fs::read_to_string(fx(DIRECTORY)).unwrap();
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
