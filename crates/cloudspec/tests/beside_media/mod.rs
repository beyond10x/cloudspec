//! A part beside an `ess_system` runtime that receives media on a range of UDP ports from a
//! local image (`docs/layers/runtimes.md` § Parts beside the runtime): the range is an ingress
//! rule of the runtime pod's policy, open to the peers of the links that reach it, to any source
//! with the port's `from: any`, and refused with neither; it gets no Service port and no
//! containerPort. Each container of the pod pulls as its own image requires: the binding's
//! local image is never pulled, the runtime's image keeps the policy it had.

use std::path::{Path, PathBuf};
use std::process::Output;

use serde_json::Value;
use serde_norway::Value as Y;

use super::{beside, cloudspec, coverage, entry, fixtures, fx, ok, scratch, G};

const ARCH: &str = "architectures/ess-system.yaml";
const DIRECTORY: &str = "ess/directory.binding.yaml";
const RANGE: &str = "{name: media, udp_range: [40000, 40099]}";
const LINKS: &str = "- {from: worker, to: dialer, carries: rtp, protocol: udp, to_port: media}\n- {from: trunk, to: dialer, carries: rtp, protocol: udp, to_port: media}\n";
const TRUNK: &str = "reach: {address: 192.0.2.0/24}";

/// `generate kubernetes` of `arch` with `binding` and `extra` arguments into a fresh directory.
fn run(arch: &str, binding: &str, name: &str, extra: &[&str]) -> (Output, PathBuf) {
    let out = scratch(name).join("out");
    let mut args = vec![
        "generate",
        "kubernetes",
        "--from",
        arch,
        "--binding",
        binding,
        "--out",
        out.to_str().unwrap(),
    ];
    args.extend_from_slice(extra);
    (cloudspec(&args), out)
}

fn yaml(path: &Path) -> Y {
    serde_norway::from_slice(&std::fs::read(path).unwrap())
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The example architecture written into `dir` with each `(from, to)` replaced once, and the
/// contract file it names beside it.
fn arch_variant(dir: &Path, edits: &[(&str, &str)]) -> String {
    let mut text = std::fs::read_to_string(fx(ARCH)).unwrap();
    for (from, to) in edits {
        assert!(text.contains(from), "{from}");
        text = text.replacen(from, to, 1);
    }
    std::fs::copy(
        fx("architectures/job_queue.contract.yaml"),
        dir.join("job_queue.contract.yaml"),
    )
    .unwrap();
    let path = dir.join("arch.yaml");
    std::fs::write(&path, text).unwrap();
    path.to_string_lossy().into_owned()
}

/// The directory-form binding written into `dir` with `extra` appended, its system directories
/// named by their absolute paths so the copy reads the same files.
fn binding_variant(dir: &Path, extra: &str) -> String {
    let mut text = std::fs::read_to_string(fx(DIRECTORY)).unwrap();
    for d in ["pool", "ledger"] {
        let abs = fixtures().join("ess").join(d);
        text = text.replace(
            &format!("{{directory: {d}}}"),
            &format!("{{directory: {}}}", abs.display()),
        );
    }
    text.push_str(extra);
    let path = dir.join("binding.yaml");
    std::fs::write(&path, text).unwrap();
    path.to_string_lossy().into_owned()
}

/// The ingress rules of a NetworkPolicy that open the dialer's range.
fn range_rules(np: &Y) -> Vec<&Y> {
    np["spec"]["ingress"]
        .as_sequence()
        .unwrap()
        .iter()
        .filter(|r| {
            r["ports"]
                .as_sequence()
                .is_some_and(|ps| ps.iter().any(|p| p.get("endPort").is_some()))
        })
        .collect()
}

/// The peers of an ingress rule as text: `pods <name>` or `ipBlock <cidr>`.
fn peers(rule: &Y) -> Vec<String> {
    rule["from"]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|p| match p["ipBlock"]["cidr"].as_str() {
            Some(c) => format!("ipBlock {c}"),
            None => format!(
                "pods {}",
                p["podSelector"]["matchLabels"]["app.kubernetes.io/name"]
                    .as_str()
                    .unwrap()
            ),
        })
        .collect()
}

fn range_port() -> Y {
    serde_norway::from_str("{protocol: UDP, port: 40000, endPort: 40099}").unwrap()
}

fn status(e: &Value) -> &str {
    e["status"].as_str().unwrap()
}

#[test]
fn a_udp_range_beside_the_runtime_is_a_rule_of_its_pod_open_to_the_peers_of_its_links() {
    let (r, out) = run(&fx(ARCH), &fx(DIRECTORY), "range-links", &[]);
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let d = yaml(&out.join("deployment-ci-pool.yaml"));
    let cs = d["spec"]["template"]["spec"]["containers"]
        .as_sequence()
        .unwrap();
    assert_eq!(cs[2]["name"].as_str(), Some("dialer"));
    assert!(
        cs[2].get("ports").is_none(),
        "no containerPort holds a range: {:?}",
        cs[2]
    );
    for f in ["service-ci-pool.yaml", "service-ci-dialer.yaml"] {
        if out.join(f).exists() {
            let text = std::fs::read_to_string(out.join(f)).unwrap();
            assert!(
                !text.contains("40000") && !text.contains("dialer-"),
                "no Service port holds a range: {text}"
            );
        }
    }
    let np = yaml(&out.join("networkpolicy-ci-allow-pool.yaml"));
    let rules = range_rules(&np);
    assert_eq!(rules.len(), 1, "one rule opens the range: {np:?}");
    assert_eq!(rules[0]["ports"].as_sequence().unwrap(), &[range_port()]);
    assert_eq!(
        peers(rules[0]),
        ["pods worker", "ipBlock 192.0.2.0/24"],
        "the worker's pods and the trunk's address, the peers of the two links; never any source"
    );
    assert!(
        !out.join("networkpolicy-ci-allow-dialer.yaml").exists(),
        "the dialer's rules are the pool's pod's"
    );
    let cov = coverage(&beside(&out));
    let e = entry(&cov, G, "parts.dialer.ports[0]");
    assert_eq!(status(e), "mapped_with_loss", "{e:#}");
    let note = e["note"].as_str().unwrap();
    assert!(
        note.contains("40000-40099") && note.contains("no Service port"),
        "{note}"
    );
    let e = entry(&cov, G, "parts.dialer.ports[0].udp_range");
    assert_eq!(status(e), "mapped", "{e:#}");
    let to = e["to"].as_str().unwrap();
    assert!(
        to.starts_with("NetworkPolicy ci/allow-pool ingress["),
        "{to}"
    );
    for l in ["links[2].network", "links[3].network"] {
        let e = entry(&cov, G, l);
        assert!(
            e["to"].as_str().unwrap().contains(to),
            "{l} reaches the range by its rule: {e:#}"
        );
    }
    let w = yaml(&out.join("networkpolicy-ci-allow-worker.yaml"));
    assert!(
        w["spec"]["egress"]
            .as_sequence()
            .unwrap()
            .iter()
            .any(
                |r| r["to"][0]["podSelector"]["matchLabels"]["app.kubernetes.io/name"].as_str()
                    == Some("pool")
                    && r["ports"]
                        .as_sequence()
                        .is_some_and(|ps| ps.contains(&range_port()))
            ),
        "the worker's egress to the range goes to the pool's pods: {w:?}"
    );
    ok(&[
        "check",
        "kubernetes",
        "--dir",
        out.to_str().unwrap(),
        "--declared",
        &fx(ARCH),
    ]);

    // The trunk reached by a host name: the address the binding's network.addresses gives it.
    let dir = scratch("range-host");
    let a = arch_variant(&dir, &[(TRUNK, "reach: {address: trunk.example}")]);
    let b = binding_variant(
        &dir,
        "network:\n  addresses: {trunk.example: 192.0.2.0/24}\n",
    );
    let (r, out) = run(&a, &b, "range-host-out", &[]);
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let np = yaml(&out.join("networkpolicy-ci-allow-pool.yaml"));
    assert_eq!(
        peers(range_rules(&np)[0]),
        ["pods worker", "ipBlock 192.0.2.0/24"]
    );
    let cov = coverage(&beside(&out));
    let e = entry(&cov, G, "parts.dialer.ports[0].udp_range");
    assert_eq!(status(e), "mapped_with_loss", "{e:#}");
    let note = e["note"].as_str().unwrap();
    assert!(
        note.contains("trunk.example") && note.contains("network.addresses"),
        "{note}"
    );

    // Without an address: no peer for the trunk, and a loss that names it.
    let dir = scratch("range-no-address");
    let a = arch_variant(&dir, &[(TRUNK, "reach: {name: trunk}")]);
    let (r, out) = run(&a, &fx(DIRECTORY), "range-no-address-out", &[]);
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let np = yaml(&out.join("networkpolicy-ci-allow-pool.yaml"));
    assert_eq!(peers(range_rules(&np)[0]), ["pods worker"]);
    let cov = coverage(&beside(&out));
    let e = entry(&cov, G, "parts.dialer.ports[0].udp_range");
    assert_eq!(status(e), "mapped_with_loss", "{e:#}");
    assert!(e["note"].as_str().unwrap().contains("trunk"), "{e:#}");
    assert_eq!(
        status(entry(&cov, G, "links[3].network")),
        "mapped_with_loss"
    );

    // With the worker's link gone too, no peer is left: no rule, never one open to any source.
    let a = arch_variant(
        &dir,
        &[
            (TRUNK, "reach: {name: trunk}"),
            (
                "- {from: worker, to: dialer, carries: rtp, protocol: udp, to_port: media}\n",
                "",
            ),
        ],
    );
    let (r, out) = run(&a, &fx(DIRECTORY), "range-no-peer-out", &[]);
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let np = out.join("networkpolicy-ci-allow-pool.yaml");
    if np.exists() {
        assert!(range_rules(&yaml(&np)).is_empty(), "{:?}", yaml(&np));
    }
    let cov = coverage(&beside(&out));
    let e = entry(&cov, G, "parts.dialer.ports[0].udp_range");
    assert_eq!(status(e), "mapped_with_loss", "{e:#}");
    assert!(e.get("to").is_none(), "{e:#}");
}

#[test]
fn a_udp_range_beside_the_runtime_that_no_link_reaches_is_refused_by_name() {
    let dir = scratch("range-unlinked");
    let a = arch_variant(&dir, &[(LINKS, "")]);
    let (r, out) = run(&a, &fx(DIRECTORY), "range-unlinked-out", &[]);
    assert_eq!(
        r.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&r.stderr)
    );
    let cov = coverage(&beside(&out));
    let e = entry(&cov, G, "parts.dialer.ports[0].udp_range");
    assert_eq!(status(e), "refused", "{e:#}");
    assert_eq!(e["rule"], "udp_range_unlinked");
    let note = e["note"].as_str().unwrap();
    assert!(
        note.contains("media") && note.contains("40000-40099") && note.contains("from: any"),
        "the refusal names the port and what is missing: {note}"
    );
}

#[test]
fn from_any_opens_a_udp_range_beside_the_runtime_to_any_source() {
    let dir = scratch("range-any");
    let a = arch_variant(
        &dir,
        &[
            (LINKS, ""),
            (RANGE, "{name: media, udp_range: [40000, 40099], from: any}"),
        ],
    );
    ok(&["check", &a]);
    let (r, out) = run(&a, &fx(DIRECTORY), "range-any-out", &[]);
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let np = yaml(&out.join("networkpolicy-ci-allow-pool.yaml"));
    let rules = range_rules(&np);
    assert_eq!(rules.len(), 1, "{np:?}");
    assert!(rules[0].get("from").is_none(), "open to any source: {np:?}");
    assert_eq!(rules[0]["ports"].as_sequence().unwrap(), &[range_port()]);
    let cov = coverage(&beside(&out));
    let e = entry(&cov, G, "parts.dialer.ports[0].udp_range");
    assert_eq!(status(e), "mapped_with_loss", "{e:#}");
    assert!(
        e["note"]
            .as_str()
            .unwrap()
            .contains("open to any source by the author's from: any"),
        "{e:#}"
    );

    // `from` takes `any` alone, and on a range alone.
    for (case, port) in [
        (
            "from-other",
            "{name: media, udp_range: [40000, 40099], from: worker}",
        ),
        ("from-tcp", "{name: media, tcp: 40000, from: any}"),
    ] {
        let dir = scratch(case);
        let a = arch_variant(&dir, &[(LINKS, ""), (RANGE, port)]);
        let r = cloudspec(&["check", &a]);
        assert_ne!(r.status.code(), Some(0), "{case}");
        let text = String::from_utf8_lossy(&r.stdout);
        assert!(
            text.contains("unknown_value") && text.contains("parts.dialer.ports[0]"),
            "{case}: {text}"
        );
    }
}

#[test]
fn each_container_of_the_runtime_pod_pulls_as_its_own_image_requires() {
    let (r, out) = run(&fx(ARCH), &fx(DIRECTORY), "pull", &[]);
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let d = yaml(&out.join("deployment-ci-pool.yaml"));
    let cs = d["spec"]["template"]["spec"]["containers"]
        .as_sequence()
        .unwrap();
    let names: Vec<&str> = cs.iter().map(|c| c["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["pool", "relay", "dialer"]);
    for c in &cs[..2] {
        assert!(
            c.get("imagePullPolicy").is_none(),
            "the runtime image and the relay's image by digest are pulled as before, no field: {c:?}"
        );
    }
    assert_eq!(cs[2]["image"].as_str(), Some("dialer:dev"));
    assert_eq!(
        cs[2]["imagePullPolicy"].as_str(),
        Some("Never"),
        "the binding's local image is never pulled"
    );
    let cov = coverage(&beside(&out));
    let e = entry(&cov, G, "binding.local_images.dialer");
    assert_eq!(status(e), "mapped", "{e:#}");
    assert_eq!(e["to"], "Deployment ci/pool containers[2].imagePullPolicy");

    // The pod-wide policy of --image-pull stays every other container's.
    let (r, out) = run(
        &fx(ARCH),
        &fx(DIRECTORY),
        "pull-never",
        &["--image-pull", "never"],
    );
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let d = yaml(&out.join("deployment-ci-pool.yaml"));
    for c in d["spec"]["template"]["spec"]["containers"]
        .as_sequence()
        .unwrap()
    {
        assert_eq!(c["imagePullPolicy"].as_str(), Some("Never"), "{c:?}");
    }
    // A local image under images that are pulled is refused, as before.
    let (r, out) = run(
        &fx(ARCH),
        &fx(DIRECTORY),
        "pull-if-not-present",
        &["--image-pull", "if-not-present"],
    );
    assert_eq!(r.status.code(), Some(1));
    let cov = coverage(&beside(&out));
    let e = entry(&cov, G, "parts.dialer.image");
    assert_eq!(e["rule"], "image_missing", "{e:#}");

    // A workload of its own on the binding's local image: Never on its container alone.
    let dir = scratch("pull-workload");
    let a = arch_variant(
        &dir,
        &[("    image: registry.example/worker@sha256:5555555555555555555555555555555555555555555555555555555555555555\n", "")],
    );
    let b = binding_variant(&dir, "  worker: worker:dev\n");
    let (r, out) = run(&a, &b, "pull-workload-out", &[]);
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let w = yaml(&out.join("deployment-ci-worker.yaml"));
    let c = &w["spec"]["template"]["spec"]["containers"][0];
    assert_eq!(c["imagePullPolicy"].as_str(), Some("Never"), "{c:?}");
    let p = yaml(&out.join("deployment-ci-pool.yaml"));
    let pulled: Vec<Option<&str>> = p["spec"]["template"]["spec"]["containers"]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|c| c.get("imagePullPolicy").and_then(Y::as_str))
        .collect();
    assert_eq!(pulled, [None, None, Some("Never")]);
    let cov = coverage(&beside(&out));
    assert_eq!(
        entry(&cov, G, "binding.local_images.worker")["to"],
        "Deployment ci/worker containers[0].imagePullPolicy"
    );
}
