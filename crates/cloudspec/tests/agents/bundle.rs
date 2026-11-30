//! The agent fixture (`fixtures/agenticspec/agent/`, hand-written): the runtime of role
//! `agent-runtime` comes from the bundle (`runtimes.agent-runtime`, else the binding's), the agent
//! document is its exact bytes (`content_base64`, checked against the digest), and each unit shape
//! (service, job, scheduled) lowers to its own object.

use sha2::{Digest, Sha256};

use super::super::{
    beside, coverage, entry, files, fixtures, fx, generate_with, scratch, status_rule,
    translate_variant, variant_of, yaml_file, G, T,
};
use super::refusals;

const AGENT: &str = "agenticspec/agent/agent.bundle.yaml";
const ARCH: &str = "cloudspec/agent/agent.yaml";
const DIGEST: &str = "sha256:e036e76f4d1c7e16225bf10bd13100865f8a985984cd564ed0ad3c74f2f3d967";
const CONTENT_TAIL: &str = "ZGVmYXVsdAo=";
const RUNTIME: &str = "registry.example/agent-runtime@sha256:4444444444444444444444444444444444444444444444444444444444444444";

fn decode(text: &str) -> Vec<u8> {
    let value = |c: u8| match c {
        b'A'..=b'Z' => c - b'A',
        b'a'..=b'z' => c - b'a' + 26,
        b'0'..=b'9' => c - b'0' + 52,
        b'+' => 62,
        _ => 63,
    };
    let mut out = Vec::new();
    for q in text.as_bytes().chunks(4) {
        let pad = q.iter().filter(|c| **c == b'=').count();
        let n = q[..4 - pad]
            .iter()
            .fold(0u32, |n, c| (n << 6) | u32::from(value(*c)))
            << (6 * pad);
        out.extend_from_slice(&[(n >> 16) as u8, (n >> 8) as u8, n as u8][..3 - pad]);
    }
    out
}

fn sha256(bytes: &[u8]) -> String {
    let mut s = String::from("sha256:");
    for b in Sha256::digest(bytes) {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// The fixture with every occurrence of `from` replaced, in the scratch directory.
fn replaced(name: &str, src: &str, pairs: &[(&str, &str)]) -> String {
    let mut text = std::fs::read_to_string(fx(src)).unwrap();
    for (from, to) in pairs {
        assert!(text.contains(from), "{from}");
        text = text.replace(from, to);
    }
    let path = scratch(name).join("bundle.yaml");
    std::fs::write(&path, text).unwrap();
    path.to_string_lossy().into_owned()
}

#[test]
fn the_configmap_holds_the_exact_bytes_whose_sha256_is_the_digest() {
    let bundle: serde_norway::Value = yaml_file(&fixtures().join(AGENT));
    let content = bundle["agents"][DIGEST]["content_base64"].as_str().unwrap();
    let bytes = decode(content);
    assert_eq!(sha256(&bytes), DIGEST);
    let out = fixtures().join("kubernetes/agent");
    for unit in ["assistant", "digest", "nightly"] {
        let cm = yaml_file(&out.join(format!("configmap-desk-{unit}-agent.yaml")));
        assert_eq!(
            cm["data"]["agent.yaml"].as_str().unwrap().as_bytes(),
            bytes.as_slice(),
            "{unit}"
        );
    }
    let cov = coverage(&beside(&out));
    let e = entry(&cov, G, "parts.assistant.package.agent");
    assert_eq!(status_rule(e), (Some("mapped"), None));
    assert!(e["note"].as_str().unwrap().contains("exact bytes"));
    let arch = yaml_file(&fixtures().join(ARCH));
    assert_eq!(
        arch["parts"]["assistant"]["package"]["agent"]["content_base64"].as_str(),
        Some(content)
    );
}

#[test]
fn bytes_that_are_not_utf8_go_to_binary_data() {
    let bytes = [0xffu8, 0xfe, 0x00, 0x01];
    let digest = sha256(&bytes);
    let b = replaced(
        "binary-data",
        AGENT,
        &[
            (DIGEST, digest.as_str()),
            (
                "content_base64: YWdlbnQ6",
                "content_base64: //4AAQ==\n    unused: YWdlbnQ6",
            ),
        ],
    );
    let (run, out) = generate_with(&b, "binary-data-out", &[]);
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let cm = yaml_file(&out.join("configmap-desk-assistant-agent.yaml"));
    assert_eq!(cm["binaryData"]["agent.yaml"].as_str(), Some("//4AAQ=="));
    assert!(cm.get("data").is_none());
}

#[test]
fn content_whose_sha256_differs_from_the_digest_is_refused() {
    let b = variant_of(AGENT, "digest-mismatch", CONTENT_TAIL, "ZGVmYXVsdQo=");
    let (code, cov, arch) = translate_variant(&b);
    assert_eq!(code, Some(1));
    assert!(arch.is_none());
    // The translator refuses each document; the part it writes without one is then refused by
    // the check for the missing setting (`agent_digest_missing`).
    let units = ["assistant", "digest", "nightly"];
    let want: Vec<(String, String)> = units
        .iter()
        .map(|u| {
            (
                format!("units.{u}.code.agents[0]"),
                "agent_digest_mismatch".to_owned(),
            )
        })
        .chain(units.iter().map(|u| {
            (
                format!("parts.{u}.package.agent.digest"),
                "agent_digest_missing".to_owned(),
            )
        }))
        .collect();
    assert_eq!(refusals(&cov), want);

    // A hand-written architecture is checked by the generator too.
    let dir = scratch("digest-mismatch-arch");
    let text = std::fs::read_to_string(fx(ARCH)).unwrap();
    assert!(text.contains(CONTENT_TAIL));
    let path = dir.join("arch.yaml");
    std::fs::write(&path, text.replace(CONTENT_TAIL, "ZGVmYXVsdQo=")).unwrap();
    let binding = dir.join("binding.yaml");
    std::fs::write(
        &binding,
        format!("roles:\n  agent-runtime:\n    image: {RUNTIME}\n"),
    )
    .unwrap();
    let (run, out) = generate_with(
        path.to_str().unwrap(),
        "digest-mismatch-arch-out",
        &["--binding", binding.to_str().unwrap()],
    );
    assert_eq!(run.status.code(), Some(1));
    let cov = coverage(&beside(&out));
    assert_eq!(
        refusals(&cov)[0],
        (
            "parts.assistant.package.agent".to_owned(),
            "agent_digest_mismatch".to_owned()
        )
    );
}

#[test]
fn each_unit_shape_lowers_to_its_own_object() {
    let out = fixtures().join("kubernetes/agent");
    let d = yaml_file(&out.join("deployment-desk-assistant.yaml"));
    assert_eq!(d["spec"]["replicas"].as_u64(), Some(2));
    let j = yaml_file(&out.join("job-desk-digest.yaml"));
    assert_eq!(j["kind"].as_str(), Some("Job"));
    assert_eq!(
        j["spec"]["template"]["spec"]["restartPolicy"].as_str(),
        Some("Never")
    );
    let c = yaml_file(&out.join("cronjob-desk-nightly.yaml"));
    assert_eq!(c["kind"].as_str(), Some("CronJob"));
    assert_eq!(c["spec"]["schedule"].as_str(), Some("0 3 * * *"));
    let arch = yaml_file(&fixtures().join(ARCH));
    for (u, shape) in [
        ("assistant", "service"),
        ("digest", "job"),
        ("nightly", "schedule"),
    ] {
        assert_eq!(arch["parts"][u]["shape"].as_str(), Some(shape), "{u}");
    }
    let cov = coverage(&beside(&out));
    assert_eq!(
        entry(&cov, T, "units.nightly.schedule")["to"],
        "parts.nightly.shape"
    );

    // Shape scheduled needs a schedule; a schedule on shape job and an unlisted shape are refused.
    for (name, from, to, object, rule) in [
        (
            "scheduled-no-schedule",
            "  schedule: \"0 3 * * *\"\n",
            "",
            "units.nightly.shape",
            "shape_form",
        ),
        (
            "job-with-schedule",
            "  shape: job\n",
            "  shape: job\n  schedule: \"@hourly\"\n",
            "units.digest.schedule",
            "shape_form",
        ),
        (
            "shape-unknown",
            "  shape: job\n",
            "  shape: batch\n",
            "units.digest.shape",
            "shape_unknown",
        ),
    ] {
        let b = variant_of(AGENT, name, from, to);
        let (code, cov, _) = translate_variant(&b);
        assert_eq!(code, Some(1), "{name}");
        assert_eq!(
            refusals(&cov),
            vec![(object.to_owned(), rule.to_owned())],
            "{name}"
        );
    }
}

#[test]
fn the_runtime_comes_from_the_bundle_first_then_its_binding_then_the_binding_file() {
    let out = fixtures().join("kubernetes/agent");
    let d = yaml_file(&out.join("deployment-desk-assistant.yaml"));
    assert_eq!(
        d["spec"]["template"]["spec"]["containers"][0]["image"].as_str(),
        Some(RUNTIME)
    );
    let cov = coverage(&beside(&out));
    let note = entry(&cov, G, "parts.assistant.package.runtime")["note"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(
        note.contains("the bundle's runtimes (runtimes.agent-runtime)"),
        "{note}"
    );
    assert_eq!(
        status_rule(entry(&cov, T, "runtimes.agent-runtime")),
        (Some("mapped"), None)
    );

    // The bundle wins over a --binding file.
    let dir = scratch("runtime-file");
    let file = dir.join("binding.yaml");
    let other = "registry.example/other@sha256:5555555555555555555555555555555555555555555555555555555555555555";
    std::fs::write(
        &file,
        format!("roles:\n  agent-runtime:\n    image: {other}\n"),
    )
    .unwrap();
    let (run, o) = generate_with(
        &fx(AGENT),
        "runtime-file-out",
        &["--binding", file.to_str().unwrap()],
    );
    assert_eq!(run.status.code(), Some(0));
    let d = yaml_file(&o.join("deployment-desk-assistant.yaml"));
    assert_eq!(
        d["spec"]["template"]["spec"]["containers"][0]["image"].as_str(),
        Some(RUNTIME)
    );

    // Without the bundle's runtimes entry, the binding's is read.
    let top = "runtimes:\n  agent-runtime:\n    image: registry.example/agent-runtime\n    tag: \"1.4\"\n    digest: sha256:4444444444444444444444444444444444444444444444444444444444444444\n";
    let b = variant_of(AGENT, "runtime-binding-only", top, "runtimes: {}\n");
    let (run, o) = generate_with(&b, "runtime-binding-only-out", &[]);
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let note = entry(&coverage(&beside(&o)), G, "parts.assistant.package.runtime")["note"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(note.contains("binding.document.runtimes"), "{note}");

    // With neither, the file binds it; with nothing at all, the unit is refused.
    let b = replaced(
        "runtime-none",
        AGENT,
        &[
            (top, "runtimes: {}\n"),
            (
                "    runtimes:\n      agent-runtime:\n",
                "    unused:\n      agent-runtime:\n",
            ),
        ],
    );
    let (run, o) = generate_with(
        &b,
        "runtime-none-file",
        &["--binding", file.to_str().unwrap()],
    );
    assert_eq!(run.status.code(), Some(0));
    let d = yaml_file(&o.join("deployment-desk-assistant.yaml"));
    assert_eq!(
        d["spec"]["template"]["spec"]["containers"][0]["image"].as_str(),
        Some(other)
    );
    let (run, o) = generate_with(&b, "runtime-none-out", &[]);
    assert_eq!(run.status.code(), Some(1));
    let r = refusals(&coverage(&beside(&o)));
    assert_eq!(r.len(), 3);
    assert!(r.iter().all(|(_, rule)| rule == "agent_runtime_unbound"));
    assert!(files(&o).is_empty(), "no manifest");
}

#[test]
fn a_local_target_pulls_the_bundle_runtime_by_name_and_tag_as_it_does_core() {
    let b = variant_of(AGENT, "runtime-local", "images: registry", "images: local");
    let (run, o) = generate_with(&b, "runtime-local-out", &[]);
    assert_eq!(run.status.code(), Some(0));
    let d = yaml_file(&o.join("deployment-desk-assistant.yaml"));
    let c = &d["spec"]["template"]["spec"]["containers"][0];
    assert_eq!(
        c["image"].as_str(),
        Some("registry.example/agent-runtime:1.4")
    );
    assert_eq!(c["imagePullPolicy"].as_str(), Some("Never"));
}

#[test]
fn the_architecture_with_the_same_runtime_in_a_binding_file_gives_the_same_manifests() {
    let dir = scratch("arch-binding");
    let file = dir.join("binding.yaml");
    std::fs::write(
        &file,
        format!("roles:\n  agent-runtime:\n    image: {RUNTIME}\n"),
    )
    .unwrap();
    let (run, o) = generate_with(
        &fx(ARCH),
        "arch-binding-out",
        &["--binding", file.to_str().unwrap()],
    );
    assert_eq!(run.status.code(), Some(0));
    let got = files(&o);
    let want = files(&fixtures().join("kubernetes/agent"));
    assert_eq!(
        got.keys().collect::<Vec<_>>(),
        want.keys().collect::<Vec<_>>()
    );
    // The source digest of the architecture differs from the bundle's; the rest is the same.
    let image = |m: &std::collections::BTreeMap<String, Vec<u8>>| {
        let d: serde_norway::Value =
            serde_norway::from_slice(&m["deployment-desk-assistant.yaml"]).unwrap();
        d["spec"]["template"]["spec"]["containers"][0]["image"].clone()
    };
    assert_eq!(image(&got), image(&want));
}
