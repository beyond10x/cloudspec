//! Runtime ports derived from an architecture (`story:runtime-ports`, `docs/layers.md` § Derived
//! runtime ports): the port vocabulary of `crates/cloudspec/format/ports.yaml` compiled into
//! `format.json`, every construct of the format table naming the ports it needs or a note why it
//! names none, `cloudspec ports` against its golden answers (`fixtures/ports/`), the same set in
//! `check --json`, and the refusal `port_not_served` of a generate target.

use std::path::PathBuf;

use serde_json::Value;

use super::{beside, cloudspec, coverage, fixtures, fx, ok, scratch};

fn format_json() -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("format/format.json");
    serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap()
}

/// The names of the ports of `format.json`.
fn port_names(f: &Value) -> Vec<String> {
    f["ports"]
        .as_array()
        .expect("format.json lists the ports of ports.yaml")
        .iter()
        .map(|p| p["port"].as_str().unwrap().to_owned())
        .collect()
}

/// A construct of the table: its path and its entry.
fn constructs(f: &Value) -> Vec<(String, Value)> {
    let mut out = Vec::new();
    let field = |at: String, v: &Value, out: &mut Vec<(String, Value)>| {
        out.push((at.clone(), v.clone()));
        for (val, n) in v["value_needs"].as_object().into_iter().flatten() {
            out.push((format!("{at}.value_needs.{val}"), n.clone()));
        }
    };
    for (k, v) in f["link"].as_object().unwrap() {
        field(format!("link.{k}"), v, &mut out);
    }
    for (k, v) in f["service"].as_object().unwrap() {
        field(format!("service.{k}"), v, &mut out);
    }
    for list in ["document", "part"] {
        let needs = &f[format!("{list}_needs")];
        for k in f[list].as_array().unwrap() {
            let k = k.as_str().unwrap();
            out.push((format!("{list}_needs.{k}"), needs[k].clone()));
        }
    }
    for (bn, b) in f["blocks"].as_object().unwrap() {
        out.push((format!("blocks.{bn}"), b.clone()));
        for (k, v) in b["part_needs"].as_object().into_iter().flatten() {
            out.push((format!("blocks.{bn}.part_needs.{k}"), v.clone()));
        }
        for (k, v) in b["fields"].as_object().into_iter().flatten() {
            field(format!("blocks.{bn}.{k}"), v, &mut out);
        }
        for (kn, kind) in b["kinds"].as_object().into_iter().flatten() {
            out.push((format!("blocks.{bn}.kinds.{kn}"), kind.clone()));
            for (k, v) in kind["fields"].as_object().into_iter().flatten() {
                field(format!("blocks.{bn}.kinds.{kn}.{k}"), v, &mut out);
            }
        }
    }
    out
}

#[test]
fn every_construct_of_the_table_names_its_ports_or_a_note() {
    let f = format_json();
    let ports = port_names(&f);
    let mut bare = Vec::new();
    let all = constructs(&f);
    for (at, c) in &all {
        let needs: Vec<&str> = c["needs"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        for n in &needs {
            assert!(ports.iter().any(|p| p == n), "{at}: needs {n}, no port");
        }
        if needs.is_empty() && c["ports_note"].as_str().is_none_or(str::is_empty) {
            bare.push(at.clone());
        }
    }
    assert!(all.len() > 200, "{} constructs", all.len());
    assert!(bare.is_empty(), "name no port and no note: {bare:#?}");
}

#[test]
fn the_port_vocabulary_has_the_node_and_cloud_ports_and_each_target_serves_known_ports() {
    let f = format_json();
    let ports = port_names(&f);
    assert_eq!(
        ports,
        [
            "exec",
            "node-facts",
            "workloads",
            "endpoints",
            "volumes",
            "images",
            "devices",
            "machines",
            "edge",
            "dns",
            "certificates",
            "objects",
            "secret-store",
            "zone-volumes",
            "managed-services",
            "network",
        ]
    );
    for p in f["ports"].as_array().unwrap() {
        assert!(!p["operations"].as_array().unwrap().is_empty(), "{p}");
    }
    let targets = f["targets"].as_object().unwrap();
    assert_eq!(
        targets.keys().collect::<Vec<_>>(),
        ["kubernetes", "systemd", "weft"]
    );
    for (t, v) in targets {
        for s in v["serves"].as_array().unwrap() {
            assert!(ports.iter().any(|p| p == s), "{t} serves {s}, no port");
        }
    }
}

/// § 2 of `docs/platform-ports.md` takes its port list and the ports each target serves from
/// `ports.yaml`: its two tables are the rows of `format.json`, in order, and nothing else.
#[test]
fn the_port_list_of_the_platform_ports_page_is_the_one_of_ports_yaml() {
    let f = format_json();
    let page = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/platform-ports.md");
    let page = std::fs::read_to_string(&page).expect("docs/platform-ports.md");
    let start = page
        .find("\n## 2. ")
        .expect("§ 2 of docs/platform-ports.md");
    let end = start
        + 1
        + page[start + 1..]
            .find("\n## ")
            .expect("a section after § 2");
    let section = &page[start..end];
    let ticked = |v: &Value| {
        v.as_array()
            .unwrap()
            .iter()
            .map(|s| format!("`{}`", s.as_str().unwrap()))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let rows = |head: &str| -> Vec<String> {
        let at = section
            .find(head)
            .unwrap_or_else(|| panic!("§ 2 has the table {head}"));
        section[at..]
            .lines()
            .skip(2)
            .take_while(|l| l.starts_with('|'))
            .map(str::to_string)
            .collect()
    };
    let ports: Vec<String> = f["ports"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            format!(
                "| {} | {} | `{}` | {} |",
                p["layer"].as_str().unwrap(),
                p["id"].as_str().unwrap(),
                p["port"].as_str().unwrap(),
                ticked(&p["operations"])
            )
        })
        .collect();
    assert_eq!(rows("| Layer | Id | Port | Operations |"), ports);
    let targets: Vec<String> = f["targets"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(t, v)| format!("| `{t}` | {} |", ticked(&v["serves"])))
        .collect();
    assert_eq!(rows("| Target | Serves |"), targets);
    let count = |layer: &str| {
        f["ports"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|p| p["layer"] == layer)
            .count()
    };
    let line = format!(
        "Node layer: {} ports. Cloud layer: {} ports.",
        count("node"),
        count("cloud")
    );
    assert!(section.contains(&line), "§ 2 says: {line}");
}

/// `cloudspec format` refuses a table construct that names no port and says no note why, naming
/// its path, and a need on a port `ports.yaml` does not have.
#[test]
fn format_refuses_a_construct_with_no_port_and_no_note() {
    let dir = scratch("format");
    let ir = dir.join("ir.json");
    std::fs::write(&ir, r#"{"domains": {}, "entities": {}, "types": {}}"#).unwrap();
    let ports = dir.join("ports.yaml");
    std::fs::write(
        &ports,
        "format: cloudspec-ports/1\nshared_refusals: [Unavailable]\nports:\n- {port: exec, id: N1, layer: node, summary: one process, operations: [run], refusals: []}\ntargets: {}\n",
    )
    .unwrap();
    let table = |field: &str| {
        format!(
            "format: cloudspec-format-table/1\ndocument: [format]\npart: [block]\nexternal: []\nlink: {{}}\ndocument_needs: {{format: {{ports_note: none}}}}\npart_needs: {{block: {{ports_note: none}}}}\nblocks:\n  thing:\n    needs: [exec]\n    fields:\n      size: {field}\n"
        )
    };
    let run = |name: &str, field: &str| {
        let t = dir.join(format!("{name}.yaml"));
        std::fs::write(&t, table(field)).unwrap();
        let out = dir.join(format!("{name}.json"));
        cloudspec(&[
            "format",
            "--ir",
            ir.to_str().unwrap(),
            "--table",
            t.to_str().unwrap(),
            "--ports",
            ports.to_str().unwrap(),
            "--out",
            out.to_str().unwrap(),
        ])
    };
    let good = run("good", "{needs: [exec]}");
    assert!(good.status.success(), "{good:?}");
    let noted = run("noted", "{ports_note: \"none: a figure\"}");
    assert!(noted.status.success(), "{noted:?}");
    let bare = run("bare", "{note: a description is no ports note}");
    assert_eq!(bare.status.code(), Some(2));
    let err = String::from_utf8_lossy(&bare.stderr);
    assert!(err.contains("blocks.thing.size"), "{err}");
    assert!(err.contains("names no port"), "{err}");
    let unknown = run("unknown", "{needs: [teleport]}");
    assert_eq!(unknown.status.code(), Some(2));
    let err = String::from_utf8_lossy(&unknown.stderr);
    assert!(err.contains("teleport"), "{err}");
}

/// The cases of `fixtures/ports/<case>.ports.json`: the input and its binding.
const CASES: [(&str, &str, Option<&str>); 5] = [
    ("host-daemon", "architectures/host-daemon.yaml", None),
    (
        "workload",
        "agenticspec/workload/workload.bundle.yaml",
        None,
    ),
    (
        "registry",
        "architectures/registry.yaml",
        Some("architectures/registry.binding.yaml"),
    ),
    (
        "l4-media",
        "architectures/l4-media.yaml",
        Some("architectures/l4-media.binding.yaml"),
    ),
    ("every", "weft/every.yaml", None),
];

fn ports_json(from: &str, binding: Option<&str>) -> Vec<u8> {
    let from = fx(from);
    let b = binding.map(fx);
    let mut args = vec!["ports", "--json", from.as_str()];
    if let Some(b) = &b {
        args.extend(["--binding", b.as_str()]);
    }
    ok(&args).stdout
}

#[test]
fn ports_answers_match_the_golden_fixtures() {
    for (case, from, binding) in CASES {
        let got = ports_json(from, binding);
        let want = std::fs::read(fixtures().join(format!("ports/{case}.ports.json")))
            .unwrap_or_else(|e| panic!("{case}: {e}"));
        assert_eq!(
            String::from_utf8_lossy(&got),
            String::from_utf8_lossy(&want),
            "{case}"
        );
    }
}

/// The ports of an answer, by name, each with its `needed_by` as `part field` strings.
fn by_port(answer: &Value) -> Vec<(String, Vec<String>)> {
    answer["ports"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            (
                p["port"].as_str().unwrap().to_owned(),
                p["needed_by"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|b| {
                        format!(
                            "{} {}",
                            b["part"].as_str().unwrap(),
                            b["field"].as_str().unwrap()
                        )
                    })
                    .collect(),
            )
        })
        .collect()
}

fn needed<'a>(ports: &'a [(String, Vec<String>)], port: &str) -> &'a [String] {
    ports
        .iter()
        .find(|(p, _)| p == port)
        .map(|(_, b)| b.as_slice())
        .unwrap_or_else(|| panic!("{port} is not needed: {ports:?}"))
}

#[test]
fn the_examples_of_the_design_derive_their_ports() {
    let answer = |from: &str, binding: Option<&str>| -> Value {
        serde_json::from_slice(&ports_json(from, binding)).unwrap()
    };
    let host = by_port(&answer("architectures/host-daemon.yaml", None));
    let names: Vec<&str> = host.iter().map(|(p, _)| p.as_str()).collect();
    // A process daemon runs as a workload, a job of one process as exec; a scope placed on a
    // pool needs a machine; a link between the two scopes needs the network, the links inside
    // the workstation do not.
    assert!(needed(&host, "workloads").contains(&"pool-daemon shape".to_owned()));
    assert!(needed(&host, "exec").contains(&"build-job shape".to_owned()));
    assert!(needed(&host, "endpoints").contains(&"pool-daemon ports".to_owned()));
    assert_eq!(needed(&host, "machines"), ["build-node placement"]);
    assert_eq!(
        needed(&host, "network"),
        [
            "pool-daemon links[3].to",
            "pool-daemon links[4].to",
            "pool-daemon links[5].to"
        ]
    );
    assert!(!names.contains(&"images"), "{names:?}");
    assert!(!names.contains(&"secret-store"), "{names:?}");

    let workload = by_port(&answer("agenticspec/workload/workload.bundle.yaml", None));
    assert!(needed(&workload, "images").contains(&"worker image".to_owned()));
    assert_eq!(needed(&workload, "volumes"), ["cache per"]);
    assert_eq!(needed(&workload, "edge"), ["worker border"]);

    // A public endpoint (layer l7, the default) needs edge, dns and certificates; a public
    // endpoint of layer l4 terminates no TLS and needs edge.
    let every = by_port(&answer("weft/every.yaml", None));
    assert!(needed(&every, "edge").contains(&"web-entry kind".to_owned()));
    for p in ["dns", "certificates"] {
        assert_eq!(needed(&every, p), ["web-entry layer"], "{p}");
    }
    let l4 = by_port(&answer(
        "architectures/l4-media.yaml",
        Some("architectures/l4-media.binding.yaml"),
    ));
    assert!(needed(&l4, "edge").contains(&"signalling-edge kind".to_owned()));
    let names: Vec<&str> = l4.iter().map(|(p, _)| p.as_str()).collect();
    assert!(!names.contains(&"certificates"), "{names:?}");

    let registry = by_port(&answer(
        "architectures/registry.yaml",
        Some("architectures/registry.binding.yaml"),
    ));
    assert!(needed(&registry, "images").contains(&"api needs".to_owned()));
    assert!(needed(&registry, "images").contains(&"worker package".to_owned()));
    // A need on container_registry is the image of the workload, not a managed service.
    let names: Vec<&str> = registry.iter().map(|(p, _)| p.as_str()).collect();
    assert!(!names.contains(&"managed-services"), "{names:?}");
}

/// A volume `in` a workload needs zone volumes, a secret file the secret store, a node pool
/// machines, a contract part a managed service, and a need a workload of the architecture
/// provides no managed service.
#[test]
fn shared_volumes_secrets_pools_and_contract_parts_derive_their_ports() {
    let dir = scratch("arch");
    let file = dir.join("a.yaml");
    std::fs::write(
        &file,
        "format: cloudspec-architecture/1
architecture: a
parts:
  s:
    block: scope
    placement: {pool: general}
  general:
    block: node_pool
    machine_type: m1
    arch: amd64
    zones: [z1]
    min_size: 1
    max_size: 1
    desired_size: 1
  api:
    block: workloads
    kind: service
    in: s
    image: api@sha256:0000000000000000000000000000000000000000000000000000000000000001
    secret_files:
    - {secret: token, path: /etc/api/token}
    needs:
    - {contract: key_value_store, name: sessions}
    - {contract: job_queue, name: jobs}
  worker:
    block: workloads
    kind: service
    in: s
    image: worker@sha256:0000000000000000000000000000000000000000000000000000000000000002
    provides:
    - {contract: job_queue}
  shared:
    block: resources
    kind: volume
    in: api
    size: 1Gi
    mount: /data
  events:
    block: stream
links:
- {from: api, to: worker, carries: jobs}
contracts:
- {name: job_queue, from: job_queue.contract.yaml}
",
    )
    .unwrap();
    std::fs::copy(
        fx("architectures/job_queue.contract.yaml"),
        dir.join("job_queue.contract.yaml"),
    )
    .unwrap();
    let out = ok(&["ports", "--json", file.to_str().unwrap()]);
    let answer: Value = serde_json::from_slice(&out.stdout).unwrap();
    let ports = by_port(&answer);
    assert_eq!(needed(&ports, "zone-volumes"), ["shared in"]);
    assert_eq!(needed(&ports, "secret-store"), ["api secret_files"]);
    assert_eq!(needed(&ports, "machines"), ["s placement", "general block"]);
    assert_eq!(
        needed(&ports, "managed-services"),
        ["api needs", "events block"]
    );
    // Two workloads on a pool of nodes may run on two of them.
    assert_eq!(needed(&ports, "network"), ["api links[0].to"]);
}

#[test]
fn check_json_carries_the_ports_answer() {
    for (case, from, binding) in CASES {
        let answer: Value = serde_json::from_slice(&ports_json(from, binding)).unwrap();
        if from.ends_with(".bundle.yaml") {
            continue; // check reads architectures, not bundles
        }
        let f = fx(from);
        let b = binding.map(fx);
        let mut args = vec!["check", "--json", f.as_str()];
        if let Some(b) = &b {
            args.extend(["--binding", b.as_str()]);
        }
        let run = cloudspec(&args);
        let report: Value = serde_json::from_slice(&run.stdout).unwrap();
        assert_eq!(report[0]["ports"], answer["ports"], "{case}");
    }
}

#[test]
fn ports_refuses_an_invalid_architecture_and_a_usage_error() {
    let run = cloudspec(&[
        "ports",
        "--json",
        &fx("architectures/broken/unknown_block.yaml"),
    ]);
    assert_eq!(run.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&run.stdout).unwrap();
    assert_eq!(report[0]["valid"], false, "{report:#}");
    let run = cloudspec(&["ports"]);
    assert_eq!(run.status.code(), Some(2));
    assert!(run.stdout.is_empty());
    let run = cloudspec(&["ports", "--frobnicate", &fx("architectures/minimal.yaml")]);
    assert_eq!(run.status.code(), Some(2));
    assert!(run.stdout.is_empty());
}

/// A generate target refuses a needed port it does not serve, by name: `port_not_served`, the
/// port, and the object `parts.<part>.<field>` that needs it.
#[test]
fn a_generate_target_refuses_each_needed_port_it_does_not_serve() {
    let f = format_json();
    let serves = |t: &str| -> Vec<String> {
        f["targets"][t]["serves"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s.as_str().unwrap().to_owned())
            .collect()
    };
    assert!(!serves("systemd").contains(&"secret-store".to_owned()));
    let out = scratch("systemd").join("out");
    let run = cloudspec(&[
        "generate",
        "systemd",
        "--from",
        &fx("architectures/workload-config-host.yaml"),
        "--scope",
        "build-node",
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(1));
    let cov = coverage(&beside(&out));
    let refused: Vec<(String, String)> = cov["steps"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| s["entries"].as_array().unwrap())
        .filter(|e| e["rule"] == "port_not_served")
        .map(|e| {
            assert!(
                e["note"].as_str().unwrap().contains("generate systemd"),
                "{e}"
            );
            (
                e["port"].as_str().unwrap().to_owned(),
                e["object"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    assert!(
        refused.contains(&("secret-store".into(), "parts.poold.environment".into())),
        "{refused:?}"
    );
    assert!(
        refused.contains(&("secret-store".into(), "parts.poold.secret_files".into())),
        "{refused:?}"
    );
    for (port, _) in &refused {
        assert!(!serves("systemd").contains(port), "{port}");
    }
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert!(stderr.contains("[port_not_served]"), "{stderr}");
}
