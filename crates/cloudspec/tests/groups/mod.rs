//! Groups (`kind: group`, layer 9): a grouping of parts with a summary and no runtime meaning.
//! The hand-written `architectures/groups.yaml` (40 parts in 6 groups) and
//! `architectures/groups-host.yaml` are valid with a group in a scope, a scope in a group and a
//! group in a group; a cycle of `in` is refused (`container_cycle`); a group takes `summary` and
//! `in` only; and `generate kubernetes`, `systemd` and `weft` give the same output with the
//! groups stripped (each part that sat in a group moved to the group's own container).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Output;

use serde_json::Value;
use serde_norway::Value as Yaml;
use sha2::{Digest, Sha256};

use super::{beside, cloudspec, ok, scratch, BESIDE};

const GROUPS: &str = "groups.yaml";
const HOST: &str = "groups-host.yaml";

/// A hand-written architecture under `architectures/`.
fn arch(rel: &str) -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../architectures")
        .join(rel)
        .to_string_lossy()
        .into_owned()
}

fn sha256(bytes: &[u8]) -> String {
    let mut out = String::from("sha256:");
    for b in Sha256::digest(bytes) {
        let _ = write!(out, "{b:02x}");
    }
    out
}

/// The architecture with its groups stripped: each group part is removed, and a part whose `in`
/// names a group sits in the first container above it that is no group (no `in` when there is
/// none). Written as `arch.yaml` into a scratch directory of its own.
fn stripped(src: &str, name: &str) -> String {
    let mut doc: Yaml = serde_norway::from_str(&std::fs::read_to_string(src).unwrap()).unwrap();
    let parts = doc["parts"].as_mapping().unwrap().clone();
    fn outer(parts: &serde_norway::Mapping, name: &str) -> Option<String> {
        let mut n = name.to_owned();
        for _ in 0..=parts.len() {
            let p = parts.get(n.as_str())?;
            if p["kind"].as_str() != Some("group") {
                return Some(n);
            }
            n = p.get("in")?.as_str()?.to_owned();
        }
        panic!("a cycle of in at {name}");
    }
    let mut out = serde_norway::Mapping::new();
    for (k, v) in &parts {
        if v["kind"].as_str() == Some("group") {
            continue;
        }
        let mut v = v.clone();
        if let Some(i) = v.get("in").and_then(Yaml::as_str).map(String::from) {
            let m = v.as_mapping_mut().unwrap();
            match outer(&parts, &i) {
                Some(c) => {
                    m.insert("in".into(), c.into());
                }
                None => {
                    m.remove("in");
                }
            }
        }
        out.insert(k.clone(), v);
    }
    doc.as_mapping_mut()
        .unwrap()
        .insert("parts".into(), Yaml::Mapping(out));
    let text = serde_norway::to_string(&doc).unwrap();
    assert!(!text.contains("kind: group"), "{text}");
    let path = scratch(name).join("arch.yaml");
    std::fs::write(&path, text).unwrap();
    path.to_string_lossy().into_owned()
}

/// Every file under a directory, recursively, by its path below it, as text.
fn tree(dir: &Path) -> BTreeMap<String, String> {
    fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, String>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(root, &p, out);
            } else {
                let rel = p.strip_prefix(root).unwrap().to_string_lossy().into_owned();
                out.insert(rel, std::fs::read_to_string(&p).unwrap());
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(dir, dir, &mut out);
    out
}

/// One generator run into a fresh directory: the run and every file it wrote, the coverage
/// report beside the directory under [`BESIDE`].
fn generate(
    target: &str,
    from: &str,
    name: &str,
    extra: &[&str],
) -> (Output, BTreeMap<String, String>) {
    let dir = scratch(name).join("out");
    let mut args = vec!["generate", target, "--from", from, "--out"];
    args.push(dir.to_str().unwrap());
    args.extend_from_slice(extra);
    let run = cloudspec(&args);
    let mut files = tree(&dir);
    if let Ok(text) = std::fs::read_to_string(beside(&dir)) {
        files.insert(BESIDE.into(), text);
    }
    (run, files)
}

/// `generate weft` into a fresh file: the run and the file's bytes.
fn weft(from: &str, name: &str) -> (Output, Vec<u8>) {
    let out = scratch(name).join("submission.json");
    let run = cloudspec(&[
        "generate",
        "weft",
        "--from",
        from,
        "--out",
        out.to_str().unwrap(),
    ]);
    (run, std::fs::read(&out).unwrap_or_default())
}

/// The output of the grouped architecture with its source digest written as the stripped one's:
/// the source digest (sha256 of the file read) is the one value that must differ.
fn same_but_digest(
    grouped: &BTreeMap<String, String>,
    plain: &BTreeMap<String, String>,
    digests: (&str, &str),
    what: &str,
) {
    assert!(!plain.is_empty(), "{what}: nothing written");
    let renamed: BTreeMap<String, String> = grouped
        .iter()
        .map(|(k, v)| (k.clone(), v.replace(digests.0, digests.1)))
        .collect();
    assert_eq!(
        renamed.keys().collect::<Vec<_>>(),
        plain.keys().collect::<Vec<_>>(),
        "{what}: the same files"
    );
    for (k, v) in &renamed {
        assert_eq!(v, &plain[k], "{what}: {k} differs");
    }
}

fn digests(grouped: &str, plain: &str) -> (String, String) {
    (
        sha256(&std::fs::read(grouped).unwrap()),
        sha256(&std::fs::read(plain).unwrap()),
    )
}

/// `cloudspec check --json` on one file: the exit code and its report.
fn check(file: &str) -> (Option<i32>, Value) {
    let run = cloudspec(&["check", "--json", file]);
    let out: Value = serde_json::from_slice(&run.stdout).unwrap_or_else(|e| {
        panic!("{e}: {}", String::from_utf8_lossy(&run.stdout));
    });
    (run.status.code(), out[0].clone())
}

/// The violations of a report as `(rule, subject, path of the message)`.
fn violations(r: &Value) -> Vec<(String, String, String)> {
    r["violations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| {
            let m = v["message"].as_str().unwrap();
            (
                v["rule"].as_str().unwrap().to_owned(),
                v["subject"].as_str().unwrap().to_owned(),
                m.split(':').next().unwrap().to_owned(),
            )
        })
        .collect()
}

/// The grouped architecture with text replacements, written to a scratch directory.
fn variant(name: &str, edits: &[(&str, &str)]) -> String {
    let mut text = std::fs::read_to_string(arch(GROUPS)).unwrap();
    for (from, to) in edits {
        assert!(text.contains(from), "{from}");
        text = text.replacen(from, to, 1);
    }
    let path = scratch(name).join("arch.yaml");
    std::fs::write(&path, text).unwrap();
    path.to_string_lossy().into_owned()
}

#[test]
fn a_group_in_a_scope_a_scope_in_a_group_and_a_group_in_a_group_are_valid() {
    let doc: Yaml =
        serde_norway::from_str(&std::fs::read_to_string(arch(GROUPS)).unwrap()).unwrap();
    let parts = doc["parts"].as_mapping().unwrap();
    assert_eq!(parts.len(), 40);
    let block = |n: &str| parts[n]["kind"].as_str().unwrap();
    let groups: Vec<&str> = parts
        .iter()
        .filter(|(_, p)| p["kind"].as_str() == Some("group"))
        .map(|(k, _)| k.as_str().unwrap())
        .collect();
    assert_eq!(groups.len(), 6, "{groups:?}");
    let within = |n: &str| parts[n]["in"].as_str().unwrap();
    assert_eq!(
        (block("storefront"), block(within("storefront"))),
        ("group", "scope")
    );
    assert_eq!(
        (block("back-office"), block(within("back-office"))),
        ("scope", "group")
    );
    assert_eq!(
        (block("catalog"), block(within("catalog"))),
        ("group", "group")
    );
    for f in [arch(GROUPS), arch(HOST)] {
        let (code, r) = check(&f);
        assert_eq!(r["valid"], true, "{r:#}");
        assert_eq!(code, Some(0));
    }
}

#[test]
fn a_cycle_of_in_is_refused_naming_each_part_on_it() {
    // shop -> catalog -> storefront -> shop, and operations in itself; checkout sits in the
    // cycle's scope but is on no cycle.
    let f = variant(
        "groups-cycle",
        &[
            (
                "  shop:\n    kind: scope\n",
                "  shop:\n    kind: scope\n    in: catalog\n",
            ),
            (
                "    summary: What the operators run\n",
                "    summary: What the operators run\n    in: operations\n",
            ),
        ],
    );
    let (code, r) = check(&f);
    assert_eq!(code, Some(1));
    let got: Vec<(String, String)> = violations(&r)
        .into_iter()
        .map(|(rule, subject, _)| (rule, subject))
        .collect();
    let want: Vec<(String, String)> = ["shop", "storefront", "catalog", "operations"]
        .iter()
        .map(|s| ("container_cycle".to_owned(), (*s).to_owned()))
        .collect();
    assert_eq!(got, want, "{r:#}");
    let shop = &r["violations"][0]["message"];
    assert_eq!(
        shop,
        "parts.shop.in: shop sits in itself: shop in catalog in storefront in shop"
    );
    let dir = scratch("groups-cycle-out");
    let run = cloudspec(&[
        "render",
        "html",
        "--from",
        &f,
        "--out",
        dir.join("page.html").to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(1), "render refuses the cycle");
    let (run, _) = generate("kubernetes", &f, "groups-cycle-kubernetes", &[]);
    assert_eq!(run.status.code(), Some(1), "generate refuses the cycle");
}

#[test]
fn a_group_takes_summary_and_in_only() {
    let f = variant(
        "groups-fields",
        &[(
            "    summary: What a customer browses\n",
            "    summary: What a customer browses\n    per: shop\n    variant: subsystem\n    replicas: 2\n    external: true\n    reach: http\n    source: {kind: hand}\n",
        )],
    );
    let (code, r) = check(&f);
    assert_eq!(code, Some(1));
    let got = violations(&r);
    let want: Vec<(String, String, String)> =
        ["per", "variant", "replicas", "external", "reach", "source"]
            .iter()
            .map(|k| {
                (
                    "unknown_field".to_owned(),
                    "storefront".to_owned(),
                    format!("parts.storefront.{k}"),
                )
            })
            .collect();
    assert_eq!(got, want, "{r:#}");
}

#[test]
fn a_group_sits_in_a_scope_or_another_group() {
    let f = variant(
        "groups-in-workload",
        &[(
            "    summary: Reports, audit and metrics\n    in: back-office\n",
            "    summary: Reports, audit and metrics\n    in: admin\n",
        )],
    );
    let (code, r) = check(&f);
    assert_eq!(code, Some(1));
    assert_eq!(
        violations(&r),
        [(
            "unknown_value".to_owned(),
            "reporting".to_owned(),
            "parts.reporting.in".to_owned()
        )],
        "{r:#}"
    );
}

#[test]
fn generate_kubernetes_and_weft_ignore_groups() {
    let grouped = arch(GROUPS);
    let plain = stripped(&grouped, "groups-plain");
    let ds = digests(&grouped, &plain);
    let (a, fa) = generate("kubernetes", &grouped, "groups-kubernetes", &[]);
    let (b, fb) = generate("kubernetes", &plain, "groups-kubernetes-plain", &[]);
    assert_eq!(
        b.status.code(),
        Some(0),
        "{}{}",
        String::from_utf8_lossy(&b.stdout),
        String::from_utf8_lossy(&b.stderr)
    );
    assert_eq!(a.status.code(), b.status.code());
    assert!(fb.len() > 30, "{:?}", fb.keys());
    same_but_digest(&fa, &fb, (&ds.0, &ds.1), "generate kubernetes");

    let (a, wa) = weft(&grouped, "groups-weft");
    let (b, wb) = weft(&plain, "groups-weft-plain");
    assert_eq!(a.status.code(), b.status.code());
    assert!(!wb.is_empty(), "no submission written");
    assert!(wa == wb, "generate weft: the submissions differ");
}

#[test]
fn generate_systemd_and_weft_ignore_groups() {
    let grouped = arch(HOST);
    let plain = stripped(&grouped, "groups-host-plain");
    let ds = digests(&grouped, &plain);
    for scope in ["workstation", "build-node"] {
        let (a, fa) = generate(
            "systemd",
            &grouped,
            &format!("groups-systemd-{scope}"),
            &["--scope", scope],
        );
        let (b, fb) = generate(
            "systemd",
            &plain,
            &format!("groups-systemd-{scope}-plain"),
            &["--scope", scope],
        );
        assert_eq!(
            b.status.code(),
            Some(0),
            "{scope}: {}{}",
            String::from_utf8_lossy(&b.stdout),
            String::from_utf8_lossy(&b.stderr)
        );
        assert_eq!(a.status.code(), b.status.code(), "{scope}");
        assert!(
            fb.keys().any(|k| k.ends_with(".service")),
            "{scope}: {:?}",
            fb.keys()
        );
        same_but_digest(
            &fa,
            &fb,
            (&ds.0, &ds.1),
            &format!("generate systemd --scope {scope}"),
        );
    }
    let (a, wa) = weft(&grouped, "groups-host-weft");
    let (b, wb) = weft(&plain, "groups-host-weft-plain");
    assert_eq!(a.status.code(), b.status.code());
    assert!(!wb.is_empty(), "no submission written");
    assert!(wa == wb, "generate weft: the submissions differ");
    let doc: Value = serde_json::from_slice(&wa).unwrap();
    let cleanup = doc["coverage"]["steps"][0]["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["object"] == "parts.cleanup")
        .expect("the snippet in a group is covered");
    // Its innermost scope is workstation, placed on a host: weft runs a snippet's Job on any
    // node, so the snippet is refused for that placement, not for its group.
    assert_eq!(
        (cleanup["status"].as_str(), cleanup["rule"].as_str()),
        (Some("refused"), Some("weft_snippet_placement_unsupported")),
        "{cleanup}"
    );
    assert_eq!(doc["architecture"]["parts"]["cleanup"]["in"], "workstation");
}

#[test]
fn a_part_in_groups_is_in_its_innermost_scope() {
    let (_, files) = generate("kubernetes", &arch(GROUPS), "groups-scope", &[]);
    for f in [
        "deployment-shop-edge-proxy.yaml",
        "deployment-shop-web.yaml",
        "deployment-shop-recommendations.yaml",
        "statefulset-shop-orders.yaml",
        "deployment-back-office-admin.yaml",
        "deployment-back-office-reports.yaml",
        "00-namespace-shop.yaml",
        "00-namespace-back-office.yaml",
    ] {
        assert!(files.contains_key(f), "{f}: {:?}", files.keys());
    }
    for g in [
        "storefront",
        "catalog",
        "checkout",
        "accounts",
        "operations",
        "reporting",
    ] {
        assert!(
            !files.keys().any(|k| k.contains(&format!("-{g}"))),
            "{g} is no object: {:?}",
            files.keys()
        );
        assert!(
            !files[BESIDE].contains(&format!("parts.{g}\"")),
            "{g} has no coverage entry"
        );
    }
    let dir = scratch("groups-scope-check").join("out");
    ok(&[
        "generate",
        "kubernetes",
        "--from",
        &arch(GROUPS),
        "--out",
        dir.to_str().unwrap(),
    ]);
    ok(&[
        "check",
        "kubernetes",
        "--dir",
        dir.to_str().unwrap(),
        "--declared",
        &arch(GROUPS),
    ]);
}
