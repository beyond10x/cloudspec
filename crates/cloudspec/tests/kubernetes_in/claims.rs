//! A PersistentVolumeClaim `translate kubernetes` reads: mounted by exactly one workload, it is a
//! volume `in` that workload; mounted by several, a volume in its scope, which workloads mount it
//! a loss (`story:shared-volume-claim`).

use serde_json::Value as Json;

use super::{entries, translated, y};
use crate::{fixtures, fx, ok, scratch};

fn entry<'a>(cov: &'a Json, object: &str) -> &'a Json {
    entries(cov)
        .into_iter()
        .find(|e| e["object"] == object)
        .unwrap_or_else(|| panic!("{object} is not in the coverage"))
}

fn note(e: &Json) -> String {
    e["note"].as_str().unwrap_or_default().to_owned()
}

#[test]
fn a_claim_one_workload_mounts_is_a_volume_in_that_workload() {
    let (a, cov) = translated(&fixtures().join("kubernetes-in/shop"), "claims-one");
    let v = &a["parts"]["uploads"];
    assert_eq!(v["in"], y("api"), "{v:?}");
    assert_eq!(v["mount"], y("/var/uploads"), "{v:?}");
    let e = entry(&cov, "PersistentVolumeClaim shop/uploads");
    assert_eq!(e["to"], "parts.uploads");
    assert!(note(e).contains("in the workload api"), "{e}");
    assert!(!note(e).contains("names no workload"), "{e}");
}

const SHARED: &str = "\
apiVersion: v1
kind: Namespace
metadata: {name: lab}
---
apiVersion: v1
kind: PersistentVolumeClaim
metadata: {name: notes, namespace: lab}
spec:
  accessModes: [ReadWriteMany]
  resources: {requests: {storage: 2Gi}}
";

fn deployment(name: &str, path: &str) -> String {
    format!(
        "---
apiVersion: apps/v1
kind: Deployment
metadata: {{name: {name}, namespace: lab}}
spec:
  replicas: 1
  selector: {{matchLabels: {{app: {name}}}}}
  template:
    metadata: {{labels: {{app: {name}}}}}
    spec:
      containers:
      - name: {name}
        image: registry.example/{name}@sha256:{digest}
        volumeMounts:
        - {{name: notes, mountPath: {path}}}
      volumes:
      - name: notes
        persistentVolumeClaim: {{claimName: notes}}
",
        digest = "1".repeat(64)
    )
}

#[test]
fn a_claim_several_workloads_mount_stays_in_its_scope_with_the_mounters_as_a_loss() {
    let dir = scratch("claims-several-in");
    let text = format!(
        "{SHARED}{}{}",
        deployment("reader", "/srv/notes"),
        deployment("writer", "/srv/notes")
    );
    std::fs::write(dir.join("lab.yaml"), text).unwrap();
    let (a, cov) = translated(&dir, "claims-several");
    let v = &a["parts"]["notes"];
    assert_eq!(v["in"], y("lab"), "{v:?}");
    assert_eq!(v["mount"], y("/srv/notes"), "{v:?}");
    let e = entry(&cov, "PersistentVolumeClaim lab/notes");
    assert_eq!(e["status"], "mapped_with_loss", "{e}");
    assert!(
        note(e).contains("reader at /srv/notes") && note(e).contains("writer at /srv/notes"),
        "{e}"
    );
    assert!(note(e).contains("several workloads"), "{e}");
    assert!(!note(e).contains("names no workload"), "{e}");
}

#[test]
fn a_volume_in_a_workload_comes_back_in_that_workload() {
    let out = scratch("claims-round-trip").join("out");
    ok(&[
        "generate",
        "kubernetes",
        "--from",
        &fx("cloudspec/shared-volume/shared-volume.yaml"),
        "--out",
        out.to_str().unwrap(),
    ]);
    let (a, _) = translated(&out, "claims-round-trip-back");
    let v = &a["parts"]["journal-state"];
    assert_eq!(v["block"], y("resources"), "{v:?}");
    assert_eq!(v["in"], y("journal"), "{v:?}");
    assert_eq!(v["mount"], y("/var/lib/journal"), "{v:?}");
    assert_eq!(v["size"], y("1Gi"), "{v:?}");
    assert_eq!(v["access"], y("read_write_once"), "{v:?}");
    assert!(v.get("per").is_none(), "{v:?}");
}
