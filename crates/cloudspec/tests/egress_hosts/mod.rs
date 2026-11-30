//! Egress to a host name (`story:egress-host-names`): a unit with any `egress` entry may reach
//! the cluster's resolver, whether or not the entry got a rule; the binding's
//! `network.addresses: {<host name>: <IP or CIDR>}` gives a host name its address, and an egress
//! entry to that host becomes an `ipBlock` rule with its port, mapped with loss naming the host
//! and the address. Without an address no rule is written and the loss names the binding field;
//! no rule is ever widened to any address. The check refuses an entry of another form
//! (`binding_address_form`). On `architectures/egress-hosts.yaml` (unit `dialer`, egress to
//! `peer.example:5060`), golden `fixtures/kubernetes/egress-hosts` with
//! `architectures/egress-hosts.binding.yaml` and `fixtures/kubernetes/egress-hosts-unbound`
//! without it.

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{architectures, beside, cloudspec, coverage, entry, fixtures, fx, output, scratch};

const ARCH: &str = "architectures/egress-hosts.yaml";
const POLICY: &str = "networkpolicy-desk-allow-dialer.yaml";

fn binding() -> String {
    architectures()
        .join("egress-hosts.binding.yaml")
        .to_string_lossy()
        .into_owned()
}

fn said(o: &std::process::Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

/// `generate kubernetes` of the architecture, with the binding or without, into the scratch
/// directory `name`.
fn generate(name: &str, binding: Option<&str>) -> PathBuf {
    let out = scratch(name).join("manifests");
    let arch = fx(ARCH);
    let mut args = vec!["generate", "kubernetes", "--from", &arch];
    if let Some(b) = binding {
        args.extend(["--binding", b]);
    }
    args.extend(["--out", out.to_str().unwrap()]);
    let run = cloudspec(&args);
    assert!(run.status.success(), "{}", said(&run));
    out
}

/// The egress rules of the dialer's NetworkPolicy.
fn egress(dir: &Path) -> Vec<serde_norway::Value> {
    let doc: serde_norway::Value =
        serde_norway::from_slice(&std::fs::read(dir.join(POLICY)).unwrap()).unwrap();
    doc["spec"]["egress"].as_sequence().unwrap().clone()
}

fn is_resolver(r: &serde_norway::Value) -> bool {
    let to = &r["to"][0];
    to["namespaceSelector"]["matchLabels"]["kubernetes.io/metadata.name"].as_str()
        == Some("kube-system")
        && to["podSelector"]["matchLabels"]["k8s-app"].as_str() == Some("kube-dns")
        && r["ports"]
            .as_sequence()
            .unwrap()
            .iter()
            .map(|p| (p["protocol"].as_str().unwrap(), p["port"].as_u64().unwrap()))
            .collect::<Vec<_>>()
            == [("UDP", 53), ("TCP", 53)]
}

#[test]
fn a_unit_whose_egress_got_no_rule_still_reaches_the_resolver() {
    let out = generate("unbound", None);
    let rules = egress(&out);
    assert_eq!(rules.len(), 1, "only the resolver rule: {rules:?}");
    assert!(is_resolver(&rules[0]), "{rules:?}");
    let text = std::fs::read_to_string(out.join(POLICY)).unwrap();
    assert!(!text.contains("ipBlock"), "never widened to any address");
    let cov = coverage(&beside(&out));
    let g = "generate kubernetes";
    let e = entry(&cov, g, "parts.dialer.egress[0]");
    assert_eq!(e["status"], "mapped_with_loss");
    assert!(e.get("to").is_none(), "no rule: {e}");
    let note = e["note"].as_str().unwrap();
    assert!(
        note.contains("peer.example") && note.contains("network.addresses"),
        "the loss names the host and the binding field that would give an address: {note}"
    );
    let dns = entry(&cov, g, "parts.dialer.network.dns");
    assert_eq!(dns["to"], "NetworkPolicy desk/allow-dialer egress[0]");
    assert_eq!(
        output(&out),
        output(&fixtures().join("kubernetes/egress-hosts-unbound"))
    );
}

#[test]
fn a_binding_address_gives_a_host_name_its_ipblock_rule() {
    let b = binding();
    let out = generate("bound", Some(&b));
    let rules = egress(&out);
    assert_eq!(rules.len(), 2, "{rules:?}");
    assert_eq!(
        rules[0]["to"][0]["ipBlock"]["cidr"].as_str(),
        Some("192.0.2.10/32")
    );
    assert_eq!(rules[0]["ports"][0]["port"].as_u64(), Some(5060));
    assert_eq!(rules[0]["ports"][0]["protocol"].as_str(), Some("TCP"));
    assert!(is_resolver(&rules[1]), "{rules:?}");
    let cov = coverage(&beside(&out));
    let e = entry(&cov, "generate kubernetes", "parts.dialer.egress[0]");
    assert_eq!(e["status"], "mapped_with_loss");
    assert_eq!(e["to"], "NetworkPolicy desk/allow-dialer egress[0]");
    let note = e["note"].as_str().unwrap();
    assert!(
        note.contains("peer.example")
            && note.contains("192.0.2.10/32")
            && note.contains("network.addresses"),
        "the loss names the host and the address the binding gave: {note}"
    );
    assert_eq!(
        output(&out),
        output(&fixtures().join("kubernetes/egress-hosts"))
    );
}

/// `story:udp-range-peer-by-pods`: the binding may give a host name pods of the cluster instead
/// of an address; the egress entry's rule names them by namespace and labels, never an
/// `ipBlock`, with its port, mapped, and the manifest check holds it to that binding.
#[test]
fn binding_pods_give_a_host_name_its_rule_by_namespace_and_labels() {
    let path = scratch("pods-binding").join("b.binding.yaml");
    std::fs::write(
        &path,
        "binding: desk-a\narchitecture: egress-hosts\nnetwork:\n  addresses:\n    peer.example: {namespace: voice, labels: {role: peer}}\n",
    )
    .unwrap();
    let b = path.to_string_lossy().into_owned();
    let out = generate("pods-bound", Some(&b));
    let rules = egress(&out);
    assert_eq!(rules.len(), 2, "{rules:?}");
    let want: serde_norway::Value = serde_norway::from_str(
        "{to: [{namespaceSelector: {matchLabels: {kubernetes.io/metadata.name: voice}}, podSelector: {matchLabels: {role: peer}}}], ports: [{protocol: TCP, port: 5060}]}",
    )
    .unwrap();
    assert_eq!(rules[0], want);
    assert!(is_resolver(&rules[1]), "{rules:?}");
    let cov = coverage(&beside(&out));
    let e = entry(&cov, "generate kubernetes", "parts.dialer.egress[0]");
    assert_eq!(e["status"], "mapped", "{e:#}");
    assert!(
        e["note"].as_str().unwrap().contains("peer.example"),
        "{e:#}"
    );
    let dir = out.to_string_lossy().into_owned();
    let arch = fx(ARCH);
    let with = cloudspec(&[
        "check",
        "kubernetes",
        "--dir",
        &dir,
        "--declared",
        &arch,
        "--binding",
        &b,
    ]);
    assert!(with.status.success(), "{}", said(&with));
    let without = cloudspec(&["check", "kubernetes", "--dir", &dir, "--declared", &arch]);
    assert_eq!(without.status.code(), Some(1), "{}", said(&without));
}

#[test]
fn the_manifest_check_holds_an_ipblock_of_a_host_to_the_binding_that_gave_it() {
    let golden = fixtures().join("kubernetes/egress-hosts");
    let dir = golden.to_string_lossy().into_owned();
    let arch = fx(ARCH);
    let b = binding();
    let with = cloudspec(&[
        "check",
        "kubernetes",
        "--dir",
        &dir,
        "--declared",
        &arch,
        "--binding",
        &b,
    ]);
    assert!(with.status.success(), "{}", said(&with));
    let without = cloudspec(&["check", "kubernetes", "--dir", &dir, "--declared", &arch]);
    assert_eq!(without.status.code(), Some(1), "{}", said(&without));
    let report: Value = serde_json::from_slice(&without.stdout).unwrap();
    let rules: Vec<&str> = report["violations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["rule"].as_str().unwrap())
        .collect();
    assert_eq!(rules, ["egress_undeclared"], "{report:#}");
    let unbound = fixtures().join("kubernetes/egress-hosts-unbound");
    let run = cloudspec(&[
        "check",
        "kubernetes",
        "--dir",
        unbound.to_str().unwrap(),
        "--declared",
        &arch,
    ]);
    assert!(
        run.status.success(),
        "the resolver rule is declared: {}",
        said(&run)
    );
}

#[test]
fn the_check_refuses_a_binding_address_of_another_form() {
    let arch = fx(ARCH);
    for (case, text, subject) in [
        (
            "host",
            "network:\n  addresses:\n    Peer_Host: 192.0.2.10\n",
            "Peer_Host",
        ),
        (
            "ip-key",
            "network:\n  addresses:\n    192.0.2.9: 192.0.2.10\n",
            "192.0.2.9",
        ),
        (
            "name",
            "network:\n  addresses:\n    peer.example: other.example\n",
            "peer.example",
        ),
        (
            "any-v4",
            "network:\n  addresses:\n    peer.example: 0.0.0.0/0\n",
            "peer.example",
        ),
        (
            "any-v6",
            "network:\n  addresses:\n    peer.example: \"::/0\"\n",
            "peer.example",
        ),
        (
            "port",
            "network:\n  addresses:\n    peer.example: 192.0.2.10:5060\n",
            "peer.example",
        ),
        (
            "list",
            "network:\n  addresses: [peer.example]\n",
            "network.addresses",
        ),
    ] {
        let path = scratch(case).join("b.binding.yaml");
        std::fs::write(
            &path,
            format!("binding: desk-a\narchitecture: egress-hosts\n{text}"),
        )
        .unwrap();
        let run = cloudspec(&[
            "check",
            "--json",
            "--binding",
            path.to_str().unwrap(),
            &arch,
        ]);
        assert_eq!(run.status.code(), Some(1), "{case}: {}", said(&run));
        let r: Value = serde_json::from_slice(&run.stdout).unwrap();
        let found: Vec<(&str, &str)> = r[0]["violations"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| (v["rule"].as_str().unwrap(), v["subject"].as_str().unwrap()))
            .collect();
        assert_eq!(found, [("binding_address_form", subject)], "{case}");
    }
    for (case, value) in [
        ("ip", "192.0.2.10"),
        ("cidr", "192.0.2.0/24"),
        ("v6", "\"2001:db8::1\""),
    ] {
        let path = scratch(&format!("ok-{case}")).join("b.binding.yaml");
        std::fs::write(
            &path,
            format!("binding: desk-a\narchitecture: egress-hosts\nnetwork:\n  addresses:\n    peer.example: {value}\n"),
        )
        .unwrap();
        let run = cloudspec(&[
            "check",
            "--json",
            "--binding",
            path.to_str().unwrap(),
            &arch,
        ]);
        assert_eq!(run.status.code(), Some(0), "{case}: {}", said(&run));
    }
}
