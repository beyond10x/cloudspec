//! An out port linked to an external part (`docs/layers/composition.md` § Addresses of contract
//! ports): the link that names the out port (`from_port`) is carried by the egress rule of the
//! part's reach, the rule an egress entry `{to: <part>}` writes, written once when the part has
//! such an entry too, and held as declared by `check kubernetes --declared`. A link with no
//! `from_port` keeps its form: an egress entry of the source decides.

use std::path::Path;

use serde_norway::Value as Y;

use super::{entries, run, yaml, ARCH};
use crate::cloudspec;

/// `ARCH` (the back on 9000) with an out port `hosted` of the front linked to an external
/// `provider` reached as `reach`; `from_port` on the link when `named`, and the front's own
/// `egress` entries when given.
fn arch(reach: &str, named: bool, egress: &str) -> String {
    let from_port = if named { ", from_port: hosted" } else { "" };
    ARCH.replace("BACK_PORT", ", tcp: 9000")
        .replace(
            "    - {name: models, direction: out, kind: use, contract: model_endpoint/1}\n",
            &format!("    - {{name: models, direction: out, kind: use, contract: model_endpoint/1}}\n    - {{name: hosted, direction: out, kind: need, contract: model_endpoint/1}}\n{egress}"),
        )
        .replace(
            "links:\n",
            &format!("  provider:\n    kind: model_endpoint\n    external: true\n{reach}links:\n- {{from: front, to: provider, carries: model_endpoint.invoke{from_port}}}\n"),
        )
}

/// The egress rules of the front's NetworkPolicy.
fn egress(out: &Path) -> Vec<Y> {
    yaml(&out.join("networkpolicy-shop-allow-front.yaml"))["spec"]["egress"]
        .as_sequence()
        .cloned()
        .unwrap_or_default()
}

/// The rules of `rules` to the ipBlock `cidr`.
fn to_block<'a>(rules: &'a [Y], cidr: &str) -> Vec<&'a Y> {
    rules
        .iter()
        .filter(|r| r["to"][0]["ipBlock"]["cidr"].as_str() == Some(cidr))
        .collect()
}

#[test]
fn a_linked_out_port_to_an_external_part_is_carried_by_the_egress_of_its_reach() {
    let (r, out, cov) = run(
        "reach",
        &arch("    reach: {address: '192.0.2.10:443'}\n", true, ""),
        None,
    );
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let rules = egress(&out);
    let to = to_block(&rules, "192.0.2.10/32");
    assert_eq!(to.len(), 1, "{rules:?}");
    assert_eq!(to[0]["ports"][0]["port"].as_u64(), Some(443), "{rules:?}");
    assert!(
        rules.iter().any(
            |r| r["to"][0]["podSelector"]["matchLabels"]["k8s-app"].as_str() == Some("kube-dns")
        ),
        "the resolver rule: {rules:?}"
    );
    let notes: Vec<String> = entries(&cov, "links[0].network")
        .iter()
        .map(|e| format!("{} {}", e["status"], e["note"]))
        .collect();
    assert!(
        notes
            .iter()
            .any(|n| n.contains("\"mapped\"") && n.contains("ipBlock 192.0.2.10/32")),
        "{notes:?}"
    );
}

#[test]
fn an_external_part_reached_as_pods_is_reached_by_its_pods() {
    let (r, out, _) = run(
        "pods",
        &arch(
            "    reach:\n      pods: {namespace: models, labels: {role: model-server}}\n",
            true,
            "",
        ),
        None,
    );
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let rules = egress(&out);
    assert!(
        rules
            .iter()
            .any(
                |r| r["to"][0]["namespaceSelector"]["matchLabels"]["kubernetes.io/metadata.name"]
                    .as_str()
                    == Some("models")
                    && r["to"][0]["podSelector"]["matchLabels"]["role"].as_str()
                        == Some("model-server")
            ),
        "{rules:?}"
    );
}

#[test]
fn the_rule_of_an_egress_entry_to_the_same_part_is_written_once() {
    let (r, out, _) = run(
        "once",
        &arch(
            "    reach: {address: '192.0.2.10:443'}\n",
            true,
            "    egress:\n    - {to: provider}\n",
        ),
        None,
    );
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let rules = egress(&out);
    assert_eq!(to_block(&rules, "192.0.2.10/32").len(), 1, "{rules:?}");
}

#[test]
fn a_link_that_names_no_out_port_keeps_its_form() {
    let (r, out, cov) = run(
        "unnamed",
        &arch("    reach: {address: '192.0.2.10:443'}\n", false, ""),
        None,
    );
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    assert!(to_block(&egress(&out), "192.0.2.10/32").is_empty());
    let notes: Vec<String> = entries(&cov, "links[0].network")
        .iter()
        .map(|e| e["note"].as_str().unwrap_or_default().to_owned())
        .collect();
    assert!(
        notes
            .iter()
            .any(|n| n.contains("an egress entry of the source decides")),
        "{notes:?}"
    );
}

#[test]
fn check_kubernetes_declared_holds_the_rule_of_the_link() {
    let text = arch("    reach: {address: '192.0.2.10:443'}\n", true, "");
    let (r, out, _) = run("declared", &text, None);
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let arch_file = out.parent().unwrap().join("ports.yaml");
    let ok = cloudspec(&[
        "check",
        "kubernetes",
        "--dir",
        out.to_str().unwrap(),
        "--declared",
        arch_file.to_str().unwrap(),
    ]);
    assert!(
        ok.status.success(),
        "{}{}",
        String::from_utf8_lossy(&ok.stdout),
        String::from_utf8_lossy(&ok.stderr)
    );
}
