//! `cloudspec check --binding <file>` (`docs/layers.md` § 5 Workload ports, § Bindings in the
//! check): the rules that read a binding, `session_without_channel`, `certificate_missing` and
//! `binding_unknown_part`, run beside the other rules; without `--binding` they do not run and
//! the answer says so in `not_run`. With `--batch`, `--binding-beside` checks each path with the
//! binding beside it (`<name>.binding.yaml`).

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::{json, Value};

use super::{fx, scratch};

const NOT_RUN: [&str; 10] = [
    "binding_address_form",
    "binding_unknown_part",
    "certificate_missing",
    "program_command_empty",
    "program_environment_name",
    "program_file_relative",
    "program_given_twice",
    "program_part_kind",
    "runtime_digest_missing",
    "session_without_channel",
];

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cloudspec"))
        .args(args)
        .stdin(Stdio::null())
        .output()
        .expect("the cloudspec binary runs")
}

fn parse(out: &Output) -> Value {
    serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
        panic!(
            "{e}: {}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
    })
}

/// `check --json [--binding <binding>] <arch>`: the exit code and the one report.
fn check(arch: &str, binding: Option<&str>) -> (Option<i32>, Value) {
    let mut args = vec!["check", "--json"];
    if let Some(b) = binding {
        args.extend(["--binding", b]);
    }
    args.push(arch);
    let out = run(&args);
    let answer = parse(&out);
    (out.status.code(), answer[0].clone())
}

/// The rule, subject and port of each violation.
fn found(r: &Value) -> Vec<(String, String, String)> {
    r["violations"]
        .as_array()
        .unwrap_or_else(|| panic!("{r:#}"))
        .iter()
        .map(|v| {
            (
                v["rule"].as_str().unwrap().to_owned(),
                v["subject"].as_str().unwrap().to_owned(),
                v["port"].as_str().unwrap_or("").to_owned(),
            )
        })
        .collect()
}

fn messages(r: &Value) -> Vec<String> {
    r["violations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["message"].as_str().unwrap().to_owned())
        .collect()
}

/// A broken architecture copied into `dir` with one text replacement, its path.
fn arch_variant(dir: &Path, rule: &str, from: &str, to: &str) -> String {
    let text = std::fs::read_to_string(fx(&format!("architectures/broken/{rule}.yaml"))).unwrap();
    assert!(text.contains(from), "{from}");
    let path = dir.join(format!("{rule}.yaml"));
    std::fs::write(&path, text.replacen(from, to, 1)).unwrap();
    path.to_string_lossy().into_owned()
}

fn write(dir: &Path, name: &str, text: &str) -> String {
    let path = dir.join(name);
    std::fs::write(&path, text).unwrap();
    path.to_string_lossy().into_owned()
}

fn session_arch() -> String {
    fx("architectures/broken/session_without_channel.yaml")
}

#[test]
fn without_binding_the_binding_rules_do_not_run_and_the_answer_says_so() {
    for rule in NOT_RUN {
        let (code, r) = check(&fx(&format!("architectures/broken/{rule}.yaml")), None);
        assert_eq!(code, Some(0), "{rule}: {r:#}");
        assert_eq!(r["not_run"], json!(NOT_RUN), "{r:#}");
        assert!(r.get("binding").is_none(), "{r:#}");
        for x in NOT_RUN {
            assert_eq!(r["kpis"][x], 0, "{rule}: {x}");
        }
    }
    // A contract document is not checked against a binding and says nothing of it.
    let (_, r) = check(&fx("architectures/job_queue.contract.yaml"), None);
    assert!(r.get("not_run").is_none(), "{r:#}");
}

#[test]
fn a_session_port_whose_binding_picks_no_transport_is_refused() {
    let dir = scratch("none");
    let b = write(&dir, "b.yaml", "binding: a\narchitecture: minimal\n");
    let (code, r) = check(&session_arch(), Some(&b));
    assert_eq!(code, Some(1));
    assert_eq!(
        found(&r),
        [(
            "session_without_channel".into(),
            "api".into(),
            "call".into()
        )]
    );
    assert!(messages(&r)[0].contains("picks no transport"), "{r:#}");
    assert_eq!(r["binding"], b.as_str());
    assert_eq!(r["kpis"]["session_without_channel"], 1);
}

#[test]
fn a_transport_that_does_not_offer_the_contract_is_refused_naming_it() {
    let b = fx("architectures/broken/session_without_channel.binding.yaml");
    let (code, r) = check(&session_arch(), Some(&b));
    assert_eq!(code, Some(1));
    let m = &messages(&r)[0];
    assert!(
        m.contains("http") && m.contains("media_session"),
        "the transport and the contract are named: {m}"
    );
}

#[test]
fn a_transport_that_lacks_a_control_command_or_codec_of_the_port_is_refused_naming_it() {
    // A port on a session block names only its block's controls (session_control_unknown), so a
    // transport of that block lacks none: a port on a service contract without over takes the
    // controls of every block.
    let dir = scratch("lacks");
    let arch = arch_variant(
        &dir,
        "session_without_channel",
        "contract: media_session/1, controls: [transfer]",
        "contract: speech_to_text/1, controls: [transfer, leave], codecs: [opus]",
    );
    let b = write(
        &dir,
        "b.yaml",
        "binding: a\narchitecture: minimal\nsessions:\n- {part: api, port: call, transport: media_bridge, codecs: [pcmu]}\n",
    );
    let (code, r) = check(&arch, Some(&b));
    assert_eq!(code, Some(1), "{r:#}");
    assert_eq!(found(&r).len(), 1, "{r:#}");
    let m = &messages(&r)[0];
    assert!(m.contains("media_bridge"), "{m}");
    assert!(m.contains("leave"), "the missing control command: {m}");
    assert!(m.contains("opus"), "the codec it lacks: {m}");
}

#[test]
fn a_transport_that_offers_the_contract_controls_and_a_codec_passes() {
    let dir = scratch("fits");
    let arch = arch_variant(
        &dir,
        "session_without_channel",
        "controls: [transfer]",
        "controls: [transfer, hold], codecs: [opus, pcmu]",
    );
    for transport in ["media_bridge", "[sip, rtp]"] {
        let b = write(
            &dir,
            "b.yaml",
            &format!("binding: a\narchitecture: minimal\nsessions:\n- {{part: api, port: call, transport: {transport}, codecs: [pcmu]}}\n"),
        );
        let (code, r) = check(&arch, Some(&b));
        assert_eq!(code, Some(0), "{transport}: {r:#}");
        assert!(r.get("not_run").is_none());
    }
}

#[test]
fn an_optional_session_port_is_never_refused() {
    let dir = scratch("optional");
    let arch = arch_variant(
        &dir,
        "session_without_channel",
        "controls: [transfer]",
        "controls: [transfer], required: false",
    );
    let b = write(&dir, "b.yaml", "binding: a\narchitecture: minimal\n");
    let (code, r) = check(&arch, Some(&b));
    assert_eq!(code, Some(0), "{r:#}");
}

/// A session port on `contract` that handles `control` passes on each transport of `carriers`
/// and is refused on `lacking`, the message naming the control it lacks.
fn control_carried(contract: &str, control: &str, carriers: &[&str], lacking: &str) {
    let dir = scratch(control);
    let arch = arch_variant(
        &dir,
        "session_without_channel",
        "contract: media_session/1, controls: [transfer]",
        &format!("contract: {contract}, controls: [{control}]"),
    );
    let binding = |transport: &str| {
        write(
            &dir,
            "b.yaml",
            &format!("binding: a\narchitecture: minimal\nsessions:\n- {{part: api, port: call, transport: {transport}}}\n"),
        )
    };
    for transport in carriers {
        let (code, r) = check(&arch, Some(&binding(transport)));
        assert_eq!(code, Some(0), "{control} on {transport}: {r:#}");
    }
    let (code, r) = check(&arch, Some(&binding(lacking)));
    assert_eq!(code, Some(1), "{control} on {lacking}: {r:#}");
    assert_eq!(
        found(&r),
        [(
            "session_without_channel".into(),
            "api".into(),
            "call".into()
        )]
    );
    let m = &messages(&r)[0];
    assert!(
        m.contains(&format!("lacks the control command {control} ")),
        "{control} on {lacking}: {m}"
    );
}

const MEDIA: [&str; 2] = ["[sip, rtp]", "media_bridge"];

#[test]
fn the_media_control_resume_is_carried_by_both_media_transports_and_not_by_websocket() {
    control_carried("media_session/1", "resume", &MEDIA, "websocket");
}

#[test]
fn the_media_control_record_start_is_carried_by_both_media_transports_and_not_by_websocket() {
    control_carried("media_session/1", "record_start", &MEDIA, "websocket");
}

#[test]
fn the_media_control_record_stop_is_carried_by_both_media_transports_and_not_by_websocket() {
    control_carried("media_session/1", "record_stop", &MEDIA, "websocket");
}

#[test]
fn the_media_control_bridge_is_carried_by_both_media_transports_and_not_by_websocket() {
    control_carried("media_session/1", "bridge", &MEDIA, "websocket");
}

#[test]
fn the_media_control_add_party_is_carried_by_both_media_transports_and_not_by_websocket() {
    control_carried("media_session/1", "add_party", &MEDIA, "websocket");
}

#[test]
fn the_media_control_remove_party_is_carried_by_both_media_transports_and_not_by_websocket() {
    control_carried("media_session/1", "remove_party", &MEDIA, "websocket");
}

#[test]
fn the_media_control_set_variable_is_carried_by_both_media_transports_and_not_by_websocket() {
    control_carried("media_session/1", "set_variable", &MEDIA, "websocket");
}

#[test]
fn the_text_control_typing_is_carried_by_websocket_and_not_by_a_media_transport() {
    control_carried("text_session/1", "typing", &["websocket"], "media_bridge");
}

/// The control names a transport carries, as the binding's refusal lists them after `it lacks the
/// control command <name> (it carries `, sorted; `none` is the empty list.
fn carried(message: &str) -> Vec<String> {
    let head = "(it carries ";
    let at = message
        .find("it lacks the control command")
        .and_then(|i| message[i..].find(head).map(|j| i + j + head.len()))
        .unwrap_or_else(|| panic!("no list of carried controls: {message}"));
    let rest = &message[at..];
    let mut names: Vec<String> = match &rest[..rest.find(')').unwrap()] {
        "none" => Vec::new(),
        list => list.split(", ").map(str::to_owned).collect(),
    };
    names.sort();
    names
}

#[test]
fn each_transport_carries_the_controls_of_the_session_block_it_carries() {
    let code = super::ports::session_controls();
    let dir = scratch("carried");
    // A port that names no block and a control no block declares: every transport lacks it and
    // lists what it carries.
    let arch = arch_variant(
        &dir,
        "session_without_channel",
        "contract: media_session/1, controls: [transfer]",
        "contract: speech_to_text/1, controls: [no_such_control]",
    );
    for (transport, block) in [
        ("[sip, rtp]", "media_session"),
        ("media_bridge", "media_session"),
        ("websocket", "text_session"),
        ("http", "request_session"),
        ("grpc", "request_session"),
    ] {
        let b = write(
            &dir,
            "b.yaml",
            &format!("binding: a\narchitecture: minimal\nsessions:\n- {{part: api, port: call, transport: {transport}}}\n"),
        );
        let (code_, r) = check(&arch, Some(&b));
        assert_eq!(code_, Some(1), "{transport}: {r:#}");
        let m = messages(&r)
            .into_iter()
            .find(|m| m.contains("the binding picks transport"))
            .unwrap_or_else(|| panic!("{transport}: {r:#}"));
        assert_eq!(carried(&m), code[block], "{transport} carries {block}: {m}");
    }
}

#[test]
fn a_service_contract_port_over_a_session_block_is_held_to_that_block() {
    let dir = scratch("over");
    let service = |over: &str| {
        arch_variant(
            &dir,
            "session_without_channel",
            "contract: media_session/1, controls: [transfer]",
            &format!("contract: speech_to_text/1{over}"),
        )
    };
    let binding = |transport: &str| {
        write(
            &dir,
            "b.yaml",
            &format!("binding: a\narchitecture: minimal\nsessions:\n- {{part: api, port: call, transport: {transport}}}\n"),
        )
    };
    // Over media_session: websocket carries no media session and is refused, naming the block.
    let arch = service(", over: media_session");
    let (code, r) = check(&arch, Some(&binding("websocket")));
    assert_eq!(code, Some(1), "{r:#}");
    assert_eq!(
        found(&r),
        [(
            "session_without_channel".into(),
            "api".into(),
            "call".into()
        )]
    );
    let m = &messages(&r)[0];
    assert!(
        m.contains("websocket") && m.contains("media_session") && m.contains("speech_to_text/1"),
        "the transport, the block and the contract are named: {m}"
    );
    for transport in MEDIA {
        let (code, r) = check(&arch, Some(&binding(transport)));
        assert_eq!(code, Some(0), "over media_session on {transport}: {r:#}");
    }
    // Over text_session, websocket carries it and a media transport does not.
    let arch = service(", over: text_session");
    let (code, r) = check(&arch, Some(&binding("websocket")));
    assert_eq!(code, Some(0), "{r:#}");
    let (code, r) = check(&arch, Some(&binding("media_bridge")));
    assert_eq!(code, Some(1), "{r:#}");
    assert!(messages(&r)[0].contains("text_session"), "{r:#}");
    // A port that names no block is checked as before: every transport carries it.
    let arch = service("");
    for transport in ["websocket", "media_bridge", "http"] {
        let (code, r) = check(&arch, Some(&binding(transport)));
        assert_eq!(code, Some(0), "no over on {transport}: {r:#}");
    }
}

#[test]
fn a_public_endpoint_without_a_certificate_is_refused_and_one_with_passes() {
    let arch = fx("architectures/broken/certificate_missing.yaml");
    let b = fx("architectures/broken/certificate_missing.binding.yaml");
    let (code, r) = check(&arch, Some(&b));
    assert_eq!(code, Some(1));
    assert_eq!(
        found(&r),
        [("certificate_missing".into(), "api".into(), "web".into())]
    );
    assert!(messages(&r)[0].contains("edge"), "the endpoint: {r:#}");

    let dir = scratch("certificate");
    for cert in ["entry-point", "shop-tls"] {
        let b = write(
            &dir,
            "b.yaml",
            &format!("binding: a\narchitecture: minimal\ncertificates:\n  edge: {cert}\n"),
        );
        let (code, r) = check(&arch, Some(&b));
        assert_eq!(code, Some(0), "{cert}: {r:#}");
    }
    // An endpoint that is not public, or a transport listener (l4), needs no certificate.
    for (from, to) in [
        ("    visibility: public\n", "    visibility: internal\n"),
        ("protocol: https", "protocol: tcp\n    layer: l4"),
    ] {
        let arch = arch_variant(&dir, "certificate_missing", from, to);
        let (code, r) = check(&arch, Some(&b));
        assert_eq!(code, Some(0), "{to}: {r:#}");
    }
}

#[test]
fn a_binding_that_names_a_part_the_architecture_lacks_is_refused_by_name() {
    let dir = scratch("unknown");
    let arch = session_arch();
    let b = write(
        &dir,
        "b.yaml",
        "binding: a\narchitecture: minimal\nsessions:\n- {part: api, port: call, transport: media_bridge}\n- {part: ghost, port: call, transport: media_bridge}\n- {part: api, port: nothing, transport: media_bridge}\ncertificates:\n  door: entry-point\ngrants:\n  host_network: [api, phantom]\nimage_build:\n  provider: builds\n  images:\n    spectre: x@sha256:0000000000000000000000000000000000000000000000000000000000000000\nlocal_images:\n  wraith: x:1\n",
    );
    let (code, r) = check(&arch, Some(&b));
    assert_eq!(code, Some(1), "{r:#}");
    let got = found(&r);
    let want: Vec<(String, String, String)> = [
        ("ghost", ""),
        ("api", "nothing"),
        ("door", ""),
        ("phantom", ""),
        ("spectre", ""),
        ("wraith", ""),
    ]
    .iter()
    .map(|(s, p)| ("binding_unknown_part".into(), (*s).into(), (*p).into()))
    .collect();
    assert_eq!(got, want, "{r:#}");
}

#[test]
fn an_ess_runtime_entry_for_a_part_the_architecture_lacks_is_refused_by_name() {
    let dir = scratch("unknown-ess");
    let arch = session_arch();
    let b = write(
        &dir,
        "b.yaml",
        "binding: a\narchitecture: minimal\nsessions:\n- {part: api, port: call, transport: media_bridge}\nprograms:\n  revenant: {command: [run]}\ness_runtime:\n  ghoul: {port: 1}\n",
    );
    let (code, r) = check(&arch, Some(&b));
    assert_eq!(code, Some(1), "{r:#}");
    // The rule, the part as the binding names it, and the path of the key the message opens with.
    let got: Vec<(String, String, String)> = found(&r)
        .into_iter()
        .zip(messages(&r))
        .map(|((rule, subject, _), m)| (rule, subject, m.split(": ").next().unwrap().to_owned()))
        .collect();
    let want: Vec<(String, String, String)> = [
        ("revenant", "binding.programs.revenant"),
        ("ghoul", "binding.ess_runtime.ghoul"),
    ]
    .iter()
    .map(|(s, p)| ("binding_unknown_part".into(), (*s).into(), (*p).into()))
    .collect();
    assert_eq!(got, want, "{r:#}");
    assert!(
        messages(&r)[1].starts_with("binding.ess_runtime.ghoul: ghoul is no part"),
        "{r:#}"
    );
    // A part the architecture has, though no ess_system part, is no unknown part here: generate
    // reports such an entry as a loss.
    let b = write(
        &dir,
        "known.yaml",
        "binding: a\narchitecture: minimal\nsessions:\n- {part: api, port: call, transport: media_bridge}\ness_runtime:\n  api: {port: 1}\n",
    );
    let (code, r) = check(&arch, Some(&b));
    assert_eq!(code, Some(0), "{r:#}");
}

#[test]
fn the_text_answer_lists_the_binding_rules_and_says_when_they_did_not_run() {
    let arch = session_arch();
    let out = run(&["check", &arch]);
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(0));
    assert!(text.contains("not run without --binding"), "{text}");
    let b = fx("architectures/broken/session_without_channel.binding.yaml");
    let out = run(&["check", "--binding", &b, &arch]);
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(1));
    assert!(text.contains("api [session_without_channel]"), "{text}");
}

#[test]
fn a_binding_that_cannot_be_read_gives_an_error_object_naming_it() {
    let dir = scratch("unreadable");
    let missing = dir.join("absent.binding.yaml");
    let (code, r) = check(&session_arch(), Some(missing.to_str().unwrap()));
    assert_eq!(code, Some(1));
    assert_eq!(r["valid"], false);
    assert!(
        r["error"].as_str().unwrap().contains("absent.binding.yaml"),
        "{r:#}"
    );
    assert_eq!(r["binding"], missing.to_str().unwrap());
    let not_map = write(&dir, "list.yaml", "- a\n");
    let (code, r) = check(&session_arch(), Some(&not_map));
    assert_eq!(code, Some(1));
    assert!(r["error"].as_str().unwrap().contains("mapping"), "{r:#}");
}

/// Copies of broken architectures into one directory, with the binding of the first two beside
/// each (`<name>.binding.yaml`) and none beside the third.
fn beside_set(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for (rule, with) in [
        ("session_without_channel", true),
        ("certificate_missing", true),
        ("binding_unknown_part", false),
    ] {
        let arch = dir.join(format!("{rule}.yaml"));
        std::fs::copy(fx(&format!("architectures/broken/{rule}.yaml")), &arch).unwrap();
        if with {
            std::fs::copy(
                fx(&format!("architectures/broken/{rule}.binding.yaml")),
                dir.join(format!("{rule}.binding.yaml")),
            )
            .unwrap();
        }
        out.push(arch);
    }
    out
}

#[test]
fn batch_reads_the_binding_beside_each_architecture_and_each_entry_is_its_single_run() {
    let dir = scratch("beside");
    let paths = beside_set(&dir);
    let p: Vec<&str> = paths.iter().map(|p| p.to_str().unwrap()).collect();
    let mut args = vec!["check", "--json", "--batch", "--binding-beside"];
    args.extend(&p);
    let out = run(&args);
    assert_eq!(out.status.code(), Some(1));
    let answer = parse(&out);
    let results = answer["results"].as_array().unwrap();
    assert_eq!(results.len(), 3);
    for (entry, path) in results.iter().zip(&paths) {
        let stem = path.file_stem().unwrap().to_str().unwrap();
        let beside = dir.join(format!("{stem}.binding.yaml"));
        let single = if beside.is_file() {
            check(path.to_str().unwrap(), Some(beside.to_str().unwrap())).1
        } else {
            check(path.to_str().unwrap(), None).1
        };
        assert_eq!(*entry, single, "{stem}");
    }
    assert_eq!(results[0]["valid"], false);
    assert_eq!(results[1]["valid"], false);
    assert_eq!(results[2]["valid"], true);
    assert_eq!(results[2]["not_run"], json!(NOT_RUN));
}

#[test]
fn batch_takes_no_single_binding_and_binding_beside_only_in_a_batch() {
    let arch = session_arch();
    let b = fx("architectures/broken/session_without_channel.binding.yaml");
    let out = run(&["check", "--json", "--binding", &b, "--batch", &arch]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("--binding-beside"),
        "the error names the batch form"
    );
    let out = run(&["check", "--json", "--binding-beside", &arch]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
}
