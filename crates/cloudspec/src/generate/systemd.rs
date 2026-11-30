//! Outbound generator: `cloudspec-architecture/2` to systemd units, one file per unit, never
//! installed or started (`cloudspec generate systemd`, `story:generate-out-systemd`).
//!
//! The units of one scope are written: the scope `--scope` names, else the one scope that holds a
//! workload. A part in another scope is listed as not selected; the scope's `placement` is only
//! noted (systemd does not choose the host its units are installed on); of a scope of several
//! `pools`, the default, the first, on which every process runs (a process takes no `node`).
//! The classes of a workload's `node.apart` are a loss: the units of a scope are installed on
//! one host (`story:workload-node-separation`).
//!
//! A `workloads` part of kind `process` becomes `<part>.service`: a user unit under `user/` when
//! `run_as.user` is `deployer` (installed in the deploying user's `systemd --user`), else a system
//! unit under `system/` with `User=<name>`. `ExecStart=` is `command`, each word quoted for
//! systemd (a placeholder of the deploying user as its specifier, every other `%` and `$`
//! doubled, a word with blanks, quotes or a backslash in double quotes).
//! Shape `daemon` or `service` (or none) is `Type=exec`, wanted by `default.target` (user) or
//! `multi-user.target` (system); shape `job` is `Type=oneshot` with no `[Install]`: started on
//! demand. `upgrade: {reload: {signal}}` adds `ExecReload=/bin/kill -<signal> $MAINPID`: the
//! process re-executes in place; with `new_pid: true` it hands over to a successor with another
//! process ID, and `KillMode=process` keeps the successor running when the old process exits.
//!
//! The host settings of a process (`story:systemd-unit-fidelity`): `restart` is `Restart=`,
//! `RestartSec=` and `RestartPreventExitStatus=` (not declared: `Restart=on-failure` on a daemon
//! or service); `stop` is `TimeoutStopSec=` and `KillMode=` (`main` process, `group`
//! control-group, `mixed`); `limits` are `CPUQuota=`, `MemoryMax=` and `LimitNOFILE=`;
//! `priority.cpu` is `CPUWeight=` (20, 100, 1000); each `prestart` command is `ExecStartPre=`
//! (`+` when privileged); each `environment_files` entry is `EnvironmentFile=` (`-` when
//! optional). A process with `per: <scope>` is a template unit `<part>@.service`, one instance
//! per instance of that scope, with `${instance}` as `%i`.
//!
//! `environment` is one `Environment=` line per text variable. A variable from a secret is refused
//! (`environment_secret_no_systemd_form`): systemd hands a credential (`LoadCredential=`) to a
//! process as a file under `$CREDENTIALS_DIRECTORY`, never as a variable, and an `Environment=`
//! line would hold the value.
//!
//! Secrets (`story:secrets-refined`, `docs/secrets.md`): systemd serves the port `secret-store`
//! by the host's credential store under the runtime directory, `%t/credstore/<secret>/<key>`
//! (`/run/credstore` for a system unit, `$XDG_RUNTIME_DIR/credstore` for a user unit), which the
//! runtime serving the port fills; no value is written into a unit. A `secret_files` entry with
//! `key` is `LoadCredential=<secret>_<key>:%t/credstore/<secret>/<key>` and
//! `BindReadOnlyPaths=%d/<secret>_<key>:<path>`; one without `key` (a directory of every key) is
//! refused (`secret_file_no_systemd_form`), since a credential directory loads every key as
//! `<secret>_<key>`. A secret of `secrets` is `LoadCredential=<secret>:%t/credstore/<secret>`, each
//! key a file `$CREDENTIALS_DIRECTORY/<secret>_<key>` (a loss: files, not variables), unless a
//! secret file of the part names it.
//!
//! A `scratch` entry of a process (`story:workload-scratch-directories`) is `RuntimeDirectory=`
//! in memory (at `/run/<rel>` in a system unit, `${runtime_dir}/<rel>` in a user unit) and
//! `StateDirectory=` on disk (at `/var/lib/<rel>` in a system unit; a loss: the directory is
//! kept, never emptied); a `size` is a loss. Any other path, a directory on disk in a user unit
//! and a scratch directory of a process with `per` are refused (`scratch_no_systemd_form`).
//!
//! A `workloads` part of kind `snippet` (one bounded command, shape `job` or none) becomes a
//! oneshot user unit `user/<part>.service` run as the deploying user, with no `[Install]`; a
//! snippet names no user. An environment that is no map of variable names to scalars is refused
//! (`environment_no_systemd_form`).
//!
//! A unix or FIFO port with `activation: socket` becomes `<part>-<port>.socket` with
//! `ListenStream=<path>` or `ListenFIFO=<path>`, `Accept=no`, named by `FileDescriptorName=` and
//! listed in the service's `Sockets=` (socket activation); with `activation: none` (the default)
//! the process creates the path itself and no unit is written. A TCP port, a UDP port, a
//! `tcp_udp` port and a range of UDP ports get no unit: the
//! process binds it. A host directory is `ReadOnlyPaths=` at its own path for `mode: ro`,
//! `BindPaths=` or `BindReadOnlyPaths=` at another; read-write at its own path it is
//! `ReadWritePaths=` only when a protection setting is on. `${runtime_dir}`, `${home}` (a user
//! unit only; the check refuses them elsewhere) and `${instance}` are written as the specifiers
//! `%t`, `%h` and `%i` wherever they stand: in a path, in any word of a command, in an
//! `environment` value. `claims` have no line (loss: a reservation, and a ceiling would cap all
//! the work a daemon runs as its children); a check has no systemd form (loss: systemd has no
//! readiness probe).
//!
//! Refused by name: a workload of kind `service` (`container_no_systemd_form`), `agent`
//! (`agent_no_systemd_form`), `frontend` (`frontend_no_systemd_form`) or `ess_system`
//! (`ess_system_no_systemd_form`), a variable from a secret
//! (`environment_secret_no_systemd_form`), a secret file without `key`
//! (`secret_file_no_systemd_form`), a scratch directory with no such path
//! (`scratch_no_systemd_form`), a `resources` part (`resource_no_systemd_form`),
//! another block (`block_no_systemd_form`), a process with an isolation other than `none`
//! (`isolation_no_systemd_form`), without `run_as` (`run_as_unset`), without `command`
//! (`command_missing`), of another shape (`shape_no_systemd_form`), or whose unit name systemd
//! does not accept (`unit_name_invalid`), `restart` policy `always` on a job
//! (`restart_no_systemd_form`), socket activation on a process with `per`
//! (`socket_per_instance_no_systemd_form`), and a required device of a process by the port it
//! needs (`port_not_served`, port `devices`): a unit reserves no device of its host and wipes
//! none between holders; an optional device is mapped with loss (the process runs without it).
//! Mapped with loss: data links and links between scopes
//! (no network rule is written), egress, contract needs, the border and `parity`.
//!
//! A binding's `systemd: {<unit>: {<section>: {<key>: <value>}}}` passes settings the
//! architecture has no construct for to a unit that is written, each listed as unmodelled; a key
//! written from the architecture is refused (`systemd_setting_modelled`), and so is a setting
//! that is no line of a unit file (`systemd_setting_invalid`) and a unit not written
//! (`systemd_unit_unknown`; a unit of a part in another scope is listed as not selected).
//! `ProtectSystem=` or `ProtectHome=` passed to a service is the protection setting that brings
//! `ReadWritePaths=`. A binding's `programs` reaches this generator applied to the parts already
//! (`arch::apply_programs`, run by `generate systemd` in `main.rs`): its `command` is `ExecStart=`,
//! each variable of its `environment` an `Environment=` line and its `environment_files` are
//! `EnvironmentFile=` lines, as the part's own would be.
//!
//! Unlike the Kubernetes generator, the units that can be written are written when other parts are
//! refused; the run then exits 1.

use serde_norway::Value;

use crate::arch::format::block_of;
use crate::cover::Step;
use crate::yaml::{at, dest, entries, seq, str_at, text};

use super::FORMAT;

pub struct Unit {
    /// The path under the output directory: `user/<name>` or `system/<name>`.
    pub file: String,
    pub text: String,
}

/// The scope a part is in, following `in`.
fn scope_of<'a>(parts: &[(&'a str, &'a Value)], name: &'a str) -> Option<&'a str> {
    crate::arch::scope_of(parts, name)
}

/// A name systemd accepts as the stem of a unit name.
fn unit_name(x: &str) -> bool {
    !x.is_empty()
        && x.len() <= 200
        && x.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | ':'))
}

/// `%` doubled: a value of a unit file with no specifier.
fn plain(x: &str) -> String {
    x.replace('%', "%%")
}

/// The placeholders and the specifiers they become: the deploying user's runtime directory and
/// home (of the user manager), and the instance of a template unit (a workload with `per`; the
/// check refuses `${instance}` elsewhere).
const SPECIFIERS: [(&str, &str); 3] = [
    ("${runtime_dir}", "%t"),
    ("${home}", "%h"),
    ("${instance}", "%i"),
];

/// A value with each placeholder of the deploying user (`${runtime_dir}`, `${home}`) written as
/// its specifier (`%t`, `%h`) wherever it stands, and every other `%` doubled; with `exec` (a word
/// of a command line) every other `$` doubled too (no variable).
fn specified(x: &str, exec: bool) -> String {
    let mut out = String::with_capacity(x.len());
    let mut rest = x;
    'next: while let Some(c) = rest.chars().next() {
        match c {
            '$' => {
                for (p, s) in SPECIFIERS {
                    if let Some(r) = rest.strip_prefix(p) {
                        out.push_str(s);
                        rest = r;
                        continue 'next;
                    }
                }
                out.push_str(if exec { "$$" } else { "$" });
            }
            '%' => out.push_str("%%"),
            c => out.push(c),
        }
        rest = &rest[c.len_utf8()..];
    }
    out
}

/// One word of a command line, quoted for systemd: a placeholder of the deploying user as its
/// specifier, every other `%` and `$` doubled (no other specifier, no variable), a lone `;`
/// escaped, and a word that is empty or holds a blank, a quote, a backslash or a control
/// character, or (`first`) starts with one of systemd's prefixes `@-:+!|`, in double quotes with
/// C escapes.
pub fn quote(word: &str, first: bool) -> String {
    quoted(&specified(word, true), first)
}

/// A word whose `%` and `$` are escaped already, quoted as [`quote`] does.
fn quoted(x: &str, first: bool) -> String {
    let x = x.to_owned();
    if x == ";" {
        return "\\;".into();
    }
    let needs = x.is_empty()
        || x.chars()
            .any(|c| c.is_whitespace() || c.is_control() || matches!(c, '"' | '\'' | '\\'))
        || (first && x.starts_with(['@', '-', ':', '+', '!', '|']));
    if !needs {
        return x;
    }
    let mut out = String::from("\"");
    for c in x.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            c if c.is_control() => out.push_str(&format!("\\x{:02x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A path as a unit file value: `%` doubled, and `${runtime_dir}` and `${home}` (the deploying
/// user's, allowed by the check only under `run_as: deployer`) as the specifiers `%t` and `%h` of
/// the user manager.
fn path(x: &str) -> String {
    specified(x, false)
}

/// A path as one word of a list of paths: [`path`], then quoted.
fn path_word(x: &str) -> String {
    quoted(&path(x), false)
}

/// An `Environment=` assignment: `NAME=value` as one word, a placeholder of the deploying user as
/// its specifier and every other `%` doubled, quoted when it holds a blank, a quote or a backslash
/// (`$` has no meaning in `Environment=`).
fn assignment(name: &str, value: &str) -> String {
    quoted(&specified(&format!("{name}={value}"), false), false)
}

/// A unit file from its sections; a section with no line is left out.
fn file(sections: &[(&str, Vec<String>)]) -> String {
    sections
        .iter()
        .filter(|(_, lines)| !lines.is_empty())
        .map(|(name, lines)| format!("[{name}]\n{}\n", lines.join("\n")))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The keys the generator writes from the architecture, by section: a binding may not set them.
const MODELLED: [(&str, &[&str]); 4] = [
    ("Unit", &["Description", "X-Cloudspec-Source"]),
    (
        "Service",
        &[
            "Type",
            "ExecStart",
            "ExecStartPre",
            "ExecReload",
            "Restart",
            "RestartSec",
            "RestartPreventExitStatus",
            "TimeoutStopSec",
            "KillMode",
            "User",
            "Environment",
            "EnvironmentFile",
            "Sockets",
            "CPUQuota",
            "MemoryMax",
            "LimitNOFILE",
            "CPUWeight",
            "ReadOnlyPaths",
            "ReadWritePaths",
            "BindPaths",
            "BindReadOnlyPaths",
            "RuntimeDirectory",
            "StateDirectory",
        ],
    ),
    (
        "Socket",
        &[
            "ListenStream",
            "ListenFIFO",
            "Accept",
            "FileDescriptorName",
            "Service",
        ],
    ),
    ("Install", &["WantedBy"]),
];

/// The settings a binding passes through for the unit `name` (`binding.systemd.<name>`), as
/// `(section, key, values)`.
fn passed<'a>(binding: Option<&'a Value>, name: &str) -> Vec<(&'a str, &'a str, Vec<&'a Value>)> {
    let unit = binding
        .and_then(|b| b.get("systemd"))
        .and_then(|s| s.get(name));
    entries(unit)
        .into_iter()
        .flat_map(|(section, keys)| {
            entries(Some(keys)).into_iter().map(move |(k, v)| {
                let values = match v {
                    Value::Sequence(xs) => xs.iter().collect(),
                    v => vec![v],
                };
                (section, k, values)
            })
        })
        .collect()
}

/// Whether the binding turns on a protection setting of the service `name` (`ProtectSystem=`,
/// `ProtectHome=`), which makes the host read-only to it: only then does a read-write host
/// directory need `ReadWritePaths=`.
fn protected(binding: Option<&Value>, name: &str) -> bool {
    passed(binding, name).iter().any(|(section, key, values)| {
        *section == "Service"
            && matches!(*key, "ProtectSystem" | "ProtectHome")
            && values.iter().any(|v| {
                !matches!(
                    text(v).as_deref(),
                    Some("no" | "false" | "0" | "off") | None
                )
            })
    })
}

/// A name of a section or a key of a unit file: a letter, then letters, digits and `-`.
fn setting_name(x: &str) -> bool {
    x.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
        && x.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

/// The text of the unit `name` from its sections, with the settings the binding passes through
/// for it (`binding.systemd.<name>.<section>.<key>`): each appended to its section (a new
/// section before `[Install]`), each listed in coverage as unmodelled. A key the generator writes
/// from the architecture is refused (`systemd_setting_modelled`), and so is a name or a value
/// that is no single line of a unit file (`systemd_setting_invalid`).
fn unit_file(
    step: &mut Step,
    binding: Option<&Value>,
    name: &str,
    sections: &[(&str, Vec<String>)],
) -> String {
    let mut sections: Vec<(String, Vec<String>)> = sections
        .iter()
        .map(|(s, l)| ((*s).to_owned(), l.clone()))
        .collect();
    for (section, key, values) in passed(binding, name) {
        let obj = format!("binding.systemd.{name}.{section}.{key}");
        let lines: Option<Vec<String>> = values
            .iter()
            .map(|v| {
                text(v)
                    .filter(|t| !t.contains(['\n', '\r']) && v.as_mapping().is_none())
                    .map(|t| format!("{key}={t}"))
            })
            .collect();
        let Some(lines) = lines.filter(|l| !l.is_empty()) else {
            step.refuse(
                &obj,
                "systemd_setting_invalid",
                "a passed setting is a scalar or a list of scalars, each one line",
            );
            continue;
        };
        if !setting_name(section) || !setting_name(key) {
            step.refuse(
                &obj,
                "systemd_setting_invalid",
                "a section and a key are a letter, then letters, digits and -",
            );
            continue;
        }
        let modelled = MODELLED
            .iter()
            .any(|(s, keys)| *s == section && keys.contains(&key));
        let at = sections.iter().position(|(s, _)| s == section);
        let written = at.is_some_and(|i| {
            sections[i]
                .1
                .iter()
                .any(|l| l.split_once('=').is_some_and(|(k, _)| k == key))
        });
        if modelled || written {
            step.refuse(
                &obj,
                "systemd_setting_modelled",
                &format!("[{section}] {key}= is written from the architecture; declare it there, not in the binding"),
            );
            continue;
        }
        step.mapped(
            &obj,
            &format!("{name} [{section}] {}", lines.join(", ")),
            "unmodelled: passed through by the binding; the architecture has no construct for it",
        );
        match at {
            Some(i) => sections[i].1.extend(lines),
            None => {
                let i = sections
                    .iter()
                    .position(|(s, _)| s == "Install")
                    .unwrap_or(sections.len());
                sections.insert(i, (section.to_owned(), lines));
            }
        }
    }
    let refs: Vec<(&str, Vec<String>)> = sections
        .iter()
        .map(|(s, l)| (s.as_str(), l.clone()))
        .collect();
    file(&refs)
}

/// The scope whose units are written: the one `--scope` names, else the one scope that holds a
/// workload; `None` when no scope holds one. An error when `--scope` names no scope part, or
/// when several scopes hold workloads and none is named.
fn selected<'a>(
    parts: &[(&'a str, &'a Value)],
    scope: Option<&str>,
) -> Result<Option<&'a str>, String> {
    let scopes: Vec<&str> = parts
        .iter()
        .filter(|(_, p)| block_of(p) == Some("scope"))
        .map(|(pn, _)| *pn)
        .collect();
    if let Some(s) = scope {
        return scopes
            .iter()
            .find(|x| **x == s)
            .map(|x| Some(*x))
            .ok_or(format!(
                "--scope {s}: no scope part of that name (scopes: {})",
                scopes.join(", ")
            ));
    }
    let mut holding: Vec<&str> = parts
        .iter()
        .filter(|(_, p)| block_of(p) == Some("workloads"))
        .filter_map(|(pn, _)| scope_of(parts, pn))
        .collect();
    holding.dedup();
    holding.sort_unstable();
    holding.dedup();
    match holding.as_slice() {
        [] => Ok(None),
        [one] => Ok(Some(*one)),
        many => Err(format!(
            "the scopes {} hold workloads, whose units go to different hosts: name one with --scope",
            many.join(", ")
        )),
    }
}

/// The context of the units of one architecture.
struct Ctx<'a> {
    arch: &'a str,
    scope: &'a str,
    digest: &'a str,
}

impl Ctx<'_> {
    fn head(&self, what: &str, object: &str) -> Vec<String> {
        vec![
            format!(
                "Description={} (architecture {}, scope {})",
                plain(what),
                plain(self.arch),
                plain(self.scope)
            ),
            format!(
                "X-Cloudspec-Source={FORMAT} {} {}",
                self.digest,
                plain(object)
            ),
        ]
    }
}

pub fn generate(
    arch: &Value,
    digest: &str,
    scope: Option<&str>,
    binding: Option<&Value>,
) -> Result<(Vec<Unit>, Step), String> {
    if str_at(arch, &["format"]) != Some(FORMAT) {
        return Err(format!("the input is not {FORMAT}"));
    }
    let name = str_at(arch, &["architecture"]).unwrap_or("");
    if let Some(want) = binding.and_then(|b| str_at(b, &["architecture"])) {
        if want != name {
            return Err(format!(
                "the binding is for architecture {want}, the input is {name}"
            ));
        }
    }
    let parts = entries(arch.get("parts"));
    let sel = selected(&parts, scope)?;
    let mut step = Step::new("generate systemd", FORMAT, digest);
    for (r, _) in entries(binding.and_then(|b| b.get("roles"))) {
        step.loss(
            &format!("binding.roles.{r}"),
            None,
            "the runtime of a role runs an agent workload, which has no systemd form",
        );
    }
    let ctx = Ctx {
        arch: name,
        scope: sel.unwrap_or(""),
        digest,
    };
    let other = |pn: &str| -> Option<String> {
        let s = scope_of(&parts, pn)?;
        (Some(s) != sel)
            .then(|| format!("in scope {s}, not selected: its units are written with --scope {s}"))
    };
    let mut out = Vec::new();
    for (pn, p) in &parts {
        let pp = format!("parts.{pn}");
        let block = block_of(p);
        if p.get("external").and_then(Value::as_bool) == Some(true) && block != Some("actors") {
            step.mapped(&pp, "", "an external dependency: never deployed, no unit");
            continue;
        }
        if block == Some("scope") {
            if Some(*pn) == sel {
                step.mapped(&pp, "", "the scope whose units are written");
                if let Some(v) = p.get("placement") {
                    placement(&mut step, pn, v);
                }
            } else {
                step.mapped(
                    &pp,
                    "",
                    &format!("a scope not selected: its units are written with --scope {pn}"),
                );
            }
            continue;
        }
        if let Some(note) = other(pn) {
            step.mapped(&pp, "", &note);
            continue;
        }
        match block {
            Some("workloads") => {
                if sel.is_none() || scope_of(&parts, pn).is_none() {
                    step.refuse(&pp, "scope_missing", "a workload must be `in` a scope part");
                    continue;
                }
                match str_at(p, &["kind"]) {
                    Some("process") => process(&mut step, &mut out, &ctx, pn, p, binding),
                    Some("snippet") => snippet(&mut step, &mut out, &ctx, pn, p, binding),
                    Some("service") => step.refuse(
                        &pp,
                        "container_no_systemd_form",
                        &format!("service workload {pn} runs a container image; a systemd unit runs a host program, and the format gives a service no command"),
                    ),
                    Some("agent") => step.refuse(
                        &pp,
                        "agent_no_systemd_form",
                        &format!("agent workload {pn} runs in the container of its runtime image; a systemd unit runs a host program"),
                    ),
                    Some("frontend") => step.refuse(
                        &pp,
                        "frontend_no_systemd_form",
                        &format!("frontend workload {pn} is a web bundle served from a built image behind an ingress; systemd has no form for either"),
                    ),
                    Some(crate::arch::ess::KIND) => step.refuse(
                        &pp,
                        "ess_system_no_systemd_form",
                        &format!("ess_system workload {pn} is an ESS system run by the runtime bound to its need on ess_runtime; a systemd unit runs a host program, and no runtime that serves ESS systems has a unit yet"),
                    ),
                    k => step.refuse(
                        &pp,
                        "block_no_systemd_form",
                        &format!("a workload of kind {} has no systemd form", k.unwrap_or("(none)")),
                    ),
                }
                apart_loss(&mut step, &pp, p, sel.unwrap_or(""));
            }
            Some("resources") => step.refuse(
                &pp,
                "resource_no_systemd_form",
                "a volume per workload instance has no systemd form; a host directory (volumes on the workload) has",
            ),
            Some("actors") => step.mapped(&pp, "", "an actor: a principal, never deployed, no unit"),
            b => step.refuse(
                &pp,
                "block_no_systemd_form",
                &format!("block {} has no systemd form", b.unwrap_or("(none)")),
            ),
        }
    }
    links(&mut step, arch, &parts, sel);
    for x in seq(arch.get("border")) {
        let b = x.as_str().unwrap_or("");
        step.loss(
            &format!("border.{b}"),
            None,
            "faces outside: systemd exposes nothing; the address the process binds decides",
        );
    }
    for (pp, x) in crate::arch::parities(arch) {
        let list = |k: &str| -> String {
            seq(x.get(k))
                .iter()
                .filter_map(text)
                .collect::<Vec<_>>()
                .join(", ")
        };
        step.loss(
            &pp,
            None,
            &format!(
                "checked by the runtime: work moves between scopes {} only when {} match; systemd has no constraint between hosts",
                list("scopes"),
                list("facts")
            ),
        );
    }
    for (u, _) in entries(binding.and_then(|b| b.get("systemd"))) {
        if out.iter().any(|x| x.file.rsplit('/').next() == Some(u)) {
            continue;
        }
        let stem = u
            .strip_suffix(".service")
            .or_else(|| u.strip_suffix(".socket"))
            .unwrap_or(u);
        let elsewhere = parts.iter().find_map(|(pn, _)| {
            let s = scope_of(&parts, pn).filter(|s| Some(*s) != sel)?;
            let named = stem == *pn
                || stem.strip_suffix('@') == Some(*pn)
                || stem
                    .strip_prefix(*pn)
                    .is_some_and(|r| r.starts_with('-') && u.ends_with(".socket"));
            named.then_some((*pn, s))
        });
        if let Some((pn, s)) = elsewhere {
            step.mapped(
                &format!("binding.systemd.{u}"),
                "",
                &format!("a unit of {pn}, in scope {s}, not selected: its settings are written with --scope {s}"),
            );
        } else {
            step.refuse(
                &format!("binding.systemd.{u}"),
                "systemd_unit_unknown",
                &format!(
                    "the binding passes settings to {u}, and no unit of that name is written for scope {}",
                    ctx.scope
                ),
            );
        }
    }
    out.sort_by(|a, b| a.file.cmp(&b.file));
    Ok((out, step))
}

/// The classes of a workload's `node.apart` (`story:workload-node-separation`): the units of a
/// scope are installed on one host, so a loss; nothing is written for them.
fn apart_loss(step: &mut Step, pp: &str, p: &Value, scope: &str) {
    let classes = crate::arch::apart::classes(p);
    if classes.is_empty() {
        return;
    }
    step.loss(
        &format!("{pp}.node.apart"),
        None,
        &format!(
            "classes {}: the units of scope {scope} are installed on one host, so no workload is kept on a node of its own; ignored",
            classes.join(", ")
        ),
    );
}

/// The placement of the selected scope: noted only.
fn placement(step: &mut Step, pn: &str, v: &Value) {
    let obj = format!("parts.{pn}.placement");
    if let Some(h) = str_at(v, &["host"]) {
        step.loss(
            &obj,
            None,
            &format!("the units are for host {h}: systemd does not choose the host its units are installed on, whoever installs them does"),
        );
    }
    // A scope of several pools: its processes take no node requirement, so each runs on the
    // default, the first.
    let pools = crate::arch::pools::allowed(v);
    if let Some(pool) = pools.first() {
        let which = if v.get("pools").is_some() {
            format!(
                ", the default of the pools its scope allows ({}), where every process runs",
                pools.join(", ")
            )
        } else {
            String::new()
        };
        step.loss(
            &obj,
            None,
            &format!("the units are for a machine of pool {pool}{which}: systemd does not choose the host its units are installed on, the runtime that leases the machine does"),
        );
        if let Some(l) = v.get("lease") {
            let hours = at(l, &["max_hours"]).and_then(text).unwrap_or_default();
            step.loss(
                &format!("{obj}.lease"),
                None,
                &format!("a lease of at most {hours} h has no systemd form: a unit has no lease end; the runtime that leases the machine ends it"),
            );
        }
    }
}

/// The links: a link to a unix or FIFO port of a selected process reaches its socket unit; a
/// link inside the scope to a TCP port is the process's own bind; a data link and a link between
/// scopes have no systemd form (no network rule is written).
fn links(step: &mut Step, arch: &Value, parts: &[(&str, &Value)], sel: Option<&str>) {
    for (i, l) in seq(arch.get("links")).iter().enumerate() {
        let obj = format!("links[{i}]");
        let from = str_at(l, &["from"]).unwrap_or("");
        let to = str_at(l, &["to"]).unwrap_or("");
        let (a, b) = (scope_of(parts, from), scope_of(parts, to));
        if sel.is_none() || (a != sel && b != sel) {
            step.mapped(&obj, "", "outside the selected scope");
            continue;
        }
        let carries = str_at(l, &["carries"]).unwrap_or("");
        let protocol = str_at(l, &["protocol"]).unwrap_or("");
        if let Some(d) = str_at(l, &["data"]) {
            step.loss(
                &obj,
                None,
                &format!("a data link ({d} of {carries} over {protocol}, {from} to {to}): systemd moves no data set, the runtime does; no network rule is written"),
            );
            continue;
        }
        let port = str_at(l, &["to_port"]).and_then(|n| {
            parts.iter().find(|(pn, _)| *pn == to).and_then(|(_, p)| {
                seq(p.get("ports"))
                    .iter()
                    .enumerate()
                    .find(|(_, x)| str_at(x, &["name"]) == Some(n))
            })
        });
        let socket = port.and_then(|(_, x)| crate::arch::socket(x).map(|k| (k, x)));
        match (socket, a == b) {
            (Some((k, x)), _) if str_at(x, &["activation"]) == Some("socket") => {
                let (j, _) = port.unwrap_or((0, x));
                let unit = socket_name(to, x, j);
                step.mapped(
                    &obj,
                    &format!("{unit}.socket"),
                    &format!("reaches the {k} port of {to} on the host's file system, through its socket unit"),
                );
            }
            (Some((k, x)), _) => step.mapped(
                &obj,
                "",
                &format!(
                    "reaches the {k} port {} that {to} creates on the host's file system; no unit",
                    str_at(x, &[k]).unwrap_or("")
                ),
            ),
            (None, true) => step.mapped(
                &obj,
                "",
                &format!("on one host: {from} reaches the port {to} binds itself; no unit"),
            ),
            (None, false) => step.loss(
                &obj,
                None,
                &format!("between scopes ({from} in {} to {to} in {}): systemd writes no network rule; the reach is the hosts' and their firewalls'", a.unwrap_or("none"), b.unwrap_or("none")),
            ),
        }
    }
}

/// The stem of the socket unit of a unix or FIFO port: `<part>-<port name>`, or `<part>-port<i>`
/// for a port without a name.
fn socket_name(pn: &str, x: &Value, i: usize) -> String {
    match str_at(x, &["name"]) {
        Some(n) => format!("{pn}-{n}"),
        None => format!("{pn}-port{i}"),
    }
}

/// `CPUQuota=` of a CPU claim in millicores: 1000 m is 100 %.
fn cpu_quota(millis: u64) -> String {
    match millis % 10 {
        0 => format!("{}%", millis / 10),
        r => format!("{}.{r}%", millis / 10),
    }
}

/// `ExecStart=` of a command, each word quoted.
fn exec_start(argv: &[&str]) -> String {
    format!("ExecStart={}", exec_line(argv))
}

/// A command line: each word quoted, the first as a program.
fn exec_line(argv: &[&str]) -> String {
    let exec: Vec<String> = argv
        .iter()
        .enumerate()
        .map(|(i, w)| quote(w, i == 0))
        .collect();
    exec.join(" ")
}

/// The note on a program named without a path.
fn lookup(argv: &[&str]) -> String {
    if argv[0].starts_with('/') || crate::arch::deployer_prefix(argv[0]).is_some() {
        String::new()
    } else {
        format!(
            "; {} is looked up on systemd's fixed search path, not a user's PATH",
            argv[0]
        )
    }
}

/// A variable name of an environment: a letter or `_`, then letters, digits and `_`.
fn variable(x: &str) -> bool {
    x.chars()
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && x.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// A workload of kind `snippet`: one bounded command (shape `job`, or none), a oneshot user unit
/// run as the deploying user, started on demand; a snippet names no user, and a system unit
/// without `User=` would run it as root.
fn snippet(
    step: &mut Step,
    out: &mut Vec<Unit>,
    ctx: &Ctx,
    pn: &str,
    p: &Value,
    binding: Option<&Value>,
) {
    let pp = format!("parts.{pn}");
    if !unit_name(pn) {
        step.refuse(
            &pp,
            "unit_name_invalid",
            &format!("{pn} is no systemd unit name: letters, digits and - _ . : only"),
        );
        return;
    }
    if let Some(s) = str_at(p, &["shape"]).filter(|s| *s != "job") {
        step.refuse(
            &format!("{pp}.shape"),
            "shape_no_systemd_form",
            &format!("shape {s}: a snippet is one bounded command, a job (Type=oneshot)"),
        );
        return;
    }
    let argv: Vec<&str> = seq(p.get("command"))
        .iter()
        .filter_map(Value::as_str)
        .collect();
    if argv.is_empty() || argv.len() != seq(p.get("command")).len() {
        step.refuse(
            &format!("{pp}.command"),
            "command_missing",
            &format!("snippet {pn}: ExecStart= needs a command, a list of words"),
        );
        return;
    }
    let env = p.get("environment");
    let vars = entries(env);
    let scalars = env.is_none_or(|e| {
        e.as_mapping().is_some_and(|m| m.len() == vars.len())
            && vars
                .iter()
                .all(|(k, v)| variable(k) && v.as_mapping().is_none() && text(v).is_some())
    });
    if !scalars {
        step.refuse(
            &format!("{pp}.environment"),
            "environment_no_systemd_form",
            "Environment= takes a variable name (a letter or _, then letters, digits and _) and a scalar each",
        );
        return;
    }
    let unit = format!("user/{pn}.service");
    let mut service = vec!["Type=oneshot".to_owned(), exec_start(&argv)];
    step.mapped(
        &pp,
        &unit,
        &format!(
            "a snippet: one bounded command, a oneshot user unit run as the deploying user (a snippet names no user; a system unit would run it as root); started on demand, no [Install]{}",
            lookup(&argv)
        ),
    );
    if !vars.is_empty() {
        step.mapped(
            &format!("{pp}.environment"),
            "Environment=",
            &format!(
                "one Environment= line per variable, in document order ({})",
                vars.len()
            ),
        );
        service.extend(
            vars.iter()
                .filter_map(|(k, v)| Some(format!("Environment={}", assignment(k, &text(v)?)))),
        );
    }
    out.push(Unit {
        text: unit_file(
            step,
            binding,
            &format!("{pn}.service"),
            &[("Unit", ctx.head(pn, &pp)), ("Service", service)],
        ),
        file: unit,
    });
}

/// The line of a scratch directory of a process (`story:workload-scratch-directories`), or why it
/// has none: in memory `RuntimeDirectory=<rel>`, at `/run/<rel>` in a system unit or
/// `${runtime_dir}/<rel>` in a user unit; on disk `StateDirectory=<rel>`, at `/var/lib/<rel>`
/// in a system unit. `<rel>` is one or more segments of letters, digits, `.`, `_` and `-`, none
/// `.` or `..`. A user unit's state directory lies under `$XDG_STATE_HOME`, which the
/// architecture cannot name, and one directory would serve every instance of a template unit.
fn scratch_line(
    at: &str,
    memory: bool,
    deployer: bool,
    per: Option<&str>,
) -> Result<String, String> {
    if let Some(s) = per {
        return Err(format!("the process runs per {s}: one RuntimeDirectory= or StateDirectory= would serve every instance of the template unit, and the first to stop removes or keeps it for all"));
    }
    let (base, key) = match (memory, deployer) {
        (true, false) => ("/run/", "RuntimeDirectory"),
        (true, true) => ("${runtime_dir}/", "RuntimeDirectory"),
        (false, false) => ("/var/lib/", "StateDirectory"),
        (false, true) => {
            return Err("a user unit's StateDirectory= lies under $XDG_STATE_HOME, a path the architecture cannot name; give the directory in memory under ${runtime_dir}/".into())
        }
    };
    let rel = at
        .strip_prefix(base)
        .map(crate::config::trimmed)
        .filter(|r| {
            !r.is_empty()
                && r.split('/').all(|x| {
                    !x.is_empty()
                        && x != "."
                        && x != ".."
                        && x.chars()
                            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
                })
        });
    match rel {
        Some(r) => Ok(format!("{key}={r}")),
        None => Err(format!(
            "{key}= makes a directory below {base} only (letters, digits, . _ - in each segment); this path is none"
        )),
    }
}

fn process(
    step: &mut Step,
    out: &mut Vec<Unit>,
    ctx: &Ctx,
    pn: &str,
    p: &Value,
    binding: Option<&Value>,
) {
    let pp = format!("parts.{pn}");
    if !unit_name(pn) {
        step.refuse(
            &pp,
            "unit_name_invalid",
            &format!("{pn} is no systemd unit name: letters, digits and - _ . : only"),
        );
        return;
    }
    let isolation = p
        .get("isolation")
        .map(|v| v.get("value").unwrap_or(v))
        .and_then(text);
    if let Some(i) = isolation.as_deref().filter(|i| *i != "none") {
        step.refuse(
            &format!("{pp}.isolation"),
            "isolation_no_systemd_form",
            &format!("isolation {i}: the generator writes no sandbox of that level; a process without one would run with all the rights of its user"),
        );
        return;
    }
    let Some(user) = str_at(p, &["run_as", "user"]) else {
        step.refuse(
            &format!("{pp}.run_as"),
            "run_as_unset",
            &format!(
                "process {pn} names no user to run as: a system unit without User= runs as root"
            ),
        );
        return;
    };
    let argv: Vec<&str> = seq(p.get("command"))
        .iter()
        .filter_map(Value::as_str)
        .collect();
    if argv.is_empty() || argv.len() != seq(p.get("command")).len() {
        step.refuse(
            &format!("{pp}.command"),
            "command_missing",
            &format!("process {pn}: ExecStart= needs a command, a list of words"),
        );
        return;
    }
    let shape = str_at(p, &["shape"]).unwrap_or("daemon");
    let job = match shape {
        "daemon" | "service" => false,
        "job" => true,
        s => {
            step.refuse(
                &format!("{pp}.shape"),
                "shape_no_systemd_form",
                &format!("shape {s}: the generator writes a daemon or a service (Type=exec) and a job (Type=oneshot) only"),
            );
            return;
        }
    };
    let deployer = user == "deployer";
    let dir = if deployer { "user" } else { "system" };
    let who = if deployer {
        "the deploying user".to_owned()
    } else {
        format!("user {user}")
    };
    let per = str_at(p, &["per"]);
    let stem = match per {
        Some(_) => format!("{pn}@"),
        None => pn.to_owned(),
    };
    let unit = format!("{dir}/{stem}.service");
    let protected = protected(binding, &format!("{stem}.service"));
    let mut service = Vec::new();
    service.push(format!("Type={}", if job { "oneshot" } else { "exec" }));
    for (j, s) in seq(p.get("prestart")).iter().enumerate() {
        let words: Vec<&str> = seq(s.get("command"))
            .iter()
            .filter_map(Value::as_str)
            .collect();
        let privileged = s.get("privileged").and_then(Value::as_bool) == Some(true);
        let line = format!(
            "ExecStartPre={}{}",
            if privileged { "+" } else { "" },
            exec_line(&words)
        );
        let o = format!("{pp}.prestart[{j}]");
        if privileged && deployer {
            step.loss(
                &o,
                Some(&line),
                "privileged: + lifts the sandbox only; a user manager has no more rights than the deploying user, so the command runs as that user",
            );
        } else if privileged {
            step.mapped(
                &o,
                &line,
                &format!("privileged: + runs it as root, not as {who}, before the process starts"),
            );
        } else {
            step.mapped(
                &o,
                &line,
                &format!("run as {who} before the process starts, in list order"),
            );
        }
        service.push(line);
    }
    service.push(exec_start(&argv));
    let lookup = lookup(&argv);
    step.mapped(
        &pp,
        &unit,
        &format!(
            "a {} unit run as {who}; ExecStart= from command{lookup}",
            if deployer { "user" } else { "system" }
        ),
    );
    if let Some(s) = per {
        step.loss(
            &format!("{pp}.per"),
            Some(&unit),
            &format!("a template unit, one instance per instance of scope {s} ({stem}<instance>.service; ${{instance}} is %i); which instances run is not written: whoever installs the unit starts or enables one per instance of {s}"),
        );
    }
    if let Some(i) = isolation {
        step.mapped(
            &format!("{pp}.isolation"),
            "",
            &format!("{i}: no sandbox directive; the process has the rights of {who}"),
        );
    }
    step.mapped(
        &format!("{pp}.run_as"),
        &unit,
        &if deployer {
            "deployer: a user unit, installed in the deploying user's systemd --user (~/.config/systemd/user)".to_owned()
        } else {
            format!("User={user}: a system unit (/etc/systemd/system)")
        },
    );

    let signal = str_at(p, &["upgrade", "reload", "signal"]);
    let new_pid = at(p, &["upgrade", "reload", "new_pid"]).and_then(Value::as_bool) == Some(true);
    let upgrade = format!("{pp}.upgrade");
    let mut kill_process = false;
    if job {
        if p.get("upgrade").is_some() {
            step.loss(
                &upgrade,
                None,
                "shape job: a run ends; systemd neither reloads nor restarts it, the next start runs the new version",
            );
        }
    } else if let Some(sig) = signal {
        let reload = format!("ExecReload=/bin/kill -{sig} $MAINPID");
        service.push(reload.clone());
        if new_pid {
            kill_process = true;
            step.loss(
                &upgrade,
                Some(&format!("{reload}, KillMode=process")),
                &format!("systemctl reload sends SIG{sig} to the main process and restarts nothing; new_pid: the process hands over to a successor with another process ID, so KillMode=process leaves the successor running when the old process exits, and a stop reaches the main process only; the successor is no longer tracked by systemd (the format declares no hand-over notification)"),
            );
        } else {
            step.mapped(
                &upgrade,
                &reload,
                &format!("systemctl reload sends SIG{sig} to the main process and restarts nothing; the process re-executes in place under the same process ID, which systemd keeps tracking"),
            );
        }
    } else {
        step.mapped(
            &upgrade,
            "",
            if p.get("upgrade").is_some() {
                "restart: a new version starts with systemctl restart"
            } else {
                "not declared, restart: a new version starts with systemctl restart"
            },
        );
    }

    let restart = format!("{pp}.restart");
    match p.get("restart") {
        Some(r) => {
            let policy = str_at(r, &["policy"]).unwrap_or("on_failure");
            if job && policy == "always" {
                step.refuse(
                    &restart,
                    "restart_no_systemd_form",
                    "policy always on shape job: a oneshot unit is started again only on failure (Restart=on-failure)",
                );
            } else {
                let mut lines = vec![format!(
                    "Restart={}",
                    match policy {
                        "always" => "always",
                        "never" => "no",
                        _ => "on-failure",
                    }
                )];
                if let Some(d) = str_at(r, &["delay"]) {
                    lines.push(format!("RestartSec={}", plain(d)));
                }
                let codes: Vec<String> = seq(r.get("keep_down_on_exit"))
                    .iter()
                    .filter_map(text)
                    .collect();
                if !codes.is_empty() {
                    lines.push(format!("RestartPreventExitStatus={}", codes.join(" ")));
                }
                step.mapped(
                    &restart,
                    &lines.join(", "),
                    &format!("policy {policy}: systemd starts the process again by it, after the delay; an exit with a code in keep_down_on_exit keeps it down"),
                );
                service.extend(lines);
            }
        }
        None if !job => {
            service.push("Restart=on-failure".into());
            step.mapped(
                &restart,
                "Restart=on-failure",
                "not declared: systemd starts the process again when it fails",
            );
        }
        None => {}
    }

    let stop = format!("{pp}.stop");
    if let Some(g) = str_at(p, &["stop", "grace"]) {
        let line = format!("TimeoutStopSec={}", plain(g));
        step.mapped(
            &format!("{stop}.grace"),
            &line,
            "the time between the stop signal and the kill",
        );
        service.push(line);
    }
    let kill = str_at(p, &["stop", "kill"]);
    if kill_process {
        service.push("KillMode=process".into());
        if let Some(k) = kill.filter(|k| *k != "main") {
            step.loss(
                &format!("{stop}.kill"),
                Some("KillMode=process"),
                &format!("kill {k}: the hand-over of upgrade (new_pid) needs KillMode=process, so a stop reaches the main process only"),
            );
        } else if kill.is_some() {
            step.mapped(
                &format!("{stop}.kill"),
                "KillMode=process",
                "kill main: a stop reaches the main process only",
            );
        }
    } else if let Some(k) = kill {
        let (mode, what) = match k {
            "main" => ("process", "the main process only"),
            "mixed" => (
                "mixed",
                "the stop signal to the main process, the kill to every process of the unit",
            ),
            _ => ("control-group", "every process the unit started"),
        };
        let line = format!("KillMode={mode}");
        step.mapped(
            &format!("{stop}.kill"),
            &line,
            &format!("kill {k}: a stop reaches {what}"),
        );
        service.push(line);
    }

    if !deployer {
        service.push(format!("User={}", plain(user)));
    }
    let mut env: Vec<String> = Vec::new();
    for (k, v) in crate::config::variables(p) {
        match v {
            Some(crate::config::Var::Text(t)) => {
                env.push(format!("Environment={}", assignment(k, &t)));
            }
            Some(crate::config::Var::Secret { secret, key }) => step.refuse(
                &format!("{pp}.environment.{k}"),
                "environment_secret_no_systemd_form",
                &format!("{k} from secret {secret}, key {key}: systemd hands a credential (LoadCredential=) to a process as a file under $CREDENTIALS_DIRECTORY, never as a variable, and an Environment= line would put the value in the unit file; give the program the key as a secret file (secret_files with key) instead"),
            ),
            None => {}
        }
    }
    if !env.is_empty() {
        step.mapped(
            &format!("{pp}.environment"),
            "Environment=",
            &format!(
                "one Environment= line per variable, in document order ({})",
                env.len()
            ),
        );
        service.extend(env);
    }
    for (i, f) in seq(p.get("environment_files")).iter().enumerate() {
        let optional = f.get("optional").and_then(Value::as_bool) == Some(true);
        let line = format!(
            "EnvironmentFile={}{}",
            if optional { "-" } else { "" },
            path(str_at(f, &["path"]).unwrap_or(""))
        );
        step.mapped(
            &format!("{pp}.environment_files[{i}]"),
            &line,
            if optional {
                "read at start; a missing file is no error"
            } else {
                "read at start; a missing file fails the start"
            },
        );
        service.push(line);
    }

    let mut sockets = Vec::new();
    for (i, x) in seq(p.get("ports")).iter().enumerate() {
        let xp = format!("{pp}.ports[{i}]");
        if x.get("direction").is_some() {
            continue;
        }
        if let Some(k) = crate::arch::socket(x) {
            let sock = str_at(x, &[k]).unwrap_or("");
            if str_at(x, &["activation"]) != Some("socket") {
                step.mapped(
                    &xp,
                    "",
                    &format!("activation none: bound by the process, which creates the {k} {sock} itself; no socket unit"),
                );
                continue;
            }
            if let Some(s) = per {
                step.refuse(
                    &xp,
                    "socket_per_instance_no_systemd_form",
                    &format!("activation socket on a process per {s}: one socket unit would serve every instance of the template unit at one path; the generator writes no socket template"),
                );
                continue;
            }
            let stem = socket_name(pn, x, i);
            if !unit_name(&stem) {
                step.refuse(
                    &xp,
                    "unit_name_invalid",
                    &format!("{stem} is no systemd unit name: letters, digits and - _ . : only"),
                );
                continue;
            }
            let fd = str_at(x, &["name"]).map_or(format!("port{i}"), str::to_owned);
            let listen = if k == "unix" {
                "ListenStream"
            } else {
                "ListenFIFO"
            };
            let text = unit_file(
                step,
                binding,
                &format!("{stem}.socket"),
                &[
                    ("Unit", ctx.head(&format!("{k} port {fd} of {pn}"), &xp)),
                    (
                        "Socket",
                        vec![
                            format!("{listen}={}", self::path(sock)),
                            "Accept=no".into(),
                            format!("FileDescriptorName={}", plain(&fd)),
                            format!("Service={pn}.service"),
                        ],
                    ),
                    ("Install", vec!["WantedBy=sockets.target".into()]),
                ],
            );
            let f = format!("{dir}/{stem}.socket");
            let act = format!("activation socket: systemd creates {sock} and hands it to the process as file descriptor {fd} (LISTEN_FDS, LISTEN_FDNAMES)");
            if deployer && crate::arch::deployer_prefix(sock).is_none() {
                let parent = sock
                    .rsplit_once('/')
                    .map_or("/", |(d, _)| if d.is_empty() { "/" } else { d });
                step.loss(
                    &xp,
                    Some(&f),
                    &format!("{act}; a user unit: the user manager creates it only if the deploying user may write {parent}"),
                );
            } else {
                step.mapped(&xp, &f, &act);
            }
            out.push(Unit { file: f, text });
            sockets.push(format!("{stem}.socket"));
            continue;
        }
        // A port below HTTP (`story:l4-media-endpoints`): bound by the process, no unit.
        let l4 = match (crate::arch::udp_range(x), x.get("tcp_udp"), x.get("udp")) {
            (Some((a, b)), _, _) => Some((a, format!("UDP ports {a}-{b}"))),
            (None, Some(v), _) => v.as_u64().map(|n| (n, format!("TCP and UDP port {n}"))),
            (None, None, Some(v)) => v.as_u64().map(|n| (n, format!("UDP port {n}"))),
            _ => None,
        };
        if let Some((lowest, what)) = l4 {
            if lowest < 1024 && user != "root" {
                step.loss(
                    &xp,
                    None,
                    &format!("the process binds {what} on every address itself, no unit; a port below 1024 needs CAP_NET_BIND_SERVICE, which the architecture does not grant to {who}"),
                );
            } else {
                step.mapped(
                    &xp,
                    "",
                    &format!("the process binds {what} on every address itself: no unit, no firewall rule"),
                );
            }
            continue;
        }
        let port = at(x, &["port"])
            .or(at(x, &["tcp"]))
            .or(Some(x))
            .and_then(Value::as_u64);
        let bind = str_at(x, &["bind"]).unwrap_or("all");
        let Some(n) = port else {
            step.mapped(&xp, "", "no address of a host port: no unit");
            continue;
        };
        if let Some(q) = x.get("published").and_then(text) {
            step.refuse(
                &xp,
                "published_no_systemd_form",
                &format!("port {n} published on {q}: callers name {q}, and a host has no port mapping from {q} to the port {n} the process binds; systemd writes none"),
            );
            continue;
        }
        let addr = if bind == "loopback" {
            format!("127.0.0.1:{n}")
        } else {
            format!("port {n} on every address")
        };
        if n < 1024 && user != "root" {
            step.loss(
                &xp,
                None,
                &format!("the process binds {addr} itself, no unit; a port below 1024 needs CAP_NET_BIND_SERVICE, which the architecture does not grant to {who}"),
            );
        } else {
            step.mapped(
                &xp,
                "",
                &format!("the process binds {addr} itself: no unit, no firewall rule"),
            );
        }
    }
    if !sockets.is_empty() {
        service.push(format!("Sockets={}", sockets.join(" ")));
    }

    if let Some(c) = p.get("claims") {
        let what: Vec<String> = [("cpu_millis", "m CPU"), ("memory_mib", " MiB")]
            .iter()
            .filter_map(|(k, u)| Some(format!("{}{u}", at(c, &[k]).and_then(text)?)))
            .collect();
        step.loss(
            &format!("{pp}.claims"),
            None,
            &format!("claims are a reservation ({}): systemd reserves nothing, and a ceiling would cap all the work the process runs as its children; no directive (a ceiling is limits)", what.join(", ")),
        );
    }
    // An optional device: the process runs without it; a required one is refused by the port it
    // needs (`port_not_served`, `crate::runtime::refuse_unserved`).
    for (i, d) in crate::arch::devices::of(p) {
        if d.optional {
            step.loss(
                &format!("{pp}.devices[{i}]"),
                None,
                &format!("an optional {} device ({}): systemd serves no devices, so no line reserves one or wipes it between holders; the process reaches the host's devices itself and runs without one", d.kind, d.count),
            );
        }
    }
    let mut limits = Vec::new();
    if let Some(c) = at(p, &["limits", "cpu_millis"]).and_then(Value::as_u64) {
        limits.push(format!("CPUQuota={}", cpu_quota(c)));
    }
    if let Some(m) = at(p, &["limits", "memory_mib"]).and_then(Value::as_u64) {
        limits.push(format!("MemoryMax={m}M"));
    }
    if let Some(n) = at(p, &["limits", "open_files"]).and_then(Value::as_u64) {
        limits.push(format!("LimitNOFILE={n}"));
    }
    if !limits.is_empty() {
        step.mapped(
            &format!("{pp}.limits"),
            &limits.join(", "),
            "ceilings: systemd enforces each on the unit's processes together",
        );
        service.extend(limits);
    }
    if let Some(cpu) = str_at(p, &["priority", "cpu"]) {
        let weight = match cpu {
            "background" => 20,
            "interactive" => 1000,
            _ => 100,
        };
        let line = format!("CPUWeight={weight}");
        step.mapped(
            &format!("{pp}.priority"),
            &line,
            &format!("cpu {cpu}: the unit's share of the CPU while the host is busy (100 is the default weight); no ceiling"),
        );
        service.push(line);
    }

    for (i, x) in seq(p.get("volumes")).iter().enumerate() {
        let host = str_at(x, &["host_path"]).unwrap_or("");
        let ro = str_at(x, &["mode"]) == Some("ro");
        let line = match str_at(x, &["mount"]) {
            Some("same") | None if !ro && !protected => None,
            Some("same") | None => Some(format!(
                "{}={}",
                if ro {
                    "ReadOnlyPaths"
                } else {
                    "ReadWritePaths"
                },
                path_word(host)
            )),
            Some(m) => Some(format!(
                "{}={}",
                if ro { "BindReadOnlyPaths" } else { "BindPaths" },
                quoted(&format!("{}:{}", path(host), path(m)), false)
            )),
        };
        let ns = if deployer {
            "; in a user unit the directive needs unprivileged user namespaces"
        } else {
            ""
        };
        let o = format!("{pp}.volumes[{i}]");
        match line {
            Some(line) => {
                step.mapped(
                    &o,
                    &line,
                    &format!(
                        "the host directory {host}, {} as far as the rights of {who} allow{ns}",
                        if ro { "read-only" } else { "read-write" }
                    ),
                );
                service.push(line);
            }
            None => step.mapped(
                &o,
                "",
                &format!("the host directory {host}, read-write at its own path as far as the rights of {who} allow; no protection setting is on, so no ReadWritePaths="),
            ),
        }
    }

    for (i, d) in crate::config::scratch(p) {
        let o = format!("{pp}.scratch[{i}]");
        match scratch_line(d.path, d.memory, deployer, per) {
            Err(why) => step.refuse(
                &o,
                "scratch_no_systemd_form",
                &format!(
                    "scratch {} on {}: {why}",
                    d.path,
                    if d.memory { "memory" } else { "disk" }
                ),
            ),
            Ok(line) => {
                let size = match d.size {
                    Some(z) => format!(
                        "; size {z} is not enforced: systemd sets no limit on one directory"
                    ),
                    None => String::new(),
                };
                if d.memory {
                    let note = format!("systemd creates {} on the tmpfs of the runtime directory, owned by {who}, when the unit starts and removes it when the unit stops{size}", d.path);
                    if d.size.is_some() {
                        step.loss(&o, Some(&line), &note);
                    } else {
                        step.mapped(&o, &line, &note);
                    }
                } else {
                    step.loss(
                        &o,
                        Some(&line),
                        &format!("systemd creates {} on the host's disk, owned by {who}, when the unit starts; it is kept across restarts and reboots, never emptied, where a scratch directory starts empty{size}", d.path),
                    );
                }
                service.push(line);
            }
        }
    }

    for (cn, c) in entries(p.get("checks")) {
        let what = match str_at(c, &["kind"]) {
            Some("http") => format!(
                "GET {} on port {}",
                str_at(c, &["path"]).unwrap_or("/"),
                at(c, &["port"])
                    .and_then(text)
                    .unwrap_or_else(|| "(none)".into())
            ),
            Some("tcp") => format!(
                "a TCP connect to port {}",
                at(c, &["port"])
                    .and_then(text)
                    .unwrap_or_else(|| "(none)".into())
            ),
            Some(k) => format!("the {k} check"),
            None => "the check".into(),
        };
        step.loss(
            &format!("{pp}.checks.{cn}"),
            None,
            &format!("systemd has no readiness probe: {what} is not run; the unit is active once the process has started"),
        );
    }
    // story:secrets-refined: the port secret-store is the host's credential store under the
    // runtime directory (%t); a missing file fails the start, as the source is an absolute path.
    let store = if deployer {
        "$XDG_RUNTIME_DIR/credstore"
    } else {
        "/run/credstore"
    };
    let mut loads: Vec<String> = Vec::new();
    let mut load = |line: String| {
        if !loads.contains(&line) {
            loads.push(line);
        }
    };
    let mut binds: Vec<String> = Vec::new();
    let files = crate::config::secret_files(p);
    for (i, f) in &files {
        let o = format!("{pp}.secret_files[{i}]");
        let Some(k) = f.key else {
            step.refuse(
                &o,
                "secret_file_no_systemd_form",
                &format!("secret {} at {} without key, every key of the secret as a file of the directory {}: LoadCredential= of a directory loads every key as a credential named {}_<key> under $CREDENTIALS_DIRECTORY, so no directory of the keys under their own names can be bound at the path; name one key per secret file", f.secret, f.path, f.path, f.secret),
            );
            continue;
        };
        let id = format!("{}_{k}", f.secret);
        let l = format!("LoadCredential={id}:%t/credstore/{}/{k}", f.secret);
        let b = format!("BindReadOnlyPaths=%d/{id}:{}", path(f.path));
        let ns = if deployer {
            "; in a user unit BindReadOnlyPaths= needs unprivileged user namespaces"
        } else {
            ""
        };
        step.mapped(
            &o,
            &format!("{l}, {b}"),
            &format!("secret {}, key {k}: the runtime serving secret-store holds the value at {store}/{}/{k} before the start; systemd copies it into the unit's credentials as $CREDENTIALS_DIRECTORY/{id}, readable by {who} only, and binds it read-only at {}; a missing value fails the start, and no value is written into the unit{ns}", f.secret, f.secret, f.path),
        );
        load(l);
        binds.push(b);
    }
    for x in seq(p.get("secrets")) {
        let s = text(x).unwrap_or_default();
        let o = format!("{pp}.secrets.{s}");
        if let Some((i, _)) = files.iter().find(|(_, f)| f.secret == s && f.key.is_some()) {
            step.mapped(
                &o,
                &format!("secret_files[{i}]"),
                &format!("secret {s} is also a secret file of {pn}: it reaches the process as that file alone, with no credential of every key"),
            );
            continue;
        }
        let l = format!("LoadCredential={s}:%t/credstore/{s}");
        step.loss(
            &o,
            Some(&l),
            &format!("secret {s}: the runtime serving secret-store holds every key of it as a file of {store}/{s}/ before the start; systemd loads each into the unit's credentials as $CREDENTIALS_DIRECTORY/{s}_<key>, readable by {who} only, and writes no value into the unit; loss: the keys reach the process as files, not as environment variables"),
        );
        load(l);
    }
    service.extend(loads);
    service.extend(binds);
    for x in seq(p.get("egress")) {
        let d = dest(x).unwrap_or_default();
        step.loss(
            &format!("{pp}.egress.{d}"),
            None,
            &format!("egress to {d}: systemd writes no network rule; the host's firewall decides"),
        );
    }
    for (i, x) in seq(p.get("needs")).iter().enumerate() {
        let contract = str_at(x, &["contract"]).unwrap_or("");
        let (field, name) = entries(Some(x))
            .into_iter()
            .find(|(k, _)| *k != "contract")
            .and_then(|(k, v)| Some((k, v.as_str()?)))
            .unwrap_or(("name", ""));
        let engine = binding.and_then(|b| str_at(b, &["needs", contract, name, "engine"]));
        let note = match engine {
            Some(e) => format!("{contract} {field} {name}: bound to engine {e}; no unit for an engine"),
            None => format!("{contract} {field} {name}: unbound, no binding names an engine (needs.{contract}.{name}.engine); no unit written"),
        };
        step.loss(&format!("{pp}.needs[{i}]"), None, &note);
    }

    let mut head = ctx.head(pn, &pp);
    if !sockets.is_empty() {
        head.push(format!("Requires={}", sockets.join(" ")));
        head.push(format!("After={}", sockets.join(" ")));
    }
    let install = if job {
        Vec::new()
    } else if deployer {
        vec!["WantedBy=default.target".into()]
    } else {
        vec!["WantedBy=multi-user.target".into()]
    };
    if job {
        step.mapped(
            &format!("{pp}.shape"),
            "Type=oneshot",
            "a job: started on demand (systemctl start), never at boot; no [Install] section",
        );
    }
    out.push(Unit {
        text: unit_file(
            step,
            binding,
            &format!("{stem}.service"),
            &[("Unit", head), ("Service", service), ("Install", install)],
        ),
        file: unit,
    });
}
