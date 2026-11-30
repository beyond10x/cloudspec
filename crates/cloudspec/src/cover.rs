//! The coverage report (`cloudspec-coverage/1`): one step per translation or generation, every
//! object of the step's input listed as mapped, mapped with loss (the loss named), refused (the
//! rule named) or not expressed (the reason named, and the gap that will express it when one is
//! known). A refused object stops the run. A not expressed object is one the source holds and
//! cloudspec does not express yet: it is left out, the rest is written, and the run goes on
//! (`story:coverage-not-expressed`). Each step has a `status`, the worst of its entries:
//! `refused`, else `mapped_with_loss`, else `mapped`; a not expressed entry counts as a loss
//! there, so a step's status keeps its three values, and `counts.not_expressed` (absent when 0)
//! counts it apart. Both are additive within `cloudspec-coverage/1` (`docs/layers.md` § Layout).
//!
//! An entry whose `object` is a source part of a bundle (`architecture.document.parts.<id>`, or
//! `nested.<digest>.document.parts.<part>` for a part of a nested document) and that is not
//! refused carries `placement`: `packed_in` with `unit`, the target part whose workload runs the
//! part, or `kept`, the part written under its own id, or `nested` with `digest`, a part that
//! nests another architecture, whose parts are source parts of their own under `nested.<digest>`.
//! No other entry carries one. The field is additive within `cloudspec-coverage/1`
//! (`docs/layers.md` § Layout).
//!
//! An entry of a field the binding gave a part (its `programs`: `parts.<part>.command`,
//! `parts.<part>.environment.<NAME>`, `parts.<part>.environment_files[<i>]`), and of a contract
//! need or contract part whose player the binding names (`generate weft`, its
//! `needs.<contract>.<name>.engine`), and of a scope's tolerations the binding leaves to the
//! cluster's admission (`generate kubernetes`, `scope_tolerations: admission`), carries
//! `source: binding`; no other entry carries one.
//! The field is additive within `cloudspec-coverage/1` as well.
//!
//! An entry of a name the translation wrote under another one (`translate kubernetes`: a Secret
//! name that is no DNS label, `story:translate-secret-names`; a workload name that is no RFC 1123
//! label, `story:part-name-form`; `translate agenticspec`: a unit or part name that is no RFC 1123
//! label, `story:agenticspec-part-names-lowered`) carries `renamed: {kind, original,
//! label}`: the source kind, the name in the source and the name written. It is mapped with loss;
//! no other entry carries one. Additive within `cloudspec-coverage/1` too.
//!
//! A translate step lists each object of its source once (`story:coverage-rename-one-entry`): a
//! rename, a refusal or a second target found later goes into the object's entry
//! ([`Step::lowered`], [`Step::refuse_listed`], [`Step::mapped_also`]), never into an entry of its
//! own.

use std::path::Path;

use serde::Serialize;

/// Where a source part went: packed in a unit's workload, kept as a part of its own id, or, for a
/// part that nests another architecture, replaced by the parts of the document of that digest.
#[derive(Serialize, Clone, PartialEq, Eq, Debug)]
#[serde(tag = "placement", rename_all = "snake_case")]
pub enum Placement {
    PackedIn { unit: String },
    Kept,
    Nested { digest: String },
}

/// Ordered from best to worst, so a step's status is the maximum of its entries' (each read
/// through [`Status::in_step`]).
#[derive(Serialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Mapped,
    MappedWithLoss,
    /// Left out: the source holds it and cloudspec does not express it yet. Never a step's
    /// status: in a step it is a loss.
    NotExpressed,
    Refused,
}

impl Status {
    /// What an entry of this status makes its step: a not expressed entry a loss.
    fn in_step(self) -> Status {
        match self {
            Status::NotExpressed => Status::MappedWithLoss,
            s => s,
        }
    }
}

#[derive(Serialize)]
pub struct Entry {
    pub object: String,
    pub status: Status,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule: Option<String>,
    /// `not_expressed`: why cloudspec does not express the object yet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// `not_expressed`: the id of the gap that will express it, when one is known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gap: Option<String>,
    pub note: String,
    /// `port_not_served`: the runtime port the object needs and the target does not serve.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<String>,
    #[serde(flatten)]
    pub placement: Option<Placement>,
    /// `binding`: the field was given by the binding (its `programs`), not by the architecture.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// A name the translation wrote under another one: the source kind, the original name and
    /// the name written (`story:translate-secret-names`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub renamed: Option<Renamed>,
}

/// A name written under another one: `{kind, original, label}`.
#[derive(Serialize, Clone, PartialEq, Eq, Debug)]
pub struct Renamed {
    pub kind: String,
    pub original: String,
    pub label: String,
}

#[derive(Serialize)]
pub struct Source {
    pub format: String,
    pub digest: String,
}

#[derive(Serialize, Default)]
pub struct Counts {
    pub mapped: usize,
    pub mapped_with_loss: usize,
    pub refused: usize,
    /// Absent when 0, so a report without such an entry keeps its bytes.
    #[serde(skip_serializing_if = "is_zero")]
    pub not_expressed: usize,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

#[derive(Serialize)]
pub struct Step {
    pub step: String,
    pub status: Status,
    pub source: Source,
    pub counts: Counts,
    pub entries: Vec<Entry>,
}

impl Step {
    pub fn new(step: &str, format: &str, digest: &str) -> Self {
        Step {
            step: step.into(),
            status: Status::Mapped,
            source: Source {
                format: format.into(),
                digest: digest.into(),
            },
            counts: Counts::default(),
            entries: Vec::new(),
        }
    }

    fn push(
        &mut self,
        object: &str,
        status: Status,
        to: Option<&str>,
        rule: Option<&str>,
        note: &str,
    ) {
        match status {
            Status::Mapped => self.counts.mapped += 1,
            Status::MappedWithLoss => self.counts.mapped_with_loss += 1,
            Status::NotExpressed => self.counts.not_expressed += 1,
            Status::Refused => self.counts.refused += 1,
        }
        self.status = self.status.max(status.in_step());
        self.entries.push(Entry {
            object: object.into(),
            status,
            to: to.map(Into::into),
            rule: rule.map(Into::into),
            reason: None,
            gap: None,
            note: note.into(),
            port: None,
            placement: None,
            source: None,
            renamed: None,
        });
    }

    /// Name the binding as the source of each field of `bound` (`parts.<part>.<field>`, a
    /// program the binding gave the part): its entry gains `source: binding`. A field with no
    /// entry of its own (a generator that names it in its part's entry) gets one, mapped, after
    /// the part's entry and the fields given before it, unless that entry is refused.
    pub fn given_by_binding(&mut self, bound: &[String]) {
        const BINDING: &str = "binding";
        for o in bound {
            if let Some(e) = self.entries.iter_mut().find(|e| e.object == *o) {
                e.source = Some(BINDING.into());
                continue;
            }
            let Some((part, field)) = o.rsplit_once('.') else {
                continue;
            };
            let Some(mut at) = self.entries.iter().position(|e| {
                e.object == part && !matches!(e.status, Status::Refused | Status::NotExpressed)
            }) else {
                continue;
            };
            at += 1;
            let inside = format!("{part}.");
            while self.entries.get(at).is_some_and(|e| {
                e.source.as_deref() == Some(BINDING) && e.object.starts_with(&inside)
            }) {
                at += 1;
            }
            let program = part.strip_prefix("parts.").unwrap_or(part);
            self.counts.mapped += 1;
            self.entries.insert(
                at,
                Entry {
                    object: o.clone(),
                    status: Status::Mapped,
                    to: None,
                    rule: None,
                    reason: None,
                    gap: None,
                    note: format!("given by the binding (programs.{program}.{field})"),
                    port: None,
                    placement: None,
                    source: Some(BINDING.into()),
                    renamed: None,
                },
            );
        }
    }

    /// Place the source part of the entry pushed last.
    pub fn place(&mut self, placement: Placement) {
        if let Some(e) = self.entries.last_mut() {
            e.placement = Some(placement);
        }
    }

    /// `to` empty: the object maps to nothing written (an empty list, a value read elsewhere).
    pub fn mapped(&mut self, object: &str, to: &str, note: &str) {
        let to = (!to.is_empty()).then_some(to);
        self.push(object, Status::Mapped, to, None, note);
    }

    /// Mapped to what the binding names (the player of a contract need), with `source: binding`.
    pub fn mapped_by_binding(&mut self, object: &str, to: &str, note: &str) {
        self.mapped(object, to, note);
        if let Some(e) = self.entries.last_mut() {
            e.source = Some("binding".into());
        }
    }

    pub fn loss(&mut self, object: &str, to: Option<&str>, note: &str) {
        self.push(object, Status::MappedWithLoss, to, None, note);
    }

    pub fn refuse(&mut self, object: &str, rule: &str, note: &str) {
        self.push(object, Status::Refused, None, Some(rule), note);
    }

    /// `object` is left out: the source holds it and cloudspec does not express it yet
    /// (`reason`; `gap`, the id of the gap that will express it, when one is known). The run
    /// goes on; the step counts it apart and takes it as a loss.
    pub fn not_expressed(&mut self, object: &str, reason: &str, gap: Option<&str>, note: &str) {
        self.push(object, Status::NotExpressed, None, None, note);
        if let Some(e) = self.entries.last_mut() {
            e.reason = Some(reason.into());
            e.gap = gap.map(Into::into);
        }
    }

    /// `port_not_served`: the object needs the runtime port `port`, which the target does not
    /// serve.
    pub fn refuse_port(&mut self, object: &str, port: &str, note: &str) {
        self.refuse(object, "port_not_served", note);
        if let Some(e) = self.entries.last_mut() {
            e.port = Some(port.into());
        }
    }

    /// Turn the mapped entry at `index` into one mapped with loss, its note `note`; any other
    /// entry is left as it is.
    pub fn lose(&mut self, index: usize, note: &str) {
        let Some(e) = self.entries.get_mut(index) else {
            return;
        };
        if e.status != Status::Mapped {
            return;
        }
        e.status = Status::MappedWithLoss;
        e.note = note.into();
        self.counts.mapped -= 1;
        self.counts.mapped_with_loss += 1;
        self.status = self.status.max(Status::MappedWithLoss);
    }

    /// Name the entry pushed last as a name written under another one.
    pub fn rename(&mut self, renamed: Renamed) {
        if let Some(e) = self.entries.last_mut() {
            e.renamed = Some(renamed);
        }
    }

    /// The index of the entry of `object`, the first when there are several.
    fn listed(&self, object: &str) -> Option<usize> {
        self.entries.iter().position(|e| e.object == object)
    }

    /// `object` written under the label of `renamed`, to `to`, `note` the loss
    /// (`story:coverage-rename-one-entry`): a step lists each object once, so the entry the step
    /// has for it already, mapped or mapped with loss, becomes mapped with loss, maps to `to`,
    /// carries `renamed` and has `note` after its own. With no entry yet, one is pushed. A
    /// refused or not expressed entry is left as it is. The index of the entry, `None` then.
    pub fn lowered(
        &mut self,
        object: &str,
        to: &str,
        note: &str,
        renamed: Renamed,
    ) -> Option<usize> {
        let Some(at) = self.listed(object) else {
            self.loss(object, Some(to), note);
            self.rename(renamed);
            return Some(self.entries.len() - 1);
        };
        let e = &mut self.entries[at];
        match e.status {
            Status::Refused | Status::NotExpressed => return None,
            Status::Mapped => {
                self.counts.mapped -= 1;
                self.counts.mapped_with_loss += 1;
            }
            Status::MappedWithLoss => {}
        }
        self.status = self.status.max(Status::MappedWithLoss);
        e.status = Status::MappedWithLoss;
        e.to = Some(to.into());
        e.renamed = Some(renamed);
        e.note = match e.note.as_str() {
            "" => note.into(),
            own => format!("{own}; {note}"),
        };
        Some(at)
    }

    /// Refuse `object` by `rule`: the entry the step has for it already becomes refused, `note`
    /// its note, with no target, placement, rename, reason or gap left; with no entry yet, one is
    /// pushed. A step lists each object once (`story:coverage-rename-one-entry`).
    pub fn refuse_listed(&mut self, object: &str, rule: &str, note: &str) {
        let Some(at) = self.listed(object) else {
            self.refuse(object, rule, note);
            return;
        };
        let e = &mut self.entries[at];
        match e.status {
            Status::Refused => {
                e.note = format!("{}; {note}", e.note);
                return;
            }
            Status::Mapped => self.counts.mapped -= 1,
            Status::MappedWithLoss => self.counts.mapped_with_loss -= 1,
            Status::NotExpressed => self.counts.not_expressed -= 1,
        }
        self.counts.refused += 1;
        self.status = Status::Refused;
        e.status = Status::Refused;
        e.rule = Some(rule.into());
        e.note = note.into();
        e.to = None;
        e.placement = None;
        e.renamed = None;
        e.reason = None;
        e.gap = None;
    }

    /// `note` on the entry of `object`, after its own note, its status and target kept; with no
    /// entry yet, `object` is mapped to `to` with `note`. A step lists each object once
    /// (`story:coverage-rename-one-entry`).
    pub fn mapped_also(&mut self, object: &str, to: &str, note: &str) {
        match self.listed(object) {
            Some(at) => {
                let e = &mut self.entries[at];
                e.note = match e.note.as_str() {
                    "" => note.into(),
                    own => format!("{own}; {note}"),
                };
            }
            None => self.mapped(object, to, note),
        }
    }

    /// The entry at `index` (mapped, or mapped with loss) now maps to nothing written: mapped
    /// with loss, no `to`, `why` before its note. A refused or not expressed entry is left as it
    /// is.
    pub fn unwritten(&mut self, index: usize, why: &str) {
        let Some(e) = self.entries.get_mut(index) else {
            return;
        };
        match e.status {
            Status::Refused | Status::NotExpressed => return,
            Status::Mapped => {
                self.counts.mapped -= 1;
                self.counts.mapped_with_loss += 1;
            }
            Status::MappedWithLoss => {}
        }
        e.status = Status::MappedWithLoss;
        e.to = None;
        e.note = if e.note.is_empty() {
            why.into()
        } else {
            format!("{why}; {}", e.note)
        };
        self.status = self.status.max(Status::MappedWithLoss);
    }

    /// The entry at `index` now maps to `to`.
    pub fn retarget(&mut self, index: usize, to: &str) {
        if let Some(e) = self.entries.get_mut(index) {
            e.to = Some(to.into());
        }
    }

    pub fn refused(&self) -> impl Iterator<Item = &Entry> {
        self.entries.iter().filter(|e| e.status == Status::Refused)
    }
}

#[derive(Serialize)]
struct Report<'a> {
    format: &'static str,
    steps: &'a [Step],
}

/// The report as a JSON value, as `write` writes it.
pub fn to_json(steps: &[Step]) -> Result<serde_json::Value, String> {
    serde_json::to_value(Report {
        format: "cloudspec-coverage/1",
        steps,
    })
    .map_err(|e| e.to_string())
}

pub fn write(path: &Path, steps: &[Step]) -> Result<(), String> {
    let report = Report {
        format: "cloudspec-coverage/1",
        steps,
    };
    let mut text = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
    text.push('\n');
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

/// Print each refused entry to stderr; true when there was one.
pub fn report_refused(steps: &[Step]) -> bool {
    let mut any = false;
    for e in steps.iter().flat_map(Step::refused) {
        any = true;
        eprintln!(
            "refused: {} [{}]: {}",
            e.object,
            e.rule.as_deref().unwrap_or(""),
            e.note
        );
    }
    any
}
