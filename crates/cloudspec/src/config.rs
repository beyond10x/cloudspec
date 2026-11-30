//! A workload's environment, arguments and secret files (`story:workload-config-env-args`,
//! `docs/layers.md` § Environment, arguments and secret files): the forms the architecture check
//! accepts and the one reading of them every generator and the manifest check share.
//!
//! - `environment: {<NAME>: <text> | {secret: <name>, key?: <key>}}`: a text is a string, a
//!   number or a bool as written; a secret is named, never given a value, and its key defaults to
//!   the variable name;
//! - `args: [<text>]`: the arguments of a container's program;
//! - `secret_files: [{secret: <name>, key?: <key>, path: <abs>}]`: a secret mounted read-only,
//!   every key in the directory `path`, or one key as the file `path`;
//! - `scratch: [{path: <abs>, size?: <n>Ki | Mi | Gi | Ti, medium?: disk | memory}]`: a writable
//!   directory of each instance that no claim backs (`story:workload-scratch-directories`).

use serde_norway::Value;

use crate::yaml::{entries, seq, text};

/// A variable name of an environment: a letter or `_`, then letters, digits and `_`.
pub fn variable(x: &str) -> bool {
    x.chars()
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && x.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// The value of one variable.
pub enum Var<'a> {
    /// A text, as written (a number or a bool in its usual spelling).
    Text(String),
    /// A secret by name and the key of it (the variable name when none is given).
    Secret { secret: &'a str, key: &'a str },
}

/// A non-empty string with no line break.
fn word(v: Option<&Value>) -> Option<&str> {
    v.and_then(Value::as_str)
        .filter(|x| !x.trim().is_empty() && !x.contains('\n'))
}

/// `{secret: <name>, key?: <key>}` and nothing else: the name and the key given.
pub fn secret_ref(v: &Value) -> Option<(&str, Option<&str>)> {
    let m = v.as_mapping()?;
    let keys: Vec<&str> = entries(Some(v)).iter().map(|(k, _)| *k).collect();
    if keys.len() != m.len() || !keys.iter().all(|k| matches!(*k, "secret" | "key")) {
        return None;
    }
    let secret = word(v.get("secret"))?;
    let key = match v.get("key") {
        None => None,
        k => Some(word(k)?),
    };
    Some((secret, key))
}

/// One variable's value, or `None` for a value of another form.
pub fn var<'a>(name: &'a str, v: &'a Value) -> Option<Var<'a>> {
    match v {
        Value::Mapping(_) => secret_ref(v).map(|(secret, key)| Var::Secret {
            secret,
            key: key.unwrap_or(name),
        }),
        _ => text(v).map(Var::Text),
    }
}

/// Each variable of a part's `environment`, in document order, with its value read.
pub fn variables(p: &Value) -> Vec<(&str, Option<Var<'_>>)> {
    entries(p.get("environment"))
        .into_iter()
        .map(|(k, v)| (k, var(k, v)))
        .collect()
}

/// Whether an `environment` is a map from variable names to texts or secrets by name.
pub fn environment_form(env: &Value) -> bool {
    env.as_mapping().is_some_and(|m| {
        m.iter().all(|(k, v)| {
            k.as_str()
                .is_some_and(|k| variable(k) && var(k, v).is_some())
        })
    })
}

/// Whether `args` is a list of texts (strings, numbers or bools).
pub fn args_form(v: &Value) -> bool {
    v.as_sequence()
        .is_some_and(|a| a.iter().all(|x| text(x).is_some()))
}

/// The words of `args`, as written.
pub fn args(p: &Value) -> Vec<String> {
    seq(p.get("args")).iter().filter_map(text).collect()
}

/// One entry of `secret_files`.
pub struct SecretFile<'a> {
    pub secret: &'a str,
    pub key: Option<&'a str>,
    pub path: &'a str,
}

/// `{secret: <name>, key?: <key>, path: <path>}` and nothing else, or `None`.
pub fn secret_file(v: &Value) -> Option<SecretFile<'_>> {
    let m = v.as_mapping()?;
    let keys: Vec<&str> = entries(Some(v)).iter().map(|(k, _)| *k).collect();
    if keys.len() != m.len() || !keys.iter().all(|k| matches!(*k, "secret" | "key" | "path")) {
        return None;
    }
    let key = match v.get("key") {
        None => None,
        k => Some(word(k)?),
    };
    Some(SecretFile {
        secret: word(v.get("secret"))?,
        key,
        path: word(v.get("path"))?,
    })
}

/// Each entry of a part's `secret_files` with its index, read where its form is right.
pub fn secret_files(p: &Value) -> Vec<(usize, SecretFile<'_>)> {
    seq(p.get("secret_files"))
        .iter()
        .enumerate()
        .filter_map(|(i, x)| Some((i, secret_file(x)?)))
        .collect()
}

/// An RFC 1123 label (a DNS label): 1 to 63 lower-case letters, digits and `-`, beginning and
/// ending with a letter or a digit. The one name every target takes as it is.
pub fn rfc1123_label(x: &str) -> bool {
    (1..=63).contains(&x.len())
        && x.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !x.starts_with('-')
        && !x.ends_with('-')
}

/// A DNS name (an RFC 1123 subdomain, `cloud.edge.Host`, `story:endpoint-host`): RFC 1123 labels
/// joined by dots, 253 characters at most, no dot at the end and no wildcard. The host a target
/// routes to an endpoint.
pub fn dns_name(x: &str) -> bool {
    x.len() <= 253 && x.split('.').all(rfc1123_label)
}

/// A size as Kubernetes writes a quantity, above zero: a decimal number with no sign (digits and
/// at most one `.`), then no suffix, a binary one (`Ki`, `Mi`, `Gi`, `Ti`, `Pi`, `Ei`), a decimal
/// one (`n`, `u`, `m`, `k`, `M`, `G`, `T`, `P`, `E`) or an exponent (`e` or `E`, then a whole
/// number, signed or not).
pub fn quantity(x: &str) -> bool {
    let end = x
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(x.len());
    let (number, suffix) = x.split_at(end);
    let points = number.bytes().filter(|b| *b == b'.').count();
    if points > 1 || !number.bytes().any(|b| matches!(b, b'1'..=b'9')) {
        return false;
    }
    const SUFFIXES: [&str; 16] = [
        "", "Ki", "Mi", "Gi", "Ti", "Pi", "Ei", "n", "u", "m", "k", "M", "G", "T", "P", "E",
    ];
    let exponent = suffix
        .strip_prefix(['e', 'E'])
        .map(|e| e.strip_prefix(['+', '-']).unwrap_or(e))
        .is_some_and(|e| !e.is_empty() && e.bytes().all(|b| b.is_ascii_digit()));
    SUFFIXES.contains(&suffix) || exponent
}

/// A secret name (`cloud.secrets.SecretName`, `story:secrets-refined`): an RFC 1123 label.
pub fn secret_name(x: &str) -> bool {
    rfc1123_label(x)
}

/// A part name (`story:part-name-form`): an RFC 1123 label, since a target names a container
/// and a label value by it (`part_name_form`).
pub fn part_name(x: &str) -> bool {
    rfc1123_label(x)
}

/// The label an inbound translator writes a name under (`story:part-name-form`, a workload or
/// Secret name of `translate kubernetes`, a unit or part name of `translate agenticspec`): lower
/// case, `_` and `.` become `-`, and a name still over 63 characters is cut to 54 characters,
/// `-` and the first 8 hex digits of the SHA-256 of the original name. A name that is an RFC 1123
/// label already is its own label. The result may still be no label (a leading `-`, another
/// character): the caller checks it with [`part_name`].
pub fn label_of(name: &str) -> String {
    let dashed = name.to_lowercase().replace(['.', '_'], "-");
    if dashed.chars().count() <= 63 {
        return dashed;
    }
    let digest = crate::yaml::sha256(name.as_bytes());
    let hex = digest.trim_start_matches("sha256:");
    let head: String = dashed.chars().take(54).collect();
    format!("{head}-{}", &hex[..8])
}

/// A key of a secret (`cloud.secrets.SecretKey`): 1 to 253 letters, digits, `-`, `_` and `.`,
/// and neither `.` nor `..`, so it is one file name on every target.
pub fn secret_key(x: &str) -> bool {
    (1..=253).contains(&x.len())
        && x.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
        && x != "."
        && x != ".."
}

/// The trees the kernel or the service manager fills, where no secret file is admitted.
pub const RESERVED: [&str; 4] = ["/proc", "/sys", "/dev", "/run/credentials"];

/// Whether an absolute path is an admitted path of a secret file (`cloud.secrets.DeliveryTarget`):
/// at most 4095 bytes, each segment a POSIX portable file name (letters, digits, `.`, `_`, `-`)
/// other than `.` and `..`, no empty segment, neither `/` nor in a tree of [`RESERVED`].
pub fn admitted_path(x: &str) -> bool {
    x.len() <= 4095
        && x.len() > 1
        && x.strip_prefix('/').is_some_and(|rest| {
            rest.split('/').all(|s| {
                !s.is_empty()
                    && s != "."
                    && s != ".."
                    && s.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
            })
        })
        && !RESERVED.iter().any(|r| within(x, r))
}

/// Every secret a part names: in `secrets`, in an environment variable and in a secret file.
pub fn secret_names(p: &Value) -> Vec<String> {
    let mut out: Vec<String> = seq(p.get("secrets")).iter().filter_map(text).collect();
    for (_, v) in variables(p) {
        if let Some(Var::Secret { secret, .. }) = v {
            out.push(secret.to_owned());
        }
    }
    out.extend(
        secret_files(p)
            .into_iter()
            .map(|(_, f)| f.secret.to_owned()),
    );
    out
}

/// One entry of `scratch` (`story:workload-scratch-directories`): a writable directory of each
/// instance that no claim backs.
pub struct Scratch<'a> {
    pub path: &'a str,
    pub size: Option<&'a str>,
    /// In memory (`medium: memory`); on the node's disk otherwise.
    pub memory: bool,
}

/// A size of a scratch directory: a whole number of at least 1, then `Ki`, `Mi`, `Gi` or `Ti`.
pub fn size_form(x: &str) -> bool {
    let n = x.trim_end_matches(['K', 'M', 'G', 'T', 'i']);
    matches!(&x[n.len()..], "Ki" | "Mi" | "Gi" | "Ti")
        && !n.is_empty()
        && !n.starts_with('0')
        && n.chars().all(|c| c.is_ascii_digit())
}

/// `{path: <path>, size?: <size>, medium?: disk | memory}` and nothing else, or `None`. The path
/// is not checked here.
pub fn scratch_entry(v: &Value) -> Option<Scratch<'_>> {
    let m = v.as_mapping()?;
    let keys: Vec<&str> = entries(Some(v)).iter().map(|(k, _)| *k).collect();
    if keys.len() != m.len()
        || !keys
            .iter()
            .all(|k| matches!(*k, "path" | "size" | "medium"))
    {
        return None;
    }
    let size = match v.get("size") {
        None => None,
        s => Some(word(s).filter(|s| size_form(s))?),
    };
    let memory = match v.get("medium") {
        None => false,
        Some(x) => match x.as_str()? {
            "disk" => false,
            "memory" => true,
            _ => return None,
        },
    };
    Some(Scratch {
        path: word(v.get("path"))?,
        size,
        memory,
    })
}

/// Each entry of a part's `scratch` with its index, read where its form is right.
pub fn scratch(p: &Value) -> Vec<(usize, Scratch<'_>)> {
    seq(p.get("scratch"))
        .iter()
        .enumerate()
        .filter_map(|(i, x)| Some((i, scratch_entry(x)?)))
        .collect()
}

/// A path without the slashes it ends in.
pub fn trimmed(x: &str) -> &str {
    x.trim_end_matches('/')
}

/// Whether the path `a` is the path `b` or lies inside it, each without a final slash.
pub fn within(a: &str, b: &str) -> bool {
    let (a, b) = (trimmed(a), trimmed(b));
    a == b || a.strip_prefix(b).is_some_and(|r| r.starts_with('/'))
}

/// What the cluster must hold before the roll for one reference: the Secret in the namespace,
/// with one key or every key.
pub fn required(ns: &str, secret: &str, key: Option<&str>) -> String {
    let keys = match key {
        Some(k) => format!("key {k}"),
        None => "every key it holds".to_owned(),
    };
    format!("the cluster must hold Secret {ns}/{secret} ({keys}) before the roll")
}
