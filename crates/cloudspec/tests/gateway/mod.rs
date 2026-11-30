//! A model gateway with a credential pool (`docs/layers.md` § Groups that provide a contract,
//! § Model routes): a group provides a contract on behalf of its parts (`provides: [{contract,
//! via: <part>.<port>}]`), a link to the group reaches that port, and callers see one
//! `model_endpoint` and nothing of the inside. `architectures/model-gateway.yaml` is the target
//! model (a service gateway with routes, an `ess_system` pool, an external provider);
//! `architectures/model-gateway-host.yaml` the same on one host, as host processes. The check
//! refuses a `via` that names no in port of a part of the group (`group_via_unknown`), one whose
//! contract differs (`group_via_contract`), and a route that names no upstream
//! (`route_upstream_unknown`). With its binding, `generate kubernetes` writes the target model,
//! and the gateway gets the address of each port it is linked to (`docs/layers/composition.md` §
//! Addresses of contract ports).

use std::path::Path;

use serde_json::Value;

use super::{beside, cloudspec, coverage, entry, fx, scratch, G};

const TARGET: &str = "architectures/model-gateway.yaml";
const HOST: &str = "architectures/model-gateway-host.yaml";
const BINDING: &str = "ess/model-gateway.binding.yaml";
const CONTRACT: &str = "credential_pool.contract.yaml";

/// `cloudspec check --json` on one file: the exit code and its one report.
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

/// Each violation of a report as `(rule, path)`, the path read off the front of its message.
fn violations(r: &Value) -> Vec<(String, String)> {
    r["violations"]
        .as_array()
        .unwrap_or_else(|| panic!("{r:#}"))
        .iter()
        .map(|v| {
            let m = v["message"].as_str().unwrap();
            (
                v["rule"].as_str().unwrap().to_owned(),
                m.split(':').next().unwrap().to_owned(),
            )
        })
        .collect()
}

/// A copy of `src` with each `(from, to)` replaced once, beside a copy of the contract document
/// it names, in a scratch directory of its own.
fn variant(src: &str, name: &str, edits: &[(&str, &str)]) -> String {
    let mut text = std::fs::read_to_string(fx(src)).unwrap();
    for (from, to) in edits {
        assert!(text.contains(from), "{name}: {from}");
        text = text.replacen(from, to, 1);
    }
    let dir = scratch(name);
    std::fs::copy(fx(&format!("architectures/{CONTRACT}")), dir.join(CONTRACT)).unwrap();
    let path = dir.join("arch.yaml");
    std::fs::write(&path, text).unwrap();
    path.to_string_lossy().into_owned()
}

fn yaml(path: &str) -> serde_norway::Value {
    serde_norway::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

#[test]
fn the_target_model_is_valid_and_its_group_provides_model_endpoint_via_the_gateway() {
    let (code, r) = check(&fx(TARGET));
    assert_eq!(violations(&r), Vec::<(String, String)>::new(), "{r:#}");
    assert_eq!(code, Some(0), "{r:#}");
    let doc = yaml(&fx(TARGET));
    let llm = &doc["parts"]["llm"];
    assert_eq!(llm["kind"].as_str(), Some("group"));
    assert_eq!(
        llm["provides"][0]["contract"].as_str(),
        Some("model_endpoint/1")
    );
    assert_eq!(llm["provides"][0]["via"].as_str(), Some("gateway.models"));
    let kinds: Vec<(&str, Option<&str>)> = ["gateway", "pool", "provider", "client"]
        .iter()
        .map(|n| (*n, doc["parts"][*n]["kind"].as_str()))
        .collect();
    assert_eq!(
        kinds,
        [
            ("gateway", Some("service")),
            ("pool", Some("ess_system")),
            ("provider", Some("model_endpoint")),
            ("client", Some("remote_agent"))
        ]
    );
    assert_eq!(
        doc["parts"]["pool"]["package"]["domain"].as_str(),
        Some("credentials")
    );
    // The caller outside reaches the group, and nothing inside it.
    let from_client: Vec<&str> = doc["links"]
        .as_sequence()
        .unwrap()
        .iter()
        .filter(|l| l["from"].as_str() == Some("client"))
        .map(|l| l["to"].as_str().unwrap())
        .collect();
    assert_eq!(from_client, ["llm"]);
    // No program is named: no image, no package of a container, no command.
    for (n, p) in doc["parts"].as_mapping().unwrap() {
        for k in ["image", "command", "args"] {
            assert!(p.get(k).is_none(), "{n:?} names a program in {k}");
        }
    }
}

#[test]
fn the_host_variant_runs_gateway_and_pool_as_host_daemons_on_one_placed_scope() {
    let (code, r) = check(&fx(HOST));
    assert_eq!(violations(&r), Vec::<(String, String)>::new(), "{r:#}");
    assert_eq!(code, Some(0), "{r:#}");
    let doc = yaml(&fx(HOST));
    for n in ["gateway", "pool"] {
        let p = &doc["parts"][n];
        assert_eq!(p["kind"].as_str(), Some("process"), "{n}");
        assert_eq!(p["shape"].as_str(), Some("daemon"), "{n}");
        assert!(
            p.get("command").is_none(),
            "{n}: the binding gives the program"
        );
    }
    assert_eq!(
        doc["parts"]["workstation"]["placement"]["host"].as_str(),
        Some("workstation")
    );
    assert_eq!(
        doc["parts"]["pool"]["provides"][0]["contract"].as_str(),
        Some("credential_pool/1"),
        "the pool's ESS specification is still declared, as the hosted contract it provides"
    );
}

#[test]
fn a_use_port_linked_to_the_group_resolves_through_the_port_the_group_provides() {
    let caller = "  client:
    kind: remote_agent
    external: true
";
    let workload = |contract: &str| {
        format!(
            "  client:
    kind: service
    replicas: 1
    ports:
    - {{name: model, direction: out, kind: use, contract: {contract}}}
"
        )
    };
    let link = "- {from: client, to: llm, carries: model_endpoint/1}";
    let linked = "- {from: client, to: llm, carries: model_endpoint/1, from_port: model}";
    let ok = variant(
        TARGET,
        "use-model",
        &[(caller, &workload("model_endpoint/1")), (link, linked)],
    );
    let (code, r) = check(&ok);
    assert_eq!(violations(&r), Vec::<(String, String)>::new(), "{r:#}");
    assert_eq!(code, Some(0));
    let other = variant(
        TARGET,
        "use-pool",
        &[(caller, &workload("credential_pool/1")), (link, linked)],
    );
    let (code, r) = check(&other);
    assert_eq!(
        violations(&r),
        [(
            "use_unresolved".to_owned(),
            "parts.client.ports[0]".to_owned()
        )],
        "{r:#}"
    );
    let m = r["violations"][0]["message"].as_str().unwrap();
    assert!(
        m.contains("llm provides no credential_pool/1"),
        "the group shows only what it provides: {m}"
    );
    assert_eq!(code, Some(1));
}

#[test]
fn each_fault_of_a_group_provides_is_refused_by_name() {
    let via = "via: gateway.models}";
    let cases: [(&str, &str, &str, &str); 6] = [
        (
            "outside",
            "via: provider.models}",
            "group_via_unknown",
            "parts.llm.provides[0].via",
        ),
        (
            "no-port",
            "via: gateway.chat}",
            "group_via_unknown",
            "parts.llm.provides[0].via",
        ),
        (
            "out-port",
            "via: gateway.hosted}",
            "group_via_unknown",
            "parts.llm.provides[0].via",
        ),
        (
            "no-dot",
            "via: gateway}",
            "group_via_unknown",
            "parts.llm.provides[0].via",
        ),
        (
            "contract",
            "via: pool.sessions}",
            "group_via_contract",
            "parts.llm.provides[0].via",
        ),
        (
            "form",
            "via: gateway.models, port: models}",
            "unknown_value",
            "parts.llm.provides[0]",
        ),
    ];
    for (name, to, rule, at) in cases {
        let file = variant(TARGET, name, &[(via, to)]);
        let (code, r) = check(&file);
        let found = violations(&r);
        assert!(
            found.contains(&(rule.to_owned(), at.to_owned())),
            "{name}: {rule} at {at}: {r:#}"
        );
        assert!(
            found
                .iter()
                .all(|(x, _)| x == rule || x == "use_unresolved"),
            "{name}: only {rule}: {r:#}"
        );
        assert_eq!(code, Some(1), "{name}");
        let v = r["violations"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["rule"] == rule)
            .unwrap();
        assert_eq!(v["subject"], "llm", "{name}");
    }
    // A provides on a contract differing from the via port's names both contracts.
    let file = variant(TARGET, "named", &[(via, "via: pool.sessions}")]);
    let (_, r) = check(&file);
    let m = r["violations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["rule"] == "group_via_contract")
        .unwrap()["message"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(
        m.contains("model_endpoint/1") && m.contains("credential_pool/1"),
        "{m}"
    );
}

#[test]
fn a_route_that_names_no_upstream_is_refused_by_name() {
    let route = "upstream: hosted, upstream_model: chat-large-2}";
    let cases: [(&str, &str, &str, &str); 3] = [
        (
            "nowhere",
            "upstream: elsewhere, upstream_model: chat-large-2}",
            "route_upstream_unknown",
            "parts.gateway.routes[0].upstream",
        ),
        (
            "not-a-need",
            "upstream: pool, upstream_model: chat-large-2}",
            "route_upstream_unknown",
            "parts.gateway.routes[0].upstream",
        ),
        (
            "form",
            "upstream: hosted, upstream_model: chat-large-2, weight: 2}",
            "unknown_value",
            "parts.gateway.routes[0]",
        ),
    ];
    for (name, to, rule, at) in cases {
        let file = variant(TARGET, name, &[(route, to)]);
        let (code, r) = check(&file);
        assert_eq!(
            violations(&r),
            [(rule.to_owned(), at.to_owned())],
            "{name}: {r:#}"
        );
        assert_eq!(code, Some(1), "{name}");
        assert_eq!(r["violations"][0]["subject"], "gateway", "{name}");
    }
}

#[test]
fn the_format_table_declares_a_group_provides_and_the_routes_of_a_gateway() {
    let format: Value = serde_json::from_slice(
        &std::fs::read(fx("../crates/cloudspec/format/format.json")).unwrap(),
    )
    .unwrap();
    let group = &format["blocks"]["group"]["fields"];
    assert!(group["provides"]["note"].is_string(), "{group:#}");
    for kind in ["service", "process"] {
        let routes = &format["blocks"]["workloads"]["kinds"][kind]["fields"]["routes"];
        assert!(routes["note"].is_string(), "{kind}: {routes:#}");
        assert!(
            routes["ports_note"].is_string() || routes["needs"].is_array(),
            "{kind}: every construct names its ports or why not"
        );
    }
}

/// The parts every runtime port of an answer of `cloudspec ports --json` (`{architecture,
/// ports}`) names.
fn needed_by(answer: &Value) -> Vec<String> {
    answer["ports"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|p| p["needed_by"].as_array().unwrap().iter())
        .map(|b| b["part"].as_str().unwrap().to_owned())
        .collect()
}

fn manifest(dir: &Path, name: &str) -> serde_norway::Value {
    let path = dir.join(name);
    serde_norway::from_slice(&std::fs::read(&path).unwrap())
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The target model with its binding: `generate kubernetes` serves the gateway's and the local
/// model runtime's `models` on 8080 and the pool's in port on the port its runtime serves, each as
/// a Service. The gateway gets `POOL_ADDRESS` and `LOCAL_ADDRESS`; the hosted provider has no
/// reach, so its `HOSTED_ADDRESS` is lost by name.
#[test]
fn generate_kubernetes_writes_the_target_model_and_gives_the_gateway_its_addresses() {
    let out = scratch("kubernetes").join("out");
    let run = cloudspec(&[
        "generate",
        "kubernetes",
        "--from",
        &fx(TARGET),
        "--binding",
        &fx(BINDING),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(
        run.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    for part in ["gateway", "local-models", "pool"] {
        let svc = manifest(&out, &format!("service-platform-{part}.yaml"));
        let ports: Vec<u64> = svc["spec"]["ports"]
            .as_sequence()
            .unwrap()
            .iter()
            .filter_map(|p| p["port"].as_u64())
            .collect();
        assert_eq!(ports, [8080], "{part}: {svc:?}");
    }
    let gateway = manifest(&out, "deployment-platform-gateway.yaml");
    let env: Vec<(String, String)> = gateway["spec"]["template"]["spec"]["containers"][0]["env"]
        .as_sequence()
        .unwrap()
        .iter()
        .filter_map(|e| {
            Some((
                e["name"].as_str()?.to_owned(),
                e["value"].as_str()?.to_owned(),
            ))
        })
        .filter(|(n, _)| n.ends_with("_ADDRESS"))
        .collect();
    assert_eq!(
        env,
        [
            (
                "POOL_ADDRESS".to_owned(),
                "pool.platform.svc:8080".to_owned()
            ),
            (
                "LOCAL_ADDRESS".to_owned(),
                "local-models.platform.svc:8080".to_owned()
            ),
        ]
    );
    let cov = coverage(&beside(&out));
    let hosted = entry(&cov, G, "parts.gateway.ports[2]");
    assert_eq!(hosted["status"], "mapped_with_loss", "{hosted}");
    assert!(
        hosted["note"]
            .as_str()
            .unwrap()
            .contains("no HOSTED_ADDRESS: provider has no reach"),
        "{hosted}"
    );
    assert!(
        super::output(&out) == super::output(Path::new(&fx("kubernetes/model-gateway"))),
        "differs from fixtures/kubernetes/model-gateway (task fixtures)"
    );
}

#[test]
fn ports_and_weft_reach_the_port_the_group_provides_and_never_the_group() {
    for arch in [TARGET, HOST] {
        let run = cloudspec(&["ports", "--json", &fx(arch)]);
        assert_eq!(run.status.code(), Some(0), "{arch}");
        let answer: Value = serde_json::from_slice(&run.stdout).unwrap();
        let by = needed_by(&answer);
        assert!(!by.iter().any(|p| p == "llm"), "{arch}: {by:?}");
    }
    let out = scratch("weft").join("host.submission.json");
    let run = cloudspec(&[
        "generate",
        "weft",
        "--from",
        &fx(HOST),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert!(Path::new(&out).is_file(), "{run:?}");
    let doc: Value = serde_json::from_slice(&std::fs::read(&out).unwrap()).unwrap();
    let arch = &doc["architecture"];
    assert!(arch["parts"].get("llm").is_none(), "groups are stripped");
    let link = arch["links"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["from"] == "session")
        .unwrap();
    assert_eq!(link["to"], "gateway", "{link:#}");
    assert_eq!(link["to_port"], "models", "{link:#}");
}
