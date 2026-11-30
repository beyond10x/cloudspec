//! Contract ports in the weft submission (`docs/layers/composition.md` § Addresses of contract
//! ports, `docs/layers/translation.md` § 11): weft serves none of them yet, so each is refused
//! by name (`weft_network_unsupported`), named with what it would be on the formation's network.
//! An in port is named with its address, `<part>:<n>`, or `no number`; an out port a link names
//! (`from_port`) with the variable its caller would get, `<PORT>_ADDRESS=<part>:<n>`, or with the
//! egress to the reach of an external part; an out port no link names keeps the row of a contract
//! port.

use serde_json::Value;

use super::{fx, scratch, ARCH};
use crate::cloudspec;

const NOT_YET: &str = "weft does not run this yet";
const IN_PORT: &str = "a contract port of a workload: an in port, served at its address on the formation's network; an out port no link names as its from_port";
const LINKED: &str =
    "an out port linked to a contract in port: the variable <PORT>_ADDRESS on the caller";
const EXTERNAL: &str = "an out port linked to an external part: egress to its reach";

/// `ARCH` with the back on `back_port`, an out port `hosted` of the front linked to an external
/// `provider` reached as `reach`, and an out port `spare` no link names.
fn arch(back_port: &str, reach: &str) -> String {
    ARCH.replace("BACK_PORT", back_port)
        .replace(
            "    - {name: models, direction: out, kind: use, contract: model_endpoint/1}\n",
            "    - {name: models, direction: out, kind: use, contract: model_endpoint/1}\n    - {name: hosted, direction: out, kind: need, contract: model_endpoint/1}\n    - {name: spare, direction: out, kind: use, contract: model_endpoint/1, required: false}\n",
        )
        .replace(
            "links:\n",
            &format!("  provider:\n    kind: model_endpoint\n    external: true\n{reach}links:\n- {{from: front, to: provider, carries: model_endpoint.invoke, from_port: hosted}}\n"),
        )
}

/// `generate weft` on `from`: the exit code and the entries of its step by object.
fn weft(name: &str, from: &str) -> (Option<i32>, Vec<Value>) {
    let out = scratch(name).join("submission.json");
    let run = cloudspec(&[
        "generate",
        "weft",
        "--from",
        from,
        "--out",
        out.to_str().unwrap(),
    ]);
    let doc: Value = serde_json::from_slice(&std::fs::read(&out).unwrap_or_else(|e| {
        panic!(
            "{e}: {:?} {}{}",
            run.status,
            String::from_utf8_lossy(&run.stdout),
            String::from_utf8_lossy(&run.stderr)
        );
    }))
    .unwrap();
    let all = doc["coverage"]["steps"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["step"] == "generate weft")
        .flat_map(|s| s["entries"].as_array().unwrap().clone())
        .collect();
    (run.status.code(), all)
}

/// Write `text` as `ports.yaml` in a fresh directory and run `generate weft` on it.
fn weft_of(name: &str, text: &str) -> (Option<i32>, Vec<Value>) {
    let dir = scratch(name);
    let from = dir.join("ports.yaml");
    std::fs::write(&from, text).unwrap();
    weft(&format!("{name}-out"), from.to_str().unwrap())
}

/// The one entry of `object`, refused `weft_network_unsupported` as weft not running `what`,
/// whose note holds `name`.
fn assert_refused(all: &[Value], object: &str, what: &str, name: &str) {
    let found: Vec<&Value> = all.iter().filter(|e| e["object"] == object).collect();
    assert_eq!(found.len(), 1, "{object}: {found:#?}");
    let e = found[0];
    assert_eq!(e["status"], "refused", "{e}");
    assert_eq!(e["rule"], "weft_network_unsupported", "{e}");
    let note = e["note"].as_str().unwrap();
    assert!(
        note.starts_with(&format!("{NOT_YET}: {what} (")),
        "{object}: {note}"
    );
    assert!(note.contains(name), "{object}: {note}");
}

#[test]
fn weft_refuses_each_contract_port_named_with_its_address_on_the_formation_network() {
    let (code, all) = weft_of(
        "weft-ports",
        &arch(
            ", tcp: 9000",
            "    reach: {address: 'models.provider.example:443'}\n",
        ),
    );
    assert_eq!(code, Some(1));
    assert_refused(
        &all,
        "parts.front.ports[0]",
        IN_PORT,
        "api, direction in, address front:8080",
    );
    assert_refused(
        &all,
        "parts.back.ports[0]",
        IN_PORT,
        "models, direction in, address back:9000",
    );
    assert_refused(
        &all,
        "parts.front.ports[1]",
        LINKED,
        "models, MODELS_ADDRESS=back:9000",
    );
    assert_refused(
        &all,
        "parts.front.ports[2]",
        EXTERNAL,
        "hosted, egress to provider at models.provider.example:443",
    );
    assert_refused(
        &all,
        "parts.front.ports[3]",
        IN_PORT,
        "spare, direction out",
    );
}

#[test]
fn a_port_with_no_number_or_an_external_part_with_no_reach_is_named_so() {
    let (code, all) = weft_of("weft-unnumbered", &arch("", ""));
    assert_eq!(code, Some(1));
    assert_refused(
        &all,
        "parts.back.ports[0]",
        IN_PORT,
        "models, direction in, no number",
    );
    assert_refused(
        &all,
        "parts.front.ports[1]",
        LINKED,
        "models, MODELS_ADDRESS, no address: ",
    );
    assert_refused(
        &all,
        "parts.front.ports[2]",
        EXTERNAL,
        "hosted, egress to provider, which has no reach",
    );
}

/// The consumer: the gateway's out port `pool` names the variable its caller would get, the ESS
/// system's runtime port unbound without a binding.
#[test]
fn the_model_gateway_names_pool_address_on_its_out_port() {
    let (code, all) = weft("weft-gateway", &fx("architectures/model-gateway.yaml"));
    assert_eq!(code, Some(1));
    assert_refused(
        &all,
        "parts.gateway.ports[1]",
        LINKED,
        "pool, POOL_ADDRESS, no address: the binding gives the runtime of pool no port",
    );
    assert_refused(
        &all,
        "parts.gateway.ports[2]",
        EXTERNAL,
        "hosted, egress to provider, which has no reach",
    );
}
