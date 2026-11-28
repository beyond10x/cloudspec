//! The rules of `docs/layers.md` § 5 Workload ports and § Frontends that `cloudspec check` runs:
//! each refusal under the name layers.md gives it, with `subject` the part and a message naming
//! what layers.md says it names, and the variant of its broken architecture that the rule accepts.

use serde_json::Value;

use super::{cloudspec, fx, variant_many};

/// `cloudspec check --json` on one file: the exit code and its report.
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

fn broken(rule: &str) -> String {
    format!("architectures/broken/{rule}.yaml")
}

/// The violations of a report as `(rule, subject, message)`.
fn violations(r: &Value) -> Vec<(String, String, String)> {
    r["violations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| {
            (
                v["rule"].as_str().unwrap().to_owned(),
                v["subject"].as_str().unwrap().to_owned(),
                v["message"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

/// The one violation of a broken architecture: its rule, subject and message; the `port` the
/// report names beside them.
fn one(file: &str) -> (String, String, String, Value) {
    let (code, r) = check(file);
    assert_eq!(code, Some(1), "{r:#}");
    let v = r["violations"].as_array().unwrap();
    assert_eq!(v.len(), 1, "{r:#}");
    let (rule, subject, message) = violations(&r).remove(0);
    (rule, subject, message, v[0]["port"].clone())
}

fn valid(file: &str) {
    let (code, r) = check(file);
    assert_eq!(code, Some(0), "{r:#}");
    assert_eq!(r["valid"], true, "{r:#}");
}

#[test]
fn an_in_port_of_an_out_kind_is_refused_naming_the_part_and_the_port() {
    let (rule, subject, message, port) = one(&fx(&broken("port_kind_direction")));
    assert_eq!(rule, "port_kind_direction");
    assert_eq!(subject, "api");
    assert_eq!(port, "orders");
    assert!(message.starts_with("parts.api.ports[1]: "), "{message}");
    assert!(
        message.contains("port orders of api") && message.contains("use is an out-kind"),
        "{message}"
    );
    valid(&variant_many(
        &broken("port_kind_direction"),
        "kind-direction-out",
        &[("direction: in, kind: use", "direction: in, kind: command")],
    ));
}

#[test]
fn a_frontend_takes_out_use_ports_only() {
    for (name, port) in [
        (
            "frontend-in",
            "{name: app, direction: in, kind: command, contract: app_api/1}",
        ),
        (
            "frontend-need",
            "{name: app, direction: out, kind: need, contract: key_value_store/1}",
        ),
        (
            "frontend-secret",
            "{name: app, direction: out, kind: secret, contract: api_token}",
        ),
    ] {
        let file = variant_many(
            &broken("frontend_use_not_public"),
            name,
            &[
                ("{name: app, direction: out, kind: use, contract: app_api/1}", port),
                (
                    "- {from: web, to: backend, carries: app_api/1, from_port: app, to_port: app}\n",
                    "",
                ),
            ],
        );
        let (rule, subject, message, p) = one(&file);
        assert_eq!(rule, "port_kind_direction", "{name}: {message}");
        assert_eq!(subject, "web", "{name}");
        assert_eq!(p, "app", "{name}");
        assert!(
            message.contains("port app of web") && message.contains("a frontend"),
            "{name}: {message}"
        );
    }
}

#[test]
fn two_ports_of_one_workload_with_one_name_are_refused() {
    let (rule, subject, message, port) = one(&fx(&broken("port_name_duplicate")));
    assert_eq!(rule, "port_name_duplicate");
    assert_eq!(subject, "api");
    assert_eq!(port, "latency");
    assert!(message.starts_with("parts.api.ports[2]: "), "{message}");
    assert!(
        message.contains("latency") && message.contains("parts.api.ports[1]"),
        "{message}"
    );
    valid(&variant_many(
        &broken("port_name_duplicate"),
        "name-unique",
        &[(
            "{name: latency, direction: out, kind: metric, contract: cloud.queue_latency",
            "{name: queue, direction: out, kind: metric, contract: cloud.queue_latency",
        )],
    ));
}

#[test]
fn a_port_that_names_a_transport_is_refused() {
    let (rule, subject, message, port) = one(&fx(&broken("port_transport_named")));
    assert_eq!(rule, "port_transport_named");
    assert_eq!(subject, "api");
    assert_eq!(port, "call");
    assert!(
        message.starts_with("parts.api.ports[1].transport: "),
        "{message}"
    );
    assert!(
        message.contains("port call of api") && message.contains("sip"),
        "{message}"
    );
    valid(&variant_many(
        &broken("port_transport_named"),
        "transport-left-to-binding",
        &[(", transport: sip", "")],
    ));
}

#[test]
fn a_frontend_use_of_a_provider_no_public_endpoint_reaches_is_refused() {
    let (rule, subject, message, port) = one(&fx(&broken("frontend_use_not_public")));
    assert_eq!(rule, "frontend_use_not_public");
    assert_eq!(subject, "web");
    assert_eq!(port, "app");
    assert!(message.starts_with("parts.web.ports[0]: "), "{message}");
    assert!(
        message.contains("use port app of web")
            && message.contains("backend")
            && message.contains("border"),
        "{message}"
    );
    // On the border, with a public_channel port, the provider is reached by the browser.
    valid(&variant_many(
        &broken("frontend_use_not_public"),
        "frontend-provider-public",
        &[
            (
                "    - {name: app, direction: in, kind: command, contract: app_api/1}\n",
                "    - {name: app, direction: in, kind: command, contract: app_api/1}\n    - {name: web, direction: in, kind: public_channel, contract: http/1}\n",
            ),
            ("border:\n- api\n", "border:\n- api\n- backend\n"),
        ],
    ));
    // On the border without a public_channel port, or with one off the border: still refused.
    for (name, pairs) in [
        (
            "frontend-provider-border-only",
            vec![("border:\n- api\n", "border:\n- api\n- backend\n")],
        ),
        (
            "frontend-provider-channel-only",
            vec![(
                "    - {name: app, direction: in, kind: command, contract: app_api/1}\n",
                "    - {name: app, direction: in, kind: command, contract: app_api/1}\n    - {name: web, direction: in, kind: public_channel, contract: http/1}\n",
            )],
        ),
    ] {
        let (code, r) = check(&variant_many(&broken("frontend_use_not_public"), name, &pairs));
        assert_eq!(code, Some(1), "{name}");
        assert!(
            violations(&r)
                .iter()
                .any(|(rule, s, _)| rule == "frontend_use_not_public" && s == "web"),
            "{name}: {r:#}"
        );
    }
}

#[test]
fn the_upstream_route_of_a_frontend_is_not_refused() {
    // The frontend's own route forwards to the provider (`forward`, `exposed_by: forward`): the
    // provider is reached through the frontend's endpoint, on the border or not.
    valid(&variant_many(
        &broken("frontend_use_not_public"),
        "frontend-upstream-route",
        &[
            (
                "    ports:\n    - {name: app, direction: out, kind: use, contract: app_api/1}\n",
                "    forward:\n    - {path: /api/, to: backend, port: 9000}\n    ports:\n    - {name: backend, direction: out, kind: use, to: backend, port: 9000, exposed_by: forward}\n",
            ),
            (
                "- {from: web, to: backend, carries: app_api/1, from_port: app, to_port: app}\n",
                "",
            ),
        ],
    ));
}

#[test]
fn a_package_kind_or_a_port_kind_outside_its_list_is_unknown_value_with_its_path() {
    let (code, r) = check(&fx(&broken("unknown_value")));
    assert_eq!(code, Some(1));
    let got = violations(&r);
    assert!(
        got.iter().all(|(rule, _, _)| rule == "unknown_value"),
        "{r:#}"
    );
    let package = got
        .iter()
        .find(|(_, s, _)| s == "web")
        .unwrap_or_else(|| panic!("no violation of web: {r:#}"));
    assert!(
        package
            .2
            .starts_with("parts.web.package.kind: zip is not one of web_bundle"),
        "{}",
        package.2
    );
    assert!(
        got.iter().any(|(_, s, m)| s == "api"
            && m.starts_with("parts.api.ports[1].kind: broadcast")
            && m.contains("use")
            && m.contains("session")),
        "{r:#}"
    );
}
