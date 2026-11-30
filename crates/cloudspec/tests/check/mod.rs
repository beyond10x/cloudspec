//! `check kubernetes` on an output directory as a whole: the coverage report beside the manifests
//! (`coverage_missing`, `generated_with_refusal`) and the objects the declared architecture needs
//! (`object_missing`). A directory a refused `generate kubernetes` left behind is refused; every
//! complete golden set under `fixtures/kubernetes/` checks valid against its declared source.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{beside, cloudspec, coverage, fixtures, fx, ok, scratch, REFS, REFUSED};

/// Each complete golden set under `fixtures/kubernetes/` and the source it was generated from. A
/// source under `architectures/` with a binding beside it is checked with that binding
/// (`check kubernetes --binding`), which declares the address it gives a host name.
const SETS: [(&str, &str); 45] = [
    ("neutral", "agenticspec/neutral/neutral.bundle.yaml"),
    ("external", "agenticspec/external/external.bundle.yaml"),
    ("crossing", "agenticspec/crossing/crossing.bundle.yaml"),
    ("workload", "agenticspec/workload/workload.bundle.yaml"),
    ("network", "agenticspec/network/network.bundle.yaml"),
    ("agent", "agenticspec/agent/agent.bundle.yaml"),
    ("packing", "agenticspec/packing/packing.bundle.yaml"),
    ("packing", "cloudspec/packing/packing.yaml"),
    (
        "shared-volume",
        "agenticspec/shared-volume/shared-volume.bundle.yaml",
    ),
    (
        "shared-volume",
        "cloudspec/shared-volume/shared-volume.yaml",
    ),
    (
        "unit-files",
        "agenticspec/unit-files/unit-files.bundle.yaml",
    ),
    ("unit-files", "cloudspec/unit-files/unit-files.yaml"),
    (
        "workstation",
        "agenticspec/workstation/workstation.split.yaml",
    ),
    ("split", "agenticspec/split/workstation.split.yaml"),
    (
        "operator-ui",
        "agenticspec/operator-ui/workstation.operator-ui.yaml",
    ),
    ("jobs", "agenticspec/jobs/scheduled-loops.jobs.yaml"),
    (
        "served-names",
        "agenticspec/served-names/workstation.served-names.yaml",
    ),
    (
        "web-bundle",
        "agenticspec/web-bundle/web-bundle.bundle.yaml",
    ),
    ("web-bundle", "cloudspec/web-bundle/web-bundle.yaml"),
    (
        "web-bundle-no-ingress",
        "agenticspec/web-bundle/web-bundle.bundle.yaml",
    ),
    (
        "web-bundle-no-ingress",
        "cloudspec/web-bundle/web-bundle.yaml",
    ),
    ("refs", REFS),
    ("registry", "architectures/registry.yaml"),
    ("cluster-api", "architectures/cluster-api.yaml"),
    ("host-services", "architectures/host-services.yaml"),
    ("journeys", "architectures/journeys.yaml"),
    ("node-pools", "architectures/node-pools.yaml"),
    ("scope-pools", "architectures/scope-pools.yaml"),
    ("l4-media", "architectures/l4-media.yaml"),
    ("workload-config", "architectures/workload-config.yaml"),
    ("workload-scratch", "architectures/workload-scratch.yaml"),
    ("endpoint-host", "architectures/endpoint-host.yaml"),
    ("ess-directory", "architectures/ess-system.yaml"),
    ("ess-artifact", "architectures/ess-system.yaml"),
    ("model-gateway", "architectures/model-gateway.yaml"),
    ("neutral", "cloudspec/neutral/control-plane-server.yaml"),
    (
        "operator-ui",
        "cloudspec/operator-ui/workstation.operator-ui.yaml",
    ),
    (
        "part-names",
        "agenticspec/part-names/part-names.bundle.yaml",
    ),
    ("part-names", "cloudspec/part-names/part-names.yaml"),
    ("egress-hosts", "architectures/egress-hosts.yaml"),
    ("egress-hosts-unbound", "architectures/egress-hosts.yaml"),
    ("nested", "agenticspec/nested/nested.bundle.yaml"),
    ("nested", "cloudspec/nested/nested.yaml"),
    (
        "accelerator",
        "agenticspec/accelerator/accelerator.bundle.yaml",
    ),
    ("accelerator", "cloudspec/accelerator/accelerator.yaml"),
];

/// The sets checked with the binding they were generated with, which the check reads
/// (`target.ingress`, `frontend.forward_args`).
const SET_BINDINGS: [(&str, &str); 1] = [(
    "web-bundle-no-ingress",
    "cloudspec/web-bundle.no-ingress.binding.yaml",
)];

/// The sets that are the output of a refused generate (coverage only), with their source.
const REFUSED_SETS: [(&str, &str); 1] = [("host-daemon", "architectures/host-daemon.yaml")];

const OPERATOR_UI: &str = "agenticspec/operator-ui/workstation.operator-ui.yaml";

/// `check kubernetes` on a directory: the exit code and the report.
fn check(dir: &Path, declared: &str) -> (Option<i32>, Value) {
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

/// A copy of a golden set, its coverage report beside it, under the scratch directory of `name`.
fn copy(set: &str, name: &str) -> PathBuf {
    let dir = scratch(name).join("out");
    std::fs::create_dir_all(&dir).unwrap();
    let golden = fixtures().join("kubernetes").join(set);
    for e in std::fs::read_dir(&golden).unwrap() {
        let p = e.unwrap().path();
        std::fs::copy(&p, dir.join(p.file_name().unwrap())).unwrap();
    }
    std::fs::copy(beside(&golden), beside(&dir)).unwrap();
    dir
}

fn violations(report: &Value) -> &[Value] {
    report["violations"].as_array().unwrap()
}

fn rules(report: &Value) -> BTreeSet<String> {
    violations(report)
        .iter()
        .map(|v| v["rule"].as_str().unwrap().to_owned())
        .collect()
}

/// Each `object_missing` violation as (part, kind).
fn missing(report: &Value) -> BTreeSet<(String, String)> {
    violations(report)
        .iter()
        .filter(|v| v["rule"] == "object_missing")
        .map(|v| {
            (
                v["part"].as_str().unwrap().to_owned(),
                v["kind"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

#[test]
fn every_complete_golden_set_checks_valid_against_its_declared_source() {
    // A golden set is the directory `<set>` (none for a refused generate) and its coverage
    // report beside it, `<set>.coverage.json`.
    let mut dirs = BTreeSet::new();
    let mut reports = BTreeSet::new();
    for e in std::fs::read_dir(fixtures().join("kubernetes")).unwrap() {
        let p = e.unwrap().path();
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        if p.is_dir() {
            if name != "broken" {
                dirs.insert(name);
            }
        } else {
            let set = name
                .strip_suffix(".coverage.json")
                .unwrap_or_else(|| panic!("{name}: neither a golden set nor its coverage report"));
            reports.insert(set.to_owned());
        }
    }
    let complete: BTreeSet<String> = SETS.iter().map(|(s, _)| (*s).to_owned()).collect();
    let named: BTreeSet<String> = SETS
        .iter()
        .chain(&REFUSED_SETS)
        .map(|(s, _)| (*s).to_owned())
        .collect();
    assert_eq!(
        dirs, complete,
        "every complete golden set names its declared source here"
    );
    assert_eq!(
        reports, named,
        "every golden set has its coverage report beside it and names its source here"
    );
    for (set, declared) in SETS {
        let dir = fx(&format!("kubernetes/{set}"));
        let source = fx(declared);
        let mut args = vec!["check", "kubernetes", "--dir", &dir, "--declared", &source];
        let binding = declared
            .strip_prefix("architectures/")
            .and_then(|n| n.strip_suffix(".yaml"))
            .map(|n| fx(&format!("architectures/{n}.binding.yaml")))
            .filter(|b| Path::new(b).is_file())
            .or_else(|| {
                SET_BINDINGS
                    .iter()
                    .find(|(s, _)| *s == set)
                    .map(|(_, b)| fx(b))
            });
        if let Some(b) = &binding {
            args.extend(["--binding", b]);
        }
        ok(&args);
    }
}

#[test]
fn the_directory_a_refused_generate_left_is_refused_naming_each_refused_entry() {
    for (name, from) in [
        ("refused-host-daemon", "architectures/host-daemon.yaml"),
        ("refused-bundle", REFUSED),
    ] {
        let out = scratch(name).join("out");
        let run = cloudspec(&[
            "generate",
            "kubernetes",
            "--from",
            &fx(from),
            "--out",
            out.to_str().unwrap(),
        ]);
        assert_eq!(run.status.code(), Some(1), "{name}: the generate refuses");
        let written: Vec<String> = std::fs::read_dir(&out)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert!(written.is_empty(), "{name}: no manifest: {written:?}");
        assert!(beside(&out).is_file(), "{name}: the coverage report beside");

        let (code, report) = check(&out, &fx(from));
        assert_eq!(code, Some(1), "{name}: {report}");
        assert_eq!(report["valid"], false, "{name}");
        assert_eq!(
            rules(&report),
            BTreeSet::from(["generated_with_refusal".into(), "object_missing".into()]),
            "{name}: {report}"
        );

        let cov = coverage(&beside(&out));
        let want: Vec<(String, String)> = cov["steps"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|s| s["entries"].as_array().unwrap())
            .filter(|e| e["status"] == "refused")
            .map(|e| {
                (
                    e["object"].as_str().unwrap().to_owned(),
                    e["rule"].as_str().unwrap().to_owned(),
                )
            })
            .collect();
        assert!(!want.is_empty(), "{name}");
        let got: Vec<(String, String)> = violations(&report)
            .iter()
            .filter(|v| v["rule"] == "generated_with_refusal")
            .map(|v| {
                assert_eq!(v["manifest"], beside(&out).to_str().unwrap(), "{v}");
                (
                    v["object"].as_str().unwrap().to_owned(),
                    v["refusal"].as_str().unwrap().to_owned(),
                )
            })
            .collect();
        assert_eq!(
            got, want,
            "{name}: one violation per refused entry, in order"
        );
    }
}

#[test]
fn a_refused_generate_of_process_workloads_misses_each_workload_object() {
    let out = scratch("refused-process").join("out");
    let from = fx("architectures/host-daemon.yaml");
    let run = cloudspec(&[
        "generate",
        "kubernetes",
        "--from",
        &from,
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(1));
    let (_, report) = check(&out, &from);
    let want: BTreeSet<(String, String)> = ["build-job", "node-daemon", "pool-daemon"]
        .iter()
        .map(|p| ((*p).to_owned(), "workload".to_owned()))
        .collect();
    assert_eq!(missing(&report), want, "{report}");
}

#[test]
fn a_directory_without_coverage_is_refused_naming_the_path_looked_at() {
    let dir = copy("refs", "check-no-coverage");
    std::fs::remove_file(beside(&dir)).unwrap();
    let (code, report) = check(&dir, &fx(REFS));
    assert_eq!(code, Some(1), "{report}");
    let v = violations(&report);
    assert_eq!(v.len(), 1, "{report}");
    assert_eq!(v[0]["rule"], "coverage_missing");
    assert_eq!(v[0]["manifest"], beside(&dir).to_str().unwrap());
}

#[test]
fn a_directory_lacking_a_declared_object_is_refused_naming_the_part_and_the_kind() {
    let dir = copy("operator-ui", "check-object-missing");
    for f in [
        "deployment-workstation-operator-ui-core.yaml",
        "service-workstation-operator-ui-core.yaml",
        "ingress-workstation-operator-ui-operator-ui.yaml",
        "statefulset-workstation-operator-ui-worker.yaml",
    ] {
        std::fs::remove_file(dir.join(f)).unwrap();
    }
    let (code, report) = check(&dir, &fx(OPERATOR_UI));
    assert_eq!(code, Some(1), "{report}");
    assert_eq!(
        rules(&report),
        BTreeSet::from(["object_missing".into()]),
        "{report}"
    );
    let want: BTreeSet<(String, String)> = [
        ("core", "Deployment"),
        ("core", "Service"),
        ("operator-ui", "Ingress"),
        ("worker", "StatefulSet"),
    ]
    .iter()
    .map(|(p, k)| ((*p).to_owned(), (*k).to_owned()))
    .collect();
    assert_eq!(missing(&report), want, "{report}");
    assert_eq!(violations(&report).len(), want.len(), "{report}");
}

/// Every file under a directory, by its path.
fn all_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            all_files(&p, out);
        } else {
            out.push(p);
        }
    }
}

/// Each file under `dir` that is not a Kubernetes object: a document without `apiVersion` or
/// `kind`, a file that is no YAML or JSON, a file with no document. `kubectl apply -f <dir>`
/// reads every `.yaml`, `.yml` and `.json` file of the directory.
fn not_objects(dir: &Path) -> Vec<String> {
    let mut paths = Vec::new();
    all_files(dir, &mut paths);
    let mut bad = Vec::new();
    for p in paths {
        let rel = p.strip_prefix(dir).unwrap().to_string_lossy().into_owned();
        let text = std::fs::read_to_string(&p).unwrap();
        let mut docs = 0;
        let mut ok = true;
        for de in serde_norway::Deserializer::from_str(&text) {
            let Ok(doc) = <serde_norway::Value as serde::Deserialize>::deserialize(de) else {
                ok = false;
                break;
            };
            if doc.is_null() {
                continue;
            }
            docs += 1;
            ok &= doc.get("apiVersion").and_then(|v| v.as_str()).is_some()
                && doc.get("kind").and_then(|v| v.as_str()).is_some();
        }
        if !ok || docs == 0 {
            bad.push(rel);
        }
    }
    bad
}

#[test]
fn every_file_generate_kubernetes_writes_into_its_output_directory_is_a_kubernetes_object() {
    for (name, from) in [
        ("objects-bundle", "agenticspec/neutral/neutral.bundle.yaml"),
        ("objects-refs", REFS),
        ("objects-host-services", "architectures/host-services.yaml"),
    ] {
        let out = scratch(name).join("out");
        ok(&[
            "generate",
            "kubernetes",
            "--from",
            &fx(from),
            "--out",
            out.to_str().unwrap(),
        ]);
        assert!(!files_of(&out).is_empty(), "{name}: manifests written");
        assert_eq!(not_objects(&out), Vec::<String>::new(), "{name}");
    }
    // A refused generate leaves its output directory empty: nothing for kubectl to apply.
    let out = scratch("objects-refused").join("out");
    let run = cloudspec(&[
        "generate",
        "kubernetes",
        "--from",
        &fx(REFUSED),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(1));
    assert_eq!(files_of(&out), Vec::<String>::new());
    // So is every golden set.
    for set in std::fs::read_dir(fixtures().join("kubernetes")).unwrap() {
        let set = set.unwrap().path();
        if set.is_dir() && !set.ends_with("broken") {
            assert_eq!(not_objects(&set), Vec::<String>::new(), "{}", set.display());
        }
    }
}

fn files_of(dir: &Path) -> Vec<String> {
    let mut paths = Vec::new();
    all_files(dir, &mut paths);
    paths
        .iter()
        .map(|p| p.strip_prefix(dir).unwrap().to_string_lossy().into_owned())
        .collect()
}

#[test]
fn the_coverage_lies_beside_the_output_directory_and_check_reads_it_there() {
    let out = scratch("coverage-default").join("out");
    ok(&[
        "generate",
        "kubernetes",
        "--from",
        &fx(REFS),
        "--out",
        out.to_str().unwrap(),
    ]);
    let cov = coverage(&beside(&out));
    assert_eq!(cov["format"], "cloudspec-coverage/1");
    assert!(!out.join("coverage.json").exists(), "no report inside");
    let (code, report) = check(&out, &fx(REFS));
    assert_eq!(code, Some(0), "{report}");
}

#[test]
fn coverage_names_the_report_path_for_generate_and_check() {
    let dir = scratch("coverage-flag");
    let out = dir.join("out");
    let report_path = dir.join("reports/refs.json");
    ok(&[
        "generate",
        "kubernetes",
        "--from",
        &fx(REFS),
        "--out",
        out.to_str().unwrap(),
        "--coverage",
        report_path.to_str().unwrap(),
    ]);
    assert_eq!(
        coverage(&report_path)["format"],
        "cloudspec-coverage/1",
        "written where --coverage names"
    );
    assert!(!beside(&out).exists(), "not at the default");
    assert!(!out.join("coverage.json").exists(), "not inside");

    // Without --coverage, check looks at the default and names it.
    let (code, report) = check(&out, &fx(REFS));
    assert_eq!(code, Some(1), "{report}");
    let v = violations(&report);
    assert_eq!(v.len(), 1, "{report}");
    assert_eq!(v[0]["rule"], "coverage_missing");
    assert_eq!(v[0]["manifest"], beside(&out).to_str().unwrap());

    let run = cloudspec(&[
        "check",
        "kubernetes",
        "--dir",
        out.to_str().unwrap(),
        "--declared",
        &fx(REFS),
        "--coverage",
        report_path.to_str().unwrap(),
    ]);
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stdout)
    );
}

#[test]
fn the_refused_bundle_misses_its_statefulset() {
    let out = scratch("refused-statefulset").join("out");
    let from = fx(REFUSED);
    let run = cloudspec(&[
        "generate",
        "kubernetes",
        "--from",
        &from,
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(1));
    let (_, report) = check(&out, &from);
    assert!(
        missing(&report).contains(&("job".to_owned(), "StatefulSet".to_owned())),
        "{report}"
    );
}

/// One service `api` in scope `shop` with a volume `data` per instance and one egress
/// destination.
const CLAIMED: &str = "format: cloudspec-architecture/2
architecture: claimed
parts:
  shop:
    kind: scope
  api:
    kind: service
    in: shop
    replicas: 1
    image: registry.example/api@sha256:1111111111111111111111111111111111111111111111111111111111111111
    isolation: container
    ports:
    - 8080
    egress:
    - payments.example:443
  data:
    kind: volume
    per: api
    access: read_write_once
    size: 1Gi
    sharing: exclusive
    mount: /data
";

/// `CLAIMED` with each replacement, written as `arch.yaml` under the scratch directory of `name`.
fn claimed(name: &str, pairs: &[(&str, &str)]) -> String {
    let mut text = CLAIMED.to_owned();
    for (from, to) in pairs {
        assert!(text.contains(from), "{from}");
        text = text.replacen(from, to, 1);
    }
    let path = scratch(name).join("arch.yaml");
    std::fs::write(&path, text).unwrap();
    path.to_string_lossy().into_owned()
}

/// `generate kubernetes` of an architecture file into `<name>/out`.
fn generated(from: &str, name: &str) -> PathBuf {
    let out = scratch(name).join("out");
    ok(&[
        "generate",
        "kubernetes",
        "--from",
        from,
        "--out",
        out.to_str().unwrap(),
    ]);
    out
}

fn statefulset(out: &Path) -> serde_norway::Value {
    serde_norway::from_slice(&std::fs::read(out.join("statefulset-shop-api.yaml")).unwrap())
        .unwrap()
}

#[test]
fn a_change_outside_the_volume_leaves_the_claim_templates_byte_equal() {
    let a = generated(&claimed("claims-a", &[]), "claims-a-out");
    let b = generated(
        &claimed(
            "claims-b",
            &[(
                "    - payments.example:443\n",
                "    - payments.example:443\n    - ledger.example:443\n",
            )],
        ),
        "claims-b-out",
    );
    let (sa, sb) = (statefulset(&a), statefulset(&b));
    assert_ne!(sa, sb, "the egress and the source digest differ");
    let claims = |s: &serde_norway::Value| {
        serde_norway::to_string(&s["spec"]["volumeClaimTemplates"]).unwrap()
    };
    assert_eq!(claims(&sa), claims(&sb), "byte-equal claim templates");
    assert!(
        !claims(&sa).contains("cloudspec/source-"),
        "no provenance in a claim template:\n{}",
        claims(&sa)
    );
    // Only the object's metadata and the pod template differ: the fields kubectl apply may
    // change in place.
    let (ma, mb) = (sa.as_mapping().unwrap(), sb.as_mapping().unwrap());
    assert_eq!(ma.keys().collect::<Vec<_>>(), mb.keys().collect::<Vec<_>>());
    for (k, v) in ma {
        if k.as_str() != Some("metadata") && k.as_str() != Some("spec") {
            assert_eq!(Some(v), mb.get(k), "{k:?}");
        }
    }
    let (pa, pb) = (
        sa["spec"].as_mapping().unwrap(),
        sb["spec"].as_mapping().unwrap(),
    );
    assert_eq!(pa.keys().collect::<Vec<_>>(), pb.keys().collect::<Vec<_>>());
    for (k, v) in pa {
        if k.as_str() != Some("template") {
            assert_eq!(Some(v), pb.get(k), "spec.{k:?}");
        }
    }
}

#[test]
fn a_changed_volume_against_the_previous_output_is_a_claim_template_changed() {
    let previous = generated(&claimed("claims-prev", &[]), "claims-prev-out");
    for (name, pairs) in [
        ("size", vec![("size: 1Gi", "size: 2Gi")]),
        (
            "access",
            vec![("access: read_write_once", "access: read_write_many")],
        ),
        (
            "added",
            vec![(
                "    mount: /data\n",
                "    mount: /data\n  cache:\n    kind: volume\n    per: api\n    access: read_write_once\n    size: 1Gi\n    sharing: exclusive\n    mount: /cache\n",
            )],
        ),
    ] {
        let declared = claimed(&format!("claims-{name}"), &pairs);
        let (code, report) = check(&previous, &declared);
        assert_eq!(code, Some(1), "{name}: {report}");
        assert_eq!(
            rules(&report),
            BTreeSet::from(["claim_template_changed".into()]),
            "{name}: {report}"
        );
        let v = &violations(&report)[0];
        assert_eq!(v["manifest"], "statefulset-shop-api.yaml", "{name}: {v}");
        assert_eq!(v["part"], "api", "{name}: {v}");
        assert!(
            v["path"]
                .as_str()
                .unwrap()
                .starts_with("spec.volumeClaimTemplates"),
            "{name}: {v}"
        );
    }
    // The volume removed: its claim template is no longer declared.
    let declared = claimed(
        "claims-removed",
        &[(
            "  data:\n    kind: volume\n    per: api\n    access: read_write_once\n    size: 1Gi\n    sharing: exclusive\n    mount: /data\n",
            "",
        )],
    );
    let (_, report) = check(&previous, &declared);
    assert!(
        rules(&report).contains("claim_template_changed"),
        "removed: {report}"
    );
    // Unchanged: valid.
    let (code, report) = check(&previous, &claimed("claims-same", &[]));
    assert_eq!(code, Some(0), "{report}");
}
