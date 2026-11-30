//! A bundle whose architecture nests another architecture (`fixtures/agenticspec/nested/`,
//! hand-written): the part `catalog` is `{block: architecture, digest}`, pinned by the canonical
//! digest of the document the bundle carries under `nested.<digest>`. Its parts become parts of
//! the result named `catalog.<part>`, written under their label `catalog-<part>`.
//! `flat.bundle.yaml` is the same architecture written flat under those labels.

use std::collections::BTreeMap;

use serde_json::Value;

use super::{entry, fx, generate, scratch, status_rule, translate_variant, T};

const NESTED: &str = "agenticspec/nested/nested.bundle.yaml";
const FLAT: &str = "agenticspec/nested/flat.bundle.yaml";
const PIN: &str = "sha256:da7c322fc5cde5ca865c9b3e65cb58c833b600ac70109e000704ebc4d53af5e4";

/// The nested fixture with each `(from, to)` replaced once, in the scratch directory.
fn variant(name: &str, pairs: &[(&str, &str)]) -> String {
    let mut text = std::fs::read_to_string(fx(NESTED)).unwrap();
    for (from, to) in pairs {
        assert!(text.contains(from), "{from}");
        text = text.replacen(from, to, 1);
    }
    let path = scratch(name).join("bundle.yaml");
    std::fs::write(&path, text).unwrap();
    path.to_string_lossy().into_owned()
}

/// Every refused entry of a coverage report: object, rule and note.
fn refused(cov: &Value) -> Vec<(String, String, String)> {
    cov["steps"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| s["entries"].as_array().unwrap())
        .filter(|e| e["status"] == "refused")
        .map(|e| {
            (
                e["object"].as_str().unwrap_or("").to_owned(),
                e["rule"].as_str().unwrap_or("").to_owned(),
                e["note"].as_str().unwrap_or("").to_owned(),
            )
        })
        .collect()
}

/// Every `sha256:<64 hex>` in a text, in order.
fn digests(text: &str) -> Vec<String> {
    text.match_indices("sha256:")
        .filter_map(|(i, _)| text.get(i..i + 71))
        .filter(|d| d[7..].bytes().all(|b| b.is_ascii_hexdigit()))
        .map(String::from)
        .collect()
}

#[test]
fn the_parts_of_a_nested_architecture_are_parts_of_the_result_under_module_dash_part() {
    let (code, cov, arch) = translate_variant(&variant("translate", &[]));
    assert_eq!(code, Some(0), "{:?}", refused(&cov));
    let arch: serde_norway::Value = serde_norway::from_str(&arch.unwrap()).unwrap();
    let parts = arch["parts"].as_mapping().unwrap();
    let names: Vec<&str> = parts.keys().filter_map(|k| k.as_str()).collect();
    for p in [
        "front",
        "user",
        "catalog-index",
        "catalog-store",
        "catalog-source",
    ] {
        assert!(names.contains(&p), "{p} in {names:?}");
    }
    for p in [
        "catalog",
        "catalog.index",
        "catalog.store",
        "catalog.source",
    ] {
        assert!(!names.contains(&p), "{p} in {names:?}");
    }
    assert_eq!(
        arch["parts"]["catalog-index"]["kind"].as_str(),
        Some("service")
    );
    assert_eq!(
        arch["parts"]["catalog-store"]["kind"].as_str(),
        Some("service")
    );
    assert_eq!(
        arch["parts"]["catalog-source"]["external"].as_bool(),
        Some(true)
    );
    let links: Vec<(&str, &str)> = arch["links"]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|l| (l["from"].as_str().unwrap(), l["to"].as_str().unwrap()))
        .collect();
    for l in [
        ("front", "catalog-index"),
        ("catalog-index", "catalog-store"),
        ("catalog-index", "catalog-source"),
    ] {
        assert!(links.contains(&l), "{l:?} in {links:?}");
    }
    let e = entry(&cov, T, "architecture.document.parts.catalog");
    assert_eq!(status_rule(e), (Some("mapped"), None));
    assert!(e["note"].as_str().unwrap().contains(PIN), "{e}");
    assert_eq!(e["placement"], "nested", "{e}");
    assert_eq!(e["digest"], PIN, "{e}");
    for p in ["index", "store", "source"] {
        let e = entry(&cov, T, &format!("architecture.document.parts.catalog.{p}"));
        assert_eq!(e["placement"], "kept", "{e}");
        assert_eq!(e["to"], format!("parts.catalog-{p}"), "{e}");
    }
    let e = entry(&cov, T, &format!("nested.{PIN}"));
    assert_eq!(status_rule(e), (Some("mapped"), None));
}

/// The NetworkPolicies of a generated directory: file name to `spec`.
fn rules(dir: &std::path::Path) -> BTreeMap<String, serde_norway::Value> {
    std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("networkpolicy-")
        })
        .map(|p| {
            let v: serde_norway::Value =
                serde_norway::from_slice(&std::fs::read(&p).unwrap()).unwrap();
            (
                p.file_name().unwrap().to_string_lossy().into_owned(),
                v["spec"].clone(),
            )
        })
        .collect()
}

#[test]
fn a_link_into_a_nested_architecture_gives_the_network_rules_of_a_flat_one() {
    let nested = rules(&generate(&fx(NESTED), "nested"));
    let flat = rules(&generate(&fx(FLAT), "flat"));
    assert!(
        nested.contains_key("networkpolicy-pair-allow-catalog-index.yaml"),
        "{:?}",
        nested.keys()
    );
    let from = &nested["networkpolicy-pair-allow-catalog-index.yaml"]["ingress"];
    assert!(
        serde_norway::to_string(from)
            .unwrap()
            .contains("name: front"),
        "the index admits the front: {from:?}"
    );
    assert_eq!(nested, flat);
}

#[test]
fn a_nested_document_off_its_pin_is_refused_naming_the_module_and_both_digests() {
    let b = variant(
        "mismatch",
        &[(
            "        store: {block: runtime}",
            "        store: {block: runtime, replicas: 2}",
        )],
    );
    let (code, cov, arch) = translate_variant(&b);
    assert_eq!(code, Some(1));
    assert!(arch.is_none());
    let r = refused(&cov);
    let (_, _, note) = r
        .iter()
        .find(|(o, rule, _)| {
            o == "architecture.document.parts.catalog" && rule == "nested_document_mismatch"
        })
        .unwrap_or_else(|| panic!("{r:?}"));
    assert!(note.contains("catalog"), "{note}");
    let ds = digests(note);
    assert!(ds.contains(&PIN.to_owned()), "{note}");
    assert!(ds.iter().any(|d| d != PIN), "{note}");

    let zeros = "sha256:0000000000000000000000000000000000000000000000000000000000000000";
    let b = variant(
        "missing",
        &[(
            &format!("digest: \"{PIN}\""),
            &format!("digest: \"{zeros}\""),
        )],
    );
    let (code, cov, _) = translate_variant(&b);
    assert_eq!(code, Some(1));
    let r = refused(&cov);
    let (_, _, note) = r
        .iter()
        .find(|(o, rule, _)| {
            o == "architecture.document.parts.catalog" && rule == "nested_document_missing"
        })
        .unwrap_or_else(|| panic!("{r:?}"));
    assert!(note.contains("catalog") && note.contains(zeros), "{note}");
}

#[test]
fn a_dotted_name_that_names_no_nested_part_is_refused_naming_the_module_and_the_part() {
    let b = variant(
        "link",
        &[(
            "- {from: front, to: catalog.index, carries: lookup}",
            "- {from: front, to: catalog.nothing, carries: lookup}",
        )],
    );
    let (code, cov, _) = translate_variant(&b);
    assert_eq!(code, Some(1));
    let r = refused(&cov);
    let (_, _, note) = r
        .iter()
        .find(|(o, rule, _)| o == "architecture.document.links[1]" && rule == "unknown_link_parts")
        .unwrap_or_else(|| panic!("{r:?}"));
    assert!(
        note.contains("catalog") && note.contains("nothing"),
        "{note}"
    );

    let b = variant(
        "external",
        &[(
            "{part: catalog.source, kind: tool",
            "{part: catalog.ghost, kind: tool",
        )],
    );
    let (code, cov, _) = translate_variant(&b);
    assert_eq!(code, Some(1));
    let r = refused(&cov);
    let (_, _, note) = r
        .iter()
        .find(|(o, rule, _)| o == "external[1]" && rule == "external_unknown")
        .unwrap_or_else(|| panic!("{r:?}"));
    assert!(note.contains("catalog") && note.contains("ghost"), "{note}");
}

#[test]
fn a_nested_part_whose_label_another_part_has_is_a_part_name_collision() {
    let b = variant(
        "collision",
        &[
            (
                "      user: {block: principal, kind: human}",
                "      user: {block: principal, kind: human}\n      catalog-store: {block: tool}",
            ),
            (
                "- {part: user, kind: human, reach: {name: user}}",
                "- {part: user, kind: human, reach: {name: user}}\n- {part: catalog-store, kind: tool, reach: {name: store}}",
            ),
        ],
    );
    let (code, cov, arch) = translate_variant(&b);
    assert_eq!(code, Some(1));
    assert!(arch.is_none());
    let r = refused(&cov);
    let hits: Vec<&String> = r
        .iter()
        .filter(|(_, rule, _)| rule == "part_name_collision")
        .map(|(_, _, note)| note)
        .collect();
    assert_eq!(hits.len(), 2, "{r:?}");
    assert!(
        hits.iter()
            .all(|n| n.contains("catalog.store") && n.contains("catalog-store")),
        "{hits:?}"
    );
}
