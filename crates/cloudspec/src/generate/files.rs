//! The files lowering of a frontend (`story:frontend-files-without-image-build`): with the
//! binding's `frontend: {lowering: files}` and a static-file server image pinned by digest
//! (`images.static_server: <ref>@sha256:<hex>`), a frontend's web bundle is not served from a
//! built image. Its archive (`files.<archive>` of the bundle, by the package's digest) is read as a
//! tar archive, its files go into ConfigMaps (`binaryData`, each ConfigMap at most
//! [`CONFIGMAP_MAX`] encoded bytes, named `<part>-files-<12 hex of the digest>-<n>`, immutable),
//! mounted together as one projected volume at `frontend.root` (default [`ROOT`]) of a container of
//! the static-file server; `frontend.args` are its arguments, with `${port}` (the route port) and
//! `${root}` filled in. cloudspec names no image of its own. On a cluster that serves no Ingress
//! (`target.ingress: none`), `frontend.forward_args` marks the server as able to forward: its
//! arguments, once per forward with the forward filled in ([`forward_words`]), follow `args`.
//!
//! Refusals, each naming the workload: `static_server_unprovided` (no `images.static_server` or no
//! sha256 digest in it), `frontend_files_missing` (no bytes for the archive: the input is an
//! architecture, or the bundle holds no `files.<archive>`), `frontend_archive_digest_mismatch`
//! (the bytes do not hash to the package's digest), `frontend_archive_form` (no base64, no tar
//! archive this reader takes, an entry other than a regular file or a directory, a path that is
//! absolute, holds `.` or `..`, or comes twice), `frontend_files_too_large` (the files total more
//! than [`FILES_MAX`] bytes, or one file does not fit one ConfigMap). An unknown
//! `frontend.lowering` is refused once, `frontend_lowering_unknown`.

use std::collections::BTreeMap;

use serde_norway::{Mapping, Value};

use crate::cover::Step;
use crate::yaml::{at, list, map, s, seq, str_at};

/// The encoded bytes of one ConfigMap's `binaryData` (keys and base64 values) at most: a
/// Kubernetes object holds at most 1 MiB, and this leaves room for its metadata.
pub const CONFIGMAP_MAX: usize = 1_000_000;
/// The total of a web bundle's files the files lowering serves at most: 4 MiB, about six
/// ConfigMaps.
pub const FILES_MAX: usize = 4 * 1024 * 1024;
/// Where the files are mounted when the binding names no `frontend.root`.
pub const ROOT: &str = "/srv/www";
/// The pod volume of the files.
pub const VOLUME: &str = "web-bundle";

/// How the binding lowers a frontend.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lowering {
    /// From the image an `image_build` provider built (no `frontend.lowering`, or `image`).
    Image,
    /// Its files in ConfigMaps, served by the static-file server.
    Files,
    /// An unknown `frontend.lowering`, refused once; no frontend is lowered.
    Refused,
}

/// The lowering the binding selects, with its coverage. A malformed `frontend.root` or
/// `frontend.args` is an error of the binding file.
pub fn lowering(step: &mut Step, binding: Option<&Value>) -> Result<Lowering, String> {
    let f = binding.and_then(|b| b.get("frontend"));
    if let Some(r) = f.and_then(|f| f.get("root")) {
        if !r.as_str().is_some_and(|r| r.starts_with('/')) {
            return Err("binding.frontend.root: an absolute path".into());
        }
    }
    if let Some(a) = f.and_then(|f| f.get("args")) {
        if !a
            .as_sequence()
            .is_some_and(|a| a.iter().all(Value::is_string))
        {
            return Err("binding.frontend.args: a list of strings".into());
        }
    }
    forward_args(binding)?;
    let obj = "binding.frontend.lowering";
    match f.map(|f| str_at(f, &["lowering"])) {
        None => Ok(Lowering::Image),
        Some(Some("files")) => {
            step.mapped(
                obj,
                "",
                "files: each frontend's web bundle is written into ConfigMaps and served by the static-file server images.static_server names; no image build",
            );
            for (k, what) in [
                ("root", "the mount path of the files in the static-file server's container"),
                ("args", "the static-file server's arguments, ${port} (the route port) and ${root} filled in"),
                ("forward_args", "the static-file server forwards: on a cluster that serves no Ingress (target.ingress: none), these arguments once per forward, ${path}, ${service} and ${service_port} filled in, carry it"),
            ] {
                if f.and_then(|f| f.get(k)).is_some() {
                    step.mapped(
                        &format!("binding.frontend.{k}"),
                        if k == "root" {
                            "volumeMounts[].mountPath"
                        } else {
                            "containers[0].args"
                        },
                        what,
                    );
                }
            }
            Ok(Lowering::Files)
        }
        Some(Some("image")) | Some(None) => {
            step.mapped(
                obj,
                "",
                "image: each frontend runs the image the binding's image_build provider built from its web bundle",
            );
            Ok(Lowering::Image)
        }
        Some(Some(other)) => {
            step.refuse(
                obj,
                "frontend_lowering_unknown",
                &format!("the binding's frontend lowering {other} is unknown; known: files, image"),
            );
            Ok(Lowering::Refused)
        }
    }
}

/// The binding's `frontend.forward_args` (`story:frontend-forward-without-ingress`): the
/// arguments that make the static-file server forward one path, given once per forward. Its
/// presence marks the server as able to forward. A list of strings that names `${path}` and
/// `${service}`; another form is an error of the binding file.
pub fn forward_args(binding: Option<&Value>) -> Result<Option<Vec<String>>, String> {
    let Some(a) = binding.and_then(|b| at(b, &["frontend", "forward_args"])) else {
        return Ok(None);
    };
    let words: Option<Vec<String>> = a
        .as_sequence()
        .and_then(|a| a.iter().map(|x| x.as_str().map(str::to_owned)).collect());
    match words {
        Some(w) if ["${path}", "${service}"]
            .iter()
            .all(|k| w.iter().any(|x| x.contains(k))) =>
        {
            Ok(Some(w))
        }
        _ => Err("binding.frontend.forward_args: a list of strings that names ${path} and ${service} (the forward's path and the Service of the unit it reaches); ${service_port}, ${port} and ${root} are filled in too".into()),
    }
}

/// The arguments of one forward when the static-file server carries the forwards: the binding
/// says the cluster serves no Ingress (`target.ingress: none`), lowers frontends as files and
/// gives [`forward_args`]. `None` in every other case: then no frontend's pods reach a unit by a
/// forward, and neither the generator nor the check writes or accepts such a rule.
pub fn carried(binding: Option<&Value>) -> Result<Option<Vec<String>>, String> {
    let not_served = super::ingresses(binding)? == super::Ingresses::NotServed;
    let files = binding.and_then(|b| str_at(b, &["frontend", "lowering"])) == Some("files");
    Ok(forward_args(binding)?.filter(|_| not_served && files))
}

/// Where the static-file server serves the files from: `frontend.root`, else [`ROOT`].
pub fn root(binding: Option<&Value>) -> String {
    binding
        .and_then(|b| str_at(b, &["frontend", "root"]))
        .unwrap_or(ROOT)
        .to_owned()
}

/// The arguments of one forward (`{path, to, port}` of a frontend part) by the template of
/// [`forward_args`]: `${path}` the forward's path, `${service}` the Service of the unit it reaches
/// (in the frontend's namespace), `${service_port}` its port, `${port}` the frontend's route port
/// and `${root}` the root of the files.
pub fn forward_words(template: &[String], forward: &Value, port: &str, root: &str) -> Vec<String> {
    let path = str_at(forward, &["path"]).unwrap_or("");
    let to = str_at(forward, &["to"]).unwrap_or("");
    let service_port = at(forward, &["port"])
        .and_then(Value::as_u64)
        .map(|x| x.to_string())
        .unwrap_or_default();
    template
        .iter()
        .map(|w| {
            w.replace("${path}", path)
                .replace("${service_port}", &service_port)
                .replace("${service}", to)
                .replace("${port}", port)
                .replace("${root}", root)
        })
        .collect()
}

/// A frontend lowered as files: the static-file server's image, its arguments, the mount, the
/// ConfigMaps and the projected volume over them.
pub struct Served {
    pub image: String,
    pub args: Option<Vec<String>>,
    pub root: String,
    pub kind: String,
    pub digest: String,
    pub archive: String,
    /// Each ConfigMap: its name and its `binaryData`.
    pub configmaps: Vec<(String, Mapping)>,
    /// The projected volume over the ConfigMaps.
    pub volume: Value,
}

/// The files of a frontend's web bundle, ready for its ConfigMaps. `None` after a refusal.
pub fn served(
    step: &mut Step,
    pp: &str,
    pn: &str,
    p: &Value,
    binding: Option<&Value>,
    files: Option<&Value>,
) -> Option<Served> {
    let obj = format!("{pp}.package");
    let kind = str_at(p, &["package", "kind"]).unwrap_or("");
    if kind != "web_bundle" {
        step.refuse(
            &obj,
            "package_kind",
            "a frontend workload's package is of kind web_bundle",
        );
        return None;
    }
    let Some(digest) = str_at(p, &["package", "digest"]).filter(|d| d.starts_with("sha256:"))
    else {
        step.refuse(
            &format!("{obj}.digest"),
            "package_digest_missing",
            &format!("workload {pn}: its web_bundle package names no sha256 digest"),
        );
        return None;
    };
    let server = binding.and_then(|b| str_at(b, &["images", "static_server"]));
    let Some(image) = server.filter(|i| {
        super::split_image(i)
            .2
            .is_some_and(|d| d.starts_with("sha256:"))
    }) else {
        let why = match server {
            Some(i) => format!("the static-file server it names ({i}) has no sha256 digest"),
            None => "the binding names no static-file server image".into(),
        };
        step.refuse(
            &obj,
            "static_server_unprovided",
            &format!("workload {pn}: the files lowering serves its web bundle with the static-file server images.static_server, pinned by digest (<ref>@sha256:<hex>), and {why}; cloudspec names no image of its own"),
        );
        return None;
    };
    let archive = str_at(p, &["package", "archive"]).unwrap_or("");
    let fail = |step: &mut Step, rule: &str, why: String| {
        step.refuse(&obj, rule, &format!("workload {pn}: {why}"));
        None
    };
    let Some(text) = files
        .and_then(|f| f.get(archive))
        .and_then(|x| str_at(x, &["base64"]))
        .filter(|_| !archive.is_empty())
    else {
        let why = if files.is_none() {
            "the input holds no files: they are in the bundle's files, so generate from the bundle"
        } else {
            "the bundle holds no files.<archive> with base64 bytes"
        };
        return fail(
            step,
            "frontend_files_missing",
            format!(
                "the files lowering needs the bytes of its archive {archive:?} ({digest}); {why}"
            ),
        );
    };
    let Some(bytes) = crate::yaml::base64_decode(text) else {
        return fail(
            step,
            "frontend_archive_form",
            format!("files.{archive}.base64 is no standard base64"),
        );
    };
    let got = crate::yaml::sha256(&bytes);
    if got != digest {
        return fail(
            step,
            "frontend_archive_digest_mismatch",
            format!(
                "the bytes of files.{archive} hash to {got}, not to the package's digest {digest}"
            ),
        );
    }
    let entries = match untar(&bytes) {
        Ok(e) => e,
        Err(e) => {
            return fail(
                step,
                "frontend_archive_form",
                format!("files.{archive} is not served: {e}"),
            )
        }
    };
    let total: usize = entries.values().map(Vec::len).sum();
    if total > FILES_MAX {
        return fail(
            step,
            "frontend_files_too_large",
            format!("the files of its web bundle total {total} bytes; the files lowering serves at most {FILES_MAX} bytes"),
        );
    }
    let hex = &digest["sha256:".len()..];
    let prefix = format!("{pn}-files-{}", &hex[..hex.len().min(12)]);
    let mut configmaps: Vec<(String, Mapping)> = Vec::new();
    let mut sources: Vec<Value> = Vec::new();
    let mut used = 0;
    for (i, (path, data)) in entries.iter().enumerate() {
        let key = key(i, path);
        let enc = crate::yaml::base64_encode(data);
        let cost = key.len() + enc.len();
        if cost > CONFIGMAP_MAX {
            return fail(
                step,
                "frontend_files_too_large",
                format!("the file {path} of its web bundle is {} bytes, {cost} encoded with its key; one ConfigMap holds at most {CONFIGMAP_MAX} encoded bytes", data.len()),
            );
        }
        if configmaps.is_empty() || used + cost > CONFIGMAP_MAX {
            configmaps.push((format!("{prefix}-{}", configmaps.len()), Mapping::new()));
            sources.push(Value::Sequence(Vec::new()));
            used = 0;
        }
        used += cost;
        let last = configmaps.len() - 1;
        configmaps[last].1.insert(s(&key), s(&enc));
        if let Some(Value::Sequence(items)) = sources.last_mut() {
            items.push(map([("key", s(&key)), ("path", s(path))]));
        }
    }
    let volume = map([
        ("name", s(VOLUME)),
        (
            "projected",
            map([(
                "sources",
                list(
                    configmaps
                        .iter()
                        .zip(sources)
                        .map(|((name, _), items)| {
                            map([("configMap", map([("name", s(name)), ("items", items)]))])
                        })
                        .collect(),
                ),
            )]),
        ),
    ]);
    let f = binding.and_then(|b| b.get("frontend"));
    let root = root(binding);
    let port = at(p, &["route", "port"])
        .and_then(Value::as_u64)
        .map(|x| x.to_string())
        .unwrap_or_default();
    let args = f.and_then(|f| f.get("args")).map(|a| {
        seq(Some(a))
            .iter()
            .filter_map(Value::as_str)
            .map(|x| x.replace("${port}", &port).replace("${root}", &root))
            .collect()
    });
    let names: Vec<String> = configmaps.iter().map(|(n, _)| n.clone()).collect();
    step.mapped(
        &obj,
        &names
            .iter()
            .map(|n| format!("ConfigMap {n}"))
            .collect::<Vec<_>>()
            .join(", "),
        &format!(
            "lowering files: the web_bundle package by digest {digest} (archive {archive}, {} files, {total} bytes) in {} ConfigMaps of at most {CONFIGMAP_MAX} encoded bytes each, named with the digest prefix and mounted as one projected volume at {root}; served by the static-file server {image}; no build runs",
            entries.len(),
            names.len()
        ),
    );
    Some(Served {
        image: image.to_owned(),
        args,
        root,
        kind: kind.to_owned(),
        digest: digest.to_owned(),
        archive: archive.to_owned(),
        configmaps,
        volume,
    })
}

/// The ConfigMap key of the `i`-th file (by path): its index, then the path with `/` as `.` and
/// any character a key does not take as `_`.
pub(super) fn key(i: usize, path: &str) -> String {
    let tail: String = path
        .chars()
        .map(|c| match c {
            '/' => '.',
            c if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') => c,
            _ => '_',
        })
        .take(240)
        .collect();
    format!("{i:04}-{tail}")
}

/// A NUL-terminated field of a header.
fn field(h: &[u8]) -> String {
    let end = h.iter().position(|b| *b == 0).unwrap_or(h.len());
    String::from_utf8_lossy(&h[..end]).into_owned()
}

/// An octal number field of a header.
fn octal(h: &[u8]) -> Result<usize, String> {
    if h.first().is_some_and(|b| b & 0x80 != 0) {
        return Err("a base-256 number field".into());
    }
    let t = field(h);
    let t = t.trim_matches(|c: char| c == ' ' || c == '\0');
    if t.is_empty() {
        return Ok(0);
    }
    usize::from_str_radix(t, 8).map_err(|_| format!("the number field {t:?} is not octal"))
}

/// The path a file is served at: a leading `./` dropped; refused when empty, absolute, or holding
/// an empty, `.` or `..` segment.
fn clean(name: &str) -> Result<String, String> {
    let mut n = name;
    while let Some(rest) = n.strip_prefix("./") {
        n = rest;
    }
    if n.is_empty()
        || n.starts_with('/')
        || n.split('/').any(|x| x.is_empty() || x == "." || x == "..")
    {
        return Err(format!(
            "the entry {name:?} is not a relative path inside the bundle"
        ));
    }
    Ok(n.to_owned())
}

/// The regular files of a tar archive (ustar with its name prefix, a GNU long name `L`, a pax
/// `path` record), by path; directories are skipped. Any other entry is refused.
pub fn untar(bytes: &[u8]) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let mut out = BTreeMap::new();
    let mut at = 0;
    let mut long: Option<String> = None;
    while at + 512 <= bytes.len() {
        let h = &bytes[at..at + 512];
        if h.iter().all(|b| *b == 0) {
            return Ok(out);
        }
        let want = octal(&h[148..156])?;
        let sum: usize = h
            .iter()
            .enumerate()
            .map(|(i, b)| {
                if (148..156).contains(&i) {
                    32
                } else {
                    *b as usize
                }
            })
            .sum();
        if sum != want {
            return Err(format!("the header at byte {at} has a wrong checksum"));
        }
        let size = octal(&h[124..136])?;
        let start = at + 512;
        let end = start
            .checked_add(size)
            .filter(|e| *e <= bytes.len())
            .ok_or(format!(
                "the entry at byte {at} runs past the end of the archive"
            ))?;
        let data = &bytes[start..end];
        at = start + size.div_ceil(512) * 512;
        let mut name = field(&h[..100]);
        let prefix = field(&h[345..500]);
        if h[257..262] == *b"ustar" && !prefix.is_empty() {
            name = format!("{prefix}/{name}");
        }
        match h[156] {
            b'L' => long = Some(field(data)),
            b'x' => long = pax_path(data)?.or(long),
            b'g' => {}
            b'5' => long = None,
            b'0' | 0 | b'7' => {
                let path = clean(&long.take().unwrap_or(name))?;
                if out.insert(path.clone(), data.to_vec()).is_some() {
                    return Err(format!("the file {path} comes twice"));
                }
            }
            t => {
                let t = char::from(t);
                return Err(format!(
                    "the entry {name:?} is of type {t:?}; only files and directories are served"
                ));
            }
        }
    }
    if at < bytes.len() {
        return Err("the archive ends inside a header".into());
    }
    Ok(out)
}

/// The `path` record of a pax extended header, if it has one.
fn pax_path(data: &[u8]) -> Result<Option<String>, String> {
    let mut rest = data;
    let mut path = None;
    while !rest.is_empty() && rest[0] != 0 {
        let sp = rest
            .iter()
            .position(|b| *b == b' ')
            .ok_or("a pax record without a length")?;
        let len: usize = std::str::from_utf8(&rest[..sp])
            .ok()
            .and_then(|x| x.parse().ok())
            .filter(|l| *l > sp && *l <= rest.len())
            .ok_or("a pax record with a wrong length")?;
        let rec = String::from_utf8_lossy(&rest[sp + 1..len]).into_owned();
        if let Some(v) = rec.trim_end_matches('\n').strip_prefix("path=") {
            path = Some(v.to_owned());
        }
        rest = &rest[len..];
    }
    Ok(path)
}
