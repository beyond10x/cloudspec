//! The rules of `docs/layers.md` § 5 Workload ports and § Frontends that `cloudspec check` runs:
//! each refusal under the name layers.md gives it, with `subject` the part and a message naming
//! what layers.md says it names, and the variant of its broken architecture that the rule accepts.

use serde_json::Value;

use super::{architectures, cloudspec, fx, scratch, variant_many};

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

/// The rules of this module, each by the name `docs/layers.md` gives it.
const PORT_RULES: [&str; 11] = [
    "port_kind_direction",
    "port_name_duplicate",
    "port_transport_named",
    "session_block_unknown",
    "session_block_mismatch",
    "session_block_not_session_port",
    "session_control_unknown",
    "frontend_use_not_public",
    "use_unresolved",
    "public_channel_off_edge",
    "contract_not_accepted",
];

#[test]
fn each_port_rule_is_a_rule_of_the_check_and_named_in_the_layers_document() {
    let (_, minimal) = check(&fx("architectures/minimal.yaml"));
    let layers =
        std::fs::read_to_string(architectures().join("../docs/layers/workload-ports.md")).unwrap();
    for rule in PORT_RULES {
        assert_eq!(minimal["kpis"][rule], 0, "{rule}: no rule of the check");
        assert!(
            layers.contains(&format!("`{rule}`")),
            "{rule}: not in docs/layers/workload-ports.md"
        );
    }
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
fn a_session_port_over_no_session_block_is_refused_by_name() {
    let (rule, subject, message, port) = one(&fx(&broken("session_block_unknown")));
    assert_eq!(rule, "session_block_unknown");
    assert_eq!(subject, "api");
    assert_eq!(port, "transcribe");
    assert!(
        message.starts_with("parts.api.ports[1].over: "),
        "{message}"
    );
    assert!(
        message.contains("port transcribe of api")
            && message.contains("video_session")
            && message.contains("media_session, text_session, request_session"),
        "the value and the three blocks: {message}"
    );
    for block in ["media_session", "text_session", "request_session"] {
        valid(&variant_many(
            &broken("session_block_unknown"),
            &format!("over-{block}"),
            &[("over: video_session", &format!("over: {block}"))],
        ));
    }
    // A port that names no block is checked as before.
    valid(&variant_many(
        &broken("session_block_unknown"),
        "over-none",
        &[(", over: video_session", "")],
    ));
}

#[test]
fn a_port_on_a_session_block_that_names_another_block_is_refused_by_name() {
    let (rule, subject, message, port) = one(&fx(&broken("session_block_mismatch")));
    assert_eq!(rule, "session_block_mismatch");
    assert_eq!(subject, "api");
    assert_eq!(port, "call");
    assert!(
        message.starts_with("parts.api.ports[1].over: "),
        "{message}"
    );
    assert!(
        message.contains("port call of api")
            && message.contains("media_session/1")
            && message.contains("text_session"),
        "the contract and the block it names: {message}"
    );
    // Naming its own block, or none, is no mismatch.
    for (name, to) in [("over-same", ", over: media_session"), ("over-none", "")] {
        valid(&variant_many(
            &broken("session_block_mismatch"),
            name,
            &[(", over: text_session", to)],
        ));
    }
}

/// The session blocks of layer 0, in the order the check names them.
pub(crate) const SESSION_BLOCKS: [&str; 3] = ["media_session", "text_session", "request_session"];

/// The control names of `block` as a `session_control_unknown` message lists them, after `the
/// control commands of <block>: ` up to `;` or `)`; `none` is the empty list.
fn listed(message: &str, block: &str) -> Vec<String> {
    let head = format!("the control commands of {block}: ");
    let at = message
        .find(&head)
        .unwrap_or_else(|| panic!("{block} not listed: {message}"));
    let rest = &message[at + head.len()..];
    let end = rest.find([';', ')']).unwrap_or(rest.len());
    match rest[..end].trim() {
        "none" => Vec::new(),
        names => names.split(", ").map(str::to_owned).collect(),
    }
}

/// The control names of each session block as the check holds them: the lists the refusal of an
/// unknown control on a port that names no block (a service contract with no `over`) prints,
/// one per block, sorted.
pub(crate) fn session_controls() -> std::collections::BTreeMap<String, Vec<String>> {
    let file = variant_many(
        &broken("session_control_unknown"),
        "controls-of-the-code",
        &[(
            "contract: media_session/1, controls: [hold, typing]",
            "contract: speech_to_text/1, controls: [no_such_control]",
        )],
    );
    let (rule, _, message, _) = one(&file);
    assert_eq!(rule, "session_control_unknown", "{message}");
    SESSION_BLOCKS
        .into_iter()
        .map(|b| {
            let mut names = listed(&message, b);
            names.sort();
            (b.to_owned(), names)
        })
        .collect()
}

#[test]
fn a_control_its_session_block_does_not_declare_is_refused_by_name() {
    let (rule, subject, message, port) = one(&fx(&broken("session_control_unknown")));
    assert_eq!(rule, "session_control_unknown");
    assert_eq!(subject, "api");
    assert_eq!(port, "call");
    assert!(
        message.starts_with("parts.api.ports[1].controls[1]: "),
        "{message}"
    );
    let code = session_controls();
    assert!(
        message.contains("port call of api")
            && message.contains("typing")
            && message.contains("media_session")
            && !message.contains("text_session"),
        "the control and the port's own block: {message}"
    );
    assert_eq!(
        listed(&message, "media_session"),
        code["media_session"],
        "the block's controls are named: {message}"
    );
    valid(&variant_many(
        &broken("session_control_unknown"),
        "control-of-the-block",
        &[("controls: [hold, typing]", "controls: [hold, resume]")],
    ));
    // A text session takes typing and refuses hold; a request session declares no control.
    valid(&variant_many(
        &broken("session_control_unknown"),
        "text-typing",
        &[(
            "media_session/1, controls: [hold, typing]",
            "text_session/1, controls: [leave, typing]",
        )],
    ));
    for (contract, block) in [
        ("text_session/1", "text_session"),
        ("request_session/1", "request_session"),
    ] {
        let (rule, _, message, _) = one(&variant_many(
            &broken("session_control_unknown"),
            &format!("{block}-hold"),
            &[(
                "media_session/1, controls: [hold, typing]",
                &format!("{contract}, controls: [hold]"),
            )],
        ));
        assert_eq!(rule, "session_control_unknown", "{message}");
        assert!(
            message.starts_with("parts.api.ports[1].controls[0]: ")
                && message.contains(&format!("which {block} does not declare")),
            "{message}"
        );
        assert_eq!(listed(&message, block), code[block], "{message}");
    }
}

#[test]
fn a_service_contract_port_is_held_to_its_block_or_to_the_union_of_the_blocks() {
    let variant = |name: &str, port: &str| {
        variant_many(
            &broken("session_control_unknown"),
            name,
            &[("contract: media_session/1, controls: [hold, typing]", port)],
        )
    };
    // Without over, a control of any block passes.
    valid(&variant(
        "union-pass",
        "contract: speech_to_text/1, controls: [hold, typing, leave, set_variable]",
    ));
    // A name no block declares is refused, the message naming the controls of every block.
    let (rule, _, message, port) = one(&variant(
        "union-refused",
        "contract: speech_to_text/1, controls: [hold, beam]",
    ));
    assert_eq!(rule, "session_control_unknown");
    assert_eq!(port, "call");
    assert!(
        message.starts_with("parts.api.ports[1].controls[1]: ")
            && message.contains("beam")
            && message.contains("no session block declares"),
        "{message}"
    );
    for block in SESSION_BLOCKS {
        assert!(
            message.contains(&format!("the control commands of {block}: ")),
            "{block}: {message}"
        );
    }
    // With over, the port is held to that block alone.
    let (rule, _, message, _) = one(&variant(
        "over-text",
        "contract: speech_to_text/1, over: text_session, controls: [typing, hold]",
    ));
    assert_eq!(rule, "session_control_unknown");
    assert!(
        message.contains("hold") && message.contains("which text_session does not declare"),
        "{message}"
    );
    valid(&variant(
        "over-media",
        "contract: speech_to_text/1, over: media_session, controls: [hold, record_start]",
    ));
}

#[test]
fn over_on_a_port_that_is_no_session_port_is_refused_by_name() {
    let (rule, subject, message, port) = one(&fx(&broken("session_block_not_session_port")));
    assert_eq!(rule, "session_block_not_session_port");
    assert_eq!(subject, "api");
    assert_eq!(port, "web");
    assert!(
        message.starts_with("parts.api.ports[1].over: "),
        "{message}"
    );
    assert!(
        message.contains("port web of api")
            && message.contains("public_channel")
            && message.contains("request_session"),
        "the port, its kind and the block it names: {message}"
    );
    valid(&variant_many(
        &broken("session_block_not_session_port"),
        "no-over",
        &[(", over: request_session", "")],
    ));
}

/// The code spans of `text`, in order.
fn spans(text: &str) -> Vec<String> {
    text.split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect()
}

fn sorted(mut v: Vec<String>) -> Vec<String> {
    v.sort();
    v
}

/// The control names `text` lists for `block` after `on <marker> `, up to `;` or `)`: code spans
/// when `ticks`, else names separated by `, `; `none` is the empty list.
fn after(text: &str, marker: &str, ticks: bool) -> Vec<String> {
    let head = format!("on {marker} ");
    let at = text
        .find(&head)
        .unwrap_or_else(|| panic!("{head:?} not in: {text}"));
    let rest = &text[at + head.len()..];
    let part = &rest[..rest.find([';', ')']).unwrap_or(rest.len())];
    if part.trim() == "none" {
        Vec::new()
    } else if ticks {
        sorted(spans(part))
    } else {
        sorted(part.split(", ").map(|s| s.trim().to_owned()).collect())
    }
}

fn doc(rel: &str) -> String {
    std::fs::read_to_string(architectures().join("..").join(rel))
        .unwrap()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn the_docs_and_the_format_table_list_the_control_names_of_the_code() {
    let code = session_controls();
    assert!(
        !code["media_session"].is_empty() && !code["text_session"].is_empty(),
        "{code:?}"
    );
    // The format table's note on session_port.controls.
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("format/format.json");
    let f: Value = serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap();
    let note = f["session_port"]["controls"]["note"]
        .as_str()
        .unwrap_or_default();
    for (block, names) in &code {
        assert_eq!(
            &after(note, block, false),
            names,
            "format table, session_port.controls on {block}: {note}"
        );
    }
    // The In-kinds row of a session port.
    let ports = doc("docs/layers/workload-ports.md");
    let row = ports
        .split(" | ")
        .find(|c| c.contains("(`controls`:"))
        .unwrap_or_else(|| panic!("docs/layers/workload-ports.md: no list of `controls`"));
    for (block, names) in &code {
        assert_eq!(
            &after(row, &format!("`{block}`"), true),
            names,
            "docs/layers/workload-ports.md, controls on {block}: {row}"
        );
    }
    // The transport table of the binding: each transport's controls are its block's.
    let runtimes =
        std::fs::read_to_string(architectures().join("../docs/layers/runtimes.md")).unwrap();
    let table: Vec<&str> = runtimes
        .lines()
        .skip_while(|l| !l.starts_with("| transport | carries | control commands |"))
        .skip(2)
        .take_while(|l| l.starts_with('|'))
        .collect();
    assert_eq!(
        table.len(),
        4,
        "docs/layers/runtimes.md: the transport table"
    );
    for row in table {
        let cells: Vec<&str> = row.split(" | ").collect();
        let block = spans(cells[1]).remove(0);
        let listed = if cells[2].trim_end_matches(" |") == "none" {
            Vec::new()
        } else {
            sorted(spans(cells[2]))
        };
        assert_eq!(
            listed, code[&block],
            "docs/layers/runtimes.md, the row {row}"
        );
    }
    // The media session block of layer 0.
    let protocols = doc("docs/layers/protocols.md");
    let at = protocols
        .find("the control commands it handles (")
        .expect("docs/layers/protocols.md: the control commands of media_session");
    let rest = &protocols[at..];
    assert_eq!(
        sorted(spans(&rest[..rest.find(')').unwrap()])),
        code["media_session"],
        "docs/layers/protocols.md: {rest}"
    );
}

#[test]
fn the_format_table_declares_the_fields_of_a_session_port() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("format/format.json");
    let f: Value = serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap();
    for field in ["controls", "codecs", "over"] {
        let x = &f["session_port"][field];
        assert!(
            x.is_object(),
            "session_port.{field}: declared in the format table"
        );
        assert!(
            x["from"].is_string() || x["note"].is_string(),
            "session_port.{field}: from or note"
        );
        assert!(
            x["ports_note"].is_string() || x["needs"].is_array(),
            "session_port.{field}: ports_note"
        );
    }
    let over = f["session_port"]["over"]["note"]
        .as_str()
        .unwrap_or_default();
    for block in ["media_session", "text_session", "request_session"] {
        assert!(
            over.contains(block),
            "session_port.over names {block}: {over}"
        );
    }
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

/// The link that resolves the use port `stt` of `use_unresolved.yaml`.
const STT_LINK: &str =
    "- {from: api, to: stt-engine, carries: speech_to_text/1, from_port: stt, to_port: audio}\n";

#[test]
fn a_required_use_port_with_no_link_to_a_provider_is_refused_naming_the_contract() {
    let (rule, subject, message, port) = one(&fx(&broken("use_unresolved")));
    assert_eq!(rule, "use_unresolved");
    assert_eq!(subject, "api");
    assert_eq!(port, "stt");
    assert!(message.starts_with("parts.api.ports[1]: "), "{message}");
    assert!(
        message.contains("use port stt of api on speech_to_text/1") && message.contains("no link"),
        "{message}"
    );
    // The link from the port to the provider's in port on the same contract and major resolves it.
    valid(&variant_many(
        &broken("use_unresolved"),
        "use-linked",
        &[("border:\n", &format!("{STT_LINK}border:\n"))],
    ));
    // An optional port is never refused; it is listed as unbound by admission.
    valid(&variant_many(
        &broken("use_unresolved"),
        "use-optional",
        &[(
            "contract: speech_to_text/1, required: true}",
            "contract: speech_to_text/1, required: false}",
        )],
    ));
}

#[test]
fn a_link_whose_ports_differ_in_contract_or_major_does_not_resolve_a_use_port() {
    for (name, provider, names) in [
        (
            "use-other-major",
            "{name: audio, direction: in, kind: session, contract: speech_to_text/2, required: true}",
            "stt-engine.audio is on speech_to_text/2",
        ),
        (
            "use-other-contract",
            "{name: audio, direction: in, kind: session, contract: text_to_speech/1, required: true}",
            "stt-engine.audio is on text_to_speech/1",
        ),
        (
            "use-out-port",
            "{name: audio, direction: out, kind: use, contract: speech_to_text/1, required: false}",
            "stt-engine.audio is no in port",
        ),
    ] {
        let file = variant_many(
            &broken("use_unresolved"),
            name,
            &[
                (
                    "{name: audio, direction: in, kind: session, contract: speech_to_text/1, required: true}",
                    provider,
                ),
                ("border:\n", &format!("{STT_LINK}border:\n")),
            ],
        );
        let (rule, subject, message, port) = one(&file);
        assert_eq!(rule, "use_unresolved", "{name}: {message}");
        assert_eq!(subject, "api", "{name}");
        assert_eq!(port, "stt", "{name}");
        assert!(
            message.contains("use port stt of api on speech_to_text/1") && message.contains(names),
            "{name}: {message}"
        );
    }
}

#[test]
fn a_usage_port_resolves_like_a_use_port() {
    let file = variant_many(
        &broken("use_unresolved"),
        "usage-unlinked",
        &[(
            "kind: use, contract: speech_to_text/1",
            "kind: usage, contract: speech_to_text/1",
        )],
    );
    let (rule, _, message, _) = one(&file);
    assert_eq!(rule, "use_unresolved");
    assert!(message.contains("usage port stt of api"), "{message}");
}

#[test]
fn a_frontend_upstream_port_resolves_through_its_forward_and_only_through_it() {
    let upstream = |name: &str, forward: &str| {
        variant_many(
            &broken("frontend_use_not_public"),
            name,
            &[
                (
                    "    ports:\n    - {name: app, direction: out, kind: use, contract: app_api/1}\n",
                    &format!("{forward}    ports:\n    - {{name: backend, direction: out, kind: use, to: backend, port: 9000, exposed_by: forward}}\n"),
                ),
                (
                    "- {from: web, to: backend, carries: app_api/1, from_port: app, to_port: app}\n",
                    "",
                ),
            ],
        )
    };
    valid(&upstream(
        "upstream-forwarded",
        "    forward:\n    - {path: /api/, to: backend, port: 9000}\n",
    ));
    for (name, forward) in [
        ("upstream-no-forward", ""),
        (
            "upstream-other-port",
            "    forward:\n    - {path: /api/, to: backend, port: 9001}\n",
        ),
    ] {
        let (rule, subject, message, port) = one(&upstream(name, forward));
        assert_eq!(rule, "use_unresolved", "{name}: {message}");
        assert_eq!(subject, "web", "{name}");
        assert_eq!(port, "backend", "{name}");
        assert!(message.contains("forward"), "{name}: {message}");
    }
}

#[test]
fn a_public_channel_port_off_the_border_is_refused() {
    let (rule, subject, message, port) = one(&fx(&broken("public_channel_off_edge")));
    assert_eq!(rule, "public_channel_off_edge");
    assert_eq!(subject, "admin");
    assert_eq!(port, "web");
    assert!(message.starts_with("parts.admin.ports[1]: "), "{message}");
    assert!(
        message.contains("public_channel port web of admin") && message.contains("border"),
        "{message}"
    );
    valid(&variant_many(
        &broken("public_channel_off_edge"),
        "public-channel-on-edge",
        &[("border:\n- api\n", "border:\n- api\n- admin\n")],
    ));
}

/// `contract_not_accepted.yaml` with replacements, beside the contract document it names.
fn not_accepted_variant(name: &str, pairs: &[(&str, &str)]) -> String {
    let dir = scratch(name);
    let src = architectures().join("broken");
    std::fs::copy(
        src.join("contract_not_accepted.contract.yaml"),
        dir.join("contract_not_accepted.contract.yaml"),
    )
    .unwrap();
    let mut text = std::fs::read_to_string(src.join("contract_not_accepted.yaml")).unwrap();
    for (from, to) in pairs {
        assert!(text.contains(from), "{from}");
        text = text.replacen(from, to, 1);
    }
    let path = dir.join("architecture.yaml");
    std::fs::write(&path, text).unwrap();
    path.to_string_lossy().into_owned()
}

#[test]
fn a_need_port_on_a_contract_off_the_accepted_list_is_refused() {
    let (rule, subject, message, port) = one(&fx(&broken("contract_not_accepted")));
    assert_eq!(rule, "contract_not_accepted");
    assert_eq!(subject, "api");
    assert_eq!(port, "jobs");
    assert!(
        message.starts_with("parts.api.ports[1].contract: "),
        "{message}"
    );
    assert!(
        message.contains("need port jobs of api") && message.contains("job_queue/1"),
        "{message}"
    );
    // A contract of a pack is on the accepted list.
    valid(&not_accepted_variant(
        "need-pack-contract",
        &[(
            "kind: need, contract: job_queue/1",
            "kind: need, contract: key_value_store/1",
        )],
    ));
    // A `needs` entry on the same named contract is no need port: the rule is the port's.
    valid(&not_accepted_variant(
        "need-entry",
        &[(
            "    - {name: jobs, direction: out, kind: need, contract: job_queue/1}\n",
            "    needs:\n    - contract: job_queue/1\n",
        )],
    ));
    // A contract named nowhere is unknown_contract alone.
    let (rule, _, message, _) = one(&not_accepted_variant(
        "need-unknown-contract",
        &[(
            "kind: need, contract: job_queue/1",
            "kind: need, contract: absent_contract/1",
        )],
    ));
    assert_eq!(rule, "unknown_contract", "{message}");
}

#[test]
fn a_frontend_package_without_its_digest_is_refused_by_name() {
    let (rule, subject, message, port) = one(&fx(&broken("package_digest_missing")));
    assert_eq!(rule, "package_digest_missing");
    assert_eq!(subject, "web");
    assert!(port.is_null(), "a rule on the package, not on a port");
    assert!(
        message.starts_with("parts.web.package.digest: "),
        "{message}"
    );
    assert!(message.contains("sha256:<64 hex>"), "{message}");
    let digest =
        "      digest: sha256:2222222222222222222222222222222222222222222222222222222222222222\n";
    valid(&variant_many(
        &broken("package_digest_missing"),
        "package-digested",
        &[(
            "      archive: web.tar\n",
            &format!("{digest}      archive: web.tar\n"),
        )],
    ));
    for (name, pairs) in [
        (
            "package-short-digest",
            vec![("      archive: web.tar\n", "      digest: sha256:2222\n      archive: web.tar\n")],
        ),
        (
            "package-upper-hex",
            vec![(
                "      archive: web.tar\n",
                "      digest: sha256:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA\n      archive: web.tar\n",
            )],
        ),
        (
            "package-absent",
            vec![("    package:\n      kind: web_bundle\n      archive: web.tar\n", "")],
        ),
    ] {
        let (rule, subject, message, _) =
            one(&variant_many(&broken("package_digest_missing"), name, &pairs));
        assert_eq!(rule, "package_digest_missing", "{name}: {message}");
        assert_eq!(subject, "web", "{name}");
        assert!(message.starts_with("parts.web.package"), "{name}: {message}");
    }
    let layers =
        std::fs::read_to_string(architectures().join("../docs/layers/workload-ports.md")).unwrap();
    assert!(layers.contains("`package_digest_missing`"));
}
