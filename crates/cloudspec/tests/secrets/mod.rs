//! Secrets (`story:secrets-refined`): the check holds every secret an architecture names to the
//! name rule of `cloud.secrets.SecretName` (`secret_name_form`), every key to the rule of
//! `cloud.secrets.SecretKey` (`secret_key_form`) and every `secret_files` path to the admitted
//! paths of `cloud.secrets.DeliveryTarget` (`secret_file_path_not_admitted`). The variants are
//! made from `architectures/workload-config.yaml`, `architectures/ess-system.yaml` and
//! `architectures/refs.yaml`.

use serde_json::Value;

use super::{cloudspec, fx, scratch};

const CONFIG: &str = "architectures/workload-config.yaml";
const ESS: &str = "architectures/ess-system.yaml";
const REFS: &str = "architectures/refs.yaml";
/// `cloudspec check --json` on one file: the exit code and the file's report.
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

/// Each violation of a check report as (rule, the object path its message starts with).
fn violations(r: &Value) -> Vec<(String, String)> {
    r["violations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| {
            let m = v["message"].as_str().unwrap();
            (
                v["rule"].as_str().unwrap().to_owned(),
                m.split(": ").next().unwrap().to_owned(),
            )
        })
        .collect()
}

/// A copy of a committed architecture with one text replaced, in the scratch directory of `name`.
fn variant(src: &str, name: &str, from: &str, to: &str) -> String {
    let text = std::fs::read_to_string(fx(src)).unwrap();
    assert!(text.contains(from), "{from}");
    let dir = scratch(name);
    let path = dir.join("arch.yaml");
    std::fs::write(&path, text.replacen(from, to, 1)).unwrap();
    // A contract document the architecture names by a relative `from` goes beside the copy.
    if text.contains("job_queue.contract.yaml") {
        std::fs::copy(
            fx("architectures/job_queue.contract.yaml"),
            dir.join("job_queue.contract.yaml"),
        )
        .unwrap();
    }
    path.to_string_lossy().into_owned()
}

/// One variant of a committed architecture: its name, the source, the text replaced and its
/// replacement, and the violations it must give as (rule, object path).
type Case<'a> = (&'a str, &'a str, &'a str, &'a str, &'a [(&'a str, &'a str)]);

/// Checks each variant and expects exactly its violations.
fn expect(cases: &[Case]) {
    for (name, src, from, to, want) in cases {
        let file = variant(src, name, from, to);
        let (code, r) = check(&file);
        let want: Vec<(String, String)> = want
            .iter()
            .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
            .collect();
        assert_eq!(violations(&r), want, "{name}: {r:#}");
        assert_eq!(code, Some(if want.is_empty() { 0 } else { 1 }), "{name}");
    }
}

const API_TOKEN: &str = "      API_TOKEN: {secret: api-token}";
const DATABASE: &str = "      DATABASE_URL: {secret: database, key: url}";
const TLS: &str = "    - {secret: tls, path: /etc/api/tls}";
const SIGNING: &str =
    "    - {secret: signing, key: private.pem, path: /etc/api/signing/private.pem}";
const POOL_DB: &str = "    secrets: [pool-db-password]";

#[test]
fn the_check_refuses_a_secret_name_that_is_no_dns_label() {
    let long = "a".repeat(64);
    let longest = "a".repeat(63);
    let env_long = format!("      API_TOKEN: {{secret: {long}}}");
    let env_longest = format!("      API_TOKEN: {{secret: {longest}}}");
    let env = "parts.api.environment.API_TOKEN";
    let file = "parts.api.secret_files[0].secret";
    let ess = "parts.pool.secrets[0]";
    expect(&[
        (
            "name-upper",
            CONFIG,
            API_TOKEN,
            "      API_TOKEN: {secret: API_TOKEN}",
            &[("secret_name_form", env)],
        ),
        (
            "name-dot",
            CONFIG,
            API_TOKEN,
            "      API_TOKEN: {secret: api.token}",
            &[("secret_name_form", env)],
        ),
        (
            "name-underscore",
            CONFIG,
            API_TOKEN,
            "      API_TOKEN: {secret: api_token}",
            &[("secret_name_form", env)],
        ),
        (
            "name-dash-first",
            CONFIG,
            API_TOKEN,
            "      API_TOKEN: {secret: -api}",
            &[("secret_name_form", env)],
        ),
        (
            "name-dash-last",
            CONFIG,
            API_TOKEN,
            "      API_TOKEN: {secret: api-}",
            &[("secret_name_form", env)],
        ),
        (
            "name-long",
            CONFIG,
            API_TOKEN,
            &env_long,
            &[("secret_name_form", env)],
        ),
        (
            "name-blank",
            CONFIG,
            API_TOKEN,
            "      API_TOKEN: {secret: api token}",
            &[("secret_name_form", env)],
        ),
        (
            "name-file",
            CONFIG,
            TLS,
            "    - {secret: Tls, path: /etc/api/tls}",
            &[("secret_name_form", file)],
        ),
        (
            "name-ess",
            ESS,
            POOL_DB,
            "    secrets: [pool_db_password]",
            &[("secret_name_form", ess)],
        ),
        (
            "name-secrets",
            REFS,
            "    - api-token",
            "    - Api-Token",
            &[("secret_name_form", "parts.api.secrets[0]")],
        ),
        ("name-longest", CONFIG, API_TOKEN, &env_longest, &[]),
        (
            "name-digits",
            CONFIG,
            API_TOKEN,
            "      API_TOKEN: {secret: 0api-1}",
            &[],
        ),
        (
            "name-one",
            CONFIG,
            API_TOKEN,
            "      API_TOKEN: {secret: a}",
            &[],
        ),
    ]);
}

#[test]
fn the_check_refuses_a_secret_key_that_is_no_file_name() {
    let long = "k".repeat(254);
    let env_long = format!("      DATABASE_URL: {{secret: database, key: {long}}}");
    let env = "parts.api.environment.DATABASE_URL";
    let file = "parts.api.secret_files[1].key";
    expect(&[
        (
            "key-dotdot",
            CONFIG,
            DATABASE,
            "      DATABASE_URL: {secret: database, key: ..}",
            &[("secret_key_form", env)],
        ),
        (
            "key-dot",
            CONFIG,
            DATABASE,
            "      DATABASE_URL: {secret: database, key: .}",
            &[("secret_key_form", env)],
        ),
        (
            "key-slash",
            CONFIG,
            SIGNING,
            "    - {secret: signing, key: ../private.pem, path: /etc/api/signing/private.pem}",
            &[("secret_key_form", file)],
        ),
        (
            "key-blank",
            CONFIG,
            DATABASE,
            "      DATABASE_URL: {secret: database, key: a url}",
            &[("secret_key_form", env)],
        ),
        (
            "key-long",
            CONFIG,
            DATABASE,
            &env_long,
            &[("secret_key_form", env)],
        ),
        (
            "key-upper",
            CONFIG,
            DATABASE,
            "      DATABASE_URL: {secret: database, key: DATABASE_URL}",
            &[],
        ),
        (
            "key-dotted",
            CONFIG,
            DATABASE,
            "      DATABASE_URL: {secret: database, key: tls.crt}",
            &[],
        ),
        // A variable from a secret without `key` takes the variable's name as the key.
        (
            "key-default",
            CONFIG,
            API_TOKEN,
            "      API_TOKEN: {secret: api-token}\n      _TOKEN2: {secret: api-token}",
            &[],
        ),
    ]);
}

#[test]
fn the_check_refuses_a_secret_file_path_outside_the_admitted_paths() {
    let path = "parts.api.secret_files[0].path";
    let deep = format!("    - {{secret: tls, path: /{}}}", "a/".repeat(2048));
    let mut cases: Vec<(String, String)> = [
        "/proc/api/tls",
        "/proc",
        "/sys/api",
        "/dev/shm/tls",
        "/run/credentials/api.service/tls",
        "/",
        "/etc/../root/tls",
        "/etc/./api/tls",
        "/etc//api/tls",
        "/etc/api/tls/",
        "/etc/api/..",
        "/etc/api tls",
        "/etc/${home}/tls",
        "/etc/api:tls",
    ]
    .iter()
    .map(|p| {
        (
            format!("path {p}"),
            format!("    - {{secret: tls, path: '{p}'}}"),
        )
    })
    .collect();
    cases.push(("path deep".into(), deep));
    for (name, to) in &cases {
        expect(&[(
            name,
            CONFIG,
            TLS,
            to,
            &[("secret_file_path_not_admitted", path)],
        )]);
    }
    expect(&[
        (
            "path-relative",
            CONFIG,
            TLS,
            "    - {secret: tls, path: etc/api/tls}",
            &[("secret_file_relative", path)],
        ),
        (
            "path-proc-like",
            CONFIG,
            TLS,
            "    - {secret: tls, path: /process/tls}",
            &[],
        ),
        (
            "path-devices",
            CONFIG,
            TLS,
            "    - {secret: tls, path: /devices/tls}",
            &[],
        ),
        (
            "path-run-secrets",
            CONFIG,
            TLS,
            "    - {secret: tls, path: /run/secrets/tls}",
            &[],
        ),
        (
            "path-dotfile",
            CONFIG,
            TLS,
            "    - {secret: tls, path: /etc/api/.tls}",
            &[],
        ),
    ]);
}

#[test]
fn the_broken_architectures_of_the_secret_rules_name_one_example_each() {
    for (rule, words) in [
        ("secret_name_form", "DNS label"),
        ("secret_key_form", "file name"),
        ("secret_file_path_not_admitted", "admitted"),
    ] {
        let (code, r) = check(&fx(&format!("architectures/broken/{rule}.yaml")));
        assert_eq!(code, Some(1), "{rule}");
        let v = r["violations"].as_array().unwrap();
        assert_eq!(v.len(), 1, "{rule}: {r:#}");
        assert_eq!(v[0]["rule"], rule);
        let m = v[0]["message"].as_str().unwrap();
        assert!(m.contains(words), "{rule}: {m}");
    }
}
