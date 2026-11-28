//! A workload's scratch directories (`story:workload-scratch-directories`): the check accepts
//! `scratch: [{path, size?, medium?: disk | memory}]` on a service, an agent, a frontend and a
//! process and refuses a malformed entry, a path given twice and a path that overlaps a secret
//! file or a volume mount by name; `generate kubernetes` writes an `emptyDir` volume per entry,
//! mounted read-write; `generate systemd` writes `RuntimeDirectory=` or `StateDirectory=` where
//! the path is one and refuses the rest by name; weft refuses each entry by name; and `check
//! kubernetes --declared` refuses an emptyDir mount that differs from the declared entries. The
//! architectures are `architectures/workload-scratch.yaml` (golden
//! `fixtures/kubernetes/workload-scratch/`) and `architectures/workload-scratch-host.yaml`.

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{beside, cloudspec, coverage, entry, fixtures, fx, ok, output, scratch, yaml_file, G};

const ARCH: &str = "architectures/workload-scratch.yaml";
const BINDING: &str = "architectures/workload-scratch.binding.yaml";
const HOST: &str = "architectures/workload-scratch-host.yaml";
const S: &str = "generate systemd";
const W: &str = "generate weft";

/// `cloudspec check --json` on one file: the exit code and the file's report.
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

/// Each violation of a check report as (rule, the object path its message starts with).
fn violations(r: &Value) -> Vec<(String, String)> {
    r["violations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| {
            let m = v["message"].as_str().unwrap();
            (
                v["rule"].as_str().unwrap().to_owned(),
                m.split(": ").next().unwrap().to_owned(),
            )
        })
        .collect()
}

/// A copy of a committed architecture with one text replaced, in the scratch directory of `name`.
fn arch_variant(src: &str, name: &str, from: &str, to: &str) -> String {
    let text = std::fs::read_to_string(fx(src)).unwrap();
    assert!(text.contains(from), "{from}");
    let path = scratch(name).join("arch.yaml");
    std::fs::write(&path, text.replacen(from, to, 1)).unwrap();
    path.to_string_lossy().into_owned()
}

/// The refused entries of one step of a coverage report, as (object, rule), in report order.
fn refused(cov: &Value, step: &str) -> Vec<(String, String)> {
    cov["steps"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["step"] == step)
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

/// The pod spec of a workload object (Deployment, StatefulSet, Job or CronJob), as JSON.
fn pod(doc: &serde_norway::Value) -> Value {
    let spec = &doc["spec"];
    let p = if spec.get("jobTemplate").is_some() {
        &spec["jobTemplate"]["spec"]["template"]["spec"]
    } else {
        &spec["template"]["spec"]
    };
    serde_json::to_value(p).unwrap()
}

/// `generate kubernetes` on the scratch architecture with its binding into the scratch
/// directory of `name`.
fn generate(name: &str) -> PathBuf {
    let out = scratch(name).join("out");
    ok(&[
        "generate",
        "kubernetes",
        "--from",
        &fx(ARCH),
        "--binding",
        &fx(BINDING),
        "--out",
        out.to_str().unwrap(),
    ]);
    out
}

/// `check kubernetes` on a directory against the scratch architecture: the exit code and report.
fn check_dir(dir: &Path, declared: &str) -> (Option<i32>, Value) {
    let run = cloudspec(&[
        "check",
        "kubernetes",
        "--dir",
        dir.to_str().unwrap(),
        "--declared",
        declared,
    ]);
    let report = serde_json::from_slice(&run.stdout).unwrap_or_else(|e| {
        panic!(
            "{e}: {}{}",
            String::from_utf8_lossy(&run.stdout),
            String::from_utf8_lossy(&run.stderr)
        )
    });
    (run.status.code(), report)
}

#[test]
fn the_check_accepts_scratch_on_a_service_an_agent_a_frontend_and_a_process() {
    for f in [ARCH, HOST] {
        let (code, r) = check(&fx(f));
        assert_eq!(code, Some(0), "{f}: {r:#}");
        assert_eq!(violations(&r), [], "{f}");
    }
}

#[test]
fn the_check_refuses_each_malformed_or_colliding_scratch_entry_by_name() {
    for (src, name, from, to, rule, path) in [
        (
            ARCH,
            "relative",
            "    - {path: /var/run/api}",
            "    - {path: var/run/api}",
            "scratch_path_form",
            "parts.api.scratch[0].path",
        ),
        (
            ARCH,
            "dot-dot",
            "    - {path: /var/run/api}",
            "    - {path: /var/run/../api}",
            "scratch_path_form",
            "parts.api.scratch[0].path",
        ),
        (
            ARCH,
            "medium",
            "    - {path: /tmp, size: 64Mi, medium: memory}",
            "    - {path: /tmp, size: 64Mi, medium: tape}",
            "scratch_path_form",
            "parts.api.scratch[1]",
        ),
        (
            ARCH,
            "size",
            "    - {path: /tmp, size: 64Mi, medium: memory}",
            "    - {path: /tmp, size: lots, medium: memory}",
            "scratch_path_form",
            "parts.api.scratch[1]",
        ),
        (
            ARCH,
            "unknown-key",
            "    - {path: /work, size: 512Mi}",
            "    - {path: /work, size: 512Mi, mode: ro}",
            "scratch_path_form",
            "parts.assistant.scratch[0]",
        ),
        (
            ARCH,
            "not-a-list",
            "    scratch:\n    - {path: /var/cache/nginx, medium: memory}",
            "    scratch: /var/cache/nginx",
            "scratch_path_form",
            "parts.web.scratch",
        ),
        (
            ARCH,
            "twice",
            "    - {path: /var/cache/api, size: 1Gi, medium: disk}",
            "    - {path: /var/run/api/, size: 1Gi, medium: disk}",
            "scratch_path_twice",
            "parts.api.scratch[2].path",
        ),
        (
            ARCH,
            "inside-secret-file",
            "    - {path: /var/run/api}",
            "    - {path: /etc/api/tls/cache}",
            "scratch_path_overlaps",
            "parts.api.scratch[0].path",
        ),
        (
            ARCH,
            "holds-secret-file",
            "    - {path: /var/run/api}",
            "    - {path: /etc/api}",
            "scratch_path_overlaps",
            "parts.api.scratch[0].path",
        ),
        (
            ARCH,
            "equals-volume-per-instance",
            "  web:\n",
            "  data:\n    block: resources\n    kind: volume\n    per: api\n    access: read_write_once\n    size: 1Gi\n    sharing: exclusive\n    mount: /var/cache/api\n  web:\n",
            "scratch_path_overlaps",
            "parts.api.scratch[2].path",
        ),
        (
            HOST,
            "inside-host-directory",
            "    run_as: {user: poold}\n",
            "    run_as: {user: poold}\n    volumes:\n    - {host_path: /srv/poold, mount: same, mode: rw}\n",
            "scratch_path_overlaps",
            "parts.poold.scratch[2].path",
        ),
        (
            HOST,
            "deployer-path",
            "    - {path: /srv/poold/work}",
            "    - {path: '${runtime_dir}/poold'}",
            "deployer_path_without_deployer",
            "parts.poold.scratch[2].path",
        ),
    ] {
        let file = arch_variant(src, &format!("scratch-check-{name}"), from, to);
        let (code, r) = check(&file);
        assert_eq!(code, Some(1), "{name}: {r:#}");
        assert_eq!(
            violations(&r),
            [(rule.to_owned(), path.to_owned())],
            "{name}: {r:#}"
        );
    }
}

#[test]
fn generate_kubernetes_lowers_each_scratch_entry_to_an_empty_dir_mounted_read_write() {
    let out = generate("scratch-kubernetes");
    let api = pod(&yaml_file(&out.join("deployment-shop-api.yaml")));
    assert_eq!(
        api["containers"][0]["volumeMounts"],
        serde_json::json!([
            {"name": "secret-file-0", "mountPath": "/etc/api/tls", "readOnly": true},
            {"name": "scratch-0", "mountPath": "/var/run/api"},
            {"name": "scratch-1", "mountPath": "/tmp"},
            {"name": "scratch-2", "mountPath": "/var/cache/api"},
        ])
    );
    assert_eq!(
        api["volumes"],
        serde_json::json!([
            {"name": "secret-file-0", "secret": {"secretName": "tls"}},
            {"name": "scratch-0", "emptyDir": {}},
            {"name": "scratch-1", "emptyDir": {"medium": "Memory", "sizeLimit": "64Mi"}},
            {"name": "scratch-2", "emptyDir": {"sizeLimit": "1Gi"}},
        ])
    );
    let job = pod(&yaml_file(&out.join("job-shop-assistant.yaml")));
    let mounts = job["containers"][0]["volumeMounts"].as_array().unwrap();
    assert!(
        mounts.contains(&serde_json::json!({"name": "scratch-0", "mountPath": "/work"})),
        "{mounts:?}"
    );
    assert!(
        job["volumes"].as_array().unwrap().contains(
            &serde_json::json!({"name": "scratch-0", "emptyDir": {"sizeLimit": "512Mi"}})
        ),
        "{job:#}"
    );
    let web = pod(&yaml_file(&out.join("deployment-shop-web.yaml")));
    assert_eq!(
        web["containers"][0]["volumeMounts"],
        serde_json::json!([{"name": "scratch-0", "mountPath": "/var/cache/nginx"}])
    );
    assert_eq!(
        web["volumes"],
        serde_json::json!([{"name": "scratch-0", "emptyDir": {"medium": "Memory"}}])
    );

    let cov = coverage(&beside(&out));
    for (object, to, words) in [
        (
            "parts.api.scratch[0]",
            "volumes.scratch-0 (emptyDir)",
            &["read-write at /var/run/api", "node's disk"][..],
        ),
        (
            "parts.api.scratch[1]",
            "volumes.scratch-1 (emptyDir)",
            &["read-write at /tmp", "memory", "64Mi"][..],
        ),
        (
            "parts.api.scratch[2]",
            "volumes.scratch-2 (emptyDir)",
            &["read-write at /var/cache/api", "1Gi"][..],
        ),
        (
            "parts.assistant.scratch[0]",
            "volumes.scratch-0 (emptyDir)",
            &["/work", "512Mi"][..],
        ),
        (
            "parts.web.scratch[0]",
            "volumes.scratch-0 (emptyDir)",
            &["/var/cache/nginx", "memory"][..],
        ),
    ] {
        let e = entry(&cov, G, object);
        assert_eq!(e["status"], "mapped", "{object}: {e:#}");
        assert_eq!(e["to"], to, "{object}");
        let n = e["note"].as_str().unwrap();
        for w in words {
            assert!(n.contains(w), "{object}: {w} in {n}");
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
fn the_workload_scratch_architecture_gives_its_golden_files_twice_alike() {
    let runs: Vec<_> = (0..2)
        .map(|i| output(&generate(&format!("scratch-golden-{i}"))))
        .collect();
    assert_eq!(runs[0], runs[1], "two runs give the same bytes");
    assert_eq!(
        runs[0],
        output(&fixtures().join("kubernetes/workload-scratch")),
        "the golden manifests"
    );
}

#[test]
fn systemd_writes_a_runtime_or_state_directory_and_refuses_the_rest_by_name() {
    let out = scratch("scratch-systemd").join("out");
    let run = cloudspec(&[
        "generate",
        "systemd",
        "--from",
        &fx(HOST),
        "--scope",
        "build-node",
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(1), "the paths with no form refuse");
    let poold = std::fs::read_to_string(out.join("system/poold.service")).unwrap();
    assert!(poold.contains("\nRuntimeDirectory=poold\n"), "{poold}");
    assert!(poold.contains("\nStateDirectory=poold/cache\n"), "{poold}");
    assert!(!poold.contains("srv"), "{poold}");
    let agentd = std::fs::read_to_string(out.join("user/agentd.service")).unwrap();
    assert!(agentd.contains("\nRuntimeDirectory=agentd\n"), "{agentd}");
    assert!(!agentd.contains("StateDirectory"), "{agentd}");

    let cov = coverage(&beside(&out));
    for (object, status, to, words) in [
        (
            "parts.poold.scratch[0]",
            "mapped_with_loss",
            "RuntimeDirectory=poold",
            &["/run/poold", "16Mi"][..],
        ),
        (
            "parts.poold.scratch[1]",
            "mapped_with_loss",
            "StateDirectory=poold/cache",
            &["/var/lib/poold/cache", "kept"][..],
        ),
        (
            "parts.agentd.scratch[0]",
            "mapped",
            "RuntimeDirectory=agentd",
            &["removes it when the unit stops"][..],
        ),
    ] {
        let e = entry(&cov, S, object);
        assert_eq!(e["status"], status, "{object}: {e:#}");
        assert_eq!(e["to"], to, "{object}");
        let n = e["note"].as_str().unwrap();
        for w in words {
            assert!(n.contains(w), "{object}: {w} in {n}");
        }
    }
    assert_eq!(
        refused(&cov, S),
        [
            (
                "parts.poold.scratch[2]".to_owned(),
                "scratch_no_systemd_form".to_owned()
            ),
            (
                "parts.agentd.scratch[1]".to_owned(),
                "scratch_no_systemd_form".to_owned()
            ),
        ]
    );
    let n = entry(&cov, S, "parts.poold.scratch[2]")["note"]
        .as_str()
        .unwrap();
    assert!(
        n.contains("/srv/poold/work") && n.contains("/var/lib/"),
        "{n}"
    );

    for (from, to, object) in [
        (
            "    - {path: /run/poold, size: 16Mi, medium: memory}",
            "    - {path: /run/poold}",
            "parts.poold.scratch[0]",
        ),
        (
            "    - {path: /var/lib/poold/cache}",
            "    - {path: /var/lib/poold/cache, medium: memory}",
            "parts.poold.scratch[1]",
        ),
        (
            "    run_as: {user: poold}\n",
            "    run_as: {user: poold}\n    per: build-node\n",
            "parts.poold.scratch[0]",
        ),
    ] {
        let file = arch_variant(HOST, "scratch-systemd-variant", from, to);
        let out = scratch("scratch-systemd-variant-out").join("out");
        cloudspec(&[
            "generate",
            "systemd",
            "--from",
            &file,
            "--scope",
            "build-node",
            "--out",
            out.to_str().unwrap(),
        ]);
        let cov = coverage(&beside(&out));
        assert!(
            refused(&cov, S).contains(&(object.to_owned(), "scratch_no_systemd_form".to_owned())),
            "{to}: {:?}",
            refused(&cov, S)
        );
    }
}

#[test]
fn weft_refuses_each_scratch_entry_by_name() {
    let out = scratch("scratch-weft").join("submission.json");
    let run = cloudspec(&[
        "generate",
        "weft",
        "--from",
        &fx(HOST),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(1));
    let doc: Value = serde_json::from_slice(&std::fs::read(&out).unwrap()).unwrap();
    let got = refused(&doc["coverage"], W);
    for object in [
        "parts.poold.scratch[0]",
        "parts.poold.scratch[1]",
        "parts.poold.scratch[2]",
        "parts.agentd.scratch[0]",
        "parts.agentd.scratch[1]",
    ] {
        assert!(
            got.contains(&(object.to_owned(), "weft_scratch_unsupported".to_owned())),
            "{object}: {got:?}"
        );
    }
}

#[test]
fn check_kubernetes_refuses_an_empty_dir_mount_that_differs_from_the_declared_scratch() {
    let golden = generate("scratch-check-golden");
    let file = "deployment-shop-api.yaml";
    let text = std::fs::read_to_string(golden.join(file)).unwrap();
    for (name, from, to) in [
        (
            "moved",
            "mountPath: /var/run/api",
            "mountPath: /var/run/other",
        ),
        ("medium", "medium: Memory", "medium: \"\""),
        ("size", "sizeLimit: 1Gi", "sizeLimit: 2Gi"),
        (
            "read-only",
            "mountPath: /var/run/api\n",
            "mountPath: /var/run/api\n          readOnly: true\n",
        ),
    ] {
        assert!(text.contains(from), "{name}: {from} in {text}");
        let dir = scratch(&format!("scratch-differs-{name}")).join("out");
        std::fs::create_dir_all(&dir).unwrap();
        for e in std::fs::read_dir(&golden).unwrap() {
            let p = e.unwrap().path();
            std::fs::copy(&p, dir.join(p.file_name().unwrap())).unwrap();
        }
        std::fs::copy(beside(&golden), beside(&dir)).unwrap();
        std::fs::write(dir.join(file), text.replacen(from, to, 1)).unwrap();
        let (code, report) = check_dir(&dir, &fx(ARCH));
        assert_eq!(code, Some(1), "{name}: {report:#}");
        let v = report["violations"].as_array().unwrap();
        assert!(
            !v.is_empty()
                && v.iter().all(|x| x["rule"] == "scratch_mount_differs"
                    && x["part"] == "api"
                    && x["manifest"] == file),
            "{name}: {report:#}"
        );
    }

    // A declared scratch directory with no mount, and an emptyDir of a part that declares none.
    for (name, from, to) in [
        (
            "removed",
            "    - {path: /var/cache/api, size: 1Gi, medium: disk}\n",
            "    - {path: /var/cache/api, size: 1Gi, medium: disk}\n    - {path: /var/spool/api}\n",
        ),
        (
            "undeclared",
            "    scratch:\n    - {path: /var/cache/nginx, medium: memory}\n",
            "",
        ),
    ] {
        let declared = arch_variant(ARCH, &format!("scratch-declared-{name}"), from, to);
        let (code, report) = check_dir(&golden, &declared);
        assert_eq!(code, Some(1), "{name}: {report:#}");
        let rules: Vec<&str> = report["violations"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x["rule"].as_str().unwrap())
            .collect();
        assert_eq!(rules, ["scratch_mount_differs"], "{name}: {report:#}");
    }
}
