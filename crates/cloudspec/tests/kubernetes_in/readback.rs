//! What `generate kubernetes` writes since node pools, scratch directories and L4 came to main,
//! read back by `translate kubernetes` (`story:translate-in-helm`, second round): node
//! requirements, tolerations, scratch directories, UDP ports, the host network and a dedicated L4
//! endpoint. The input is `fixtures/kubernetes-in/media`, synthetic.

use serde_json::Value as Json;
use serde_norway::Value;

use super::{entries, translated, y};
use crate::fixtures;

const MEDIA: &str = "kubernetes-in/media";

fn media(name: &str) -> (Value, Json) {
    translated(&fixtures().join(MEDIA), name)
}

fn entry<'a>(cov: &'a Json, object: &str) -> &'a Json {
    entries(cov)
        .into_iter()
        .find(|e| e["object"] == object)
        .unwrap_or_else(|| panic!("{object} is not in the coverage"))
}

#[test]
fn node_arch_and_pool_come_back_from_the_node_selector_and_the_required_node_affinity() {
    let (a, cov) = media("readback-node");
    assert_eq!(a["parts"]["edge"]["node"], y("{arch: arm64}"));
    assert_eq!(a["parts"]["worker"]["node"], y("{pool: batch}"));
    let group = entry(
        &cov,
        "Deployment media/edge: nodeSelector.pool.example/group",
    );
    assert_eq!(group["status"], "mapped_with_loss", "{group}");
    let preferred = entry(
        &cov,
        "Deployment media/worker: affinity.nodeAffinity.preferredDuringSchedulingIgnoredDuringExecution",
    );
    assert_eq!(preferred["status"], "mapped_with_loss", "{preferred}");
}

#[test]
fn pod_tolerations_come_back_as_tolerations() {
    let (a, _) = media("readback-tolerations");
    assert_eq!(
        a["parts"]["edge"]["tolerations"],
        y("[{key: dedicated, value: media, effect: no_schedule}, {key: spot}]")
    );
    assert!(a["parts"]["worker"].get("tolerations").is_none());
}

#[test]
fn an_empty_dir_comes_back_as_a_scratch_directory() {
    let (a, _) = media("readback-scratch");
    assert_eq!(
        a["parts"]["edge"]["scratch"],
        y("[{path: /run/edge, size: 32Mi, medium: memory}, {path: /var/cache/edge}]")
    );
}

#[test]
fn udp_ports_a_tcp_udp_name_pair_and_a_range_with_an_end_port_rule_come_back() {
    let (a, _) = media("readback-udp");
    assert_eq!(
        a["parts"]["edge"]["ports"],
        y("[{name: sip, tcp_udp: 5060}, {name: control, udp: 7000}, {udp_range: [30000, 30003]}, {udp: 40000}, {udp: 40001}]")
    );
}

#[test]
fn host_network_comes_back_as_network_host_and_its_grant_is_listed_in_the_coverage() {
    let (a, cov) = media("readback-host");
    assert_eq!(a["parts"]["edge"]["network"], y("host"));
    assert!(a["parts"]["worker"].get("network").is_none());
    let grant = entry(&cov, "binding: grants.host_network");
    assert_eq!(grant["status"], "mapped_with_loss", "{grant}");
    assert!(
        grant["note"]
            .as_str()
            .unwrap()
            .contains("host_network: [edge]"),
        "{grant}"
    );
}

#[test]
fn a_load_balancer_service_comes_back_as_a_dedicated_l4_endpoint_on_the_border() {
    let (a, _) = media("readback-lb");
    let ep = &a["parts"]["edge-lb"];
    for (k, v) in [
        ("kind", "endpoint"),
        ("visibility", "public"),
        ("protocol", "udp"),
        ("layer", "l4"),
    ] {
        assert_eq!(ep[k], y(v), "parts.edge-lb.{k}: {ep:?}");
    }
    assert_eq!(ep["dedicated"], Value::Bool(true));
    let links: Vec<(&str, &str)> = a["links"]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|l| (l["from"].as_str().unwrap(), l["to"].as_str().unwrap()))
        .collect();
    assert!(links.contains(&("edge-lb", "edge")), "{links:?}");
    // The UDP range and the two ports no Service fronts reach the pods at their node's address.
    assert_eq!(a["border"], y("[edge-lb, edge-node]"));
}
