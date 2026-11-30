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

// An address resolved at apply time (`story:binding-address-resolved-at-apply`): the binding
// gives a host name the token `cluster-host`, the address of the host the cluster runs on, which
// differs per machine. The rule's peer is the placeholder `<cluster-host:<host name>>`, listed
// with its host in `<dir>.placeholders.json`, and the documented apply step replaces it.

/// The token, and the placeholder `generate kubernetes` writes for `peer.example`.
const TOKEN: &str = "cluster-host";
const PLACEHOLDER: &str = "<cluster-host:peer.example>";

/// A binding of the architecture that gives `peer.example` the value `value`, in the scratch
/// directory `name`.
fn binding_with(name: &str, value: &str) -> String {
    let path = scratch(name).join("b.binding.yaml");
    std::fs::write(
        &path,
        format!("binding: desk-a\narchitecture: egress-hosts\nnetwork:\n  addresses:\n    peer.example: {value}\n"),
    )
    .unwrap();
    path.to_string_lossy().into_owned()
}

/// The list of placeholders beside an output directory: `<dir>.placeholders.json`.
fn placeholders(dir: &Path) -> PathBuf {
    let name = dir.file_name().unwrap().to_string_lossy();
    dir.with_file_name(format!("{name}.placeholders.json"))
}

/// Every `ipBlock` CIDR of the NetworkPolicies of a directory, ingress and egress.
fn cidrs(dir: &Path) -> Vec<String> {
    fn walk(v: &serde_norway::Value, out: &mut Vec<String>) {
        match v {
            serde_norway::Value::Mapping(m) => {
                for (k, x) in m {
                    if k.as_str() == Some("ipBlock") {
                        out.push(x["cidr"].as_str().unwrap_or("").to_owned());
                    }
                    walk(x, out);
                }
            }
            serde_norway::Value::Sequence(xs) => xs.iter().for_each(|x| walk(x, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for (name, bytes) in super::files(dir) {
        if name.starts_with("networkpolicy-") {
            walk(&serde_norway::from_slice(&bytes).unwrap(), &mut out);
        }
    }
    out
}

/// The rules of the violations of a `check kubernetes` report.
fn violations(o: &std::process::Output) -> Vec<String> {
    let report: Value = serde_json::from_slice(&o.stdout).unwrap_or(Value::Null);
    report["violations"]
        .as_array()
        .map(|vs| {
            vs.iter()
                .map(|v| v["rule"].as_str().unwrap().to_owned())
                .collect()
        })
        .unwrap_or_default()
}

/// `check kubernetes` of `dir` against the architecture, with the binding and more arguments.
fn check(dir: &Path, binding: Option<&str>, more: &[&str]) -> std::process::Output {
    let arch = fx(ARCH);
    let mut args = vec![
        "check",
        "kubernetes",
        "--dir",
        dir.to_str().unwrap(),
        "--declared",
    ];
    args.push(&arch);
    if let Some(b) = binding {
        args.extend(["--binding", b]);
    }
    args.extend(more);
    cloudspec(&args)
}

#[test]
fn the_check_accepts_the_cluster_host_token_and_names_any_other_value() {
    let arch = fx(ARCH);
    let ok = binding_with("token", TOKEN);
    let run = cloudspec(&["check", "--json", "--binding", &ok, &arch]);
    assert_eq!(run.status.code(), Some(0), "{}", said(&run));
    for (case, value) in [("other", "gateway-host"), ("upper", "Cluster-Host")] {
        let b = binding_with(case, value);
        let run = cloudspec(&["check", "--json", "--binding", &b, &arch]);
        assert_eq!(run.status.code(), Some(1), "{case}: {}", said(&run));
        let r: Value = serde_json::from_slice(&run.stdout).unwrap();
        let vs = r[0]["violations"].as_array().unwrap();
        assert_eq!(vs.len(), 1, "{case}: {r:#}");
        assert_eq!(vs[0]["rule"], "binding_address_form", "{case}");
        let message = vs[0]["message"].as_str().unwrap();
        for word in [value, "IP", "CIDR", TOKEN] {
            assert!(
                message.contains(word),
                "{case}: the refusal names the value and the accepted forms ({word}): {message}"
            );
        }
    }
}

#[test]
fn a_cluster_host_token_writes_a_placeholder_and_its_list_never_an_open_rule() {
    let b = binding_with("binding", TOKEN);
    let out = generate("token", Some(&b));
    let rules = egress(&out);
    assert_eq!(rules.len(), 2, "{rules:?}");
    assert_eq!(
        rules[0]["to"][0]["ipBlock"]["cidr"].as_str(),
        Some(PLACEHOLDER)
    );
    assert_eq!(rules[0]["ports"][0]["port"].as_u64(), Some(5060));
    assert!(is_resolver(&rules[1]), "{rules:?}");
    let all = cidrs(&out);
    assert!(!all.is_empty());
    for c in &all {
        assert!(
            !c.ends_with("/0"),
            "nothing generated opens a rule to every address: {all:?}"
        );
    }
    let list: Value = serde_json::from_slice(
        &std::fs::read(placeholders(&out)).expect("the list of placeholders beside the directory"),
    )
    .unwrap();
    assert_eq!(list["format"], "cloudspec-placeholders/1");
    assert_eq!(
        list["placeholders"],
        serde_json::json!([{"placeholder": PLACEHOLDER, "host": "peer.example", "token": TOKEN}])
    );
    let cov = coverage(&beside(&out));
    let e = entry(&cov, "generate kubernetes", "parts.dialer.egress[0]");
    assert_eq!(e["status"], "mapped_with_loss");
    assert_eq!(e["to"], "NetworkPolicy desk/allow-dialer egress[0]");
    let note = e["note"].as_str().unwrap();
    assert!(
        note.contains("peer.example") && note.contains("address resolved at apply time"),
        "{note}"
    );
}

/// The apply step of `docs/cli.md`: the one line that replaces each placeholder of `$dir` with
/// `$CLUSTER_HOST_CIDR`.
fn apply_step() -> String {
    let doc =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/cli.md"))
            .unwrap();
    doc.lines()
        .find(|l| l.contains("<cluster-host:") && l.contains("$CLUSTER_HOST_CIDR"))
        .expect("docs/cli.md documents the apply step")
        .to_owned()
}

#[test]
fn the_manifest_check_accepts_the_placeholder_and_refuses_it_after_the_apply_step() {
    let b = binding_with("binding", TOKEN);
    let out = generate("token", Some(&b));
    let run = check(&out, Some(&b), &[]);
    assert!(run.status.success(), "{}", said(&run));
    let run = check(&out, None, &[]);
    assert_eq!(violations(&run), ["egress_undeclared"], "{}", said(&run));

    // Left in place where an address is required after the apply step.
    let run = check(&out, Some(&b), &["--cluster-host", "192.0.2.20/32"]);
    assert_eq!(run.status.code(), Some(1), "{}", said(&run));
    assert!(
        violations(&run)
            .iter()
            .any(|r| r == "placeholder_unresolved"),
        "{}",
        said(&run)
    );
    for open in ["0.0.0.0/0", "::/0", "192.0.2.20", "cluster-host", ""] {
        let run = check(&out, Some(&b), &["--cluster-host", open]);
        assert_eq!(run.status.code(), Some(2), "{open}: {}", said(&run));
    }

    // The documented apply step, then the check with the address it put in place.
    let applied = scratch("applied").join("manifests");
    std::fs::create_dir_all(&applied).unwrap();
    for (name, bytes) in super::files(&out) {
        std::fs::write(applied.join(name), bytes).unwrap();
    }
    std::fs::copy(beside(&out), beside(&applied)).unwrap();
    let step = std::process::Command::new("sh")
        .args(["-c", &apply_step()])
        .env("dir", &applied)
        .env("CLUSTER_HOST_CIDR", "192.0.2.20/32")
        .output()
        .unwrap();
    assert!(step.status.success(), "{}", said(&step));
    assert_eq!(
        egress(&applied)[0]["to"][0]["ipBlock"]["cidr"].as_str(),
        Some("192.0.2.20/32")
    );
    let run = check(&applied, Some(&b), &["--cluster-host", "192.0.2.20/32"]);
    assert!(run.status.success(), "{}", said(&run));
    let run = check(&applied, Some(&b), &["--cluster-host", "192.0.2.30/32"]);
    assert_eq!(violations(&run), ["egress_undeclared"], "{}", said(&run));

    // A placeholder the list beside the directory does not hold.
    std::fs::remove_file(placeholders(&out)).unwrap();
    let run = check(&out, Some(&b), &[]);
    assert_eq!(
        violations(&run),
        ["placeholder_list_missing"],
        "{}",
        said(&run)
    );
    std::fs::write(
        placeholders(&out),
        r#"{"format": "cloudspec-placeholders/1", "placeholders": []}"#,
    )
    .unwrap();
    let run = check(&out, Some(&b), &[]);
    assert_eq!(violations(&run), ["placeholder_unlisted"], "{}", said(&run));
}

/// One binding gives one host name the token `cluster-host` and another pods of the cluster:
/// each egress entry keeps its own form. The first is the placeholder `ipBlock`, mapped with
/// loss and the only entry of the list beside the directory; the second names its pods by
/// namespace and labels, never an `ipBlock`, mapped. The check holds both to the binding before
/// and after the apply step.
#[test]
fn one_binding_with_a_cluster_host_and_pods_writes_each_its_own_rule() {
    let dir = scratch("mixed");
    let arch = dir.join("a.yaml");
    let entry_peer = "    - name: peer\n      address: peer.example:5060\n";
    let text = std::fs::read_to_string(fx(ARCH)).unwrap();
    assert!(text.contains(entry_peer));
    std::fs::write(
        &arch,
        text.replace(
            entry_peer,
            &format!("{entry_peer}    - name: media\n      address: media.example:7000\n"),
        ),
    )
    .unwrap();
    let arch = arch.to_string_lossy().into_owned();
    let b = dir.join("b.binding.yaml");
    std::fs::write(
        &b,
        "binding: desk-a\narchitecture: egress-hosts\nnetwork:\n  addresses:\n    peer.example: cluster-host\n    media.example: {namespace: media, labels: {app: relay}}\n",
    )
    .unwrap();
    let b = b.to_string_lossy().into_owned();
    let out = dir.join("manifests");
    let run = cloudspec(&[
        "generate",
        "kubernetes",
        "--from",
        &arch,
        "--binding",
        &b,
        "--out",
        out.to_str().unwrap(),
    ]);
    assert!(run.status.success(), "{}", said(&run));

    let pods: serde_norway::Value = serde_norway::from_str(
        "{to: [{namespaceSelector: {matchLabels: {kubernetes.io/metadata.name: media}}, podSelector: {matchLabels: {app: relay}}}], ports: [{protocol: TCP, port: 7000}]}",
    )
    .unwrap();
    let rules = egress(&out);
    assert_eq!(rules.len(), 3, "{rules:?}");
    assert_eq!(
        rules[0]["to"][0]["ipBlock"]["cidr"].as_str(),
        Some(PLACEHOLDER),
        "{rules:?}"
    );
    assert_eq!(rules[0]["ports"][0]["port"].as_u64(), Some(5060));
    assert_eq!(rules[1], pods, "the pods are no ipBlock: {rules:?}");
    assert!(is_resolver(&rules[2]), "{rules:?}");

    let cov = coverage(&beside(&out));
    let peer = entry(&cov, "generate kubernetes", "parts.dialer.egress[0]");
    assert_eq!(peer["status"], "mapped_with_loss", "{peer:#}");
    let note = peer["note"].as_str().unwrap();
    assert!(
        note.contains("peer.example") && note.contains("address resolved at apply time"),
        "{note}"
    );
    let media = entry(&cov, "generate kubernetes", "parts.dialer.egress[1]");
    assert_eq!(media["status"], "mapped", "{media:#}");
    assert!(
        media["note"].as_str().unwrap().contains("media.example"),
        "{media:#}"
    );
    let list: Value = serde_json::from_slice(&std::fs::read(placeholders(&out)).unwrap()).unwrap();
    assert_eq!(
        list["placeholders"],
        serde_json::json!([{"placeholder": PLACEHOLDER, "host": "peer.example", "token": TOKEN}])
    );

    let check_at = |d: &Path, more: &[&str]| {
        let mut args = vec![
            "check",
            "kubernetes",
            "--dir",
            d.to_str().unwrap(),
            "--declared",
            &arch,
            "--binding",
            &b,
        ];
        args.extend(more);
        cloudspec(&args)
    };
    let run = check_at(&out, &[]);
    assert!(run.status.success(), "{}", said(&run));
    let cidr = "192.0.2.10/32";
    let run = check_at(&out, &["--cluster-host", cidr]);
    assert_eq!(run.status.code(), Some(1), "{}", said(&run));
    assert!(
        violations(&run)
            .iter()
            .any(|r| r == "placeholder_unresolved"),
        "{}",
        said(&run)
    );
    // Only the placeholder's rule is refused; the rule to the pods stands.
    let report: Value = serde_json::from_slice(&run.stdout).unwrap();
    for v in report["violations"].as_array().unwrap() {
        assert!(
            v["path"].as_str().unwrap().starts_with("spec.egress[0]."),
            "{}",
            said(&run)
        );
    }

    // The documented apply step on a copy, with both files beside the directory copied.
    let applied = scratch("mixed-applied").join("manifests");
    std::fs::create_dir_all(&applied).unwrap();
    for (name, bytes) in super::files(&out) {
        std::fs::write(applied.join(name), bytes).unwrap();
    }
    std::fs::copy(beside(&out), beside(&applied)).unwrap();
    std::fs::copy(placeholders(&out), placeholders(&applied)).unwrap();
    let step = std::process::Command::new("sh")
        .args(["-c", &apply_step()])
        .env("dir", &applied)
        .env("CLUSTER_HOST_CIDR", cidr)
        .output()
        .unwrap();
    assert!(step.status.success(), "{}", said(&step));
    let rules = egress(&applied);
    assert_eq!(rules[0]["to"][0]["ipBlock"]["cidr"].as_str(), Some(cidr));
    assert_eq!(rules[1], pods);
    let run = check_at(&applied, &["--cluster-host", cidr]);
    assert!(run.status.success(), "{}", said(&run));
}
