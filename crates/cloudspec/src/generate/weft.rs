//! Outbound generator: the weft submission (`cloudspec-weft-submission/1`), one JSON document
//! `{format, architecture, binding, coverage, digests: {architecture, binding}}`.
//!
//! weft runs a cloudspec specification itself: the architecture and the binding go in unchanged,
//! as JSON, and each digest is the sha256 of the canonical JSON of its member ([`canonical`]:
//! keys sorted, no white space). The coverage says which parts weft runs today, by the table of
//! [`runs`]: a workload of kind `snippet` (one bounded command) maps; every other workload kind, a
//! port, an egress destination, a link, an ingress on the border, a secret and a volume is
//! refused by name with the note "weft does not run this yet". As the Kubernetes generator does,
//! the file is written and a refusal makes the exit code 1.
//!
//! A snippet part: `{block: workloads, kind: snippet, command: [<argv>...], environment?: {<name>:
//! <value>}, shape?: job, in?: <scope part>, source?}` (`blocks/5-workloads/workloads.yaml`:
//! `PackageKind::Snippet`, `Process.command`, `Process.environment`).

pub mod runs;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde_norway::Value;

use crate::cover::{self, Step};
use crate::yaml::{self, entries, seq, str_at, text};
use runs::{Runs, TABLE};

pub const FORMAT: &str = "cloudspec-weft-submission/1";

/// The canonical JSON of a value: object keys sorted by their UTF-8 bytes, no white space,
/// strings and numbers as serde_json writes them.
pub fn canonical(v: &serde_json::Value) -> String {
    serde_json::to_string(&sorted(v)).expect("a JSON value serializes")
}

/// The value with every object rebuilt in key order, so the output is sorted whether or not
/// serde_json keeps insertion order.
fn sorted(v: &serde_json::Value) -> serde_json::Value {
    match v {
        serde_json::Value::Object(m) => {
            let mut keys: Vec<&String> = m.keys().collect();
            keys.sort();
            serde_json::Value::Object(
                keys.into_iter()
                    .map(|k| (k.clone(), sorted(&m[k])))
                    .collect(),
            )
        }
        serde_json::Value::Array(a) => serde_json::Value::Array(a.iter().map(sorted).collect()),
        other => other.clone(),
    }
}

fn json(v: &Value) -> Result<serde_json::Value, String> {
    serde_json::to_value(v).map_err(|e| format!("not representable as JSON: {e}"))
}

/// One coverage entry by the row of the table: mapped to the row's construct, or refused with
/// its refusal name and the note [`runs::NOT_YET`].
fn cover(step: &mut Step, row: usize, object: &str, name: &str) {
    let r = &TABLE[row];
    match r.runs {
        Runs::Yes(to) => step.mapped(object, to, &format!("{} ({name})", r.what)),
        Runs::No(rule) => step.refuse(
            object,
            rule,
            &format!("{}: {} ({name})", runs::NOT_YET, r.what),
        ),
    }
}

/// The ports, egress destinations and secrets of a workload, each refused by name.
fn network_and_secrets(step: &mut Step, pp: &str, p: &Value) {
    for (i, x) in seq(p.get("ports")).iter().enumerate() {
        let port = text(x)
            .or_else(|| x.get("port").and_then(text))
            .unwrap_or_default();
        cover(
            step,
            runs::PORT,
            &format!("{pp}.ports[{i}]"),
            &format!("port {port}"),
        );
    }
    for (i, x) in seq(p.get("egress")).iter().enumerate() {
        let to = yaml::dest(x).unwrap_or_default();
        cover(step, runs::EGRESS, &format!("{pp}.egress[{i}]"), &to);
    }
    for (i, x) in seq(p.get("secrets")).iter().enumerate() {
        let name = text(x).unwrap_or_default();
        cover(step, runs::SECRET, &format!("{pp}.secrets[{i}]"), &name);
    }
}

/// A snippet part: the part, its command and environment mapped; any other field refused.
fn snippet(step: &mut Step, pp: &str, pn: &str, p: &Value) {
    cover(step, runs::SNIPPET, pp, pn);
    let command = seq(p.get("command"));
    if command.is_empty() || command.iter().any(|a| a.as_str().is_none()) {
        cover(step, runs::COMMAND_MISSING, &format!("{pp}.command"), pn);
    } else {
        cover(
            step,
            runs::COMMAND,
            &format!("{pp}.command"),
            &format!("{} words", command.len()),
        );
    }
    if let Some(env) = p.get("environment") {
        let vars = entries(Some(env));
        let scalars = env.as_mapping().is_some_and(|m| m.len() == vars.len())
            && vars.iter().all(|(_, v)| text(v).is_some());
        if scalars {
            let names: Vec<&str> = vars.iter().map(|(k, _)| *k).collect();
            cover(
                step,
                runs::ENVIRONMENT,
                &format!("{pp}.environment"),
                &names.join(", "),
            );
        } else {
            cover(
                step,
                runs::ENVIRONMENT_INVALID,
                &format!("{pp}.environment"),
                pn,
            );
        }
    }
    network_and_secrets(step, pp, p);
    for (k, v) in entries(Some(p)) {
        let read = match k {
            "block" | "kind" | "in" | "source" | "command" | "environment" => true,
            "ports" | "egress" | "secrets" => true,
            "shape" => v.as_str() == Some("job"),
            _ => false,
        };
        if !read {
            cover(step, runs::SNIPPET_FIELD, &format!("{pp}.{k}"), k);
        }
    }
}

/// The coverage of the weft step over an architecture whose digest is `digest`.
pub fn coverage(arch: &Value, digest: &str) -> Step {
    let mut step = Step::new("generate weft", crate::generate::FORMAT, digest);
    let parts = entries(arch.get("parts"));
    let external = |p: &Value| p.get("external").and_then(Value::as_bool) == Some(true);
    for (pn, p) in &parts {
        let pp = format!("parts.{pn}");
        if external(p) {
            cover(&mut step, runs::EXTERNAL, &pp, pn);
            continue;
        }
        match (str_at(p, &["block"]), str_at(p, &["kind"])) {
            (Some("scope"), _) => cover(&mut step, runs::SCOPE, &pp, pn),
            (Some("workloads"), Some("snippet")) => snippet(&mut step, &pp, pn, p),
            (Some("workloads"), kind) => {
                let row = match kind {
                    Some("service") => runs::SERVICE,
                    Some("agent") => runs::AGENT,
                    Some("frontend") => runs::FRONTEND,
                    _ => runs::OTHER_KIND,
                };
                let kind = kind.unwrap_or("none");
                cover(&mut step, row, &pp, &format!("{pn}, workload kind {kind}"));
                network_and_secrets(&mut step, &pp, p);
            }
            (Some("resources"), Some("volume")) => cover(&mut step, runs::VOLUME, &pp, pn),
            (Some("resources"), kind) => cover(
                &mut step,
                runs::OTHER_RESOURCE,
                &pp,
                &format!("{pn}, resource kind {}", kind.unwrap_or("none")),
            ),
            (block, _) => cover(
                &mut step,
                runs::OTHER_BLOCK,
                &pp,
                &format!("{pn}, block {}", block.unwrap_or("none")),
            ),
        }
    }
    for (i, l) in seq(arch.get("links")).iter().enumerate() {
        let name = format!(
            "{}->{}:{}",
            str_at(l, &["from"]).unwrap_or(""),
            str_at(l, &["to"]).unwrap_or(""),
            str_at(l, &["carries"]).unwrap_or("")
        );
        cover(&mut step, runs::LINK, &format!("links[{i}]"), &name);
    }
    for b in seq(arch.get("border")) {
        let name = text(b).unwrap_or_default();
        let ext = parts.iter().any(|(pn, p)| *pn == name && external(p));
        let row = if ext {
            runs::BORDER_EXTERNAL
        } else {
            runs::BORDER_INGRESS
        };
        cover(&mut step, row, &format!("border.{name}"), &name);
    }
    step
}

/// The submission of an architecture and its binding, with the coverage of `steps` before the
/// weft step; the steps gain the weft step.
pub fn submission(
    arch: &Value,
    binding: Option<&Value>,
    steps: &mut Vec<Step>,
) -> Result<serde_json::Value, String> {
    if str_at(arch, &["format"]) != Some(crate::generate::FORMAT) {
        return Err(format!("the input is not {}", crate::generate::FORMAT));
    }
    if let (Some(want), Some(got)) = (
        binding.and_then(|b| str_at(b, &["architecture"])),
        str_at(arch, &["architecture"]),
    ) {
        if want != got {
            return Err(format!(
                "the binding is for architecture {want}, the input is {got}"
            ));
        }
    }
    let a = json(arch)?;
    let b = binding
        .map(json)
        .transpose()?
        .unwrap_or(serde_json::Value::Null);
    let da = yaml::sha256(canonical(&a).as_bytes());
    let db = yaml::sha256(canonical(&b).as_bytes());
    steps.push(coverage(arch, &da));
    let mut digests = serde_json::Map::new();
    digests.insert("architecture".into(), da.into());
    digests.insert("binding".into(), db.into());
    let mut doc = serde_json::Map::new();
    doc.insert("format".into(), FORMAT.into());
    doc.insert("architecture".into(), a);
    doc.insert("binding".into(), b);
    doc.insert("coverage".into(), cover::to_json(steps)?);
    doc.insert("digests".into(), digests.into());
    Ok(sorted(&serde_json::Value::Object(doc)))
}

/// `generate weft --from <bundle|architecture> [--binding f] --out <submission.json>`: writes the
/// submission (pretty JSON, keys sorted, a final newline), prints its sha256 and lists each
/// refusal; exit 1 on a refusal. A bundle whose translation refuses writes nothing.
pub fn run(args: &[String]) -> Result<ExitCode, String> {
    let from = crate::need(args, "--from")?;
    let out = PathBuf::from(crate::need(args, "--out")?);
    let mut steps = Vec::new();
    let (arch, _, _) = crate::architecture(&from, &mut steps)?;
    if cover::report_refused(&steps) {
        return Ok(ExitCode::from(1));
    }
    let source = yaml::load(Path::new(&from))?.0;
    let file = crate::flag(args, "--binding")
        .map(|p| yaml::load(Path::new(&p)).map(|(v, _)| v))
        .transpose()?;
    let binding = crate::binding(&source, file, &arch)?;
    let doc = submission(&arch, binding.as_ref(), &mut steps)?;
    let mut bytes = serde_json::to_string_pretty(&doc).map_err(|e| e.to_string())?;
    bytes.push('\n');
    std::fs::write(&out, &bytes).map_err(|e| format!("{}: {e}", out.display()))?;
    println!("{}", yaml::sha256(bytes.as_bytes()));
    Ok(if cover::report_refused(&steps) {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    })
}
