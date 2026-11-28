//! A unit's volume claim that is not per instance (`fixtures/agenticspec/shared-volume/`): the
//! claim `journal-state`, named after no part, `per_instance: false` with two writers, becomes a
//! `resources` volume `in` the unit's workload; `generate kubernetes` writes one
//! PersistentVolumeClaim and mounts it in the Deployment's pod; `check kubernetes` reports a
//! declared shared volume whose claim or mount is missing. No claim of a unit is dropped without
//! a coverage line.

use std::path::Path;

use serde_json::Value;

use super::{
    beside, cloudspec, coverage, entry, files, fixtures, fx, generate_with, ok, scratch,
    status_rule, translate_variant, translate_yaml, variant_many, G, T,
};

const SHARED: &str = "agenticspec/shared-volume/shared-volume.bundle.yaml";
const CLAIM: &str = "units.journal.claims.volumes.journal-state";

fn note(e: &Value) -> String {
    e["note"].as_str().unwrap_or_default().to_owned()
}

#[test]
fn a_claim_named_after_no_part_has_its_line_in_the_coverage() {
    let (code, cov, arch) = translate_variant(&variant_many(SHARED, "shared-line", &[]));
    assert_eq!(code, Some(0), "{cov}");
    let e = entry(&cov, T, CLAIM);
    assert_eq!(status_rule(e), (Some("mapped"), None), "{e}");
    assert_eq!(e["to"], "parts.journal-state");
    let arch = translate_yaml(arch);
    assert!(arch["parts"]["journal-state"].is_mapping(), "{arch:?}");
}

#[test]
fn every_claim_of_every_fixture_bundle_has_a_coverage_line() {
    let mut claims = 0;
    for d in std::fs::read_dir(fixtures().join("agenticspec")).unwrap() {
        let dir = d.unwrap().path();
        for f in std::fs::read_dir(&dir).unwrap() {
            let f = f.unwrap().path();
            let name = f.file_name().unwrap().to_string_lossy().into_owned();
            if !name.ends_with(".yaml") || name.ends_with(".binding.yaml") {
                continue;
            }
            let b: serde_norway::Value =
                serde_norway::from_slice(&std::fs::read(&f).unwrap()).unwrap();
            if b["format"].as_str() != Some("agenticspec-deployment/1") {
                continue;
            }
            let out = scratch(&format!("claims-{name}")).join("arch.yaml");
            cloudspec(&[
                "translate",
                "agenticspec",
                "--from",
                f.to_str().unwrap(),
                "--out",
                out.to_str().unwrap(),
            ]);
            let cov = coverage(&out.with_file_name("arch.coverage.json"));
            let objects: Vec<String> = cov["steps"][0]["entries"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(|e| e["object"].as_str().map(String::from))
                .collect();
            for u in b["units"].as_sequence().into_iter().flatten() {
                let un = u["name"].as_str().unwrap_or_default();
                let vols = u["claims"]["volumes"].as_sequence().into_iter().flatten();
                for (i, v) in vols.enumerate() {
                    claims += 1;
                    // The claim itself, or a field of it (a refused mount stops the claim there).
                    let by_name = v["name"]
                        .as_str()
                        .map(|vn| format!("units.{un}.claims.volumes.{vn}"));
                    let by_index = format!("units.{un}.claims.volumes[{i}]");
                    let names = |o: &str| {
                        by_name.as_deref().is_some_and(|b| {
                            o == b || o.strip_prefix(b).is_some_and(|r| r.starts_with('.'))
                        }) || o == by_index
                    };
                    assert!(
                        objects.iter().any(|o| names(o)),
                        "{name}: no coverage line for claim {i} of unit {un}"
                    );
                }
            }
        }
    }
    assert!(claims >= 6, "{claims} claims");
}

#[test]
fn a_shared_claim_maps_to_a_volume_in_the_units_workload_with_its_writers_noted() {
    let (code, cov, arch) = translate_variant(&variant_many(SHARED, "shared-map", &[]));
    assert_eq!(code, Some(0), "{cov}");
    let arch = translate_yaml(arch);
    let v = &arch["parts"]["journal-state"];
    assert_eq!(v["block"].as_str(), Some("resources"));
    assert_eq!(v["kind"].as_str(), Some("volume"));
    assert_eq!(v["in"].as_str(), Some("journal"), "{v:?}");
    assert!(v.get("per").is_none(), "{v:?}");
    assert_eq!(v["size"].as_str(), Some("1Gi"));
    assert_eq!(v["access"].as_str(), Some("read_write_once"));
    assert_eq!(v["mount"].as_str(), Some("/var/lib/journal"));
    let w = entry(&cov, T, &format!("{CLAIM}.writers"));
    assert_eq!(status_rule(w), (Some("mapped"), None), "{w}");
    assert_eq!(w["to"], "parts.journal");
    assert!(note(w).contains("runtime, indexer"), "{w}");
    assert!(note(w).contains("packed in workload journal"), "{w}");

    // Without writers it maps the same, with no writers line.
    let (code, cov, arch) = translate_variant(&variant_many(
        SHARED,
        "shared-no-writers",
        &[(" writers: [runtime, indexer],", "")],
    ));
    assert_eq!(code, Some(0), "{cov}");
    assert_eq!(
        translate_yaml(arch)["parts"]["journal-state"]["in"].as_str(),
        Some("journal")
    );
    assert!(cov["steps"][0]["entries"]
        .as_array()
        .unwrap()
        .iter()
        .all(|e| e["object"] != format!("{CLAIM}.writers")));
}

#[test]
fn a_shared_claim_that_cannot_map_is_refused_by_name() {
    for (case, pairs, object, rule) in [
        (
            "writer-outside",
            vec![(
                "per_instance: false, writers: [runtime, indexer]",
                "per_instance: false, writers: [runtime, reader]",
            )],
            format!("{CLAIM}.writers"),
            "volume_writer_outside",
        ),
        (
            "no-per-instance",
            vec![(" per_instance: false,", "")],
            CLAIM.to_owned(),
            "volume_form",
        ),
        (
            "name-taken",
            vec![("name: journal-state,", "name: reader,")],
            "units.journal.claims.volumes.reader".to_owned(),
            "volume_name_taken",
        ),
        (
            "relative-mount",
            vec![("mount: /var/lib/journal", "mount: var/lib/journal")],
            format!("{CLAIM}.mount"),
            "volume_mount_relative",
        ),
    ] {
        let (code, cov, _) =
            translate_variant(&variant_many(SHARED, &format!("shared-{case}"), &pairs));
        assert_eq!(code, Some(1), "{case}: {cov}");
        assert_eq!(
            status_rule(entry(&cov, T, &object)),
            (Some("refused"), Some(rule)),
            "{case}"
        );
    }
}

#[test]
fn generate_writes_one_claim_and_mounts_it_in_the_deployment() {
    let golden = fixtures().join("kubernetes/shared-volume");
    let names: Vec<String> = files(&golden).into_keys().collect();
    assert!(
        !names.iter().any(|n| n.starts_with("statefulset-")),
        "{names:?}"
    );
    let d: serde_norway::Value = serde_norway::from_slice(
        &std::fs::read(golden.join("deployment-desk-journal.yaml")).unwrap(),
    )
    .unwrap();
    let pod = &d["spec"]["template"]["spec"];
    let vols = pod["volumes"].as_sequence().unwrap();
    assert!(
        vols.iter()
            .any(|v| v["name"].as_str() == Some("journal-state")
                && v["persistentVolumeClaim"]["claimName"].as_str() == Some("journal-state")),
        "{vols:?}"
    );
    let mounts = pod["containers"][0]["volumeMounts"].as_sequence().unwrap();
    assert!(
        mounts
            .iter()
            .any(|m| m["name"].as_str() == Some("journal-state")
                && m["mountPath"].as_str() == Some("/var/lib/journal")),
        "{mounts:?}"
    );
    let c: serde_norway::Value = serde_norway::from_slice(
        &std::fs::read(golden.join("persistentvolumeclaim-desk-journal-state.yaml")).unwrap(),
    )
    .unwrap();
    assert_eq!(c["kind"].as_str(), Some("PersistentVolumeClaim"));
    assert_eq!(c["metadata"]["namespace"].as_str(), Some("desk"));
    assert_eq!(c["spec"]["accessModes"][0].as_str(), Some("ReadWriteOnce"));
    assert_eq!(
        c["spec"]["resources"]["requests"]["storage"].as_str(),
        Some("1Gi")
    );
    let cov = coverage(&beside(&golden));
    let e = entry(&cov, G, "parts.journal-state");
    assert_eq!(status_rule(e), (Some("mapped"), None), "{e}");
    assert_eq!(e["to"], "PersistentVolumeClaim desk/journal-state");
}

#[test]
fn a_read_write_once_shared_volume_on_more_than_one_replica_is_refused_by_name() {
    let two = variant_many(
        SHARED,
        "shared-two",
        &[(
            "parts: [runtime, indexer]\n  replicas: 1",
            "parts: [runtime, indexer]\n  replicas: 2",
        )],
    );
    let (run, out) = generate_with(&two, "shared-two-out", &[]);
    assert_eq!(run.status.code(), Some(1));
    let cov = coverage(&beside(&out));
    let e = entry(&cov, G, "parts.journal-state");
    assert_eq!(
        status_rule(e),
        (Some("refused"), Some("volume_shared_read_write_once"))
    );
    assert!(
        note(e).contains("journal-state") && note(e).contains("2 replicas"),
        "{e}"
    );

    let many = variant_many(
        SHARED,
        "shared-two-many",
        &[
            (
                "parts: [runtime, indexer]\n  replicas: 1",
                "parts: [runtime, indexer]\n  replicas: 2",
            ),
            ("access: read_write_once", "access: read_write_many"),
        ],
    );
    let (run, _) = generate_with(&many, "shared-two-many-out", &[]);
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
}

/// The golden set of the bundle copied to a scratch directory, with its coverage beside it.
fn copy_set(name: &str) -> std::path::PathBuf {
    let golden = fixtures().join("kubernetes/shared-volume");
    let set = scratch(name).join("set");
    std::fs::create_dir_all(&set).unwrap();
    for (f, bytes) in files(&golden) {
        std::fs::write(set.join(f), bytes).unwrap();
    }
    std::fs::copy(beside(&golden), beside(&set)).unwrap();
    set
}

fn check(set: &Path) -> (Option<i32>, Vec<Value>) {
    let out = cloudspec(&[
        "check",
        "kubernetes",
        "--dir",
        set.to_str().unwrap(),
        "--declared",
        &fx(SHARED),
    ]);
    let report: Value = serde_json::from_slice(&out.stdout).unwrap();
    (
        out.status.code(),
        report["violations"].as_array().cloned().unwrap_or_default(),
    )
}

#[test]
fn the_check_reports_a_shared_volume_whose_claim_or_mount_is_missing() {
    let golden = fixtures().join("kubernetes/shared-volume");
    ok(&[
        "check",
        "kubernetes",
        "--dir",
        golden.to_str().unwrap(),
        "--declared",
        &fx(SHARED),
    ]);

    let set = copy_set("no-claim");
    std::fs::remove_file(set.join("persistentvolumeclaim-desk-journal-state.yaml")).unwrap();
    let (code, v) = check(&set);
    assert_eq!(code, Some(1));
    assert_eq!(v.len(), 1, "{v:?}");
    assert_eq!(v[0]["rule"], "object_missing");
    assert_eq!(v[0]["part"], "journal-state");
    assert_eq!(v[0]["kind"], "PersistentVolumeClaim");

    let set = copy_set("no-mount");
    let d = set.join("deployment-desk-journal.yaml");
    let text = std::fs::read_to_string(&d).unwrap();
    assert!(text.contains("mountPath: /var/lib/journal"));
    std::fs::write(
        &d,
        text.replace(
            "mountPath: /var/lib/journal",
            "mountPath: /var/lib/elsewhere",
        ),
    )
    .unwrap();
    let (code, v) = check(&set);
    assert_eq!(code, Some(1));
    assert_eq!(v.len(), 1, "{v:?}");
    assert_eq!(v[0]["rule"], "shared_volume_unmounted");
    assert_eq!(v[0]["part"], "journal");
    assert_eq!(v[0]["kind"], "Deployment");
}
