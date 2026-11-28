//! Media below HTTP (`story:l4-media-endpoints`), on `architectures/l4-media.yaml` and its
//! binding: a served port `{udp: n}`, `{tcp_udp: n}` (one name, both protocols) or `{udp_range:
//! [a, b]}`; an endpoint of `layer: l4` with `dedicated: true` (a load balancer of its own); the
//! need `network: host`, which admission refuses unless the binding grants it
//! (`host_network_ungranted`). `generate kubernetes` writes UDP Service ports, both protocols for
//! `tcp_udp`, a range as container ports with loss, a LoadBalancer Service for a dedicated
//! endpoint and `hostNetwork` when granted; a call journey over UDP and a port range is judged
//! for single points of failure like an HTTP path; `generate systemd` and `generate weft` map or
//! refuse the new forms by name.

use std::collections::BTreeMap;

use serde_json::Value;

use super::{
    beside, cloudspec, coverage, entry, fixtures, fx, generate_with, output, scratch, variant_many,
    yaml_file, G,
};

const L4: &str = "architectures/l4-media.yaml";
const BINDING: &str = "architectures/l4-media.binding.yaml";

/// `cloudspec check --json [flags] <file>`: the exit code and the file's report.
fn check(flags: &[&str], file: &str) -> (Option<i32>, Value) {
    let mut args = vec!["check", "--json"];
    args.extend_from_slice(flags);
    args.push(file);
    let run = cloudspec(&args);
    let out: Value = serde_json::from_slice(&run.stdout).unwrap_or_else(|e| {
        panic!(
            "{e}: {}{}",
            String::from_utf8_lossy(&run.stdout),
            String::from_utf8_lossy(&run.stderr)
        )
    });
    (run.status.code(), out[0].clone())
}

/// The (rule, message) of each violation.
fn violations(r: &Value) -> Vec<(String, String)> {
    r["violations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| {
            (
                v["rule"].as_str().unwrap().to_owned(),
                v["message"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

/// A variant of the example refused for `rule` alone, each message starting with `path`.
fn refused_for(name: &str, pairs: &[(&str, &str)], rule: &str, path: &str) {
    let arch = variant_many(L4, name, pairs);
    let (code, r) = check(&[], &arch);
    assert_eq!(code, Some(1), "{name}: {r:#}");
    let got = violations(&r);
    assert!(!got.is_empty(), "{name}: {r:#}");
    for (rl, msg) in &got {
        assert_eq!(rl, rule, "{name}: {r:#}");
        assert!(msg.starts_with(path), "{name}: {msg}");
    }
}

/// `generate kubernetes` of the example with its binding: the output directory.
fn generated(name: &str) -> std::path::PathBuf {
    let (run, out) = generate_with(&fx(L4), name, &["--binding", &fx(BINDING)]);
    assert!(
        run.status.success(),
        "{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    out
}

fn yaml(text: &str) -> serde_norway::Value {
    serde_norway::from_str(text).unwrap()
}

#[test]
fn the_example_with_udp_tcp_udp_and_range_ports_an_l4_endpoint_and_host_network_is_valid() {
    let (code, r) = check(&[], &fx(L4));
    assert_eq!(code, Some(0), "{r:#}");
    assert_eq!(r["valid"], true, "{r:#}");
    assert!(violations(&r).is_empty(), "{r:#}");
}

#[test]
fn a_port_of_another_form_is_an_unknown_value() {
    let cases: [(&str, &str, &str); 6] = [
        (
            "{udp: 70000}",
            "{name: control, udp: 7000}",
            "parts.media.ports[0]",
        ),
        (
            "{udp_range: [20009, 20000]}",
            "{name: rtp, udp_range: [20000, 20009]}",
            "parts.media.ports[1]",
        ),
        (
            "{udp_range: [20000]}",
            "{name: rtp, udp_range: [20000, 20009]}",
            "parts.media.ports[1]",
        ),
        (
            "{name: control, udp: 7000, bind: loopback}",
            "{name: control, udp: 7000}",
            "parts.media.ports[0]",
        ),
        (
            "{name: sip, tcp_udp: 5060, published: 5061}",
            "{name: sip, tcp_udp: 5060}",
            "parts.signalling.ports[0]",
        ),
        (
            "{name: sip, tcp_udp: 5060, udp: 5062}",
            "{name: sip, tcp_udp: 5060}",
            "parts.signalling.ports[0]",
        ),
    ];
    for (i, (to, from, path)) in cases.iter().enumerate() {
        refused_for(
            &format!("l4-port-{i}"),
            &[(from, to)],
            "unknown_value",
            path,
        );
    }
}

#[test]
fn an_endpoint_takes_layer_l4_or_l7_and_dedicated_as_a_bool() {
    refused_for(
        "l4-layer",
        &[("layer: l4", "layer: l3")],
        "unknown_value",
        "parts.signalling-edge.layer",
    );
    refused_for(
        "l4-dedicated",
        &[("dedicated: true", "dedicated: own")],
        "unknown_value",
        "parts.signalling-edge.dedicated",
    );
    let arch = variant_many(L4, "l4-layer-l7", &[("layer: l4", "layer: l7")]);
    assert_eq!(check(&[], &arch).0, Some(0));
}

#[test]
fn the_network_need_is_isolated_or_host() {
    refused_for(
        "l4-network",
        &[(
            "    network: host\n    image: registry.example/signalling",
            "    network: bridge\n    image: registry.example/signalling",
        )],
        "unknown_value",
        "parts.signalling.network",
    );
}

#[test]
fn admission_refuses_host_network_the_binding_does_not_grant() {
    // No binding: both workloads ask for the host network and neither is granted.
    let (run, out) = generate_with(&fx(L4), "l4-ungranted", &[]);
    assert_eq!(run.status.code(), Some(1));
    let cov = coverage(&beside(&out));
    for part in ["signalling", "media"] {
        let e = entry(&cov, G, &format!("parts.{part}.network"));
        assert_eq!(e["status"], "refused", "{e}");
        assert_eq!(e["rule"], "host_network_ungranted", "{e}");
        assert!(
            e["note"].as_str().unwrap().contains("grants.host_network"),
            "{e}"
        );
    }
    // A binding that grants one of them refuses the other alone.
    let dir = scratch("l4-one-grant");
    let b = dir.join("one.binding.yaml");
    std::fs::write(
        &b,
        "binding: one\narchitecture: l4-media\ngrants:\n  host_network: [media]\n",
    )
    .unwrap();
    let (run, out) = generate_with(
        &fx(L4),
        "l4-one-grant-out",
        &["--binding", b.to_str().unwrap()],
    );
    assert_eq!(run.status.code(), Some(1));
    let cov = coverage(&beside(&out));
    assert_eq!(
        entry(&cov, G, "parts.signalling.network")["rule"],
        "host_network_ungranted"
    );
    assert_ne!(entry(&cov, G, "parts.media.network")["status"], "refused");
}

#[test]
fn host_network_is_written_only_when_granted() {
    let out = generated("l4-host-network");
    for part in ["signalling", "media"] {
        let d = yaml_file(&out.join(format!("deployment-calls-{part}.yaml")));
        let pod = &d["spec"]["template"]["spec"];
        assert_eq!(pod["hostNetwork"], yaml("true"), "{part}");
        assert_eq!(pod["dnsPolicy"], yaml("ClusterFirstWithHostNet"), "{part}");
    }
    let cov = coverage(&beside(&out));
    let e = entry(&cov, G, "parts.signalling.network");
    assert_eq!(
        e["to"], "hostNetwork: true, dnsPolicy: ClusterFirstWithHostNet",
        "{e}"
    );
    assert!(e["note"].as_str().unwrap().contains("granted"), "{e}");
    // Without the need, no hostNetwork, whatever the binding grants.
    let arch = variant_many(
        L4,
        "l4-no-need",
        &[(
            "    network: host\n    image: registry.example/signalling",
            "    image: registry.example/signalling",
        )],
    );
    let (run, out) = generate_with(&arch, "l4-no-need-out", &["--binding", &fx(BINDING)]);
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let pod = &yaml_file(&out.join("deployment-calls-signalling.yaml"))["spec"]["template"]["spec"];
    assert!(pod.get("hostNetwork").is_none(), "{pod:?}");
    assert!(pod.get("dnsPolicy").is_none(), "{pod:?}");
    let cov = coverage(&beside(&out));
    let e = entry(&cov, G, "binding.grants.host_network[0]");
    assert_eq!(e["status"], "mapped_with_loss", "{e}");
}

#[test]
fn udp_ports_are_service_ports_and_tcp_udp_gives_both_protocols() {
    let out = generated("l4-udp-service");
    let svc = yaml_file(&out.join("service-calls-signalling.yaml"));
    assert_eq!(
        svc["spec"]["ports"],
        yaml(
            "[{name: sip-tcp, port: 5060, targetPort: 5060}, {name: status, port: 8080, targetPort: 8080}, {name: sip-udp, port: 5060, targetPort: 5060, protocol: UDP}]"
        )
    );
    let d = yaml_file(&out.join("deployment-calls-signalling.yaml"));
    assert_eq!(
        d["spec"]["template"]["spec"]["containers"][0]["ports"],
        yaml(
            "[{containerPort: 5060}, {containerPort: 8080}, {containerPort: 5060, protocol: UDP}]"
        )
    );
    let svc = yaml_file(&out.join("service-calls-media.yaml"));
    assert_eq!(
        svc["spec"]["ports"],
        yaml("[{name: control, port: 7000, targetPort: 7000, protocol: UDP}]")
    );
    let cov = coverage(&beside(&out));
    let e = entry(&cov, G, "parts.signalling.ports");
    assert!(e["note"].as_str().unwrap().contains("TCP and UDP"), "{e}");
}

#[test]
fn a_port_range_is_container_ports_and_mapped_with_loss() {
    let out = generated("l4-range");
    let d = yaml_file(&out.join("deployment-calls-media.yaml"));
    let ports = d["spec"]["template"]["spec"]["containers"][0]["ports"]
        .as_sequence()
        .unwrap()
        .clone();
    assert_eq!(ports.len(), 11, "{ports:?}");
    assert_eq!(ports[0], yaml("{containerPort: 7000, protocol: UDP}"));
    for (k, p) in ports[1..].iter().enumerate() {
        assert_eq!(
            *p,
            yaml(&format!("{{containerPort: {}, protocol: UDP}}", 20000 + k))
        );
    }
    let cov = coverage(&beside(&out));
    let e = entry(&cov, G, "parts.media.ports[1]");
    assert_eq!(e["status"], "mapped_with_loss", "{e}");
    assert!(
        e["note"]
            .as_str()
            .unwrap()
            .contains("a Service cannot carry a range"),
        "{e}"
    );
    // The network rules carry the range whole.
    let np = yaml_file(&out.join("networkpolicy-calls-allow-media.yaml"));
    let text = serde_norway::to_string(&np).unwrap();
    assert!(text.contains("endPort: 20009"), "{text}");
}

#[test]
fn a_dedicated_endpoint_is_a_load_balancer_service_of_its_own() {
    let out = generated("l4-lb");
    let svc = yaml_file(&out.join("service-calls-signalling-edge.yaml"));
    assert_eq!(svc["spec"]["type"], yaml("LoadBalancer"));
    assert_eq!(
        svc["spec"]["selector"],
        yaml("{app.kubernetes.io/name: signalling}")
    );
    assert_eq!(
        svc["spec"]["ports"],
        yaml(
            "[{name: sip-tcp, port: 5060, targetPort: 5060}, {name: sip-udp, port: 5060, targetPort: 5060, protocol: UDP}]"
        )
    );
    let cov = coverage(&beside(&out));
    let e = entry(&cov, G, "parts.signalling-edge");
    assert_eq!(
        e["to"], "Service calls/signalling-edge (LoadBalancer)",
        "{e}"
    );
    assert_eq!(
        entry(&cov, G, "border.signalling-edge")["to"],
        "Service calls/signalling-edge (LoadBalancer)"
    );
    // An endpoint that is not dedicated keeps no Kubernetes form, as before.
    let arch = variant_many(L4, "l4-shared", &[("    dedicated: true\n", "")]);
    let (run, out) = generate_with(&arch, "l4-shared-out", &["--binding", &fx(BINDING)]);
    assert_eq!(run.status.code(), Some(1));
    let cov = coverage(&beside(&out));
    assert_eq!(
        entry(&cov, G, "parts.signalling-edge")["rule"],
        "block_unmapped"
    );
    // A dedicated endpoint that reaches no workload by a link is refused by name.
    let arch = variant_many(
        L4,
        "l4-lb-nothing",
        &[(
            "- {from: signalling-edge, to: signalling, carries: sip, protocol: udp, to_port: sip}\n",
            "",
        ), ("path: [caller->signalling-edge, signalling-edge->signalling, signalling->media]", "path: [caller->media]")],
    );
    let (run, out) = generate_with(&arch, "l4-lb-nothing-out", &["--binding", &fx(BINDING)]);
    assert_eq!(run.status.code(), Some(1));
    let cov = coverage(&beside(&out));
    assert_eq!(
        entry(&cov, G, "parts.signalling-edge")["rule"],
        "dedicated_endpoint_unmapped"
    );
}

#[test]
fn the_example_generates_the_golden_manifests() {
    let out = generated("l4-golden");
    let got: BTreeMap<String, Vec<u8>> = output(&out);
    assert_eq!(got, output(&fixtures().join("kubernetes/l4-media")));
}

/// The findings of a report's warnings, each as (journey, part, reason), sorted.
fn findings(r: &Value) -> Vec<(String, String, String)> {
    let mut out: Vec<(String, String, String)> = r["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| {
            (
                w["journey"].as_str().unwrap().to_owned(),
                w["part"].as_str().unwrap().to_owned(),
                w["reason"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    out.sort();
    out
}

#[test]
fn a_call_journey_over_udp_a_port_range_and_host_network_is_judged_like_an_http_path() {
    let (code, r) = check(&[], &fx(L4));
    assert_eq!(code, Some(0), "{r:#}");
    let res = &r["resilience"];
    assert_eq!(res["journeys"], serde_json::json!(["call", "media"]));
    assert_eq!(
        findings(&r),
        [(
            "call".to_owned(),
            "signalling".to_owned(),
            "one_instance".to_owned()
        )]
    );
    assert_eq!(
        res["blast_radius"],
        serde_json::json!({
            "calls": [],
            "caller": [],
            "signalling-edge": ["call"],
            "signalling": ["call"],
            "media": ["call", "media"],
        })
    );
    let (code, _) = check(&["--strict"], &fx(L4));
    assert_eq!(code, Some(1));
    // The host network keeps the two media instances on two nodes: they bind the same ports.
    // Without it, two instances with no required spread may share one node.
    let arch = variant_many(
        L4,
        "l4-media-shared-node",
        &[(
            "    network: host\n    image: registry.example/media",
            "    image: registry.example/media",
        )],
    );
    let (_, r) = check(&[], &arch);
    let f = findings(&r);
    assert!(
        f.contains(&("call".into(), "media".into(), "one_failure_domain".into()))
            && f.contains(&("media".into(), "media".into(), "one_failure_domain".into())),
        "{f:?}"
    );
}

#[test]
fn systemd_maps_the_udp_ports_of_a_process_by_name() {
    let arch = variant_many(
        "architectures/host-daemon.yaml",
        "l4-systemd",
        &[(
            "    - {name: ssh, tcp: 22, bind: all, protocol: ssh}\n",
            "    - {name: ssh, tcp: 22, bind: all, protocol: ssh}\n    - {name: beacon, udp: 7400}\n    - {name: sip, tcp_udp: 5060}\n    - {name: rtp, udp_range: [20000, 20009]}\n",
        )],
    );
    let out = scratch("l4-systemd-out").join("units");
    let run = cloudspec(&[
        "generate",
        "systemd",
        "--from",
        &arch,
        "--scope",
        "build-node",
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let cov = coverage(&beside(&out));
    let s = "generate systemd";
    for (i, what) in [
        (1, "UDP port 7400"),
        (2, "TCP and UDP port 5060"),
        (3, "UDP ports 20000-20009"),
    ] {
        let e = entry(&cov, s, &format!("parts.node-daemon.ports[{i}]"));
        assert_eq!(e["status"], "mapped", "{e}");
        assert!(e["note"].as_str().unwrap().contains(what), "{e}");
    }
}

#[test]
fn weft_refuses_udp_ports_the_l4_endpoint_and_host_network_by_name() {
    let out = scratch("l4-weft").join("submission.json");
    let run = cloudspec(&[
        "generate",
        "weft",
        "--from",
        &fx(L4),
        "--binding",
        &fx(BINDING),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(1));
    let doc: Value = serde_json::from_slice(&std::fs::read(&out).unwrap()).unwrap();
    let all: Vec<&Value> = doc["coverage"]["steps"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["step"] == "generate weft")
        .flat_map(|s| s["entries"].as_array().unwrap())
        .collect();
    let find = |o: &str| {
        *all.iter()
            .find(|e| e["object"] == o)
            .unwrap_or_else(|| panic!("no weft entry for {o}"))
    };
    for (o, rule, name) in [
        (
            "parts.signalling.ports[0]",
            "weft_network_unsupported",
            "tcp_udp 5060",
        ),
        (
            "parts.media.ports[0]",
            "weft_network_unsupported",
            "udp 7000",
        ),
        (
            "parts.media.ports[1]",
            "weft_network_unsupported",
            "udp_range 20000-20009",
        ),
        (
            "parts.signalling-edge",
            "weft_network_unsupported",
            "layer l4, dedicated",
        ),
        (
            "parts.signalling.network",
            "weft_host_network_unsupported",
            "signalling",
        ),
    ] {
        let e = find(o);
        assert_eq!(e["rule"], rule, "{e}");
        assert!(e["note"].as_str().unwrap().contains(name), "{e}");
    }
}

#[test]
fn a_host_network_workload_with_scratch_keeps_its_empty_dir() {
    // The media workload on the host network with a scratch directory
    // (`story:workload-scratch-directories`): the pod gets hostNetwork and the emptyDir both.
    let arch = variant_many(
        L4,
        "l4-host-scratch",
        &[(
            "    - {name: rtp, udp_range: [20000, 20009]}\n",
            "    - {name: rtp, udp_range: [20000, 20009]}\n    scratch:\n    - {path: /var/spool/media, size: 256Mi}\n",
        )],
    );
    let (run, out) = generate_with(&arch, "l4-host-scratch-out", &["--binding", &fx(BINDING)]);
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let d = yaml_file(&out.join("deployment-calls-media.yaml"));
    let pod = &d["spec"]["template"]["spec"];
    assert_eq!(pod["hostNetwork"], yaml("true"));
    assert_eq!(pod["dnsPolicy"], yaml("ClusterFirstWithHostNet"));
    assert_eq!(
        pod["volumes"],
        yaml("[{name: scratch-0, emptyDir: {sizeLimit: 256Mi}}]")
    );
    assert_eq!(
        pod["containers"][0]["volumeMounts"],
        yaml("[{name: scratch-0, mountPath: /var/spool/media}]")
    );
    let cov = coverage(&beside(&out));
    assert_eq!(entry(&cov, G, "parts.media.scratch[0]")["status"], "mapped");
    assert_eq!(
        entry(&cov, G, "parts.media.network")["to"],
        "hostNetwork: true, dnsPolicy: ClusterFirstWithHostNet"
    );
    // The manifest check holds the directory to the declared scratch and finds it whole.
    let check = cloudspec(&[
        "check",
        "kubernetes",
        "--dir",
        out.to_str().unwrap(),
        "--declared",
        &arch,
    ]);
    let report: Value = serde_json::from_slice(&check.stdout).unwrap();
    assert_eq!(check.status.code(), Some(0), "{report:#}");
    assert_eq!(report["valid"], true, "{report:#}");
}
