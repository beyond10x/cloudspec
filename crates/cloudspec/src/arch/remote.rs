//! A contract hosted in a repository (`docs/layers.md` § Contract documents and packs): the
//! resolution of a `from` of the form `<repository>@<revision>:<path>` against a local clone
//! `<dir>/<repository>` (`cloudspec check --repositories <dir>`), and the verification of a
//! contract's operations by reference against the ESS domain of its repository.
//!
//! Everything is read with git from the clone at the revision (`git rev-parse`, `git cat-file`,
//! `git ls-tree`), or, for a contract given by a relative `from`, from the working tree of the git
//! repository holding the document (`git ls-files`). git never fetches here: lazy fetching is off
//! and every transport protocol is refused. No `ess` runs: the domain is read the way the ESS
//! documents are written, the specification's `ess-inputs.yaml`, its `specification` files, the
//! one with `system: <system>` and the one with `domain: <system>.<domain>`, and the names of its
//! `commands`, `events` and `views`.
//!
//! - `contract_clone_missing`: `<dir>/<repository>` is no git repository of its own;
//! - `contract_revision_missing`: the clone has no commit by that revision;
//! - `contract_domain_missing`: no ESS specification of the repository at the revision declares
//!   the system, or several do, or the specification has no file of the domain; for a relative
//!   `from` only once the system is found there, since a document copied from another repository
//!   names a system that is not in this one;
//! - `contract_operation_missing`: a command, event or view the contract names that the domain
//!   does not declare, named with the domain's file and the revision.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;

use serde_norway::Value;

use crate::yaml::{seq, str_at};

/// Where a contract document was read from.
pub enum Tree {
    /// A clone at a commit: the repository's name, the revision as written and the commit.
    Clone {
        dir: PathBuf,
        name: String,
        revision: String,
        commit: String,
    },
    /// The working tree of the git repository holding a document given by a relative `from`.
    Work { root: PathBuf },
}

impl Tree {
    /// The revision as a message names it.
    fn label(&self) -> String {
        match self {
            Tree::Clone {
                name,
                revision,
                commit,
                ..
            } => format!("{name}@{revision} (commit {commit})"),
            Tree::Work { .. } => "the working tree of its repository".into(),
        }
    }

    /// A key of the tree for the cache of reads.
    fn key(&self) -> String {
        match self {
            Tree::Clone { dir, commit, .. } => format!("{}@{commit}", dir.display()),
            Tree::Work { root } => root.display().to_string(),
        }
    }
}

/// A refusal: the rule and the reason, without the field's path.
pub type Refusal = (&'static str, String);

/// git in `dir`: no fetch, no transport, no fsmonitor, no prompt. The output when it succeeds.
fn git(dir: &Path, args: &[&str]) -> Option<Vec<u8>> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "protocol.allow=never", "-c", "core.fsmonitor=false"])
        .args(args)
        .env("GIT_NO_LAZY_FETCH", "1")
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    out.status.success().then_some(out.stdout)
}

fn line(bytes: Vec<u8>) -> String {
    String::from_utf8_lossy(&bytes).trim().to_owned()
}

/// A name of one path segment that cannot be read as an option: the repository of a `from`.
fn segment(x: &str) -> bool {
    !x.is_empty() && x != "." && x != ".." && !x.starts_with('-') && !x.contains(['/', '\\'])
}

/// The contract document at `from` (`<repository>@<revision>:<path>`) in the clone under
/// `repositories`, with the tree it was read from.
pub fn resolve(repositories: &Path, from: &str) -> Result<(String, Tree), Refusal> {
    let (repo, rest) = from.split_once('@').unwrap_or((from, ""));
    let (revision, path) = rest.split_once(':').unwrap_or((rest, ""));
    if !segment(repo) {
        return Err((
            "contract_form",
            format!(
                "{from}: the repository {repo} is no name of one directory under the repositories"
            ),
        ));
    }
    if revision.starts_with('-') || revision.chars().any(char::is_whitespace) {
        return Err((
            "contract_form",
            format!("{from}: {revision} is no revision"),
        ));
    }
    if path.starts_with('/') {
        return Err((
            "contract_form",
            format!("{from}: {path} is absolute; a path relative to the repository"),
        ));
    }
    let dir = repositories.join(repo);
    let own = dir.is_dir()
        && git(&dir, &["rev-parse", "--absolute-git-dir"])
            .map(line)
            .and_then(|g| std::fs::canonicalize(g).ok())
            .zip(std::fs::canonicalize(&dir).ok())
            .is_some_and(|(g, d)| g == d || g == d.join(".git"));
    if !own {
        return Err((
            "contract_clone_missing",
            format!(
                "{from}: no clone of {repo} at {}; a remote contract is read from a local clone <repositories>/<repository>, never fetched",
                dir.display()
            ),
        ));
    }
    let commit = git(
        &dir,
        &[
            "rev-parse",
            "--verify",
            "--quiet",
            "--end-of-options",
            &format!("{revision}^{{commit}}"),
        ],
    )
    .map(line)
    .filter(|c| !c.is_empty());
    let Some(commit) = commit else {
        return Err((
            "contract_revision_missing",
            format!(
                "{from}: the clone of {repo} at {} has no commit {revision}",
                dir.display()
            ),
        ));
    };
    let tree = Tree::Clone {
        dir,
        name: repo.into(),
        revision: revision.into(),
        commit,
    };
    match read(&tree, path) {
        Some(text) => Ok((text, tree)),
        None => Err((
            "contract_form",
            format!("{from}: {path} cannot be read in {}", tree.label()),
        )),
    }
}

/// The working tree of the git repository holding the document at `file`, when there is one.
pub fn work_tree(file: &Path) -> Option<Tree> {
    let dir = file.parent().filter(|p| !p.as_os_str().is_empty())?;
    work_tree_of(dir)
}

/// The working tree of the git repository holding the directory `dir`, when there is one.
fn work_tree_of(dir: &Path) -> Option<Tree> {
    let root = git(dir, &["rev-parse", "--show-toplevel"]).map(line)?;
    Some(Tree::Work {
        root: PathBuf::from(root),
    })
}

/// The views, each with its fields, and the events of the domain of an ESS package.
pub struct Domain {
    /// The domain and the file it was read from, as a message names them.
    pub label: String,
    pub views: BTreeMap<String, Vec<String>>,
    pub events: Vec<String>,
}

/// The domain an ESS package names (`path`, and `domain` or `system`), read from the working tree
/// of the git repository holding the directory `base`: the specification `<path>/ess-inputs.yaml`,
/// its system file and the file of `<system>.<domain>`, or with `system` every domain file of
/// that system. Names are kept without the qualifier `<system>.<domain>.`; of a whole system also
/// as `<domain>.<name>`. None when there is no such tree, specification, system or domain: the
/// package names a repository the check does not read, and nothing is judged.
pub fn ess_domain(
    base: &Path,
    path: &str,
    domain: Option<&str>,
    system: Option<&str>,
) -> Option<Domain> {
    let inside = !path.starts_with('/') && !path.split('/').any(|s| s == "..");
    if !inside {
        return None;
    }
    let tree = work_tree_of(base)?;
    let dir = path.trim_matches('/');
    let dir = if dir == "." { "" } else { dir };
    let inputs = join(dir, "ess-inputs.yaml");
    let doc = read(&tree, &inputs).as_deref().and_then(yaml)?;
    let files: Vec<(String, Value)> = seq(doc.get("specification"))
        .iter()
        .filter_map(Value::as_str)
        .filter_map(|f| {
            let name = join(dir, f);
            let v = read(&tree, &name).as_deref().and_then(yaml)?;
            Some((name, v))
        })
        .collect();
    let name = files.iter().find_map(|(_, v)| str_at(v, &["system"]))?;
    if system.is_some_and(|s| s != name) {
        return None;
    }
    let wanted = domain.map(|d| format!("{name}.{d}"));
    let mut out = Domain {
        label: String::new(),
        views: BTreeMap::new(),
        events: Vec::new(),
    };
    let mut read_from = Vec::new();
    for (file, v) in &files {
        let Some(q) = str_at(v, &["domain"]) else {
            continue;
        };
        if wanted.as_deref().is_some_and(|w| w != q) || !q.starts_with(&format!("{name}.")) {
            continue;
        }
        let short = &q[name.len() + 1..];
        let keys = |n: &str| {
            let mut k = vec![n.to_owned()];
            if wanted.is_none() {
                k.push(format!("{short}.{n}"));
            }
            k
        };
        for n in declared(v, q, "events") {
            out.events.extend(keys(&n));
        }
        let prefix = format!("{q}.");
        for x in seq(v.get("views")) {
            let Some(n) = str_at(x, &["name"]) else {
                continue;
            };
            let n = n.strip_prefix(&prefix).unwrap_or(n);
            let fields: Vec<String> = seq(x.get("fields"))
                .iter()
                .filter_map(|f| str_at(f, &["name"]).map(str::to_owned))
                .collect();
            for k in keys(n) {
                out.views.insert(k, fields.clone());
            }
        }
        read_from.push(format!("{q} ({file})"));
    }
    if read_from.is_empty() {
        return None;
    }
    out.label = format!("the domain {}", read_from.join(", "));
    Some(out)
}

/// Reads and listings of trees, so a batch reads each once.
fn cache() -> &'static Mutex<BTreeMap<String, Option<String>>> {
    static C: std::sync::OnceLock<Mutex<BTreeMap<String, Option<String>>>> =
        std::sync::OnceLock::new();
    C.get_or_init(|| Mutex::new(BTreeMap::new()))
}

fn cached(key: String, f: impl FnOnce() -> Option<String>) -> Option<String> {
    if let Some(v) = cache().lock().ok().and_then(|c| c.get(&key).cloned()) {
        return v;
    }
    let v = f();
    if let Ok(mut c) = cache().lock() {
        c.insert(key, v.clone());
    }
    v
}

/// The text of the file at `path` (relative to the repository) in the tree.
fn read(tree: &Tree, path: &str) -> Option<String> {
    cached(format!("{}\0{path}", tree.key()), || match tree {
        Tree::Clone { dir, commit, .. } => {
            git(dir, &["cat-file", "blob", &format!("{commit}:{path}")])
                .map(|b| String::from_utf8_lossy(&b).into_owned())
        }
        Tree::Work { root } => std::fs::read_to_string(root.join(path)).ok(),
    })
}

/// The paths of every `ess-inputs.yaml` of the tree, sorted.
fn specifications(tree: &Tree) -> Vec<String> {
    let listed = cached(format!("{}\0(list)", tree.key()), || {
        let bytes = match tree {
            Tree::Clone { dir, commit, .. } => {
                git(dir, &["ls-tree", "-r", "-z", "--name-only", commit])
            }
            Tree::Work { root } => git(
                root,
                &[
                    "ls-files",
                    "-z",
                    "--cached",
                    "--others",
                    "--exclude-standard",
                ],
            ),
        }?;
        Some(String::from_utf8_lossy(&bytes).into_owned())
    })
    .unwrap_or_default();
    let mut out: Vec<String> = listed
        .split('\0')
        .filter(|p| *p == "ess-inputs.yaml" || p.ends_with("/ess-inputs.yaml"))
        .map(str::to_owned)
        .collect();
    out.sort();
    out.dedup();
    out
}

fn yaml(text: &str) -> Option<Value> {
    serde_norway::from_str(text).ok()
}

/// `a/b` from the directory `a` (or none) and the path `b`.
fn join(dir: &str, path: &str) -> String {
    let path = path.strip_prefix("./").unwrap_or(path);
    if dir.is_empty() {
        path.to_owned()
    } else {
        format!("{dir}/{path}")
    }
}

/// One specification of the tree: its `ess-inputs.yaml` and its files with what they say.
struct Specification {
    inputs: String,
    files: Vec<(String, Value)>,
}

/// The specifications of the tree whose system file says `system: <system>`.
fn systems(tree: &Tree, system: &str) -> Vec<Specification> {
    let mut out = Vec::new();
    for inputs in specifications(tree) {
        let Some(doc) = read(tree, &inputs).as_deref().and_then(yaml) else {
            continue;
        };
        let dir = inputs
            .strip_suffix("ess-inputs.yaml")
            .unwrap_or("")
            .trim_end_matches('/')
            .to_owned();
        let names: Vec<String> = seq(doc.get("specification"))
            .iter()
            .filter_map(Value::as_str)
            .map(|f| join(&dir, f))
            .collect();
        // The system file first: a specification of another system is left after one read.
        let mut files = Vec::new();
        let mut ours = false;
        for name in &names {
            let Some(v) = read(tree, name).as_deref().and_then(yaml) else {
                continue;
            };
            if let Some(s) = str_at(&v, &["system"]) {
                if s != system {
                    break;
                }
                ours = true;
            }
            files.push((name.clone(), v));
        }
        if ours {
            out.push(Specification { inputs, files });
        }
    }
    out
}

/// The names a domain declares under `kind` (`commands`, `events`, `views`), without the
/// qualifier `<system>.<domain>.`.
fn declared(domain: &Value, qualified: &str, kind: &str) -> Vec<String> {
    let prefix = format!("{qualified}.");
    seq(domain.get(kind))
        .iter()
        .filter_map(|x| str_at(x, &["name"]))
        .map(|n| n.strip_prefix(&prefix).unwrap_or(n).to_owned())
        .collect()
}

const KINDS: [(&str, &str); 3] = [
    ("commands", "command"),
    ("events", "event"),
    ("views", "view"),
];

/// The operations of a contract document by reference against the domain in `tree`: each
/// refusal, by rule and reason.
pub fn verify(doc: &Value, tree: &Tree) -> Vec<Refusal> {
    let ops = doc.get("operations");
    let (Some(system), Some(domain)) = (
        ops.and_then(|o| str_at(o, &["system"])),
        ops.and_then(|o| str_at(o, &["domain"])),
    ) else {
        return Vec::new();
    };
    let ops = ops.unwrap_or(&Value::Null);
    let label = tree.label();
    let found = systems(tree, system);
    let clone = matches!(tree, Tree::Clone { .. });
    let spec = match found.as_slice() {
        [] if clone => {
            return vec![(
                "contract_domain_missing",
                format!("operations.system: no ESS specification (ess-inputs.yaml) of {label} declares the system {system}"),
            )];
        }
        [] => return Vec::new(),
        [one] => one,
        many => {
            let paths: Vec<&str> = many.iter().map(|s| s.inputs.as_str()).collect();
            return vec![(
                "contract_domain_missing",
                format!(
                    "operations.system: several ESS specifications of {label} declare the system {system} ({}); the domain is not known",
                    paths.join(", ")
                ),
            )];
        }
    };
    let qualified = format!("{system}.{domain}");
    let Some((file, d)) = spec
        .files
        .iter()
        .find(|(_, v)| str_at(v, &["domain"]) == Some(qualified.as_str()))
    else {
        return vec![(
            "contract_domain_missing",
            format!(
                "operations.domain: no file of the specification {} at {label} declares the domain {qualified}",
                spec.inputs
            ),
        )];
    };
    let mut out = Vec::new();
    for (kind, one) in KINDS {
        let have = declared(d, &qualified, kind);
        for (i, name) in seq(ops.get(kind))
            .iter()
            .filter_map(Value::as_str)
            .enumerate()
        {
            if !have.iter().any(|h| h == name) {
                out.push((
                    "contract_operation_missing",
                    format!("operations.{kind}[{i}]: {name} is no {one} of the domain {qualified} ({file} at {label})"),
                ));
            }
        }
    }
    out
}
