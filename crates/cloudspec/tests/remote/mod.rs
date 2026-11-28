//! `cloudspec check --repositories <dir>` (`docs/layers.md` § Contract documents and packs): a
//! contract `from` of the form `<repository>@<revision>:<path>` is read from the local clone
//! `<dir>/<repository>` at that revision with git, never fetched; a missing clone or revision is
//! refused by name; without the flag the form stays `contract_remote_unsupported`. For a local
//! or resolved contract whose ESS domain is in its repository, each command, event and view the
//! contract names must be declared by the domain, else `contract_operation_missing` names it with
//! the domain's path and the revision. Each test builds its own git repository under its scratch
//! directory from `fixtures/repositories/hosting/`; no test uses the network.

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::Value;

use super::{fixtures, fx, scratch};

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

/// git in `dir`, with no configuration of the host (no hooks, no signing, a fixed author and
/// date), so the repository is the same on every machine.
pub fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args([
            "-c",
            "core.hooksPath=/dev/null",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "tag.gpgsign=false",
            "-c",
            "init.defaultBranch=main",
        ])
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "fixture")
        .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
        .env("GIT_COMMITTER_NAME", "fixture")
        .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
        .env("GIT_AUTHOR_DATE", "2026-01-01T00:00:00Z")
        .env("GIT_COMMITTER_DATE", "2026-01-01T00:00:00Z")
        .stdin(Stdio::null())
        .output()
        .expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap() {
        let p = e.unwrap().path();
        let dest = to.join(p.file_name().unwrap());
        if p.is_dir() {
            copy_tree(&p, &dest);
        } else {
            std::fs::copy(&p, &dest).unwrap();
        }
    }
}

/// `<dir>/hosting`: a git repository of `fixtures/repositories/hosting/`, one commit tagged
/// `v1`, then a second tagged `v2` whose domain pool no longer declares `CancelJob`.
pub fn repositories(dir: &Path) -> PathBuf {
    let root = dir.join("repositories");
    let repo = root.join("hosting");
    copy_tree(&fixtures().join("repositories/hosting"), &repo);
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "hosting v1"]);
    git(&repo, &["tag", "v1"]);
    let pool = repo.join("spec/pool.yaml");
    let text = std::fs::read_to_string(&pool).unwrap();
    let cut = text.replace(
        "  - name: hosting.pool.CancelJob\n    input:\n      - {name: job_id, type: String}\n",
        "",
    );
    assert_ne!(text, cut);
    std::fs::write(&pool, cut).unwrap();
    git(
        &repo,
        &["commit", "-q", "-a", "-m", "hosting v2: no CancelJob"],
    );
    git(&repo, &["tag", "v2"]);
    root
}

/// An architecture in `dir` that names the contract `name` from `from`, provided by one part.
fn architecture(dir: &Path, name: &str, from: &str) -> String {
    let text = format!(
        "format: cloudspec-architecture/1\n\
         architecture: remote\n\
         summary: One service provides a contract hosted in another repository.\n\
         contracts:\n\
         - {{name: {name}, version: 1, from: \"{from}\"}}\n\
         parts:\n\
         \x20 ci:\n\
         \x20   block: scope\n\
         \x20 queue:\n\
         \x20   block: workloads\n\
         \x20   kind: service\n\
         \x20   in: ci\n\
         \x20   replicas: 1\n\
         \x20   image: registry.example/queue@sha256:4444444444444444444444444444444444444444444444444444444444444444\n\
         \x20   isolation: container\n\
         \x20   ports:\n\
         \x20   - {{name: jobs, tcp: 7000}}\n\
         \x20   provides:\n\
         \x20   - {{contract: {name}/1, port: jobs}}\n\
         links: []\n\
         border: []\n"
    );
    let path = dir.join("remote.yaml");
    std::fs::write(&path, text).unwrap();
    path.to_string_lossy().into_owned()
}

/// `check --json [--repositories <dir>] <arch>`: the exit code and the one report.
fn check(arch: &str, repositories: Option<&Path>) -> (Option<i32>, Value) {
    let mut args = vec!["check", "--json"];
    let r;
    if let Some(dir) = repositories {
        r = dir.to_string_lossy().into_owned();
        args.extend(["--repositories", r.as_str()]);
    }
    args.push(arch);
    let out = run(&args);
    let answer = parse(&out);
    (out.status.code(), answer[0].clone())
}

fn rules(r: &Value) -> Vec<String> {
    r["violations"]
        .as_array()
        .unwrap_or_else(|| panic!("{r:#}"))
        .iter()
        .map(|v| v["rule"].as_str().unwrap().to_owned())
        .collect()
}

fn messages(r: &Value) -> String {
    r["violations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["message"].as_str().unwrap())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn without_the_flag_a_remote_from_stays_unsupported() {
    let dir = scratch("unsupported");
    let arch = architecture(
        &dir,
        "job_queue",
        "hosting@v1:contracts/job_queue.contract.yaml",
    );
    let (code, r) = check(&arch, None);
    assert_eq!(code, Some(1));
    assert_eq!(rules(&r), ["contract_remote_unsupported"]);
}

#[test]
fn a_remote_contract_resolves_from_the_clone_at_its_revision() {
    let dir = scratch("resolves");
    let repos = repositories(&dir);
    let arch = architecture(
        &dir,
        "job_queue",
        "hosting@v1:contracts/job_queue.contract.yaml",
    );
    let (code, r) = check(&arch, Some(&repos));
    assert_eq!(code, Some(0), "{r:#}");
    assert_eq!(r["kpis"]["contract_remote_unsupported"], 0);
}

#[test]
fn an_operation_the_domain_lacks_at_the_revision_is_refused_with_its_path_and_revision() {
    let dir = scratch("at-revision");
    let repos = repositories(&dir);
    let arch = architecture(
        &dir,
        "job_queue",
        "hosting@v2:contracts/job_queue.contract.yaml",
    );
    let (code, r) = check(&arch, Some(&repos));
    assert_eq!(code, Some(1), "{r:#}");
    assert_eq!(rules(&r), ["contract_operation_missing"]);
    let m = messages(&r);
    for want in ["CancelJob", "hosting.pool", "spec/pool.yaml", "v2"] {
        assert!(m.contains(want), "{want}: {m}");
    }
    assert_eq!(r["violations"][0]["subject"], "job_queue");

    let arch = architecture(
        &dir,
        "job_board",
        "hosting@v1:contracts/job_board.contract.yaml",
    );
    let (code, r) = check(&arch, Some(&repos));
    assert_eq!(code, Some(1), "{r:#}");
    assert_eq!(rules(&r), ["contract_operation_missing"]);
    assert!(messages(&r).contains("PauseQueue"), "{r:#}");
}

#[test]
fn a_missing_clone_or_revision_is_refused_by_name() {
    let dir = scratch("missing");
    let repos = repositories(&dir);
    let arch = architecture(
        &dir,
        "job_queue",
        "elsewhere@v1:contracts/job_queue.contract.yaml",
    );
    let (code, r) = check(&arch, Some(&repos));
    assert_eq!(code, Some(1));
    assert_eq!(rules(&r), ["contract_clone_missing"]);
    assert!(messages(&r).contains("elsewhere"), "{r:#}");

    let arch = architecture(
        &dir,
        "job_queue",
        "hosting@v9:contracts/job_queue.contract.yaml",
    );
    let (code, r) = check(&arch, Some(&repos));
    assert_eq!(code, Some(1));
    assert_eq!(rules(&r), ["contract_revision_missing"]);
    assert!(messages(&r).contains("v9"), "{r:#}");

    // A path that is not in the tree at the revision is a contract document that cannot be read.
    let arch = architecture(
        &dir,
        "job_queue",
        "hosting@v1:contracts/absent.contract.yaml",
    );
    let (code, r) = check(&arch, Some(&repos));
    assert_eq!(code, Some(1));
    assert_eq!(rules(&r), ["contract_form"]);
}

#[test]
fn a_repository_name_that_leaves_the_directory_or_a_revision_like_a_flag_is_refused() {
    let dir = scratch("names");
    let repos = repositories(&dir);
    for from in [
        "../hosting@v1:contracts/job_queue.contract.yaml",
        "hosting@--all:contracts/job_queue.contract.yaml",
    ] {
        let arch = architecture(&dir, "job_queue", from);
        let (code, r) = check(&arch, Some(&repos));
        assert_eq!(code, Some(1), "{from}");
        assert_eq!(rules(&r), ["contract_form"], "{from}: {r:#}");
    }
}

#[test]
fn a_system_or_domain_the_repository_lacks_is_refused() {
    let dir = scratch("domain");
    let repos = repositories(&dir);
    let repo = repos.join("hosting");
    let contract = repo.join("contracts/job_queue.contract.yaml");
    let text = std::fs::read_to_string(&contract).unwrap();
    std::fs::write(&contract, text.replace("  domain: pool", "  domain: board")).unwrap();
    git(&repo, &["commit", "-q", "-a", "-m", "v3: another domain"]);
    git(&repo, &["tag", "v3"]);
    let arch = architecture(
        &dir,
        "job_queue",
        "hosting@v3:contracts/job_queue.contract.yaml",
    );
    let (code, r) = check(&arch, Some(&repos));
    assert_eq!(code, Some(1), "{r:#}");
    assert_eq!(rules(&r), ["contract_domain_missing"]);
    assert!(messages(&r).contains("hosting.board"), "{r:#}");
}

#[test]
fn a_local_contract_is_verified_against_the_domain_of_its_own_repository() {
    // The broken architecture names a contract of the system cloud (blocks/) that names a
    // command the domain cloud.edge does not declare.
    let (code, r) = check(
        &fx("architectures/broken/contract_operation_missing.yaml"),
        None,
    );
    assert_eq!(code, Some(1));
    assert_eq!(rules(&r), ["contract_operation_missing"]);
    assert!(messages(&r).contains("blocks/7-edge/edge.yaml"), "{r:#}");
    // hosted-contract.yaml names a contract of a system that is not in this repository: it is
    // not verified, and valid.
    let (code, _) = check(&fx("architectures/hosted-contract.yaml"), None);
    assert_eq!(code, Some(0));
}

#[test]
fn a_batch_reads_the_repositories_too() {
    let dir = scratch("batch");
    let repos = repositories(&dir);
    let arch = architecture(
        &dir,
        "job_queue",
        "hosting@v2:contracts/job_queue.contract.yaml",
    );
    let r = repos.to_string_lossy().into_owned();
    let out = run(&["check", "--json", "--repositories", &r, "--batch", &arch]);
    assert_eq!(out.status.code(), Some(1));
    let answer = parse(&out);
    let (_, single) = check(&arch, Some(&repos));
    assert_eq!(answer["results"][0], single);
}
