//! `cloudspec`: the first runnable slice of the translator and the Kubernetes generator.
//!
//! ```text
//! cloudspec translate agenticspec --from <bundle> --out <architecture.yaml> [--coverage <file>]
//! cloudspec translate kubernetes --from <directory> --out <architecture.yaml> [--coverage <file>]
//!     [--namespace <name>] [--node-group-label <key>]... [--pools <architecture>] [--strict-pools]
//!     [--scope-tolerations <pods|admission>]
//!     [--fail-on <rule>]...
//! cloudspec generate kubernetes --from <bundle-or-architecture> --out <dir>
//!     [--image-pull <always|if-not-present|never>] [--image-tag <unit>=<tag>]... [--binding <file>]
//!     [--coverage <file>]
//! cloudspec generate weft --from <bundle-or-architecture> [--binding <file>] --out <submission.json>
//! cloudspec generate systemd --from <bundle-or-architecture> --out <dir> [--scope <scope>]
//!     [--binding <file>] [--coverage <file>]
//! cloudspec check kubernetes --dir <dir> --declared <bundle-or-architecture> [--binding <file>]
//!     [--coverage <file>] [--cluster-host <cidr>]
//! cloudspec render html --from <bundle-or-architecture> [--coverage <coverage.json>]
//!     [--check <check.json>] [--binding <file>] --out <page.html> [--model <model.json>]
//!     [--embeddable]
//! cloudspec check [--json] [--strict] [--load <profile>] [--binding <file>] [--known <file>]
//!     [--repositories <dir>] <architecture-or-contract>...
//! cloudspec check --json [--strict] [--known <file>] [--repositories <dir>] --batch
//!     [--binding-beside] <architecture-or-contract>...
//! cloudspec simulate --load <profile> --seed <n> [--json] [--detail] <architecture>
//! cloudspec simulate --load <profile> --seed <n> [--json] [--detail] --batch <architecture>...
//! cloudspec compare --measured <snapshot> --simulated <simulate.json> [--tolerance <file>]
//!     [--seed <n>] [--json]
//! cloudspec ports [--json] [--binding <file>] <bundle-or-architecture>
//! cloudspec format --ir <blocks-ir.json> --table <table.yaml> --ports <ports.yaml> --out <format.json>
//! ```
//!
//! `check` (without `kubernetes`) is the architecture check (`src/arch/`). `translate`, `generate`
//! and `render` run it on the architecture they write or read and exit 1 on a violation, with the
//! check's report printed; a translation lists each violation as refused, by rule name.
//! `translate kubernetes` leaves a refused object out and writes the architecture all the same
//! when the check passes, with exit 1 (`story:translate-kubernetes-round-3`); with
//! `--strict-pools` a pool label value no pool of `--pools` declares is such a refusal
//! (`pool_undeclared`, `story:translate-strict-pools`). A translation that writes no
//! architecture removes the one an earlier run left at `--out`. With `--load`
//! it checks a `cloudspec-load/1` load profile against each architecture too. `format`
//! compiles `format/table.yaml` against `blocks/` (`task format`). `check --json --batch` prints
//! one answer `{"results": [...]}`, one entry per path in argument order, each the object `check
//! --json <path>` prints for that path alone; exit 1 when an entry is not valid; exit 2 and no
//! answer without a path, without `--json` or with an unknown flag (`arch::cmd`).
//!
//! `simulate` runs the load model of an architecture under a load profile and a seed
//! (`src/simulate.rs`): one line of JSON, the KPIs overall, per part and per journey; a refused
//! architecture or profile answers `{"error": ...}` with exit 1, a usage error exits 2 with no
//! answer. `simulate --batch` runs many architectures under the one profile and seed for
//! metaspec's search: one line `{"results": [...]}`, each entry byte for byte the line a single
//! run of that path prints, exit 1 when an entry is an error object.
//!
//! `compare` compares a `cloudspec-measured/1` snapshot with a simulate answer per KPI
//! (`src/kpi/`, `docs/layers/measured.md`): measured, simulated, difference and whether it is
//! within its tolerance; a figure not measured or not simulated is not comparable. Exit 1 when a
//! comparable figure is outside, 2 on a usage error or a snapshot the check refuses. `check`
//! takes a `cloudspec-kpi-binding/1` or a `cloudspec-measured/1` document too.
//!
//! `render html` writes one self-contained page, drawn by agenticspec's renderer crate
//! (`agenticspec-render`; `src/render/` maps the architecture onto its model): one band per
//! layer, the scopes and groups as regions in the workload band, the parts, ports and links, the
//! refusals of a check result, a binding's session transports and the coverage report. Given a bundle, it translates it in memory and lists that
//! translation's coverage unless `--coverage` names a file. `--model` also writes the page model
//! (`agenticspec-render-model/1`) as JSON. `--embeddable` adds the embed mode of
//! `src/render/embed.rs`: shown in a frame, the page drops its inner scroll panes, follows the
//! theme of its host and posts its height.
//!
//! The architecture is written in the `cloudspec-architecture/2` document form of
//! `docs/layers.md` § Layout, since `blocks/` does not exist yet. Constructs used:
//!
//! - top level: `format`, `architecture` (the name), `summary`, `source`, `contracts`
//!   (`[{name, version?, from}]`, contract documents outside the packs, `from` relative to the
//!   architecture file, or `<repository>@<revision>:<path>` read from a local clone with `check
//!   --repositories`; `src/contracts.rs`, `src/arch/remote.rs`), `parts`, `links`, `border`, `parity` (`{scopes,
//!   facts}` or a list of them: facts that must match between scopes, checked by the runtime);
//! - `provides: [{contract, port?, guarantees?}]` on a workload of kind `service`, `agent` or
//!   `process`: a contract it serves; a need on that contract resolves to it;
//! - `parts`: a map from a name to `{block, ...fields}` with the blocks `scope` (layer 3; with
//!   `placement` `{host}`, `{pool, lease: {max_hours}}` or `{pools: [<pool>...], lease?}`),
//!   `workloads` (layer 5; `kind: service` with `shape` `service`, `job`, `schedule` (with `calendar`)
//!   or `daemon`, `replicas`, `image` as `name@sha256:<digest>`,
//!   `claims` `{cpu_millis, memory_mib}`, `limits`, `isolation`, `ports` (a number: served on every
//!   address; `{port, bind: loopback | all, name, protocol}`: loopback only or every address, with
//!   the Service port's name and protocol when the source names them; `{tcp, bind?}`, the same with
//!   no bind on every address; either with `published: <n>`, the number callers name (the
//!   Service port; the process binds the other); `{name, unix: <path>, activation?}` and `{name,
//!   fifo: <path>, activation?}` (`none`, the default, or `socket`), a socket on the host, linked
//!   by `to_port` from its own scope only), `checks` `{<name>: {kind: http, path, port} | {kind:
//!   tcp, port} | {kind: exec, command, port}}`, `secrets` by name, `egress` as a name or
//!   `{name, to, carries, link, named, unresolved, address}` (`address`: a CIDR, an IP,
//!   host:port or `{namespace, labels}`), `network: isolated` when the workload requires network
//!   isolation, `needs` as `{contract, <field>}` (a contract need, layer 1: `{contract:
//!   model_endpoint, route}`)); `workloads` of `kind: agent` with `shape` (`service`, `job`, `schedule` with
//!   `calendar`) and `package` `{agent: {digest, content_base64 | document}, runtime: {role} | {image}}` in place
//!   of `image`, and checks also of `{kind: role, role, step}`; `workloads` of `kind: frontend`
//!   with `package` `{kind: web_bundle, digest, archive}`, `route` `{port, bind, path, name,
//!   protocol}`, `forward` `[{path, to, port}]` and out ports `{name, direction: out, kind: use, to,
//!   port, exposed_by}` in place of `image` and served `ports`; a `service` with `package` `{kind:
//!   build_context, archive, build}` in place of `image`, or with a need `{contract:
//!   container_registry, image, digest, tag}` in place of `image` (docs/layers.md § Container
//!   registry, § Image build, § 5 Frontends); `workloads` of `kind: process` (a program on its
//!   scope's host; `shape`, `command`, `environment`, `isolation`, `run_as` `{user: <name> |
//!   deployer}`, required under isolation `none`, `upgrade` `restart | {reload: {signal,
//!   new_pid?}}`, `limits`, `priority`, `stop`, `prestart`, `restart`, `environment_files` and
//!   `per: <scope>` (`${instance}` in its words); a path may start with `${runtime_dir}/` or
//!   `${home}/` under `run_as` `deployer`; docs/layers.md § Hosts);
//!   `resources` (layer 4; `kind: volume`, `access`, `size`, `sharing`, `mount`) and `actors`
//!   (layer 13; `kind`, `external`), and `group` (layer 9; `summary` and `in` only, no runtime
//!   meaning: every generator reads the architecture with its groups stripped, `arch::groups`);
//! - an external part: `external: true`, never deployed, with `reach` `{address}` or `{name}`
//!   when declared; a principal is an `actors` part, any other keeps its source block;
//! - containment: `in: <scope part>` on a workload (or `in: <group>` in a scope: the scope is the
//!   innermost one), `in` on a group (a scope or another group) and on a scope (a group), no cycle;
//!   `per: <workload part>` on a volume (one copy
//!   per instance), `per: <scope part>` on a process (one process per instance of the scope);
//! - `links`: `{from, to, carries, protocol, data, source}` (`protocol` when the source names a
//!   transport; `data: push | pull | both` when the link moves the data set it carries; `to_port`
//!   a port of `to` by name, or a TCP port by the number callers name, its `published`);
//!   `border`: names of parts;
//! - `source` on the document and on every part and link: `{format, digest, path}`
//!   (`story:source-field`);
//! - a `workloads` part of `kind: snippet` (`command`, `environment`, `shape`), mapped by
//!   `generate weft` only (`src/generate/weft.rs`).
//!
//! A binding (`generate kubernetes --binding <file>`, layer 10): `{binding, architecture, roles:
//! {<role>: {image, checks: {<step>: <check>}}}, needs: {<contract>: {<name>: {engine}}},
//! image_build: {provider, images: {<part>: <name>@sha256:<digest>}}, frontend: {lowering: files |
//! image, root?, args?}, images: {static_server: <ref>@sha256:<digest>}, target: {registry,
//! images}}` (`frontend` and `images`: a frontend's web bundle served as files by a static-file
//! server, `src/generate/files.rs`); `ess_runtime: {<part>: {image, port, files: {directory} |
//! {image}, configuration?, trusted_caller: {caller_header, secret_header, secret, key?}}}`,
//! the runtime of an `ess_system` part, a directory relative to the binding file
//! (`src/generate/ess.rs`);
//! it names the runtime of a role, the engine of a need, the image an `image_build` provider built
//! for a part, and the target's registry (`<host[:port]/prefix>`) and image store (`registry` or
//! `local`, over a bundle's `target.images`) for one deployment, and changes nothing in the
//! architecture. `local_images: {<part>: <name>:<tag>}` names the image of a workload the
//! architecture gives none, by tag alone, on a target whose images are local (`target.images:
//! local` or `--image-pull never`); from a bundle it is each unit whose code names such an image
//! (an architecture image names its digest, `image_digest_missing`). `systemd: {<unit>:
//! {<section>: {<key>: <value> | [<value>...]}}}` passes
//! settings the architecture has no construct for to a unit `generate systemd` writes; each is
//! listed as unmodelled (`docs/layers.md` § systemd units). `sessions: [{part, port, transport,
//! codecs?}]` and `certificates: {<endpoint>: entry-point | <certificate>}` are read by `check
//! --binding` (`src/arch/binding.rs`, `docs/layers.md` § 5 Bindings in the check). `programs:
//! {<part>: {command: [<argv>...], environment?: {<NAME>: <string>}, environment_files?:
//! [<path>...]}}` gives a process or a
//! snippet the program the architecture names none for, and a service or an agent its
//! `environment` alone; `check --binding` holds it to its rules, and `generate weft`, `generate
//! systemd` and `generate kubernetes` check against the binding first and apply it to the parts
//! (`arch::apply_programs`, `docs/layers/hosts.md` § Programs). The accepted
//! kinds and roles are `translation/accepts.yaml`, compiled in.
//!
//! Coverage (`cloudspec-coverage/1`): every object of the input mapped, mapped with loss,
//! refused by rule or not expressed (left out with its reason, the run going on); a refused
//! object stops the run with exit 1. The output is deterministic: the
//! same input gives the same bytes. `generate kubernetes` and `generate systemd` write it at
//! `--coverage`, else beside the output directory as `<dir>.coverage.json`, and `check kubernetes`
//! reads it there: `kubectl apply -f <dir>` applies every file of the directory. Beside it as
//! `<dir>.placeholders.json`, `generate kubernetes` lists each placeholder of an address resolved
//! at apply time it wrote (`cloudspec-placeholders/1`), and `check kubernetes` reads it there.

mod accepts;
mod arch;
mod check;
mod config;
mod contracts;
mod cover;
mod generate;
mod kpi;
mod marked;
mod reference;
mod render;
mod runtime;
mod simulate;
mod translate;
mod yaml;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde_norway::{Mapping, Value};

const USAGE: &str = "usage:
  cloudspec translate agenticspec --from <bundle> --out <architecture.yaml> [--coverage <file>]
  cloudspec translate kubernetes --from <directory> --out <architecture.yaml> [--coverage <file>]
      [--namespace <name>] [--node-group-label <key>]... [--pools <architecture>] [--strict-pools]
      [--scope-tolerations <pods|admission>]
      [--fail-on <rule>]...
  cloudspec generate kubernetes --from <bundle-or-architecture> --out <dir>
      [--image-pull <always|if-not-present|never>] [--image-tag <unit>=<tag>]... [--binding <file>]
      [--coverage <file>]
  cloudspec generate weft --from <bundle-or-architecture> [--binding <file>] --out <submission.json>
  cloudspec generate systemd --from <bundle-or-architecture> --out <dir> [--scope <scope>]
      [--binding <file>] [--coverage <file>]
  cloudspec check kubernetes --dir <dir> --declared <bundle-or-architecture> [--binding <file>]
      [--coverage <file>] [--cluster-host <cidr>]
  cloudspec render html --from <bundle-or-architecture> [--coverage <coverage.json>]
      [--check <check.json>] [--binding <file>] --out <page.html> [--model <model.json>]
      [--embeddable]
  cloudspec check [--json] [--strict] [--load <profile>] [--binding <file>] [--known <file>]
      [--repositories <dir>] <architecture-or-contract>...
  cloudspec check --json [--strict] [--known <file>] [--repositories <dir>] --batch
      [--binding-beside] <architecture-or-contract>...
  cloudspec simulate --load <profile> --seed <n> [--json] [--detail] <architecture>
  cloudspec simulate --load <profile> --seed <n> [--json] [--detail] --batch <architecture>...
  cloudspec compare --measured <snapshot> --simulated <simulate.json> [--tolerance <file>]
      [--seed <n>] [--json]
  cloudspec ports [--json] [--binding <file>] <bundle-or-architecture>
  cloudspec format --ir <blocks-ir.json> --table <table.yaml> --ports <ports.yaml> --out <format.json>
  cloudspec reference --ir <blocks-ir.json> --blocks <dir> --contracts <dir> --format <format.json> --out <dir> [--source-base <url>] [--page-bound <elements>]";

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
        ["translate", "kubernetes"] => translate_kubernetes_cmd(rest),
        ["generate", "kubernetes"] => generate_cmd(rest),
        ["generate", "weft"] => generate::weft::run(rest),
        ["generate", "systemd"] => systemd_cmd(rest),
        ["check", "kubernetes"] => check_cmd(rest),
        ["check", ..] => arch::cmd(&args[1..]),
        ["format", ..] => arch::format::cmd(&args[1..]),
        ["reference", ..] => reference::cmd(&args[1..]),
        ["ports", ..] => runtime::cmd(&args[1..]),
        ["render", "html"] => render_cmd(rest),
        ["simulate", ..] => simulate::cmd(&args[1..]),
        ["compare", ..] => kpi::compare::cmd(args),
        _ => Err(USAGE.into()),
    }
}

fn read_json(path: &str) -> Result<serde_json::Value, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("{path}: {e}"))
}

fn render_cmd(args: &[String]) -> Result<ExitCode, String> {
    let from = need(args, "--from")?;
    let out = PathBuf::from(need(args, "--out")?);
    let mut steps = Vec::new();
    let (arch, _, _) = architecture(&from, &mut steps)?;
    let valid = checked(&from, &arch, steps.last_mut())?;
    if cover::report_refused(&steps) || !valid {
        return Ok(ExitCode::from(1));
    }
    let coverage = match flag(args, "--coverage") {
        Some(p) => Some(read_json(&p)?),
        None if !steps.is_empty() => Some(cover::to_json(&steps)?),
        None => None,
    };
    let check = flag(args, "--check").map(|p| read_json(&p)).transpose()?;
    let binding = flag(args, "--binding")
        .map(|p| yaml::load(Path::new(&p)).map(|(v, _)| v))
        .transpose()?;
    let page = render::map::page(
        &arch,
        &render::map::Inputs {
            coverage: coverage.as_ref(),
            check: check.as_ref(),
            binding: binding.as_ref(),
        },
    );
    page.check()
        .map_err(|e| format!("render: the page model is refused: {e}"))?;
    if let Some(m) = flag(args, "--model") {
        let mut text = serde_json::to_string_pretty(&page).map_err(|e| e.to_string())?;
        text.push('\n');
        std::fs::write(&m, text).map_err(|e| format!("{m}: {e}"))?;
    }
    let mut html = render::render(&page);
    if args.iter().any(|a| a == "--embeddable") {
        html = render::embed::embeddable(&html)?;
    }
    std::fs::write(&out, html).map_err(|e| format!("{}: {e}", out.display()))?;
    Ok(ExitCode::SUCCESS)
}

/// The coverage report of a translation: `--coverage`, else `<stem>.coverage.json` beside the
/// architecture.
fn translation_coverage(args: &[String], out: &Path) -> PathBuf {
    flag(args, "--coverage")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let stem = out
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("architecture");
            out.with_file_name(format!("{stem}.coverage.json"))
        })
}

/// Check a translated architecture, write its coverage, and the architecture unless an object
/// was refused. `partial`: the translator left each refused object out of the architecture, so
/// it is written when the check passes; the exit is 1 all the same. A result the check refuses
/// as a whole writes no architecture, and the run says so on stderr. A run that writes no
/// architecture removes the one an earlier run left at `out`, so no reader takes an old
/// architecture for the answer (`story:translate-strict-pools`). A refusal by a rule of
/// `fail_on` makes the exit 3 instead of 1, after the same writes (`story:translate-fail-on`).
fn write_translation(
    out: &Path,
    cov: &Path,
    arch: &Value,
    mut step: cover::Step,
    partial: bool,
    fail_on: &[String],
) -> Result<ExitCode, String> {
    let valid = checked(&out.to_string_lossy(), arch, Some(&mut step))?;
    let steps = [step];
    cover::write(cov, &steps)?;
    let refused = cover::report_refused(&steps);
    let failed = steps
        .iter()
        .flat_map(cover::Step::refused)
        .any(|e| e.rule.as_ref().is_some_and(|r| fail_on.contains(r)));
    let refused_code = ExitCode::from(if failed { 3 } else { 1 });
    if !valid {
        eprintln!(
            "no architecture written: the check refuses the translated architecture as a whole ({})",
            out.display()
        );
    }
    if refused && !(partial && valid) {
        if out.is_file() {
            std::fs::remove_file(out).map_err(|e| format!("{}: {e}", out.display()))?;
            eprintln!(
                "removed the architecture an earlier run left at {}",
                out.display()
            );
        }
        return Ok(refused_code);
    }
    std::fs::write(out, yaml::to_string(arch)?).map_err(|e| format!("{}: {e}", out.display()))?;
    Ok(if refused {
        refused_code
    } else {
        ExitCode::SUCCESS
    })
}

/// The rules of `--fail-on <rule>` (repeatable), each one translate kubernetes can refuse with:
/// a rule of the translator or of the architecture check. Any other is a usage error before the
/// run, listing the rules it can emit.
fn fail_on_rules(args: &[String]) -> Result<Vec<String>, String> {
    if args.last().is_some_and(|a| a == "--fail-on") {
        return Err(format!("--fail-on <rule>\n{USAGE}"));
    }
    let emits: std::collections::BTreeSet<&str> = translate::kubernetes::REFUSALS
        .iter()
        .chain(arch::RULES.iter())
        .copied()
        .collect();
    let mut rules = Vec::new();
    for w in args.windows(2).filter(|w| w[0] == "--fail-on") {
        let rule = &w[1];
        if rule.is_empty() || rule.starts_with("--") {
            return Err(format!("--fail-on <rule>\n{USAGE}"));
        }
        if !emits.contains(rule.as_str()) {
            return Err(format!(
                "--fail-on {rule}: translate kubernetes never refuses with this rule\nrules it can emit: {}",
                emits.iter().copied().collect::<Vec<_>>().join(", ")
            ));
        }
        rules.push(rule.clone());
    }
    Ok(rules)
}

/// `translate kubernetes`: the rendered manifests of a directory; the architecture is named after
/// the directory. A refused object is left out: the architecture is written without it, and the
/// exit is 1, or 3 when a rule of `--fail-on` (or `pool_undeclared` under `--strict-pools`)
/// refused it.
fn translate_kubernetes_cmd(args: &[String]) -> Result<ExitCode, String> {
    let from = PathBuf::from(need(args, "--from")?);
    let out = PathBuf::from(need(args, "--out")?);
    let cov = translation_coverage(args, &out);
    let mut fail_on = fail_on_rules(args)?;
    let mut opts = translate::kubernetes::Options::default();
    if let Some(ns) = flag(args, "--namespace") {
        if ns.is_empty() || ns.starts_with("--") {
            return Err(format!("--namespace <name>\n{USAGE}"));
        }
        opts.namespace = ns;
    }
    for w in args.windows(2).filter(|w| w[0] == "--node-group-label") {
        if w[1].is_empty() || w[1].starts_with("--") {
            return Err(format!("--node-group-label <key>\n{USAGE}"));
        }
        opts.node_group_labels.push(w[1].clone());
    }
    if let Some(file) = flag(args, "--pools") {
        if file.is_empty() || file.starts_with("--") {
            return Err(format!("--pools <architecture>\n{USAGE}"));
        }
        opts.pools = Some(label_values(&file)?);
    }
    if args.iter().any(|a| a == "--strict-pools") {
        if opts.pools.is_none() {
            return Err(format!(
                "--strict-pools needs --pools <architecture>: without the pools no value is undeclared\n{USAGE}"
            ));
        }
        opts.strict_pools = true;
        fail_on.push("pool_undeclared".into());
    }
    if args.iter().any(|a| a == "--scope-tolerations") {
        match flag(args, "--scope-tolerations").as_deref() {
            Some("pods") => {}
            Some("admission") => {
                let Some(file) = flag(args, "--pools") else {
                    return Err(format!(
                        "--scope-tolerations admission needs --pools <architecture>: the scope's tolerations are those of its scope there\n{USAGE}"
                    ));
                };
                opts.site_tolerations = Some(site_tolerations(&file)?);
            }
            _ => return Err(format!("--scope-tolerations <pods|admission>\n{USAGE}")),
        }
    }
    let (objs, digest) = translate::kubernetes::read(&from, &opts)?;
    let name = from
        .canonicalize()
        .map_err(|e| format!("{}: {e}", from.display()))?
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "architecture".into());
    let (arch, step) = translate::kubernetes::translate(&name, &objs, &digest, &opts)?;
    write_translation(&out, &cov, &arch, step, true, &fail_on)
}

/// The node pools of the architecture `--pools` names, as (label value, pool name)
/// (`story:pool-label-value`): each `node_pool` part, selected by its `label_value`, else its
/// name. The architecture check runs on it first, and a violation is a usage error.
fn label_values(file: &str) -> Result<Vec<(String, String)>, String> {
    let (doc, _) = yaml::load(Path::new(file))?;
    let report = arch::report(file, &doc);
    if !report.valid {
        let why: Vec<String> = report
            .violations
            .iter()
            .flatten()
            .map(|v| format!("{} ({})", v.message, v.rule))
            .chain(report.error.clone())
            .collect();
        return Err(format!(
            "--pools {file}: not a valid architecture: {}",
            why.join("; ")
        ));
    }
    let doc = marked::unmark(&doc);
    Ok(yaml::entries(doc.get("parts"))
        .into_iter()
        .filter(|(_, p)| arch::pools::is_pool(p))
        .map(|(n, p)| (arch::pools::label_of(n, p).to_owned(), n.to_owned()))
        .collect())
}

/// The tolerations of each scope part of the architecture `--pools` names, by scope name
/// (`--scope-tolerations admission`, `story:scope-tolerations`): a scope without any is left out.
/// [`label_values`] has checked the architecture.
fn site_tolerations(file: &str) -> Result<Vec<(String, Vec<Value>)>, String> {
    let (doc, _) = yaml::load(Path::new(file))?;
    let doc = marked::unmark(&doc);
    Ok(yaml::entries(doc.get("parts"))
        .into_iter()
        .filter(|(_, p)| arch::format::block_of(p) == Some("scope"))
        .map(|(n, p)| (n.to_owned(), yaml::seq(p.get("tolerations")).to_vec()))
        .filter(|(_, t)| !t.is_empty())
        .collect())
}

fn translate_cmd(args: &[String]) -> Result<ExitCode, String> {
    let from = need(args, "--from")?;
    let out = PathBuf::from(need(args, "--out")?);
    let cov = translation_coverage(args, &out);
    let (bundle, _) = yaml::load(Path::new(&from))?;
    let (arch, step) = translate::translate(&bundle)?;
    write_translation(&out, &cov, &arch, step, false, &[])
}

/// The architecture check on the architecture a command reads or writes. On a violation the
/// check's report is printed and each violation becomes a refused entry of `step` (the
/// translation that wrote the architecture), by rule name; false then.
fn checked(file: &str, arch: &Value, step: Option<&mut cover::Step>) -> Result<bool, String> {
    checked_bound(file, arch, None, step)
}

/// [`checked`], against the binding `binding` (its file and document) when one is given, as
/// `check --binding` checks it: a generator that applies the binding's programs reads only
/// programs the check admits.
fn checked_bound(
    file: &str,
    arch: &Value,
    binding: Option<(&str, &Value)>,
    step: Option<&mut cover::Step>,
) -> Result<bool, String> {
    let report = arch::report_against(file, arch, false, None, binding, None);
    if report.valid {
        return Ok(true);
    }
    arch::print_json(std::slice::from_ref(&report))?;
    if let Some(s) = step {
        arch::refuse(&report, s);
    }
    Ok(false)
}

/// An architecture from a file: as it is, or translated in memory from a bundle. The text is the
/// architecture's bytes, whose digest is the source digest of the generator step. The third value
/// is a bundle's `target.images`, a target fact the architecture does not hold.
fn architecture(
    path: &str,
    steps: &mut Vec<cover::Step>,
) -> Result<(Value, String, Option<String>), String> {
    let (doc, text) = yaml::load(Path::new(path))?;
    match yaml::str_at(&doc, &["format"]) {
        Some(translate::FORMAT) => {
            let (arch, step) = translate::translate(&doc)?;
            steps.push(step);
            let text = yaml::to_string(&arch)?;
            let images = translate::images(&doc).ok().flatten().map(Into::into);
            Ok((arch, text, images))
        }
        // A retired version is read too, so the check refuses it by its rule (`format_retired`).
        Some(generate::FORMAT | arch::RETIRED) => Ok((doc, text, None)),
        other => Err(format!(
            "{path}: format {other:?} is neither {} nor {}",
            translate::FORMAT,
            generate::FORMAT
        )),
    }
}

/// The image pull policy: `--image-pull` wins over the bundle's `target.images`; with neither,
/// no field is written.
fn pull(
    flag_value: Option<&str>,
    images: Option<(&str, &str)>,
    tags: BTreeMap<String, String>,
    registry: Option<(String, String)>,
) -> Result<generate::Pull, String> {
    let (policy, object, note) = match (flag_value, images) {
        (Some(v), _) => {
            let policy = match v {
                "always" => "Always",
                "if-not-present" => "IfNotPresent",
                "never" => "Never",
                _ => return Err(format!("--image-pull: always, if-not-present or never\n{USAGE}")),
            };
            (Some(policy), "--image-pull", format!("decided by --image-pull {v}"))
        }
        (None, Some((i, from))) => (
            (i == "local").then_some("Never"),
            from,
            format!("decided by the binding's target.images ({i}): local images are never pulled, registry images get no field"),
        ),
        (None, None) => (
            None,
            "image_pull",
            "not declared (no --image-pull, no target.images): no imagePullPolicy written".into(),
        ),
    };
    Ok(generate::Pull {
        policy,
        object: object.into(),
        note,
        tags,
        registry,
    })
}

/// The target's facts a `--binding` file may give (`target.images`, `target.registry`), else the
/// bundle's binding (`binding.document.target.<key>`): the value and the object it came from.
fn target_fact(
    file: Option<&Value>,
    source: &Value,
    key: &str,
) -> Result<Option<(String, String)>, String> {
    let given = file
        .and_then(|f| yaml::at(f, &["target", key]))
        .map(|v| (v, format!("binding.target.{key}")))
        .or_else(|| {
            yaml::at(source, &["binding", "document", "target", key])
                .filter(|_| yaml::str_at(source, &["format"]) == Some(translate::FORMAT))
                .map(|v| (v, format!("binding.document.target.{key}")))
        });
    let Some((v, from)) = given else {
        return Ok(None);
    };
    let x = v.as_str().ok_or(format!("{from}: a string"))?.to_owned();
    let ok = match key {
        "images" => matches!(x.as_str(), "registry" | "local"),
        _ => !x.is_empty() && !x.ends_with('/') && !x.contains(['@', ' ']) && !x.contains("://"),
    };
    if !ok {
        return Err(match key {
            "images" => format!("{from}: known values: registry, local"),
            _ => format!("{from}: a registry is <host[:port]/prefix>, with no scheme, digest or trailing slash"),
        });
    }
    Ok(Some((x, from)))
}

/// Every `--image-tag <unit>=<tag>`, by unit.
fn image_tags(args: &[String]) -> Result<BTreeMap<String, String>, String> {
    let mut tags = BTreeMap::new();
    for w in args.windows(2).filter(|w| w[0] == "--image-tag") {
        match w[1].split_once('=') {
            Some((u, t)) if !u.is_empty() && !t.is_empty() => {
                tags.insert(u.to_owned(), t.to_owned());
            }
            _ => return Err(format!("--image-tag: <unit>=<tag>\n{USAGE}")),
        }
    }
    Ok(tags)
}

/// The coverage report of an output directory: `--coverage`, else `<dir>.coverage.json` beside
/// the directory, never inside it (`kubectl apply -f <dir>` reads every `.json` file there). A
/// directory given as `.` or `..` is named by its canonical path, so it must exist.
fn coverage_path(args: &[String], dir: &Path) -> Result<PathBuf, String> {
    if let Some(p) = flag(args, "--coverage") {
        return Ok(PathBuf::from(p));
    }
    beside_dir(dir, ".coverage.json")
}

/// The list of placeholders of addresses resolved at apply time, beside the output directory:
/// `<dir>.placeholders.json` (`story:binding-address-resolved-at-apply`).
fn placeholders_path(dir: &Path) -> Result<PathBuf, String> {
    beside_dir(dir, ".placeholders.json")
}

/// The file `<dir><suffix>` beside the directory `dir`.
fn beside_dir(dir: &Path, suffix: &str) -> Result<PathBuf, String> {
    let dir = if dir.file_name().is_some() {
        dir.to_owned()
    } else {
        dir.canonicalize()
            .map_err(|e| format!("{}: {e}", dir.display()))?
    };
    let mut file = dir
        .file_name()
        .ok_or(format!(
            "{}: the directory has no name to put the coverage beside; name it with --coverage <file>",
            dir.display()
        ))?
        .to_owned();
    file.push(suffix);
    Ok(dir.with_file_name(file))
}

/// Write the coverage report, creating its directory.
fn write_coverage(path: &Path, steps: &[cover::Step]) -> Result<(), String> {
    if let Some(d) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    cover::write(path, steps)
}

/// A run refused before any step: no report of an earlier run stays at the path.
fn remove_coverage(path: &Path) -> Result<(), String> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            Err(format!("{}: {e}", path.display()))
        }
        _ => Ok(()),
    }
}

fn generate_cmd(args: &[String]) -> Result<ExitCode, String> {
    let from = need(args, "--from")?;
    let out = PathBuf::from(need(args, "--out")?);
    let image_pull = flag(args, "--image-pull");
    let tags = image_tags(args)?;
    pull(image_pull.as_deref(), None, BTreeMap::new(), None)?;
    if out.read_dir().is_ok_and(|mut d| d.next().is_some()) {
        return Err(format!(
            "{}: the output directory is not empty",
            out.display()
        ));
    }
    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    let cov = coverage_path(args, &out)?;
    let mut steps = Vec::new();
    let (arch, text, _) = architecture(&from, &mut steps)?;
    let file = binding_file(args)?;
    let bound = file.as_ref().map(|(f, b)| (f.as_str(), b));
    let valid = checked_bound(&from, &arch, bound, steps.last_mut())?;
    if !valid || steps.iter().any(|s| s.refused().next().is_some()) {
        if steps.is_empty() {
            remove_coverage(&cov)?;
        } else {
            write_coverage(&cov, &steps)?;
        }
        cover::report_refused(&steps);
        return Ok(ExitCode::from(1));
    }
    // The values a search may change, before they are put in place.
    let marked_arch = arch.clone();
    // Groups have no runtime meaning: the generator reads the architecture without them.
    let arch = arch::groups::ungrouped(&marked::unmark(&arch));
    for u in tags.keys() {
        if arch::format::block_of(&arch["parts"][u.as_str()]) != Some("workloads") {
            return Err(format!(
                "--image-tag: {u} is no workload of the architecture"
            ));
        }
    }
    let source = yaml::load(Path::new(&from))?.0;
    let mut net = generate::network::target(&source)?;
    let file = file.map(|(_, b)| b);
    let images = target_fact(file.as_ref(), &source, "images")?;
    let registry = target_fact(file.as_ref(), &source, "registry")?;
    let pull = pull(
        image_pull.as_deref(),
        images.as_ref().map(|(v, o)| (v.as_str(), o.as_str())),
        tags,
        registry,
    )?;
    let binding = binding(&source, file, &arch)?;
    net.addresses = generate::network::addresses(binding.as_ref());
    net.pods = generate::network::host_pods(binding.as_ref());
    net.ess_ports = generate::network::ess_ports(binding.as_ref());
    let files = source
        .get("files")
        .filter(|_| yaml::str_at(&source, &["format"]) == Some(translate::FORMAT));
    // A directory the binding names (`ess_runtime.<part>.files.directory`) is relative to it.
    let base = flag(args, "--binding").map(|p| match Path::new(&p).parent() {
        Some(d) if !d.as_os_str().is_empty() => d.to_owned(),
        _ => PathBuf::from("."),
    });
    // The programs of the binding on the parts: a service or an agent takes its environment.
    let (arch, given) = arch::apply_programs(&arch, binding.as_ref());
    let (manifests, mut step) = generate::generate(
        &arch,
        &yaml::sha256(text.as_bytes()),
        &pull,
        &net,
        binding.as_ref(),
        files,
        base.as_deref(),
    )?;
    step.given_by_binding(&given);
    generate::ess::varied(&mut step, &marked_arch, binding.as_ref());
    runtime::refuse_unserved(&mut step, "kubernetes", &arch, binding.as_ref());
    steps.push(step);
    write_coverage(&cov, &steps)?;
    if cover::report_refused(&steps) {
        return Ok(ExitCode::from(1));
    }
    let mut texts = Vec::new();
    for m in &manifests {
        let path = out.join(&m.file);
        let text = yaml::to_string(&m.doc)?;
        std::fs::write(&path, &text).map_err(|e| format!("{}: {e}", path.display()))?;
        texts.push(text);
    }
    // The placeholders of addresses resolved at apply time, listed beside the directory.
    let list = placeholders_path(&out)?;
    match generate::network::placeholder_list(&net.addresses, texts.iter().map(String::as_str)) {
        Some(l) => std::fs::write(
            &list,
            serde_json::to_string_pretty(&l).map_err(|e| e.to_string())? + "\n",
        )
        .map_err(|e| format!("{}: {e}", list.display()))?,
        None => remove_coverage(&list)?,
    }
    print_check(&check::check_dir(
        &out,
        &cov,
        &list,
        &arch,
        &net.addresses,
        &net.pods,
        false,
        binding.as_ref(),
    )?)
}

/// `generate systemd`: the architecture check first (on a violation, or a refused translation of
/// a bundle, no unit is written); then the units of one scope, written even when other parts are
/// refused, with exit 1 when one is.
fn systemd_cmd(args: &[String]) -> Result<ExitCode, String> {
    let from = need(args, "--from")?;
    let out = PathBuf::from(need(args, "--out")?);
    let scope = flag(args, "--scope");
    if out.read_dir().is_ok_and(|mut d| d.next().is_some()) {
        return Err(format!(
            "{}: the output directory is not empty",
            out.display()
        ));
    }
    let file = binding_file(args)?;
    let binding = file.as_ref().map(|(_, b)| b.clone());
    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    let cov = coverage_path(args, &out)?;
    let mut steps = Vec::new();
    let (arch, text, _) = architecture(&from, &mut steps)?;
    let bound = file.as_ref().map(|(f, b)| (f.as_str(), b));
    let valid = checked_bound(&from, &arch, bound, steps.last_mut())?;
    if !valid || steps.iter().any(|s| s.refused().next().is_some()) {
        if steps.is_empty() {
            remove_coverage(&cov)?;
        } else {
            write_coverage(&cov, &steps)?;
        }
        cover::report_refused(&steps);
        return Ok(ExitCode::from(1));
    }
    // Groups have no runtime meaning: the generator reads the architecture without them.
    let arch = arch::groups::ungrouped(&marked::unmark(&arch));
    let (arch, given) = arch::apply_programs(&arch, binding.as_ref());
    let (units, mut step) = generate::systemd::generate(
        &arch,
        &yaml::sha256(text.as_bytes()),
        scope.as_deref(),
        binding.as_ref(),
    )?;
    step.given_by_binding(&given);
    runtime::refuse_unserved(&mut step, "systemd", &arch, binding.as_ref());
    steps.push(step);
    for u in &units {
        let path = out.join(&u.file);
        if let Some(d) = path.parent() {
            std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
        }
        std::fs::write(&path, &u.text).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    write_coverage(&cov, &steps)?;
    Ok(if cover::report_refused(&steps) {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    })
}

/// The `--binding` file, its path and what it holds, when given; it must be a mapping.
fn binding_file(args: &[String]) -> Result<Option<(String, Value)>, String> {
    let Some(p) = flag(args, "--binding") else {
        return Ok(None);
    };
    let (v, _) = yaml::load(Path::new(&p))?;
    if v.as_mapping().is_none() {
        return Err(format!("{p}: the binding is not a mapping"));
    }
    Ok(Some((p, v)))
}

/// The binding the generator reads: the `--binding` file, where the runtime of each role an agent
/// workload names is taken from the bundle first (`runtimes.<role>`, else the binding's
/// `runtimes.<role>`), with the member it came from as `source`, the local image of each unit
/// whose code names one by tag alone (`local_images.<unit>`), and the bundle's
/// `target.ingress` where the file states none. `None`: no binding at all.
fn binding(source: &Value, file: Option<Value>, arch: &Value) -> Result<Option<Value>, String> {
    let had_file = file.is_some();
    let mut root = match file {
        Some(Value::Mapping(m)) => m,
        Some(_) => return Err("--binding: the file is not a mapping".into()),
        None => Mapping::new(),
    };
    let s = |x: &str| Value::String(x.to_owned());
    if yaml::str_at(source, &["format"]) == Some(translate::FORMAT) {
        // How the cluster serves Ingress objects: the file's `target.ingress`, else the bundle's.
        if let Some(v) = yaml::at(source, &["binding", "document", "target", "ingress"]) {
            let target = root
                .entry(s("target"))
                .or_insert_with(|| Value::Mapping(Mapping::new()));
            let Value::Mapping(target) = target else {
                return Err("--binding: target is not a mapping".into());
            };
            target.entry(s("ingress")).or_insert_with(|| v.clone());
        }
        let local = translate::local_images(source);
        if !local.is_empty() {
            let images = root
                .entry(s("local_images"))
                .or_insert_with(|| Value::Mapping(Mapping::new()));
            let Value::Mapping(images) = images else {
                return Err("--binding: local_images is not a mapping".into());
            };
            for (unit, image) in local {
                images.insert(s(&unit), s(&image));
            }
        }
        // The roles a workload runs by (`package.runtime.role`) and those its role checks name.
        let roles: std::collections::BTreeSet<&str> = yaml::entries(arch.get("parts"))
            .into_iter()
            .flat_map(|(_, p)| {
                yaml::str_at(p, &["package", "runtime", "role"])
                    .into_iter()
                    .chain(generate::check_roles(p))
            })
            .collect();
        for role in roles {
            let Some((image, from, entry)) = translate::role_runtime(source, role) else {
                continue;
            };
            let mut m = Mapping::new();
            m.insert(s("image"), s(&image));
            m.insert(s("source"), s(&format!("{from} (runtimes.{role})")));
            let file_checks = root
                .get("roles")
                .and_then(|r| r.get(role))
                .and_then(|r| r.get("checks"))
                .cloned();
            let checks = entry.get("checks").cloned().or(file_checks);
            if let Some(c) = checks {
                m.insert(s("checks"), c);
            }
            let roles = root
                .entry(s("roles"))
                .or_insert_with(|| Value::Mapping(Mapping::new()));
            match roles {
                Value::Mapping(r) => {
                    r.insert(s(role), Value::Mapping(m));
                }
                _ => return Err("--binding: roles is not a mapping".into()),
            }
        }
    }
    Ok((had_file || !root.is_empty()).then_some(Value::Mapping(root)))
}

fn check_cmd(args: &[String]) -> Result<ExitCode, String> {
    let dir = PathBuf::from(need(args, "--dir")?);
    let declared = need(args, "--declared")?;
    let cov = coverage_path(args, &dir)?;
    let (arch, _, _) = architecture(&declared, &mut Vec::new())?;
    let arch = arch::groups::ungrouped(&marked::unmark(&arch));
    let file = binding_file(args)?;
    let addresses = generate::network::addresses(file.as_ref().map(|(_, b)| b));
    let pods = generate::network::host_pods(file.as_ref().map(|(_, b)| b));
    // After the apply step: the address it put in place of each placeholder.
    let applied = flag(args, "--cluster-host");
    let addresses = match applied.as_deref() {
        None => addresses,
        Some(c) => match generate::network::block(c).filter(|b| !b.ends_with("/0")) {
            Some(b) => generate::network::resolved(&addresses, &b),
            None => {
                return Err(format!(
                    "--cluster-host: {c} is no CIDR, or is every address (a prefix length of 0): the address of the host the cluster runs on, as the apply step put it in place (192.0.2.10/32)"
                ))
            }
        },
    };
    let list = placeholders_path(&dir)?;
    // The binding as `generate kubernetes` reads it: the file, and the bundle's target.
    let source = yaml::load(Path::new(&declared))?.0;
    let bound = binding(&source, file.map(|(_, b)| b), &arch)?;
    print_check(&check::check_dir(
        &dir,
        &cov,
        &list,
        &arch,
        &addresses,
        &pods,
        applied.is_some(),
        bound.as_ref(),
    )?)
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
