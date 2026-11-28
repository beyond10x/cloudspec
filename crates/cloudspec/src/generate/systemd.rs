//! Outbound generator: `cloudspec-architecture/1` to systemd units, one file per unit, never
//! installed or started (`cloudspec generate systemd`, `story:generate-out-systemd`).
//!
//! The units of one scope are written: the scope `--scope` names, else the one scope that holds a
//! workload. A part in another scope is listed as not selected; the scope's `placement` is only
//! noted (systemd does not choose the host its units are installed on).
//!
//! A `workloads` part of kind `process` becomes `<part>.service`: a user unit under `user/` when
//! `run_as.user` is `deployer` (installed in the deploying user's `systemd --user`), else a system
//! unit under `system/` with `User=<name>`. `ExecStart=` is `command`, each word quoted for
//! systemd (a placeholder of the deploying user as its specifier, every other `%` and `$`
//! doubled, a word with blanks, quotes or a backslash in double quotes).
//! Shape `daemon` or `service` (or none) is `Type=exec`, wanted by `default.target` (user) or
//! `multi-user.target` (system); shape `job` is `Type=oneshot` with no `[Install]`: started on
//! demand. `upgrade: restart` (the default) is `Restart=on-failure`; `upgrade: {reload: {signal}}`
//! adds `ExecReload=/bin/kill -<signal> $MAINPID` and `KillMode=process`, so a clean exit of the
//! old process after a hand-over starts no second copy and does not kill its successor.
//!
//! `environment` is one `Environment=` line per variable.
//!
//! A `workloads` part of kind `snippet` (one bounded command, shape `job` or none) becomes a
//! oneshot user unit `user/<part>.service` run as the deploying user, with no `[Install]`; a
//! snippet names no user. An environment that is no map of variable names to scalars is refused
//! (`environment_no_systemd_form`).
//!
//! A unix or FIFO port with `activation: socket` becomes `<part>-<port>.socket` with
//! `ListenStream=<path>` or `ListenFIFO=<path>`, `Accept=no`, named by `FileDescriptorName=` and
//! listed in the service's `Sockets=` (socket activation); with `activation: none` (the default)
//! the process creates the path itself and no unit is written. A TCP port gets no unit: the
//! process binds it. A host directory is `ReadWritePaths=` or `ReadOnlyPaths=` by `mode` at its
//! own path, `BindPaths=` or `BindReadOnlyPaths=` at another. `${runtime_dir}` and `${home}` (a
//! user unit only; the check refuses them elsewhere) are written as the specifiers `%t` and `%h`
//! wherever they stand: in a path, in any word of `command` and in an `environment` value.
//! `claims` are `CPUQuota=` and `MemoryMax=`, with loss (a
//! ceiling, not a reservation); a check has no systemd form (loss: systemd has no readiness
//! probe).
//!
//! Refused by name: a workload of kind `service` (`container_no_systemd_form`), `agent`
//! (`agent_no_systemd_form`) or `frontend` (`frontend_no_systemd_form`), a secret
//! (`secret_no_systemd_form`), a `resources` part (`resource_no_systemd_form`), another block
//! (`block_no_systemd_form`), a process with an isolation other than `none`
//! (`isolation_no_systemd_form`), without `run_as` (`run_as_unset`), without `command`
//! (`command_missing`), of another shape (`shape_no_systemd_form`), or whose unit name systemd
//! does not accept (`unit_name_invalid`). Mapped with loss: data links and links between scopes
//! (no network rule is written), egress, contract needs, the border and `parity`.
//!
//! Unlike the Kubernetes generator, the units that can be written are written when other parts are
//! refused; the run then exits 1.

use serde_norway::Value;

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

/// The placeholders of the deploying user and the specifiers of the user manager they become.
const SPECIFIERS: [(&str, &str); 2] = [("${runtime_dir}", "%t"), ("${home}", "%h")];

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

/// The scope whose units are written: the one `--scope` names, else the one scope that holds a
/// workload; `None` when no scope holds one. An error when `--scope` names no scope part, or
/// when several scopes hold workloads and none is named.
fn selected<'a>(
    parts: &[(&'a str, &'a Value)],
    scope: Option<&str>,
) -> Result<Option<&'a str>, String> {
    let scopes: Vec<&str> = parts
        .iter()
        .filter(|(_, p)| str_at(p, &["block"]) == Some("scope"))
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
        .filter(|(_, p)| str_at(p, &["block"]) == Some("workloads"))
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
        let block = str_at(p, &["block"]);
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
                    Some("snippet") => snippet(&mut step, &mut out, &ctx, pn, p),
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
                    k => step.refuse(
                        &pp,
                        "block_no_systemd_form",
                        &format!("a workload of kind {} has no systemd form", k.unwrap_or("(none)")),
                    ),
                }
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
    out.sort_by(|a, b| a.file.cmp(&b.file));
    Ok((out, step))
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
    if let Some(pool) = str_at(v, &["pool"]) {
        step.loss(
            &obj,
            None,
            &format!("the units are for a machine of pool {pool}: systemd does not choose the host its units are installed on, the runtime that leases the machine does"),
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
    let exec: Vec<String> = argv
        .iter()
        .enumerate()
        .map(|(i, w)| quote(w, i == 0))
        .collect();
    format!("ExecStart={}", exec.join(" "))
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
fn snippet(step: &mut Step, out: &mut Vec<Unit>, ctx: &Ctx, pn: &str, p: &Value) {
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
        file: unit,
        text: file(&[("Unit", ctx.head(pn, &pp)), ("Service", service)]),
    });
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
    let mut service = Vec::new();
    service.push(format!("Type={}", if job { "oneshot" } else { "exec" }));
    service.push(exec_start(&argv));
    let lookup = lookup(&argv);
    let unit = format!("{dir}/{pn}.service");
    step.mapped(
        &pp,
        &unit,
        &format!(
            "a {} unit run as {who}; ExecStart= from command{lookup}",
            if deployer { "user" } else { "system" }
        ),
    );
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
    let upgrade = p.get("upgrade").map(|_| format!("{pp}.upgrade"));
    if job {
        if let Some(o) = &upgrade {
            step.loss(
                o,
                None,
                "shape job: a run ends; systemd neither reloads nor restarts it, the next start runs the new version",
            );
        }
    } else if let Some(sig) = signal {
        service.push(format!("ExecReload=/bin/kill -{sig} $MAINPID"));
        service.push("KillMode=process".into());
        service.push("Restart=on-failure".into());
        step.loss(
            upgrade.as_deref().unwrap_or(&pp),
            Some(&format!("ExecReload=/bin/kill -{sig} $MAINPID, KillMode=process, Restart=on-failure")),
            &format!("systemctl reload sends SIG{sig} to the main process and restarts nothing; a clean exit of the old process after a hand-over starts no second copy, and KillMode=process leaves its successor running; a successor with another process ID is no longer tracked by systemd (the format declares no hand-over notification)"),
        );
    } else {
        service.push("Restart=on-failure".into());
        let o = upgrade.unwrap_or(format!("{pp}.upgrade"));
        step.mapped(
            &o,
            "Restart=on-failure",
            if p.get("upgrade").is_some() {
                "restart: a new version starts with systemctl restart; systemd restarts the process when it fails"
            } else {
                "not declared, restart: a new version starts with systemctl restart; systemd restarts the process when it fails"
            },
        );
    }
    if !deployer {
        service.push(format!("User={}", plain(user)));
    }
    let env: Vec<String> = entries(p.get("environment"))
        .into_iter()
        .filter_map(|(k, v)| Some(format!("Environment={}", assignment(k, &text(v)?))))
        .collect();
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
            let text = file(&[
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
            ]);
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
        let port = at(x, &["port"])
            .or(at(x, &["tcp"]))
            .or(Some(x))
            .and_then(Value::as_u64);
        let bind = str_at(x, &["bind"]).unwrap_or("all");
        let Some(n) = port else {
            step.mapped(&xp, "", "no address of a host port: no unit");
            continue;
        };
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

    let mut claims = Vec::new();
    if let Some(c) = at(p, &["claims", "cpu_millis"]).and_then(Value::as_u64) {
        claims.push(format!("CPUQuota={}", cpu_quota(c)));
    }
    if let Some(m) = at(p, &["claims", "memory_mib"]).and_then(Value::as_u64) {
        claims.push(format!("MemoryMax={m}M"));
    }
    if !claims.is_empty() {
        step.loss(
            &format!("{pp}.claims"),
            Some(&claims.join(", ")),
            "a claim reserves; systemd enforces it as a ceiling and reserves nothing",
        );
        service.extend(claims);
    }

    for (i, x) in seq(p.get("volumes")).iter().enumerate() {
        let host = str_at(x, &["host_path"]).unwrap_or("");
        let ro = str_at(x, &["mode"]) == Some("ro");
        let line = match str_at(x, &["mount"]) {
            Some("same") | None => format!(
                "{}={}",
                if ro {
                    "ReadOnlyPaths"
                } else {
                    "ReadWritePaths"
                },
                path_word(host)
            ),
            Some(m) => format!(
                "{}={}",
                if ro { "BindReadOnlyPaths" } else { "BindPaths" },
                quoted(&format!("{}:{}", path(host), path(m)), false)
            ),
        };
        let ns = if deployer {
            "; in a user unit the directive needs unprivileged user namespaces"
        } else {
            ""
        };
        step.mapped(
            &format!("{pp}.volumes[{i}]"),
            &line,
            &format!(
                "the host directory {host}, {} as far as the rights of {who} allow{ns}",
                if ro { "read-only" } else { "read-write" }
            ),
        );
        service.push(line);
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
            Some(k) => format!("the {k} check"),
            None => "the check".into(),
        };
        step.loss(
            &format!("{pp}.checks.{cn}"),
            None,
            &format!("systemd has no readiness probe: {what} is not run; the unit is active once the process has started"),
        );
    }
    for x in seq(p.get("secrets")) {
        let s = text(x).unwrap_or_default();
        step.refuse(
            &format!("{pp}.secrets.{s}"),
            "secret_no_systemd_form",
            &format!("secret {s}: no secret store is bound to a systemd unit, and the architecture names no credential file on the host"),
        );
    }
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
        file: unit,
        text: file(&[("Unit", head), ("Service", service), ("Install", install)]),
    });
}
