//! `cloudspec`: the first runnable slice of the translator and the Kubernetes generator.
//!
//! ```text
//! cloudspec translate agenticspec --from <bundle> --out <architecture.yaml> [--coverage <file>]
//! cloudspec generate kubernetes --from <bundle-or-architecture> --out <dir>
//! cloudspec check kubernetes --dir <dir> --declared <bundle-or-architecture>
//! ```
//!
//! The architecture is written in the `cloudspec-architecture/1` document form of
//! `docs/layers.md` § Layout, since `blocks/` does not exist yet. Constructs used:
//!
//! - top level: `format`, `architecture` (the name), `summary`, `source`, `parts`, `links`,
//!   `border`;
//! - `parts`: a map from a name to `{block, ...fields}` with the blocks `scope` (layer 3),
//!   `workloads` (layer 5; `kind: service`, `replicas`, `image` as `name@sha256:<digest>`,
//!   `claims` `{cpu_millis, memory_mib}`, `isolation`, `ports`, `checks` `{<name>: {kind, path,
//!   port}}`, `secrets` and `egress` by name), `resources` (layer 4; `kind: volume`, `access`,
//!   `size`, `sharing`) and `actors` (layer 13; `kind`, `external`);
//! - containment: `in: <scope part>` on a workload, `per: <workload part>` on a volume (one copy
//!   per instance);
//! - `links`: `{from, to, carries, source}`; `border`: names of parts;
//! - `source` on the document and on every part and link: `{format, digest, path}`
//!   (`story:source-field`).
//!
//! Coverage (`cloudspec-coverage/1`): every object of the input mapped, mapped with loss or
//! refused by rule; a refused object stops the run with exit 1. The output is deterministic: the
//! same input gives the same bytes.

mod check;
mod cover;
mod generate;
mod translate;
mod yaml;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde_norway::Value;

const USAGE: &str = "usage:
  cloudspec translate agenticspec --from <bundle> --out <architecture.yaml> [--coverage <file>]
  cloudspec generate kubernetes --from <bundle-or-architecture> --out <dir>
  cloudspec check kubernetes --dir <dir> --declared <bundle-or-architecture>";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("cloudspec: {e}");
            ExitCode::from(2)
        }
    }
}

fn flag(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn need(args: &[String], name: &str) -> Result<String, String> {
    flag(args, name).ok_or(format!("missing {name} <value>\n{USAGE}"))
}

fn run(args: &[String]) -> Result<ExitCode, String> {
    let words: Vec<&str> = args.iter().take(2).map(String::as_str).collect();
    let rest = args.get(2..).unwrap_or(&[]);
    match words.as_slice() {
        ["translate", "agenticspec"] => translate_cmd(rest),
        ["generate", "kubernetes"] => generate_cmd(rest),
        ["check", "kubernetes"] => check_cmd(rest),
        _ => Err(USAGE.into()),
    }
}

fn translate_cmd(args: &[String]) -> Result<ExitCode, String> {
    let from = need(args, "--from")?;
    let out = PathBuf::from(need(args, "--out")?);
    let cov = flag(args, "--coverage")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let stem = out
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("architecture");
            out.with_file_name(format!("{stem}.coverage.json"))
        });
    let (bundle, _) = yaml::load(Path::new(&from))?;
    let (arch, step) = translate::translate(&bundle)?;
    let steps = [step];
    cover::write(&cov, &steps)?;
    if cover::report_refused(&steps) {
        return Ok(ExitCode::from(1));
    }
    std::fs::write(&out, yaml::to_string(&arch)?).map_err(|e| format!("{}: {e}", out.display()))?;
    Ok(ExitCode::SUCCESS)
}

/// An architecture from a file: as it is, or translated in memory from a bundle. The text is the
/// architecture's bytes, whose digest is the source digest of the generator step.
fn architecture(path: &str, steps: &mut Vec<cover::Step>) -> Result<(Value, String), String> {
    let (doc, text) = yaml::load(Path::new(path))?;
    match yaml::str_at(&doc, &["format"]) {
        Some(translate::FORMAT) => {
            let (arch, step) = translate::translate(&doc)?;
            steps.push(step);
            let text = yaml::to_string(&arch)?;
            Ok((arch, text))
        }
        Some(generate::FORMAT) => Ok((doc, text)),
        other => Err(format!(
            "{path}: format {other:?} is neither {} nor {}",
            translate::FORMAT,
            generate::FORMAT
        )),
    }
}

fn generate_cmd(args: &[String]) -> Result<ExitCode, String> {
    let from = need(args, "--from")?;
    let out = PathBuf::from(need(args, "--out")?);
    if out.read_dir().is_ok_and(|mut d| d.next().is_some()) {
        return Err(format!(
            "{}: the output directory is not empty",
            out.display()
        ));
    }
    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    let mut steps = Vec::new();
    let (arch, text) = architecture(&from, &mut steps)?;
    if steps.iter().any(|s| s.refused().next().is_some()) {
        cover::write(&out.join("coverage.json"), &steps)?;
        cover::report_refused(&steps);
        return Ok(ExitCode::from(1));
    }
    let (manifests, step) = generate::generate(&arch, &yaml::sha256(text.as_bytes()))?;
    steps.push(step);
    cover::write(&out.join("coverage.json"), &steps)?;
    if cover::report_refused(&steps) {
        return Ok(ExitCode::from(1));
    }
    for m in &manifests {
        let path = out.join(&m.file);
        std::fs::write(&path, yaml::to_string(&m.doc)?)
            .map_err(|e| format!("{}: {e}", path.display()))?;
    }
    print_check(&check::check_dir(&out, &arch)?)
}

fn check_cmd(args: &[String]) -> Result<ExitCode, String> {
    let dir = need(args, "--dir")?;
    let declared = need(args, "--declared")?;
    let (arch, _) = architecture(&declared, &mut Vec::new())?;
    print_check(&check::check_dir(Path::new(&dir), &arch)?)
}

fn print_check(report: &check::Report) -> Result<ExitCode, String> {
    println!(
        "{}",
        serde_json::to_string_pretty(report).map_err(|e| e.to_string())?
    );
    Ok(if report.valid {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}
