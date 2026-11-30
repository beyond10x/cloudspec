//! Addresses of contract ports (`docs/layers/composition.md` § Addresses of contract ports,
//! `story:contract-port-addresses`): a contract in port of kind `session` or `command` is served
//! on its number (`published`, else `tcp`) and reached at the part's name on the network of the
//! architecture. `generate kubernetes` writes it as a Service port named after the port, opens it
//! to any source only on a border part (every other part is reached by the peers of its links
//! alone), refuses one without a number by name, and reaches an `ess_system`'s in ports on the
//! port its runtime serves. A caller whose out port a link carries (`from_port`) gets the address
//! of the far port as `<PORT>_ADDRESS`, the address an external part's reach writes included.

use std::path::{Path, PathBuf};

use serde_json::Value;
use serde_norway::Value as Y;

use super::{beside, cloudspec, coverage, fx, scratch, G};

mod egress;
mod variables;
mod weft;

/// An architecture of two services in one scope: `front` on the border with a contract in port
/// `api` on 8080 and an out port `models`, linked to `back`'s contract in port `models`, which
/// is reached at `BACK_PORT` (replaced by each test).
const ARCH: &str = "format: cloudspec-architecture/2
architecture: ports
summary: Two services; the front on the border uses the back's model endpoint over a link.
parts:
  shop:
    kind: scope
  front:
    kind: service
    in: shop
    replicas: 1
    image: registry.example/front@sha256:1111111111111111111111111111111111111111111111111111111111111111
    isolation: container
    ports:
    - {name: api, direction: in, kind: session, contract: model_endpoint/1, tcp: 8080}
    - {name: models, direction: out, kind: use, contract: model_endpoint/1}
  back:
    kind: service
    in: shop
    replicas: 1
    image: registry.example/back@sha256:2222222222222222222222222222222222222222222222222222222222222222
    isolation: container
    ports:
    - {name: models, direction: in, kind: session, contract: model_endpoint/1BACK_PORT}
links:
- {from: front, to: back, carries: model_endpoint/1, from_port: models, to_port: models}
border: [front]
";

/// Write `text` as `ports.yaml` in a fresh directory and run `generate kubernetes` on it, with
/// `binding` when given: the run, the output directory and the coverage report.
fn run(name: &str, text: &str, binding: Option<&str>) -> (std::process::Output, PathBuf, Value) {
    let dir = scratch(name);
    let arch = dir.join("ports.yaml");
    std::fs::write(&arch, text).unwrap();
    let out = dir.join("out");
    let mut args = vec![
        "generate",
        "kubernetes",
        "--from",
        arch.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ];
    if let Some(b) = binding {
        args.extend(["--binding", b]);
    }
    let r = cloudspec(&args);
    let cov = coverage(&beside(&out));
    (r, out, cov)
}

fn yaml(path: &Path) -> Y {
    serde_norway::from_slice(&std::fs::read(path).unwrap())
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The entries of the generate step for `object`, in order.
fn entries<'a>(cov: &'a Value, object: &str) -> Vec<&'a Value> {
    cov["steps"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["step"] == G)
        .flat_map(|s| s["entries"].as_array().unwrap())
        .filter(|e| e["object"] == object)
        .collect()
}

/// The rules of every refused entry of the generate step, with their objects.
fn refused(cov: &Value) -> Vec<(String, String)> {
    cov["steps"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["step"] == G)
        .flat_map(|s| s["entries"].as_array().unwrap())
        .filter(|e| e["status"] == "refused")
        .map(|e| {
            (
                e["object"].as_str().unwrap().to_owned(),
                e["rule"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

#[test]
fn a_numbered_contract_in_port_is_a_service_port_named_after_it_at_its_address() {
    let (r, out, cov) = run("numbered", &ARCH.replace("BACK_PORT", ", tcp: 9000"), None);
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let svc = yaml(&out.join("service-shop-back.yaml"));
    let ports = svc["spec"]["ports"].as_sequence().unwrap();
    assert_eq!(ports.len(), 1, "{ports:?}");
    assert_eq!(ports[0]["name"].as_str(), Some("models"));
    assert_eq!(ports[0]["port"].as_u64(), Some(9000));
    assert_eq!(ports[0]["targetPort"].as_u64(), Some(9000));
    let notes: Vec<String> = entries(&cov, "parts.back.ports[0]")
        .iter()
        .map(|e| e["note"].as_str().unwrap_or_default().to_owned())
        .collect();
    assert!(
        notes
            .iter()
            .any(|n| n.contains("model_endpoint/1") && n.contains("address back.shop.svc:9000")),
        "{notes:?}"
    );
}

#[test]
fn an_interior_contract_port_is_open_to_the_peers_of_its_links_alone() {
    let (r, out, cov) = run("interior", &ARCH.replace("BACK_PORT", ", tcp: 9000"), None);
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let back = yaml(&out.join("networkpolicy-shop-allow-back.yaml"));
    let ingress = back["spec"]["ingress"].as_sequence().unwrap();
    assert!(
        ingress.iter().all(|r| r.get("from").is_some()),
        "a rule open to any source on the interior part: {ingress:?}"
    );
    assert!(
        ingress
            .iter()
            .any(
                |r| r["from"][0]["podSelector"]["matchLabels"]["app.kubernetes.io/name"].as_str()
                    == Some("front")
                    && r["ports"][0]["port"].as_u64() == Some(9000)
            ),
        "{ingress:?}"
    );
    let net: Vec<String> = entries(&cov, "parts.back.ports[0]")
        .iter()
        .map(|e| e["note"].as_str().unwrap_or_default().to_owned())
        .collect();
    assert!(
        net.iter()
            .any(|n| n.contains("open only to the peers of its links")),
        "{net:?}"
    );
    // The border part's contract port faces outside: open to any source.
    let front = yaml(&out.join("networkpolicy-shop-allow-front.yaml"));
    let open = front["spec"]["ingress"].as_sequence().unwrap();
    assert!(
        open.iter()
            .any(|r| r.get("from").is_none() && r["ports"][0]["port"].as_u64() == Some(8080)),
        "{open:?}"
    );
}

#[test]
fn a_contract_in_port_without_a_number_is_refused_by_name_on_its_port() {
    let (r, _, cov) = run("unnumbered", &ARCH.replace("BACK_PORT", ""), None);
    assert_eq!(r.status.code(), Some(1));
    let refused = refused(&cov);
    assert!(
        refused.contains(&(
            "parts.back.ports[0]".to_owned(),
            "contract_port_unnumbered".to_owned()
        )),
        "{refused:?}"
    );
    assert!(
        refused.iter().all(|(_, rule)| rule != "port_form"),
        "{refused:?}"
    );
}

#[test]
fn a_link_to_an_ess_system_reaches_the_port_its_runtime_serves() {
    let dir = scratch("ess");
    let out = dir.join("out");
    let r = cloudspec(&[
        "generate",
        "kubernetes",
        "--from",
        &fx("architectures/ess-system.yaml"),
        "--binding",
        &fx("ess/directory.binding.yaml"),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let pool = yaml(&out.join("networkpolicy-ci-allow-pool.yaml"));
    // The rules of the links from worker alone: one to the pool, one to the part beside it (the
    // range of the other part beside it has a rule of its own, from every peer of the range).
    let ingress = pool["spec"]["ingress"].as_sequence().unwrap();
    let from_worker: Vec<Vec<u64>> = ingress
        .iter()
        .filter(|r| {
            r["from"].as_sequence().is_some_and(|f| f.len() == 1)
                && r["from"][0]["podSelector"]["matchLabels"]["app.kubernetes.io/name"].as_str()
                    == Some("worker")
        })
        .map(|r| {
            r["ports"]
                .as_sequence()
                .map(|p| p.iter().filter_map(|x| x["port"].as_u64()).collect())
                .unwrap_or_default()
        })
        .collect();
    assert!(
        from_worker.contains(&vec![8080]),
        "no rule from worker on the runtime's port: {ingress:?}"
    );
    assert!(
        from_worker.iter().all(|p| !p.is_empty()),
        "a rule from worker on every port of the pod: {ingress:?}"
    );
}

#[test]
fn a_number_on_an_in_port_of_an_ess_system_is_refused_by_name() {
    let text = std::fs::read_to_string(fx("architectures/ess-system.yaml")).unwrap();
    let from = "- {name: jobs, direction: in, kind: command, contract: job_queue/1}";
    assert!(text.contains(from));
    let text = text.replace(
        from,
        "- {name: jobs, direction: in, kind: command, contract: job_queue/1, tcp: 7000}",
    );
    let dir = scratch("ess-tcp");
    // The binding names its system files relative to itself: copy both beside the variant.
    let binding = std::fs::read_to_string(fx("ess/directory.binding.yaml")).unwrap();
    std::fs::write(dir.join("ess-system.yaml"), text).unwrap();
    std::fs::write(dir.join("directory.binding.yaml"), binding).unwrap();
    for d in ["pool", "ledger"] {
        copy_dir(&PathBuf::from(fx(&format!("ess/{d}"))), &dir.join(d));
    }
    std::fs::copy(
        fx("architectures/job_queue.contract.yaml"),
        dir.join("job_queue.contract.yaml"),
    )
    .unwrap();
    let out = dir.join("out");
    let r = cloudspec(&[
        "generate",
        "kubernetes",
        "--from",
        dir.join("ess-system.yaml").to_str().unwrap(),
        "--binding",
        dir.join("directory.binding.yaml").to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(
        r.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&r.stdout)
    );
    let refused = refused(&coverage(&beside(&out)));
    assert!(
        refused.contains(&(
            "parts.pool.ports[0]".to_owned(),
            "ess_port_number".to_owned()
        )),
        "{refused:?}"
    );
}

/// Copy the directory `from` to `to`, recursively.
fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap() {
        let p = e.unwrap().path();
        let t = to.join(p.file_name().unwrap());
        if p.is_dir() {
            copy_dir(&p, &t);
        } else {
            std::fs::copy(&p, &t).unwrap();
        }
    }
}
