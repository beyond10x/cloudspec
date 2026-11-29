//! A part names what it is with one field, `kind` (`docs/layers.md` § Layout): the block is worked
//! out from the kind through the one kind vocabulary of the format table (`format.json`, `kinds`).
//! A `cloudspec-architecture/2` document whose part writes `block` is refused as
//! `part_block_removed`, a `cloudspec-architecture/1` document as `format_retired`, and the
//! table compiler refuses two blocks that give the same kind name.

use serde_json::{json, Value};

use super::{architectures, cloudspec, fixtures, scratch};

/// A `/2` document with a part of each form: blocks with kinds (`service`, `volume`, `endpoint` with
/// its visibility, the actor `human`) and blocks without (`scope`, `group`, `node_pool`, a contract block
/// `queue`).
const KIND_ONLY: &str = "\
format: cloudspec-architecture/2
architecture: kinds
summary: One part of each form, each naming its kind alone.
parts:
  pool:
    kind: node_pool
    machine_type: standard-4
    desired_size: 2
    arch: amd64
    zones: [zone-a]
  shop:
    kind: scope
    placement: {pool: pool}
  back:
    kind: group
    in: shop
  api:
    kind: service
    in: back
    replicas: 1
    image: registry.example/api@sha256:1111111111111111111111111111111111111111111111111111111111111111
    claims:
      cpu_millis: 100
      memory_mib: 64
    isolation: container
    ports:
    - 8080
  data:
    kind: volume
    per: api
    access: read_write_once
    size: 1Gi
    sharing: exclusive
    mount: /data
  jobs:
    kind: queue
    in: shop
  gate:
    kind: endpoint
    visibility: public
    protocol: https
  customer:
    kind: human
    external: true
links:
- {from: customer, to: gate, carries: https}
- {from: gate, to: api, carries: http, protocol: http}
- {from: api, to: jobs, carries: enqueue}
border:
- gate
";

fn check_text(name: &str, text: &str) -> (Option<i32>, Value) {
    let dir = scratch(name);
    let path = dir.join(format!("{name}.yaml"));
    std::fs::write(&path, text).unwrap();
    let run = cloudspec(&["check", "--json", path.to_str().unwrap()]);
    let out: Value = serde_json::from_slice(&run.stdout).unwrap_or_else(|e| {
        panic!(
            "{e}: {}{}",
            String::from_utf8_lossy(&run.stdout),
            String::from_utf8_lossy(&run.stderr)
        )
    });
    (run.status.code(), out[0].clone())
}

fn violations(r: &Value) -> Vec<(String, String, String)> {
    r["violations"]
        .as_array()
        .unwrap_or_else(|| panic!("{r:#}"))
        .iter()
        .map(|v| {
            (
                v["rule"].as_str().unwrap().to_owned(),
                v["subject"].as_str().unwrap().to_owned(),
                v["message"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

#[test]
fn a_version_2_document_whose_parts_name_their_kind_alone_is_valid() {
    let (code, r) = check_text("kinds", KIND_ONLY);
    assert_eq!(violations(&r), [], "{r:#}");
    assert_eq!(r["valid"], true, "{r:#}");
    assert_eq!(r["architecture"], "kinds");
    assert_eq!(r["parts"], 8);
    assert_eq!(code, Some(0));
}

#[test]
fn a_part_that_writes_block_is_refused_by_name_with_the_kind_to_write() {
    let text = KIND_ONLY
        .replace(
            "    kind: service\n",
            "    block: workloads\n    kind: service\n",
        )
        .replace("  jobs:\n    kind: queue\n", "  jobs:\n    block: queue\n")
        .replace(
            "    kind: human\n    external: true\n",
            "    block: actors\n    kind: human\n    external: true\n",
        );
    let (code, r) = check_text("block", &text);
    let got = violations(&r);
    assert_eq!(
        got.iter()
            .map(|(rule, subject, _)| (rule.as_str(), subject.as_str()))
            .collect::<Vec<_>>(),
        [
            ("part_block_removed", "api"),
            ("part_block_removed", "jobs"),
            ("part_block_removed", "customer")
        ],
        "{r:#}"
    );
    for (i, part, write) in [
        (0, "api", "write kind: service"),
        (1, "jobs", "write kind: queue"),
        (2, "customer", "write kind: human"),
    ] {
        let m = &got[i].2;
        assert!(
            m.starts_with(&format!("parts.{part}.block:")) && m.ends_with(write),
            "{m}"
        );
    }
    assert_eq!(code, Some(1));
}

#[test]
fn a_version_1_document_is_refused_naming_the_version_and_the_change() {
    let text = KIND_ONLY.replace("cloudspec-architecture/2", "cloudspec-architecture/1");
    let (code, r) = check_text("v1", &text);
    let got = violations(&r);
    assert_eq!(got.len(), 1, "{r:#}");
    let (rule, subject, message) = &got[0];
    assert_eq!(rule, "format_retired");
    assert_eq!(subject, "kinds");
    for word in [
        "cloudspec-architecture/1",
        "cloudspec-architecture/2",
        "kind",
        "block",
    ] {
        assert!(message.contains(word), "{word}: {message}");
    }
    assert_eq!(r["valid"], false);
    assert_eq!(code, Some(1));
}

#[test]
fn a_kind_no_block_gives_is_unknown_and_an_external_part_may_keep_a_kind_of_its_source() {
    let text = KIND_ONLY.replace("    kind: queue\n", "    kind: relay\n");
    let (code, r) = check_text("unknown", &text);
    let got = violations(&r);
    assert_eq!(got.len(), 1, "{r:#}");
    assert_eq!(
        (got[0].0.as_str(), got[0].1.as_str()),
        ("unknown_block", "jobs")
    );
    assert!(
        got[0].2.starts_with("parts.jobs.kind: relay"),
        "{}",
        got[0].2
    );
    assert_eq!(code, Some(1));
    let text = KIND_ONLY.replace(
        "    kind: queue\n    in: shop\n",
        "    kind: relay\n    variant: smtp\n    external: true\n",
    );
    let (code, r) = check_text("external", &text);
    assert_eq!(violations(&r), [], "{r:#}");
    assert_eq!(code, Some(0));
}

/// The one kind vocabulary: every kind name with the block it belongs to, a block with kinds by
/// each of its kinds, a block without by its own name.
#[test]
fn the_format_holds_one_kind_vocabulary_with_the_block_of_each_kind() {
    let format: Value = serde_json::from_slice(
        &std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("format/format.json"))
            .unwrap(),
    )
    .unwrap();
    let kinds = format["kinds"].as_object().expect("format.json has kinds");
    for (kind, block) in [
        ("service", "workloads"),
        ("agent", "workloads"),
        ("process", "workloads"),
        ("frontend", "workloads"),
        ("snippet", "workloads"),
        ("ess_system", "workloads"),
        ("volume", "resources"),
        ("scope", "scope"),
        ("human", "actors"),
        ("remote_agent", "actors"),
        ("endpoint", "endpoints"),
        ("group", "group"),
        ("node_pool", "node_pool"),
        ("queue", "queue"),
        ("record_store", "record_store"),
    ] {
        assert_eq!(kinds.get(kind), Some(&json!(block)), "{kind}");
    }
    for (bn, b) in format["blocks"].as_object().unwrap() {
        match b["kinds"].as_object() {
            Some(ks) => {
                assert!(kinds.get(bn).is_none(), "{bn}: a block with kinds");
                for k in ks.keys() {
                    assert_eq!(kinds[k], json!(bn), "{k}");
                }
            }
            None => assert_eq!(kinds.get(bn), Some(&json!(bn)), "{bn}"),
        }
    }
    assert_eq!(
        kinds.len(),
        format["blocks"]
            .as_object()
            .unwrap()
            .values()
            .map(|b| b["kinds"].as_object().map_or(1, |k| k.len()))
            .sum::<usize>()
    );
    assert!(
        format["part"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f == "kind")
            && !format["part"]
                .as_array()
                .unwrap()
                .iter()
                .any(|f| f == "block"),
        "{:#}",
        format["part"]
    );
    // No block keeps a field named kind of its own beside the vocabulary (an actor's kind was such
    // a field before it became a kind of its block, an endpoint's is its visibility).
    for (bn, b) in format["blocks"].as_object().unwrap() {
        assert!(b["fields"].get("kind").is_none(), "{bn}: a field kind");
        for (kn, k) in b["kinds"].as_object().into_iter().flatten() {
            assert!(k["fields"].get("kind").is_none(), "{bn}.{kn}: a field kind");
        }
    }
}

/// The architecture documents of the repository, hand-written or written by a tool, as YAML: every
/// `*.yaml` under `architectures/` and `fixtures/` whose format is `cloudspec-architecture/2`.
fn documents() -> Vec<(String, serde_norway::Value)> {
    fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "yaml") {
                out.push(p);
            }
        }
    }
    let mut paths = Vec::new();
    walk(&architectures(), &mut paths);
    walk(&fixtures(), &mut paths);
    paths.sort();
    paths
        .into_iter()
        .filter_map(|p| {
            // A golden manifest set holds several documents in one file: no architecture.
            let doc: serde_norway::Value =
                serde_norway::from_slice(&std::fs::read(&p).unwrap()).ok()?;
            (doc["format"].as_str() == Some("cloudspec-architecture/2"))
                .then(|| (p.to_string_lossy().into_owned(), doc))
        })
        .collect()
}

/// Every kind a part of an architecture of the repository writes is in the one vocabulary, or the
/// kind an external part kept of its source; no part writes a block.
#[test]
fn every_kind_the_architectures_of_the_repository_write_is_in_the_vocabulary() {
    let format: Value = serde_json::from_slice(
        &std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("format/format.json"))
            .unwrap(),
    )
    .unwrap();
    let kinds = format["kinds"].as_object().unwrap();
    let docs = documents();
    assert!(docs.len() >= 100, "{} documents", docs.len());
    let mut seen = std::collections::BTreeSet::new();
    for (path, doc) in &docs {
        for (pn, p) in doc["parts"].as_mapping().into_iter().flatten() {
            let pn = pn.as_str().unwrap_or("");
            // The one broken example of `part_block_removed` writes one on purpose.
            if !path.ends_with("broken/part_block_removed.yaml") {
                assert!(p.get("block").is_none(), "{path}: parts.{pn}.block");
            }
            let kind = p["kind"].as_str();
            let external = p["external"].as_bool() == Some(true);
            match kind {
                Some(k) if kinds.contains_key(k) => {
                    seen.insert(k.to_owned());
                }
                _ if external || path.ends_with("broken/unknown_block.yaml") => {}
                _ => panic!("{path}: parts.{pn}.kind {kind:?} is no kind of the format"),
            }
        }
    }
    for k in ["human", "remote_agent", "endpoint", "service", "scope"] {
        assert!(seen.contains(k), "{k}: no architecture writes it");
    }
}

/// Two blocks that would give the same kind name: the table does not compile.
#[test]
fn two_blocks_giving_the_same_kind_name_fail_the_table() {
    let dir = scratch("table");
    let ir = dir.join("ir.json");
    std::fs::write(&ir, r#"{"domains": {}, "entities": {}, "types": {}}"#).unwrap();
    let ports = dir.join("ports.yaml");
    std::fs::write(
        &ports,
        "format: cloudspec-ports/1\nshared_refusals: []\nports: []\ntargets: {}\n",
    )
    .unwrap();
    let table = |blocks: &str| {
        format!(
            "format: cloudspec-format-table/1\ndocument: [format, parts]\npart: [kind, in]\n\
             external: [variant]\nlink: {{}}\n\
             document_needs: {{format: {{ports_note: none}}, parts: {{ports_note: none}}}}\n\
             part_needs: {{kind: {{ports_note: none}}, in: {{ports_note: none}}}}\nblocks:\n{blocks}"
        )
    };
    let run = |name: &str, blocks: &str| {
        let path = dir.join(format!("{name}.yaml"));
        std::fs::write(&path, table(blocks)).unwrap();
        let out = dir.join(format!("{name}.json"));
        let r = cloudspec(&[
            "format",
            "--ir",
            ir.to_str().unwrap(),
            "--table",
            path.to_str().unwrap(),
            "--ports",
            ports.to_str().unwrap(),
            "--out",
            out.to_str().unwrap(),
        ]);
        (r, out)
    };
    let (ok, out) = run(
        "unique",
        "  workloads: {ports_note: none, kinds: {service: {ports_note: none}, agent: {ports_note: none}}}\n  scope: {ports_note: none}\n",
    );
    assert!(
        ok.status.success(),
        "{}",
        String::from_utf8_lossy(&ok.stderr)
    );
    let compiled: Value = serde_json::from_slice(&std::fs::read(&out).unwrap()).unwrap();
    assert_eq!(
        compiled["kinds"],
        json!({"agent": "workloads", "scope": "scope", "service": "workloads"})
    );
    for (name, blocks, kind) in [
        (
            "kind-twice",
            "  workloads: {kinds: {service: {}}}\n  mesh: {kinds: {service: {}}}\n",
            "service",
        ),
        (
            "block-as-kind",
            "  workloads: {kinds: {scope: {}}}\n  scope: {}\n",
            "scope",
        ),
    ] {
        let (r, out) = run(name, blocks);
        let err = String::from_utf8_lossy(&r.stderr);
        assert!(!r.status.success(), "{name}: compiled");
        assert!(!out.exists(), "{name}: no format.json written");
        assert!(
            err.contains(&format!("kind {kind}")) && err.contains("two blocks"),
            "{name}: {err}"
        );
    }
}
