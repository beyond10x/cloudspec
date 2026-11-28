//! The known violations of `cloudspec check --known <file>` (`docs/layers.md` § Known
//! violations): a YAML or JSON list of `{rule, subject, reason, file?}`, the violations a
//! consumer accepts for now, each with its reason. A listed violation the check still reports is
//! moved to the report's `known` and does not fail it; a listed entry the check no longer reports
//! is the report's `stale` and fails it, as a violation the list does not name does.
//!
//! `rule` is a rule of the check, `subject` the violation's subject, `reason` a non-empty text.
//! `file` is the path of the document as the run is given it; with `--batch` every entry names
//! it. An entry without `file` holds for every document of the run; one whose `file` is not a
//! document of the run is not read. Any fault of the list is an error of the run (exit 2).

use super::{FileReport, Violation, RULES};
use crate::yaml::{entries, str_at};
use serde::Serialize;

/// One entry of the list.
pub struct Entry {
    pub file: Option<String>,
    pub rule: String,
    pub subject: String,
    pub reason: String,
}

/// A listed violation the check still reports: the violation and the list's reason.
#[derive(Serialize)]
pub struct Known {
    #[serde(flatten)]
    pub violation: Violation,
    pub reason: String,
}

/// A listed entry the check no longer reports.
#[derive(Serialize)]
pub struct Stale {
    pub rule: String,
    pub subject: String,
    pub reason: String,
}

const FIELDS: [&str; 4] = ["file", "rule", "subject", "reason"];

/// The list at `path`; `batch`: every entry names its `file`.
pub fn read(path: &str, batch: bool) -> Result<Vec<Entry>, String> {
    let (doc, _) = crate::yaml::load(std::path::Path::new(path))
        .map_err(|e| format!("--known {path}: {e}"))?;
    let Some(list) = doc.as_sequence() else {
        return Err(format!(
            "--known {path}: a list of {{rule, subject, reason, file?}}"
        ));
    };
    let mut out: Vec<Entry> = Vec::new();
    for (i, x) in list.iter().enumerate() {
        let at = format!("--known {path}: [{i}]");
        if x.as_mapping().is_none() {
            return Err(format!(
                "{at}: an entry is {{rule, subject, reason, file?}}"
            ));
        }
        if let Some((k, _)) = entries(Some(x))
            .into_iter()
            .find(|(k, _)| !FIELDS.contains(k))
        {
            return Err(format!(
                "{at}.{k}: a field an entry does not declare (rule, subject, reason, file)"
            ));
        }
        let text = |k: &str| str_at(x, &[k]).filter(|s| !s.trim().is_empty());
        let Some(rule) = text("rule") else {
            return Err(format!("{at}.rule: required, a rule of the check"));
        };
        if !RULES.contains(&rule) {
            return Err(format!("{at}.rule: {rule} is no rule of the check"));
        }
        let Some(subject) = text("subject") else {
            return Err(format!("{at}.subject: required, the violation's subject"));
        };
        let Some(reason) = text("reason") else {
            return Err(format!(
                "{at}.reason: required, a non-empty text: why the violation is accepted"
            ));
        };
        let file = text("file").map(str::to_owned);
        if batch && file.is_none() {
            return Err(format!(
                "{at}.file: required with --batch, the path of the document as the run is given it"
            ));
        }
        if out
            .iter()
            .any(|e| e.file == file && e.rule == rule && e.subject == subject)
        {
            return Err(format!("{at}: {rule} on {subject} is listed twice"));
        }
        out.push(Entry {
            file,
            rule: rule.into(),
            subject: subject.into(),
            reason: reason.into(),
        });
    }
    Ok(out)
}

/// Hold the report of one document to the list: each finding (a violation, or a warning) an
/// entry for it names moves to `known`; each such entry with no finding is `stale`. Valid when
/// no violation and no stale entry is left. An error object is left as it is.
pub fn apply(r: &mut FileReport, list: &[Entry]) {
    if r.error.is_some() {
        return;
    }
    let mine: Vec<&Entry> = list
        .iter()
        .filter(|e| e.file.as_deref().is_none_or(|f| f == r.file))
        .collect();
    let listed = |v: &Violation| {
        mine.iter()
            .find(|e| e.rule == v.rule && e.subject == v.subject)
            .map(|e| e.reason.clone())
    };
    let mut known = Vec::new();
    let mut found = |list: &mut Option<Vec<Violation>>| {
        let all = list.take().unwrap_or_default();
        let mut kept = Vec::new();
        for v in all {
            match listed(&v) {
                Some(reason) => known.push(Known {
                    violation: v,
                    reason,
                }),
                None => kept.push(v),
            }
        }
        *list = Some(kept);
    };
    found(&mut r.violations);
    found(&mut r.warnings);
    let stale: Vec<Stale> = mine
        .iter()
        .filter(|e| {
            !known
                .iter()
                .any(|k| k.violation.rule == e.rule && k.violation.subject == e.subject)
        })
        .map(|e| Stale {
            rule: e.rule.clone(),
            subject: e.subject.clone(),
            reason: e.reason.clone(),
        })
        .collect();
    r.valid = r.violations().is_empty() && stale.is_empty();
    r.known = Some(known);
    r.stale = Some(stale);
}
