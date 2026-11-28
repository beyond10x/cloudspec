//! One core unit that packs a runtime, a loop and two border channels
//! (`fixtures/agenticspec/packing/`): a border part packed in a unit names that unit, and two links
//! that meet once their ends name the units that pack them are merged, whichever of them moved.

use serde_json::Value;

use super::{entry, status_rule, translate_variant, translate_yaml, variant_many, T};

const PACKING: &str = "agenticspec/packing/packing.bundle.yaml";
const LOOP_LINK: &str = "    - {from: loop, to: model, carries: model_call}\n";
const RUNTIME_LINK: &str = "    - {from: assistant, to: model, carries: model_call}\n";

/// The `(from, to, carries)` of each translated link.
fn links(arch: &serde_norway::Value) -> Vec<(String, String, String)> {
    arch["links"]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|l| {
            let f = |k: &str| l[k].as_str().unwrap_or_default().to_owned();
            (f("from"), f("to"), f("carries"))
        })
        .collect()
}

fn to_model(arch: &serde_norway::Value) -> Vec<String> {
    links(arch)
        .into_iter()
        .filter(|(f, t, _)| f == "assistant" && t == "model")
        .map(|(_, _, c)| c)
        .collect()
}

fn note(e: &Value) -> String {
    e["note"].as_str().unwrap_or_default().to_owned()
}

#[test]
fn a_border_part_packed_in_a_unit_names_that_unit_with_loss() {
    let (code, cov, arch) = translate_variant(&variant_many(PACKING, "packing-border", &[]));
    assert_eq!(code, Some(0), "{cov}");
    let arch = translate_yaml(arch);
    assert_eq!(
        arch["border"].as_sequence().unwrap(),
        &vec![serde_norway::Value::from("assistant")]
    );
    let page = entry(&cov, T, "architecture.document.border[0]");
    assert_eq!(status_rule(page), (Some("mapped_with_loss"), None));
    assert_eq!(page["to"], "border[0]");
    assert!(note(page).contains("packed in unit assistant"), "{page}");
    let chat = entry(&cov, T, "architecture.document.border[1]");
    assert_eq!(status_rule(chat), (Some("mapped_with_loss"), None));
    assert_eq!(chat["to"], "border[0]");
    assert!(note(chat).contains("packed in unit assistant"), "{chat}");
}

#[test]
fn the_unit_is_on_the_border_once_beside_a_part_it_packs() {
    for (case, border, note_of_second) in [
        (
            "unit-first",
            "[assistant, page]",
            "the unit is on the border once",
        ),
        ("unit-later", "[page, assistant]", "on the border already"),
    ] {
        let b = variant_many(
            PACKING,
            &format!("packing-border-{case}"),
            &[("border: [page, chat]", &format!("border: {border}"))],
        );
        let (code, cov, arch) = translate_variant(&b);
        assert_eq!(code, Some(0), "{case}: {cov}");
        assert_eq!(
            translate_yaml(arch)["border"].as_sequence().unwrap(),
            &vec![serde_norway::Value::from("assistant")],
            "{case}"
        );
        let second = entry(&cov, T, "architecture.document.border[1]");
        assert_eq!(
            status_rule(second),
            (Some("mapped_with_loss"), None),
            "{case}"
        );
        assert!(note(second).contains(note_of_second), "{case}: {second}");
    }
}

#[test]
fn a_border_part_that_resolves_to_nothing_is_still_refused() {
    let b = variant_many(
        PACKING,
        "packing-border-nowhere",
        &[("border: [page, chat]", "border: [page, nowhere]")],
    );
    let (code, cov, _) = translate_variant(&b);
    assert_eq!(code, Some(1));
    assert_eq!(
        status_rule(entry(&cov, T, "border[1]")),
        (Some("refused"), Some("border_without_part"))
    );
}

#[test]
fn links_that_meet_after_packing_merge_whichever_of_them_moved() {
    // The fixture: the earlier link moved (loop -> model), the later one is the document's own.
    let earlier = variant_many(PACKING, "packing-merge-earlier", &[]);
    // The later link moved: the document's own link first.
    let later = variant_many(
        PACKING,
        "packing-merge-later",
        &[
            (LOOP_LINK, ""),
            (RUNTIME_LINK, &format!("{RUNTIME_LINK}{LOOP_LINK}")),
        ],
    );
    // Both moved: the second link comes from the page, packed in the same unit.
    let both = variant_many(
        PACKING,
        "packing-merge-both",
        &[(
            RUNTIME_LINK,
            "    - {from: page, to: model, carries: model_call}\n",
        )],
    );
    for (case, b) in [("earlier", earlier), ("later", later), ("both", both)] {
        let (code, cov, arch) = translate_variant(&b);
        assert_eq!(code, Some(0), "{case}: {cov}");
        let arch = translate_yaml(arch);
        assert_eq!(to_model(&arch), ["model_call"], "{case}");
        let merged = entry(&cov, T, "architecture.document.links[4]");
        assert_eq!(
            status_rule(merged),
            (Some("mapped_with_loss"), None),
            "{case}"
        );
        let kept = merged["to"].as_str().unwrap();
        assert!(kept.starts_with("links["), "{case}: {merged}");
        assert!(note(merged).contains("merged"), "{case}: {merged}");
    }
}

#[test]
fn links_that_meet_after_packing_keep_the_carries_of_both() {
    let b = variant_many(
        PACKING,
        "packing-merge-carries",
        &[(
            RUNTIME_LINK,
            "    - {from: assistant, to: model, carries: embedding}\n",
        )],
    );
    let (code, cov, arch) = translate_variant(&b);
    assert_eq!(code, Some(0), "{cov}");
    let mut carries = to_model(&translate_yaml(arch));
    carries.sort();
    assert_eq!(carries, ["embedding", "model_call"]);
}

#[test]
fn two_links_on_one_pair_in_the_document_neither_moved_are_still_refused() {
    let b = variant_many(PACKING, "packing-twice", &[(LOOP_LINK, RUNTIME_LINK)]);
    let (code, cov, _) = translate_variant(&b);
    assert_eq!(code, Some(1));
    let refused: Vec<(Option<&str>, Option<&str>)> = cov["steps"][0]["entries"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["status"] == "refused")
        .map(status_rule)
        .collect();
    assert_eq!(refused, [(Some("refused"), Some("link_declared_twice"))]);
}
