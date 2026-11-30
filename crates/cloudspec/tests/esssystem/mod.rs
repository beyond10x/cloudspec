//! A workload of kind `ess_system` (`docs/layers.md` § ESS systems): an ESS system, or one domain
//! of it, in a repository at a full revision, run by the runtime bound to its contract need on
//! `ess_runtime`. The check accepts `architectures/ess-system.yaml` and refuses each fault of the
//! package and a missing runtime need by name; `generate systemd` and `generate weft` refuse the
//! kind by name and run nothing of it, and `generate kubernetes` without a binding refuses the
//! runtime by name (its form with one: `tests/ess_kubernetes`).

use serde_json::Value;

use super::{beside, cloudspec, coverage, fx, scratch, variant_of};

const ARCH: &str = "architectures/ess-system.yaml";

/// The package of the part `pool` in [`ARCH`], as written there.
const PACKAGE: &str = "    package:
      repository: https://git.example/example/pool.git
      ref: 4b8d47c0e1f2a3b4c5d6e7f8091a2b3c4d5e6f70
      path: spec
      domain: pool
";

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

/// [`ARCH`] with the package of `pool` replaced, beside a copy of the contract document it names.
fn with_package(name: &str, package: &str) -> String {
    let path = variant_of(ARCH, name, PACKAGE, package);
    let dir = std::path::Path::new(&path).parent().unwrap();
    std::fs::copy(
        fx("architectures/job_queue.contract.yaml"),
        dir.join("job_queue.contract.yaml"),
    )
    .unwrap();
    path
}

#[test]
fn the_example_architecture_with_two_ess_system_workloads_is_valid() {
    let (code, r) = check(&fx(ARCH));
    assert_eq!(violations(&r), []);
    assert_eq!(code, Some(0), "{r:#}");
    let doc: serde_norway::Value =
        serde_norway::from_slice(&std::fs::read(fx(ARCH)).unwrap()).unwrap();
    let mut kinds: Vec<(&str, Option<&str>, Option<&str>)> = doc["parts"]
        .as_mapping()
        .unwrap()
        .iter()
        .filter(|(_, p)| p["kind"].as_str() == Some("ess_system"))
        .map(|(n, p)| {
            (
                n.as_str().unwrap(),
                p["package"].get("domain").and_then(|v| v.as_str()),
                p["package"].get("system").and_then(|v| v.as_str()),
            )
        })
        .collect();
    kinds.sort();
    assert_eq!(
        kinds,
        [
            ("ledger", None, Some("ledger")),
            ("pool", Some("pool"), None)
        ],
        "one part runs a whole system, one a single domain"
    );
}

#[test]
fn the_format_knows_the_kind_and_where_blocks_declare_its_package() {
    let format: Value = serde_json::from_slice(
        &std::fs::read(fx("../crates/cloudspec/format/format.json")).unwrap(),
    )
    .unwrap();
    let kind = &format["blocks"]["workloads"]["kinds"]["ess_system"]["fields"];
    assert_eq!(
        kind["package"]["from"], "cloud.workloads.EssPackage",
        "{kind:#}"
    );
    let mut fields: Vec<&str> = kind
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    fields.sort();
    assert_eq!(
        fields,
        [
            "configuration",
            "egress",
            "logs",
            "needs",
            "package",
            "ports",
            "provides",
            "replicas",
            "scale",
            "secrets",
            "traces"
        ]
    );
    // The fields a service has, cited where the service cites them.
    let service = &format["blocks"]["workloads"]["kinds"]["service"]["fields"];
    for f in ["replicas", "secrets", "scale", "egress"] {
        assert_eq!(kind[f]["from"], service[f]["from"], "{f}");
    }
    assert_eq!(
        kind["configuration"]["from"],
        "cloud.workloads.EssConfigurationEntry"
    );
    let endpoint = &format["blocks"]["endpoints"]["fields"];
    assert_eq!(
        endpoint["certificate"]["from"],
        "cloud.edge.EdgeCertificate"
    );
}

/// A case of the package: its name, the package as written, and the violations it gives as
/// `(rule, path)`.
type Case = (
    &'static str,
    String,
    &'static [(&'static str, &'static str)],
);

#[test]
fn each_fault_of_the_package_is_refused_by_name_with_the_field() {
    let pool = |body: &str| format!("    package:\n{body}");
    let cases: [Case; 13] = [
        (
            "missing",
            String::new(),
            &[("ess_package_form", "parts.pool.package")],
        ),
        (
            "not-a-map",
            "    package: https://git.example/example/pool.git\n".into(),
            &[("ess_package_form", "parts.pool.package")],
        ),
        (
            "no-repository",
            pool("      ref: 4b8d47c0e1f2a3b4c5d6e7f8091a2b3c4d5e6f70\n      path: spec\n      domain: pool\n"),
            &[("ess_package_form", "parts.pool.package.repository")],
        ),
        (
            "no-ref",
            pool("      repository: https://git.example/example/pool.git\n      path: spec\n      domain: pool\n"),
            &[("ess_package_form", "parts.pool.package.ref")],
        ),
        (
            "no-path",
            pool("      repository: https://git.example/example/pool.git\n      ref: 4b8d47c0e1f2a3b4c5d6e7f8091a2b3c4d5e6f70\n      domain: pool\n"),
            &[("ess_package_form", "parts.pool.package.path")],
        ),
        (
            "extra",
            format!("{PACKAGE}      kind: web_bundle\n"),
            &[("ess_package_form", "parts.pool.package.kind")],
        ),
        (
            "both",
            format!("{PACKAGE}      system: example\n"),
            &[("ess_package_form", "parts.pool.package")],
        ),
        (
            "neither",
            pool("      repository: https://git.example/example/pool.git\n      ref: 4b8d47c0e1f2a3b4c5d6e7f8091a2b3c4d5e6f70\n      path: spec\n"),
            &[("ess_package_form", "parts.pool.package")],
        ),
        (
            "empty-domain",
            PACKAGE.replace("domain: pool", "domain: \"\""),
            &[("ess_package_form", "parts.pool.package.domain")],
        ),
        (
            "short-ref",
            PACKAGE.replace("4b8d47c0e1f2a3b4c5d6e7f8091a2b3c4d5e6f70", "4b8d47c"),
            &[("ess_package_ref_form", "parts.pool.package.ref")],
        ),
        (
            "upper-ref",
            PACKAGE.replace(
                "4b8d47c0e1f2a3b4c5d6e7f8091a2b3c4d5e6f70",
                "4B8D47C0E1F2A3B4C5D6E7F8091A2B3C4D5E6F70",
            ),
            &[("ess_package_ref_form", "parts.pool.package.ref")],
        ),
        (
            "absolute-path",
            PACKAGE.replace("path: spec", "path: /srv/pool/spec"),
            &[("ess_package_path_form", "parts.pool.package.path")],
        ),
        (
            "outside-path",
            PACKAGE.replace("path: spec", "path: spec/../../other"),
            &[("ess_package_path_form", "parts.pool.package.path")],
        ),
    ];
    for (name, package, want) in cases {
        let f = with_package(&format!("ess-package-{name}"), &package);
        let (code, r) = check(&f);
        let want: Vec<(String, String)> = want
            .iter()
            .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
            .collect();
        assert_eq!(violations(&r), want, "{name}");
        assert_eq!(code, Some(1), "{name}");
        for v in r["violations"].as_array().unwrap() {
            assert_eq!(v["subject"], "pool", "{name}");
        }
    }
}

#[test]
fn the_runtime_is_a_contract_need_on_ess_runtime_as_a_port_or_a_needs_entry() {
    // `pool` declares it as an out port of kind need, `ledger` in `needs`: both pass.
    let text = std::fs::read_to_string(fx(ARCH)).unwrap();
    assert!(text.contains("kind: need, contract: ess_runtime/1"));
    assert!(text.contains("- contract: ess_runtime\n"));
    // Without it the part is refused, at its needs.
    let port = "    - {name: runtime, direction: out, kind: need, contract: ess_runtime/1}\n";
    let f = variant_of(ARCH, "ess-need-port", port, "");
    std::fs::copy(
        fx("architectures/job_queue.contract.yaml"),
        std::path::Path::new(&f)
            .parent()
            .unwrap()
            .join("job_queue.contract.yaml"),
    )
    .unwrap();
    let (code, r) = check(&f);
    assert_eq!(
        violations(&r),
        [(
            "ess_runtime_need_missing".to_owned(),
            "parts.pool.needs".to_owned()
        )]
    );
    assert_eq!(code, Some(1));
    // A need on another contract is no runtime.
    let f = variant_of(
        ARCH,
        "ess-need-other",
        "- contract: ess_runtime\n",
        "- contract: key_value_store\n",
    );
    std::fs::copy(
        fx("architectures/job_queue.contract.yaml"),
        std::path::Path::new(&f)
            .parent()
            .unwrap()
            .join("job_queue.contract.yaml"),
    )
    .unwrap();
    let (code, r) = check(&f);
    assert_eq!(
        violations(&r),
        [(
            "ess_runtime_need_missing".to_owned(),
            "parts.ledger.needs".to_owned()
        )]
    );
    assert_eq!(code, Some(1));
}

/// The refused entries of the step `step` of a coverage report as `(object, rule)`.
fn refused(cov: &Value, step: &str) -> Vec<(String, String)> {
    cov["steps"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["step"] == step)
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

/// The two ess_system parts of [`ARCH`], in document order, each refused for `rule`.
fn ess_parts(rule: &str) -> Vec<(String, String)> {
    ["parts.pool", "parts.ledger"]
        .iter()
        .map(|o| ((*o).to_owned(), rule.to_owned()))
        .collect()
}

#[test]
fn generate_kubernetes_without_a_binding_refuses_the_runtime_by_name_and_writes_no_manifest() {
    let out = scratch("ess-kubernetes").join("out");
    let run = cloudspec(&[
        "generate",
        "kubernetes",
        "--from",
        &fx(ARCH),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(1));
    let written = std::fs::read_dir(&out).map(|d| d.count()).unwrap_or(0);
    assert_eq!(written, 0, "no manifest on a refusal");
    let cov = coverage(&beside(&out));
    // Each part at its need on ess_runtime: a port of kind need, a needs entry.
    assert_eq!(
        refused(&cov, "generate kubernetes"),
        [
            (
                "parts.pool.ports[1]".to_owned(),
                "ess_runtime_unbound".to_owned()
            ),
            (
                "parts.ledger.needs[0]".to_owned(),
                "ess_runtime_unbound".to_owned()
            ),
        ]
    );
}

#[test]
fn generate_systemd_refuses_the_kind_by_name() {
    let out = scratch("ess-systemd").join("out");
    let run = cloudspec(&[
        "generate",
        "systemd",
        "--from",
        &fx(ARCH),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(1));
    let cov = coverage(&beside(&out));
    let rules: Vec<(String, String)> = refused(&cov, "generate systemd")
        .into_iter()
        .filter(|(o, _)| o == "parts.ledger" || o == "parts.pool")
        .collect();
    assert_eq!(rules, ess_parts("ess_system_no_systemd_form"));
}

#[test]
fn generate_weft_refuses_the_kind_by_name() {
    let out = scratch("ess-weft").join("submission.json");
    let run = cloudspec(&[
        "generate",
        "weft",
        "--from",
        &fx(ARCH),
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(1));
    let doc: Value = serde_json::from_slice(&std::fs::read(&out).unwrap()).unwrap();
    let rules: Vec<(String, String)> = refused(&doc["coverage"], "generate weft")
        .into_iter()
        .filter(|(o, _)| o == "parts.ledger" || o == "parts.pool")
        .collect();
    assert_eq!(rules, ess_parts("weft_ess_system_unsupported"));
}

/// The configuration of the part `pool` in [`ARCH`], as written there.
const CONFIGURATION: &str = "    configuration:
    - {name: queue_limit, type: integer, required: false, value: 100}
    - {name: region, type: string, required: true}
    - {name: drain_after, type: duration, required: false, value: 30s}
    - {name: verbose, type: boolean, required: false, value: false}
";

/// [`ARCH`] with the configuration of `pool` replaced, beside a copy of its contract document.
fn with_configuration(name: &str, configuration: &str) -> String {
    let path = variant_of(ARCH, name, CONFIGURATION, configuration);
    let dir = std::path::Path::new(&path).parent().unwrap();
    std::fs::copy(
        fx("architectures/job_queue.contract.yaml"),
        dir.join("job_queue.contract.yaml"),
    )
    .unwrap();
    path
}

#[test]
fn an_ess_system_takes_replicas_secrets_scale_and_configuration_as_a_service_does() {
    let doc: serde_norway::Value =
        serde_norway::from_slice(&std::fs::read(fx(ARCH)).unwrap()).unwrap();
    let pool = &doc["parts"]["pool"];
    for f in ["replicas", "secrets", "scale", "configuration"] {
        assert!(pool.get(f).is_some(), "{f}: the example uses each field");
    }
    let (code, r) = check(&fx(ARCH));
    assert_eq!(violations(&r), []);
    assert_eq!(code, Some(0));
    // Every type of the list, each with a value of it, and a required entry without a value.
    let all = "    configuration:
    - {name: a, type: string, required: false, value: eu-west}
    - {name: b, type: integer, required: false, value: -3}
    - {name: c, type: number, required: false, value: 0.5}
    - {name: d, type: number, required: false, value: 2}
    - {name: e, type: boolean, required: true, value: true}
    - {name: f, type: duration, required: false, value: 250ms}
    - {name: g, type: string, required: true}
    - {name: h, type: integer, required: false}
";
    let (code, r) = check(&with_configuration("ess-config-all", all));
    assert_eq!(violations(&r), [], "{r:#}");
    assert_eq!(code, Some(0));
}

/// A case of the configuration: its name, the configuration as written, and the violations it
/// gives as `(rule, path)`.
type ConfigCase = (
    &'static str,
    &'static str,
    &'static [(&'static str, &'static str)],
);

#[test]
fn each_fault_of_the_configuration_is_refused_by_name_with_the_entry() {
    let cases: [ConfigCase; 12] = [
        (
            "not-a-list",
            "    configuration: {region: eu}\n",
            &[("ess_configuration_form", "parts.pool.configuration")],
        ),
        (
            "not-a-map",
            "    configuration:\n    - region\n",
            &[("ess_configuration_form", "parts.pool.configuration[0]")],
        ),
        (
            "no-name",
            "    configuration:\n    - {type: string, required: true}\n",
            &[("ess_configuration_form", "parts.pool.configuration[0].name")],
        ),
        (
            "no-type",
            "    configuration:\n    - {name: region, required: true}\n",
            &[("ess_configuration_form", "parts.pool.configuration[0].type")],
        ),
        (
            "no-required",
            "    configuration:\n    - {name: region, type: string}\n",
            &[(
                "ess_configuration_form",
                "parts.pool.configuration[0].required",
            )],
        ),
        (
            "required-text",
            "    configuration:\n    - {name: region, type: string, required: yes please}\n",
            &[(
                "ess_configuration_form",
                "parts.pool.configuration[0].required",
            )],
        ),
        (
            "extra-field",
            "    configuration:\n    - {name: region, type: string, required: true, default: eu}\n",
            &[(
                "ess_configuration_form",
                "parts.pool.configuration[0].default",
            )],
        ),
        (
            "twice",
            "    configuration:\n    - {name: region, type: string, required: true}\n    - {name: region, type: string, required: false, value: eu}\n",
            &[(
                "ess_configuration_name_twice",
                "parts.pool.configuration[1].name",
            )],
        ),
        (
            "type",
            "    configuration:\n    - {name: colour, type: colour, required: true}\n",
            &[("ess_configuration_type", "parts.pool.configuration[0].type")],
        ),
        (
            "value",
            "    configuration:\n    - {name: workers, type: integer, required: false, value: many}\n    - {name: ratio, type: number, required: false, value: half}\n    - {name: verbose, type: boolean, required: false, value: 1}\n    - {name: drain, type: duration, required: false, value: soon}\n    - {name: region, type: string, required: false, value: 7}\n",
            &[
                ("ess_configuration_value", "parts.pool.configuration[0].value"),
                ("ess_configuration_value", "parts.pool.configuration[1].value"),
                ("ess_configuration_value", "parts.pool.configuration[2].value"),
                ("ess_configuration_value", "parts.pool.configuration[3].value"),
                ("ess_configuration_value", "parts.pool.configuration[4].value"),
            ],
        ),
        (
            "secret-type",
            "    configuration:\n    - {name: api_key, type: secret, required: true}\n",
            &[(
                "ess_configuration_secret",
                "parts.pool.configuration[0].type",
            )],
        ),
        (
            "secret-value",
            "    configuration:\n    - {name: api_key, type: string, required: true, value: {secret: pool-api-key}}\n",
            &[(
                "ess_configuration_secret",
                "parts.pool.configuration[0].value",
            )],
        ),
    ];
    for (name, configuration, want) in cases {
        let (code, r) = check(&with_configuration(
            &format!("ess-config-{name}"),
            configuration,
        ));
        let got = violations(&r);
        let want: Vec<(String, String)> = want
            .iter()
            .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
            .collect();
        assert_eq!(got, want, "{name}: {r:#}");
        assert_eq!(code, Some(1), "{name}");
        for v in r["violations"].as_array().unwrap() {
            assert_eq!(v["subject"], "pool", "{name}");
        }
    }
}

#[test]
fn a_public_endpoint_names_its_certificate_where_certificate_missing_reads_it() {
    let binding = fx("architectures/broken/certificate_missing.binding.yaml");
    let check_with = |arch: &str| {
        let run = cloudspec(&["check", "--json", "--binding", &binding, arch]);
        let out: Value = serde_json::from_slice(&run.stdout).unwrap();
        (run.status.code(), out[0].clone())
    };
    for (name, cert, valid) in [
        ("entry-point", "entry-point", true),
        ("named", "shop-tls", true),
        ("empty", "\"\"", false),
    ] {
        let arch = variant_of(
            "architectures/broken/certificate_missing.yaml",
            &format!("ess-cert-{name}"),
            "    protocol: https\n",
            &format!("    protocol: https\n    certificate: {cert}\n"),
        );
        // Without --binding the field is known to the format.
        let (code, r) = check(&arch);
        assert_eq!(code, Some(0), "{name}: {r:#}");
        let (code, r) = check_with(&arch);
        assert_eq!(code, Some(if valid { 0 } else { 1 }), "{name}: {r:#}");
        if !valid {
            assert_eq!(violations(&r)[0].0, "certificate_missing");
        }
    }
}

/// The part `worker` of [`ARCH`] as written there; a part is added before it.
const WORKER: &str = "  worker:\n    kind: service\n";

/// [`ARCH`] with one text replaced, beside a copy of the contract document it names.
fn arch_with(name: &str, from: &str, to: &str) -> String {
    let path = variant_of(ARCH, name, from, to);
    let dir = std::path::Path::new(&path).parent().unwrap();
    std::fs::copy(
        fx("architectures/job_queue.contract.yaml"),
        dir.join("job_queue.contract.yaml"),
    )
    .unwrap();
    path
}

#[test]
fn a_part_is_placed_beside_an_ess_system_part_alone_and_refused_by_name_otherwise() {
    // The example places the relay beside the pool, and the check accepts it.
    let doc: serde_norway::Value =
        serde_norway::from_slice(&std::fs::read(fx(ARCH)).unwrap()).unwrap();
    assert_eq!(doc["parts"]["relay"]["beside"].as_str(), Some("pool"));
    let (code, r) = check(&fx(ARCH));
    assert_eq!(violations(&r), []);
    assert_eq!(code, Some(0));
    let helper = |beside: &str| {
        format!("  echo:\n    kind: service\n    in: ci\n    beside: {beside}\n    image: registry.example/echo@sha256:7777777777777777777777777777777777777777777777777777777777777777\n    isolation: container\n{WORKER}")
    };
    let outside = "  outside:\n    kind: ess_system\n    external: true\n";
    let edge = "  edge:\n    kind: scope\n";
    for (case, from, to, want) in [
        (
            "beside-a-service",
            WORKER.to_owned(),
            helper("worker"),
            ("beside_target", "parts.echo.beside"),
        ),
        (
            "beside-a-part-beside-another",
            WORKER.to_owned(),
            helper("relay"),
            ("beside_target", "parts.echo.beside"),
        ),
        (
            "beside-an-external-part",
            WORKER.to_owned(),
            format!("{outside}{}", helper("outside")),
            ("beside_target", "parts.echo.beside"),
        ),
        (
            "beside-no-part",
            WORKER.to_owned(),
            helper("nowhere"),
            ("beside_target", "parts.echo.beside"),
        ),
        (
            "beside-from-another-scope",
            WORKER.to_owned(),
            format!("{edge}{}", helper("pool").replace("in: ci", "in: edge")),
            ("beside_target", "parts.echo.beside"),
        ),
        (
            "an-external-part-beside",
            "    beside: pool\n".to_owned(),
            "    beside: pool\n    external: true\n".to_owned(),
            ("beside_target", "parts.relay.beside"),
        ),
        // An ess_system part of its own, which no part runs beside: both example runtimes have
        // a part beside them, which would be beside a part beside another.
        (
            "beside-on-an-ess-system",
            WORKER.to_owned(),
            format!("  extra:\n    kind: ess_system\n    in: ci\n    beside: pool\n    package:\n      repository: https://git.example/example/ledger.git\n      ref: 0f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c\n      path: .\n      system: ledger\n    needs:\n    - contract: ess_runtime\n{WORKER}"),
            ("unknown_field", "parts.extra.beside"),
        ),
    ] {
        let arch = arch_with(case, &from, &to);
        let (code, r) = check(&arch);
        let got = violations(&r);
        assert_eq!(
            got,
            [(want.0.to_owned(), want.1.to_owned())],
            "{case}: {r:#}"
        );
        assert_eq!(code, Some(1), "{case}");
        if want.0 == "beside_target" {
            let v = &r["violations"][0];
            let subject = want.1.split('.').nth(1).unwrap();
            assert_eq!(v["subject"], subject, "{case}: the part placed beside");
        }
    }
}

#[test]
fn an_ess_system_part_takes_egress_entries_as_a_workload_does() {
    // The example gives the pool an egress entry, and the check accepts it.
    let doc: serde_norway::Value =
        serde_norway::from_slice(&std::fs::read(fx(ARCH)).unwrap()).unwrap();
    assert_eq!(
        doc["parts"]["pool"]["egress"][0].as_str(),
        Some("198.51.100.0/24:443")
    );
    let (code, r) = check(&fx(ARCH));
    assert_eq!(violations(&r), []);
    assert_eq!(code, Some(0));
    // The other ess_system part takes the object form of an entry too.
    let arch = arch_with(
        "ledger-egress",
        "      system: ledger\n",
        "      system: ledger\n    egress:\n    - {name: archive, address: 'archive.example:443'}\n",
    );
    let (code, r) = check(&arch);
    assert_eq!(violations(&r), [], "{r:#}");
    assert_eq!(code, Some(0));
}
