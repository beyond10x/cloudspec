//! The check of a manifest set against a declared architecture (requirement R68 of
//! `story:generate-out-kubernetes`). It refuses:
//!
//! - `secret_undeclared`: a reference to a secret the architecture does not declare for the part
//!   (`secretKeyRef`, `secretRef`, a `secret` volume or projection, `imagePullSecrets`, a `Secret`
//!   object, a kustomize `secretGenerator` entry);
//! - `secret_value`: a `Secret` with `data` or `stringData`, a `secretGenerator` with `literals`,
//!   `files` or `envs`;
//! - `egress_undeclared`: a destination in the egress annotation the part does not declare, or an
//!   egress rule of a NetworkPolicy that allows a destination the part does not declare: a rule
//!   with no `to` (every destination), an `ipBlock` that is no addressed destination of the part,
//!   pods of a unit it has no link to or of a namespace and labels it does not declare, or the
//!   cluster resolver for a part with no egress;
//! - `egress_unknown_key`: a key in the egress annotation namespace other than `destinations`.
//!
//! A refusal names the manifest, the document, the object path and the rule, never the value.
//! The part of an object is its `cloudspec/part` annotation; an object without one is held to the
//! union of every part's declarations.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_norway::Value;

use crate::generate::network::{self, Allowed};
use crate::generate::{EGRESS_KEY, EGRESS_PREFIX};
use crate::yaml::{at, dest, entries, seq, str_at, text};

#[derive(Serialize)]
pub struct Violation {
    pub manifest: String,
    pub document: usize,
    pub path: String,
    pub rule: &'static str,
    pub message: &'static str,
}

#[derive(Serialize)]
pub struct Report {
    pub format: &'static str,
    pub valid: bool,
    pub violations: Vec<Violation>,
}

const MSG_SECRET_REF: &str =
    "references a secret the declared architecture does not name for this part";
const MSG_SECRET_VALUE: &str = "carries a secret value; a manifest set holds secret names only";
const MSG_EGRESS: &str =
    "names an egress destination the declared architecture does not name for this part";
const MSG_EGRESS_RULE: &str =
    "a NetworkPolicy egress rule allows a destination the declared architecture does not name for this part";
const MSG_EGRESS_KEY: &str =
    "a key in the egress annotation namespace that is not known (known: destinations)";

struct Declared {
    secrets: BTreeSet<String>,
    egress: BTreeSet<String>,
}

fn declared(arch: &Value, part: Option<&str>) -> Declared {
    let mut d = Declared {
        secrets: BTreeSet::new(),
        egress: BTreeSet::new(),
    };
    for (pn, p) in entries(arch.get("parts")) {
        if part.is_some_and(|x| x != pn) {
            continue;
        }
        d.secrets
            .extend(seq(p.get("secrets")).iter().filter_map(text));
        d.egress
            .extend(seq(p.get("egress")).iter().filter_map(dest));
    }
    d
}

pub fn check_dir(dir: &Path, arch: &Value) -> Result<Report, String> {
    let mut files = Vec::new();
    collect(dir, &mut files)?;
    files.sort();
    let mut out = Vec::new();
    for f in files {
        let rel = f
            .strip_prefix(dir)
            .unwrap_or(&f)
            .to_string_lossy()
            .into_owned();
        let body = std::fs::read_to_string(&f).map_err(|e| format!("{rel}: {e}"))?;
        let kustomization = matches!(
            f.file_name().and_then(|n| n.to_str()),
            Some("kustomization.yaml" | "kustomization.yml")
        );
        for (i, de) in serde_norway::Deserializer::from_str(&body).enumerate() {
            let doc = Value::deserialize(de).map_err(|e| format!("{rel}: {e}"))?;
            if doc.is_null() {
                continue;
            }
            let part = str_at(&doc, &["metadata", "annotations", "cloudspec/part"]);
            let mut c = Ctx {
                manifest: &rel,
                doc: i,
                d: declared(arch, part),
                net: network::allowed(arch, part),
                out: &mut out,
            };
            c.document(&doc, kustomization);
        }
    }
    Ok(Report {
        format: "cloudspec-check/1",
        valid: out.is_empty(),
        violations: out,
    })
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let rd = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for e in rd {
        let p = e.map_err(|e| e.to_string())?.path();
        if p.is_dir() {
            collect(&p, out)?;
        } else if matches!(p.extension().and_then(|x| x.to_str()), Some("yaml" | "yml")) {
            out.push(p);
        }
    }
    Ok(())
}

/// A path segment: `.key`, or `["key"]` when the key holds a dot or a slash.
fn join(path: &str, key: &str) -> String {
    if key.contains(['.', '/']) {
        format!("{path}[\"{key}\"]")
    } else if path.is_empty() {
        key.to_owned()
    } else {
        format!("{path}.{key}")
    }
}

struct Ctx<'a> {
    manifest: &'a str,
    doc: usize,
    d: Declared,
    net: Allowed,
    out: &'a mut Vec<Violation>,
}

impl Ctx<'_> {
    fn refuse(&mut self, path: String, rule: &'static str, message: &'static str) {
        self.out.push(Violation {
            manifest: self.manifest.into(),
            document: self.doc,
            path,
            rule,
            message,
        });
    }

    fn name_ref(&mut self, v: &Value, key: &str, path: &str) {
        if let Some(name) = at(v, &[key]).and_then(text) {
            if !self.d.secrets.contains(&name) {
                self.refuse(join(path, key), "secret_undeclared", MSG_SECRET_REF);
            }
        }
    }

    fn document(&mut self, doc: &Value, kustomization: bool) {
        let kind = str_at(doc, &["kind"]);
        if kind == Some("Secret") {
            if let Some(m) = doc.get("metadata") {
                self.name_ref(m, "name", "metadata");
            }
            for field in ["data", "stringData"] {
                for (k, _) in entries(doc.get(field)) {
                    self.refuse(join(field, k), "secret_value", MSG_SECRET_VALUE);
                }
            }
        }
        if kustomization || kind == Some("Kustomization") {
            for (i, g) in seq(doc.get("secretGenerator")).iter().enumerate() {
                let gp = format!("secretGenerator[{i}]");
                self.name_ref(g, "name", &gp);
                for field in ["literals", "files", "envs"] {
                    for (j, _) in seq(g.get(field)).iter().enumerate() {
                        self.refuse(
                            format!("{gp}.{field}[{j}]"),
                            "secret_value",
                            MSG_SECRET_VALUE,
                        );
                    }
                }
            }
        }
        if kind == Some("NetworkPolicy") {
            self.network_policy(doc);
        }
        self.walk(doc, "", None);
    }

    fn walk(&mut self, v: &Value, path: &str, parent: Option<&str>) {
        match v {
            Value::Mapping(m) => {
                for (k, val) in m {
                    let Some(k) = k.as_str() else { continue };
                    let p = join(path, k);
                    match k {
                        "secretKeyRef" | "secretRef" => self.name_ref(val, "name", &p),
                        "secret" if val.is_mapping() => {
                            let key = if val.get("secretName").is_some() {
                                "secretName"
                            } else {
                                "name"
                            };
                            self.name_ref(val, key, &p);
                        }
                        "imagePullSecrets" => {
                            for (i, x) in seq(Some(val)).iter().enumerate() {
                                self.name_ref(x, "name", &format!("{p}[{i}]"));
                            }
                        }
                        "annotations" if parent == Some("metadata") => self.egress(val, &p),
                        _ => {}
                    }
                    self.walk(val, &p, Some(k));
                }
            }
            Value::Sequence(xs) => {
                for (i, x) in xs.iter().enumerate() {
                    self.walk(x, &format!("{path}[{i}]"), parent);
                }
            }
            _ => {}
        }
    }

    fn network_policy(&mut self, doc: &Value) {
        let ns = str_at(doc, &["metadata", "namespace"]).unwrap_or("");
        for (i, r) in seq(at(doc, &["spec", "egress"])).iter().enumerate() {
            let rp = format!("spec.egress[{i}]");
            let to = seq(r.get("to"));
            if to.is_empty() {
                self.refuse(rp, "egress_undeclared", MSG_EGRESS_RULE);
                continue;
            }
            for (j, peer) in to.iter().enumerate() {
                if !network::peer_declared(&self.net, peer, ns) {
                    self.refuse(
                        format!("{rp}.to[{j}]"),
                        "egress_undeclared",
                        MSG_EGRESS_RULE,
                    );
                }
            }
        }
    }

    fn egress(&mut self, annotations: &Value, path: &str) {
        for (k, v) in entries(Some(annotations)) {
            if !k.starts_with(EGRESS_PREFIX) {
                continue;
            }
            let p = join(path, k);
            if k != EGRESS_KEY {
                self.refuse(p, "egress_unknown_key", MSG_EGRESS_KEY);
                continue;
            }
            let all = text(v).unwrap_or_default();
            for (i, dest) in all.split(',').map(str::trim).enumerate() {
                if !self.d.egress.contains(dest) {
                    self.refuse(format!("{p}[{i}]"), "egress_undeclared", MSG_EGRESS);
                }
            }
        }
    }
}
