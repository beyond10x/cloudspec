//! `translate kubernetes` on Secret names a cluster allows and a DNS label does not hold
//! (`story:translate-secret-names`): a name with a dot, or over 63 characters, is written under a
//! derived label with a loss naming both; two names of one label are refused by name; a refused
//! object never drops the architecture. The input is `fixtures/kubernetes-in/secrets`, synthetic.

use std::path::Path;
use std::process::Output;

use serde_json::Value as Json;
use serde_norway::Value;
use sha2::{Digest, Sha256};

use super::{entries, y};
use crate::{cloudspec, coverage, files, fixtures, scratch};

const SECRETS: &str = "kubernetes-in/secrets";
const GOLDEN: &str = "cloudspec/kubernetes-secrets";

const DOTTED: &str = "app.yaml-web-config";
const LONG: &str =
    "service-a-database-user-credentials-generated-by-the-release-for-the-primary-database-pool";
const LONG_DOTTED: &str = "worker-values.yaml-batch-service-a-queue-consumer-connection-settings";
const ABSENT_DOTTED: &str = "tls.web.example-cert";

/// The label the story names: dots to `-`, and a name still over 63 characters cut to 54
/// characters, `-` and the first 8 hex digits of the SHA-256 of the original name.
fn label(original: &str) -> String {
    let dashed = original.replace('.', "-");
    if dashed.len() <= 63 {
        return dashed;
    }
    let hex: String = Sha256::digest(original.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    format!("{}-{}", &dashed[..54], &hex[..8])
}

/// `cloud.secrets.SecretName`: 1 to 63 lower-case letters, digits and `-`, no `-` at either end.
fn dns_label(x: &str) -> bool {
    (1..=63).contains(&x.len())
        && x.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !x.starts_with('-')
        && !x.ends_with('-')
}

/// `translate kubernetes --from <from> --out <scratch>/secrets.yaml`: the run, the output path,
/// the architecture when written and the coverage.
fn run(from: &Path, name: &str) -> (Output, std::path::PathBuf, Option<Value>, Json) {
    let out = scratch(name).join("secrets.yaml");
    let o = cloudspec(&[
        "translate",
        "kubernetes",
        "--from",
        from.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ]);
    let arch = out
        .is_file()
        .then(|| serde_norway::from_slice(&std::fs::read(&out).unwrap()).unwrap());
    let cov = coverage(&out.with_file_name("secrets.coverage.json"));
    (o, out, arch, cov)
}

/// The run on the fixture: exit 1 for the refused pair, the architecture written all the same.
fn secrets(name: &str) -> (Output, Value, Json) {
    let (o, _, arch, cov) = run(&fixtures().join(SECRETS), name);
    assert_eq!(
        o.status.code(),
        Some(1),
        "the colliding pair is refused, so the run exits 1:\n{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    let arch = arch.unwrap_or_else(|| {
        panic!(
            "the architecture of the rest is written:\n{}{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        )
    });
    (o, arch, cov)
}

fn entry<'a>(cov: &'a Json, object: &str) -> &'a Json {
    entries(cov)
        .into_iter()
        .find(|e| e["object"] == object)
        .unwrap_or_else(|| panic!("{object} is not in the coverage"))
}

#[test]
fn the_derived_labels_are_the_ones_the_story_names() {
    assert_eq!(label(DOTTED), "app-yaml-web-config");
    assert_eq!(LONG.len(), 90);
    assert_eq!(
        label(LONG),
        "service-a-database-user-credentials-generated-by-the-r-a096fbe4"
    );
    assert_eq!(
        label(LONG_DOTTED),
        "worker-values-yaml-batch-service-a-queue-consumer-conn-4015ed98"
    );
    for x in [DOTTED, LONG, LONG_DOTTED, ABSENT_DOTTED] {
        assert!(!dns_label(x), "{x} is no DNS label");
        assert!(dns_label(&label(x)), "{} is a DNS label", label(x));
    }
}

#[test]
fn secret_names_match_the_golden_architecture_and_coverage() {
    let (o, out, _, _) = run(&fixtures().join(SECRETS), "golden");
    assert_eq!(
        o.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&o.stderr)
    );
    assert_eq!(
        files(out.parent().unwrap()),
        files(&fixtures().join(GOLDEN))
    );
}

#[test]
fn a_dotted_or_long_secret_name_is_written_under_its_derived_label_in_every_reference() {
    let (_, a, _) = secrets("labels");
    let web = &a["parts"]["web"];
    assert_eq!(web["secrets"], y("[app-yaml-web-config]"), "envFrom");
    assert_eq!(
        web["environment"],
        y(&format!(
            "{{DB_USER: {{secret: {}, key: username}}, TOKEN: {{secret: plain-token}}}}",
            label(LONG)
        )),
        "env from a Secret key"
    );
    assert_eq!(
        web["secret_files"],
        y("[{secret: tls-web-example-cert, path: /etc/tls}]"),
        "a Secret volume"
    );
    let worker = &a["parts"]["worker"];
    assert_eq!(
        worker["environment"],
        y(&format!(
            "{{DB_PASSWORD: {{secret: {}, key: password}}}}",
            label(LONG)
        )),
        "one original gives one label in every workload"
    );
}

#[test]
fn every_derived_name_is_a_loss_entry_naming_the_kind_object_original_and_label() {
    let (_, _, cov) = secrets("losses");
    for (original, written_by) in [
        (DOTTED, "parts.web"),
        (LONG, "parts.web, parts.worker"),
        (ABSENT_DOTTED, "parts.web, parts.worker"),
        (LONG_DOTTED, "parts.worker"),
    ] {
        let e = entry(&cov, &format!("Secret apps/{original}"));
        assert_eq!(e["status"], "mapped_with_loss", "{e}");
        assert_eq!(e["to"], written_by, "{e}");
        assert_eq!(
            e["renamed"],
            serde_json::json!({"kind": "Secret", "original": original, "label": label(original)}),
            "{e}"
        );
        let note = e["note"].as_str().unwrap();
        assert!(
            note.contains(original) && note.contains(&label(original)),
            "{e}"
        );
    }
    let renamed: Vec<&str> = entries(&cov)
        .into_iter()
        .filter(|e| e.get("renamed").is_some())
        .map(|e| e["object"].as_str().unwrap())
        .collect();
    assert_eq!(
        renamed.len(),
        4,
        "a name that is a label, or that no workload reads, is not renamed: {renamed:?}"
    );
    let plain = entry(&cov, "Secret apps/plain-token");
    assert_eq!(plain["status"], "mapped", "{plain}");
    let unused = entry(&cov, "Secret apps/unused.secret");
    assert_eq!(unused["status"], "mapped", "nothing written: {unused}");
}

#[test]
fn two_originals_of_one_label_are_refused_by_name_and_both_listed() {
    let (o, a, cov) = secrets("collision");
    let refused: Vec<(&str, &str)> = entries(&cov)
        .into_iter()
        .filter(|e| e["status"] == "refused")
        .map(|e| (e["object"].as_str().unwrap(), e["rule"].as_str().unwrap()))
        .collect();
    assert_eq!(
        refused,
        vec![
            ("Secret apps/worker.settings", "secret_name_collision"),
            ("Secret apps/worker-settings", "secret_name_collision"),
        ]
    );
    for object in ["Secret apps/worker-settings", "Secret apps/worker.settings"] {
        let note = entry(&cov, object)["note"].as_str().unwrap().to_owned();
        assert!(
            note.contains("worker-settings, worker.settings")
                && note.contains("label worker-settings"),
            "{object}: {note}"
        );
    }
    let stderr = String::from_utf8_lossy(&o.stderr);
    assert!(
        stderr.contains("Secret apps/worker.settings [secret_name_collision]")
            && stderr.contains("Secret apps/worker-settings [secret_name_collision]"),
        "{stderr}"
    );
    let worker = &a["parts"]["worker"];
    assert!(
        worker.get("secrets").is_none(),
        "a refused Secret is not written: {worker:?}"
    );
    assert_eq!(
        worker["secret_files"],
        y(&format!(
            "[{{secret: {}, key: connection, path: /etc/queue/connection}}, {{secret: tls-web-example-cert, path: /etc/tls}}]",
            label(LONG_DOTTED)
        ))
    );
    for (object, to) in [
        (
            "Deployment apps/worker: containers[0].volumeMounts[1]",
            Some("parts.worker.secret_files[0]"),
        ),
        (
            "Deployment apps/worker: containers[0].volumeMounts[2]",
            Some("parts.worker.secret_files[1]"),
        ),
        (
            "Deployment apps/worker: containers[0].volumeMounts[0]",
            None,
        ),
        ("Deployment apps/worker: containers[0].envFrom[0]", None),
    ] {
        let e = entry(&cov, object);
        assert_eq!(e["to"].as_str(), to, "{e}");
        if to.is_none() {
            assert_eq!(e["status"], "mapped_with_loss", "{e}");
            assert!(
                e["note"]
                    .as_str()
                    .unwrap()
                    .contains("secret_name_collision"),
                "{e}"
            );
        }
    }
}

#[test]
fn the_same_input_gives_the_same_labels_and_bytes_twice() {
    let (_, x, _, _) = run(&fixtures().join(SECRETS), "twice-a");
    let (_, z, _, _) = run(&fixtures().join(SECRETS), "twice-b");
    assert_eq!(std::fs::read(&x).unwrap(), std::fs::read(&z).unwrap());
    assert_eq!(
        std::fs::read(x.with_file_name("secrets.coverage.json")).unwrap(),
        std::fs::read(z.with_file_name("secrets.coverage.json")).unwrap()
    );
}

#[test]
fn a_result_the_check_refuses_as_a_whole_writes_nothing_and_says_so() {
    let dir = scratch("whole").join("in");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("app.yaml"),
        "apiVersion: apps/v1\nkind: Deployment\nmetadata:\n  name: web\n  namespace: apps\nspec:\n  selector:\n    matchLabels: {app: web}\n  template:\n    metadata:\n      labels: {app: web}\n    spec:\n      containers:\n      - name: web\n        image: registry.example/web@sha256:b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1b1\n        env:\n        - name: TOKEN\n          valueFrom:\n            secretKeyRef: {name: app.yaml-token, key: bad/key}\n",
    )
    .unwrap();
    let (o, out, arch, cov) = run(&dir, "whole-out");
    assert_eq!(o.status.code(), Some(1));
    assert!(arch.is_none() && !out.exists(), "nothing is written");
    let stderr = String::from_utf8_lossy(&o.stderr);
    assert!(
        stderr.contains(&format!(
            "no architecture written: the check refuses the translated architecture as a whole ({})",
            out.display()
        )),
        "{stderr}"
    );
    let rules: Vec<&str> = entries(&cov)
        .into_iter()
        .filter(|e| e["status"] == "refused")
        .filter_map(|e| e["rule"].as_str())
        .collect();
    assert_eq!(
        rules,
        vec!["secret_key_form"],
        "the dotted name is not the cause"
    );
}
