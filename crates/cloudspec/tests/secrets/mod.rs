//! Secrets (`story:secrets-refined`, `docs/secrets.md`): the check holds every secret an
//! architecture names to the name rule of `cloud.secrets.SecretName` (`secret_name_form`), every
//! key to the rule of `cloud.secrets.SecretKey` (`secret_key_form`) and every `secret_files`
//! path to the admitted paths of `cloud.secrets.DeliveryTarget`
//! (`secret_file_path_not_admitted`); `generate systemd` delivers a secret as a systemd
//! credential loaded from the host's credential store, never writing a value into a unit, and
//! serves the port `secret-store`. The architectures are `architectures/workload-config.yaml`
//! (the variants of the check) and `architectures/host-secrets.yaml` (golden
//! `fixtures/systemd/host-secrets/build-node/`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{
    beside, cloudspec, coverage, entry, fixtures, fx, scratch, status_rule, with_coverage,
};

const CONFIG: &str = "architectures/workload-config.yaml";
const ESS: &str = "architectures/ess-system.yaml";
const HOST: &str = "architectures/host-secrets.yaml";
const REFS: &str = "architectures/refs.yaml";
const S: &str = "generate systemd";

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
const POOL_DB: &str = "    secrets: [pool-db-password, pool-trusted-caller]";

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
            "    secrets: [pool_db_password, pool-trusted-caller]",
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

/// Every file under a directory, by its path below it, with its bytes.
fn tree(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(root, &p, out);
            } else {
                let rel = p.strip_prefix(root).unwrap().to_string_lossy().into_owned();
                out.insert(rel, std::fs::read(&p).unwrap());
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(dir, dir, &mut out);
    out
}

/// `generate systemd --scope build-node` on the host architecture: the exit code and the output.
fn systemd(name: &str) -> (Option<i32>, PathBuf) {
    let out = scratch(name).join("out");
    let run = cloudspec(&[
        "generate",
        "systemd",
        "--from",
        &fx(HOST),
        "--scope",
        "build-node",
        "--out",
        out.to_str().unwrap(),
    ]);
    (run.status.code(), out)
}

#[test]
fn systemd_serves_the_secret_store_port() {
    let f: Value = serde_json::from_slice(
        &std::fs::read(fixtures().join("../crates/cloudspec/format/format.json")).unwrap(),
    )
    .unwrap();
    let serves: Vec<&str> = f["targets"]["systemd"]["serves"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s.as_str().unwrap())
        .collect();
    assert!(serves.contains(&"secret-store"), "{serves:?}");
}

#[test]
fn systemd_delivers_a_secret_as_a_credential_and_writes_no_value() {
    let (code, out) = systemd("secrets-systemd");
    let cov = coverage(&beside(&out));
    assert_eq!(code, Some(0), "{cov:#}");
    let poold = std::fs::read_to_string(out.join("system/poold.service")).unwrap();
    for line in [
        "LoadCredential=pool-token_token:%t/credstore/pool-token/token",
        "BindReadOnlyPaths=%d/pool-token_token:/etc/poold/token",
        "LoadCredential=pool-db-password:%t/credstore/pool-db-password",
    ] {
        assert!(poold.contains(&format!("\n{line}\n")), "{line} in {poold}");
    }
    let agentd = std::fs::read_to_string(out.join("user/agentd.service")).unwrap();
    for line in [
        "LoadCredential=model-api-key_token:%t/credstore/model-api-key/token",
        "BindReadOnlyPaths=%d/model-api-key_token:/run/secrets/model-token",
    ] {
        assert!(
            agentd.contains(&format!("\n{line}\n")),
            "{line} in {agentd}"
        );
    }
    // A secret is named only where it is loaded and bound; no line of a unit holds a value.
    for unit in [&poold, &agentd] {
        assert!(!unit.contains("SetCredential"), "{unit}");
        for l in unit.lines() {
            if ["pool-token", "pool-db-password", "model-api-key"]
                .iter()
                .any(|s| l.contains(s))
            {
                assert!(
                    l.starts_with("LoadCredential=") || l.starts_with("BindReadOnlyPaths="),
                    "{l} in {unit}"
                );
            }
        }
    }
    for (object, to, words) in [
        (
            "parts.poold.secret_files[0]",
            "LoadCredential=pool-token_token:%t/credstore/pool-token/token, BindReadOnlyPaths=%d/pool-token_token:/etc/poold/token",
            &["secret-store", "/run/credstore/pool-token/token", "before the start", "/etc/poold/token"][..],
        ),
        (
            "parts.agentd.secret_files[0]",
            "LoadCredential=model-api-key_token:%t/credstore/model-api-key/token, BindReadOnlyPaths=%d/model-api-key_token:/run/secrets/model-token",
            &["secret-store", "$XDG_RUNTIME_DIR/credstore/model-api-key/token", "before the start", "user namespaces"][..],
        ),
    ] {
        let e = entry(&cov, S, object);
        assert_eq!(status_rule(e), (Some("mapped"), None), "{object}: {e:#}");
        assert_eq!(e["to"], to, "{object}");
        let n = e["note"].as_str().unwrap();
        for w in words {
            assert!(n.contains(w), "{object}: {w} in {n}");
        }
    }
    let e = entry(&cov, S, "parts.poold.secrets.pool-db-password");
    assert_eq!(status_rule(e), (Some("mapped_with_loss"), None), "{e:#}");
    let n = e["note"].as_str().unwrap();
    assert!(
        n.contains("$CREDENTIALS_DIRECTORY/pool-db-password_<key>")
            && n.contains("not as environment variables"),
        "{n}"
    );
    let all = serde_json::to_string(&cov).unwrap();
    assert!(!all.contains("port_not_served"), "{all}");
}

#[test]
fn systemd_still_refuses_a_variable_from_a_secret_and_a_whole_secret_as_a_directory() {
    let src = std::fs::read_to_string(fx(HOST)).unwrap();
    let text = src
        .replacen(
            "    - {secret: pool-token, key: token, path: /etc/poold/token}",
            "    - {secret: pool-token, key: token, path: /etc/poold/token}\n    - {secret: tls, path: /etc/poold/tls}",
            1,
        )
        .replacen(
            "      POOLD_LOG: info",
            "      POOLD_LOG: info\n      POOLD_TOKEN: {secret: pool-token}",
            1,
        );
    assert_ne!(text, src);
    let dir = scratch("secrets-systemd-refused");
    let arch = dir.join("arch.yaml");
    std::fs::write(&arch, text).unwrap();
    let out = dir.join("out");
    let run = cloudspec(&[
        "generate",
        "systemd",
        "--from",
        arch.to_str().unwrap(),
        "--scope",
        "build-node",
        "--out",
        out.to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(1));
    let cov = coverage(&beside(&out));
    for (object, rule, words) in [
        (
            "parts.poold.environment.POOLD_TOKEN",
            "environment_secret_no_systemd_form",
            &["$CREDENTIALS_DIRECTORY", "Environment="][..],
        ),
        (
            "parts.poold.secret_files[1]",
            "secret_file_no_systemd_form",
            &["every key", "tls_<key>"][..],
        ),
    ] {
        let e = entry(&cov, S, object);
        assert_eq!(status_rule(e), (Some("refused"), Some(rule)), "{object}");
        let n = e["note"].as_str().unwrap();
        for w in words {
            assert!(n.contains(w), "{object}: {w} in {n}");
        }
    }
    let unit = std::fs::read_to_string(out.join("system/poold.service")).unwrap();
    assert!(!unit.contains("POOLD_TOKEN"), "{unit}");
    assert!(!unit.contains("credstore/tls"), "{unit}");
}

#[test]
fn the_host_secrets_architecture_gives_its_golden_units_twice_alike() {
    let mut runs = Vec::new();
    for i in 0..2 {
        let (code, out) = systemd(&format!("secrets-golden-{i}"));
        assert_eq!(code, Some(0));
        runs.push(with_coverage(&out, tree(&out)));
    }
    assert_eq!(runs[0], runs[1], "two runs give the same bytes");
    let golden = fixtures().join("systemd/host-secrets/build-node");
    assert_eq!(
        runs[0],
        with_coverage(&golden, tree(&golden)),
        "the golden units"
    );
}
