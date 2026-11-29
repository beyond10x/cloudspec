//! An endpoint of kind `node_address` (`story:node-address-endpoint`, the consumer's gap N13): a
//! workload on its node's network that callers reach at the address of the node it runs on is on
//! the border, so a journey enters through it. The check refuses it before a workload without
//! `network: host` (`node_address_without_host_network`); `generate kubernetes` writes no object
//! for it; `translate kubernetes` reads it from a host-network pod whose port no Service fronts.
//! On `architectures/node-address.yaml`: caller -> node_address endpoint -> signalling (host
//! network) -> media (host network).

use serde_json::Value;

use super::{architectures, cloudspec, coverage, files, fixtures, fx, scratch};

const NODE_ADDRESS: &str = "architectures/node-address.yaml";

fn check(file: &str) -> (Option<i32>, Value) {
    let run = cloudspec(&["check", "--json", file]);
    let out: Value = serde_json::from_slice(&run.stdout).unwrap_or_else(|e| {
        panic!(
            "{e}: {}{}",
            String::from_utf8_lossy(&run.stdout),
            String::from_utf8_lossy(&run.stderr)
        )
    });
    (run.status.code(), out[0].clone())
}

#[test]
fn a_journey_enters_through_a_node_address_endpoint_and_the_workload_s_node_is_its_failure_domain()
{
    let (code, r) = check(&fx(NODE_ADDRESS));
    assert_eq!(code, Some(0), "{r}");
    assert_eq!(r["valid"], true, "{r}");
    let findings: Vec<(String, String, String, String)> = r["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| {
            (
                w["journey"].as_str().unwrap().to_owned(),
                w["part"].as_str().unwrap().to_owned(),
                w["reason"].as_str().unwrap().to_owned(),
                w["message"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    assert_eq!(findings.len(), 1, "{findings:?}");
    let (j, p, reason, message) = &findings[0];
    assert_eq!(
        (j.as_str(), p.as_str(), reason.as_str()),
        ("call", "signalling", "one_instance")
    );
    assert!(message.contains("node's address"), "{message}");
    assert_eq!(
        r["resilience"]["blast_radius"]["signalling-node"],
        serde_json::json!(["call"])
    );
}

#[test]
fn the_check_refuses_a_node_address_endpoint_before_a_workload_without_host_network() {
    let (code, r) = check(&fx(
        "architectures/broken/node_address_without_host_network.yaml",
    ));
    assert_eq!(code, Some(1), "{r}");
    let rules: Vec<(&str, &str)> = r["violations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| (v["rule"].as_str().unwrap(), v["subject"].as_str().unwrap()))
        .collect();
    assert_eq!(
        rules,
        vec![("node_address_without_host_network", "signalling-node")]
    );
}

#[test]
fn generate_kubernetes_writes_no_object_for_a_node_address_endpoint_and_maps_it() {
    let out = scratch("node-address-generate").join("manifests");
    let binding = architectures().join("node-address.binding.yaml");
    let run = cloudspec(&[
        "generate",
        "kubernetes",
        "--from",
        &fx(NODE_ADDRESS),
        "--binding",
        binding.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    for (name, body) in files(&out) {
        assert!(
            !String::from_utf8_lossy(&body).contains("name: signalling-node"),
            "{name} is an object of the endpoint"
        );
    }
    let cov = coverage(&out.with_file_name("manifests.coverage.json"));
    let entries: Vec<&Value> = cov["steps"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| s["entries"].as_array().unwrap())
        .collect();
    for object in [
        "parts.signalling-node",
        "border.signalling-node",
        "links[0]",
        "links[1]",
    ] {
        let e = entries
            .iter()
            .find(|e| e["object"] == object)
            .unwrap_or_else(|| panic!("{object} is not in the coverage"));
        assert_eq!(e["status"], "mapped", "{e}");
    }
}

#[test]
fn translate_kubernetes_reads_a_host_network_pod_whose_port_no_service_fronts_as_a_node_address_endpoint(
) {
    let out = scratch("node-address-translate").join("arch.yaml");
    let run = cloudspec(&[
        "translate",
        "kubernetes",
        "--from",
        fixtures().join("kubernetes-in/signal").to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert!(
        run.status.success(),
        "{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    let a: serde_norway::Value = serde_norway::from_slice(&std::fs::read(&out).unwrap()).unwrap();
    let ep = &a["parts"]["sip-node"];
    for (k, v) in [
        ("kind", "endpoint"),
        ("visibility", "node_address"),
        ("protocol", "udp"),
        ("layer", "l4"),
    ] {
        assert_eq!(ep[k].as_str(), Some(v), "parts.sip-node.{k}: {ep:?}");
    }
    assert!(ep.get("dedicated").is_none(), "{ep:?}");
    assert!(
        a["parts"].get("mixer-node").is_none(),
        "a pod whose ports a Service fronts is reached through the Service"
    );
    let border: Vec<&str> = a["border"]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|b| b.as_str().unwrap())
        .collect();
    assert_eq!(border, ["sip-node"]);
    let links: Vec<(&str, &str)> = a["links"]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|l| (l["from"].as_str().unwrap(), l["to"].as_str().unwrap()))
        .collect();
    assert!(links.contains(&("sip-node", "sip")), "{links:?}");
}
