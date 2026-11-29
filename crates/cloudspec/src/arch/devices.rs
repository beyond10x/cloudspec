//! The devices a workload asks of its node (`docs/layers/workloads.md` § Devices): `devices:
//! [{kind: gpu | accelerator, count: <n>, memory?: <n>Ki | Mi | Gi | Ti, optional?: false}]` on a
//! service or a process, each a device class of `cloud.inventory.Device` (`class_name`, its
//! `memory_bytes`). An optional device is one the workload runs without when its node has none.
//!
//! - `device_kind_unknown`: an entry with no `kind`, or one other than `gpu` or `accelerator`;
//! - `device_count_invalid`: an entry with no `count`, or one that is no whole number of at
//!   least 1;
//! - `unknown_value`: `devices` that is no list, an entry that is no map of these four fields,
//!   a `memory` that is no size and an `optional` that is no bool.

use serde_norway::Value;

use super::format::block_of;
use super::Checker;
use crate::yaml::{entries, seq, str_at};

/// The device kinds a workload may ask for: the classes of `cloud.inventory.Device` a workload
/// holds whole (a slice and an interconnect domain are the runtime's).
pub const KINDS: [&str; 2] = ["gpu", "accelerator"];

const FIELDS: [&str; 4] = ["kind", "count", "memory", "optional"];
const FORM: &str =
    "{kind: gpu | accelerator, count: <n>, memory?: <n>Ki | Mi | Gi | Ti, optional?: false}";

/// One device entry as the generators read it, after the check admitted it.
pub struct Device<'a> {
    pub kind: &'a str,
    pub count: u64,
    pub memory: Option<&'a str>,
    pub optional: bool,
}

/// The devices of a part the check admits, each with its index; an entry of another form is
/// left out.
pub fn of(p: &Value) -> Vec<(usize, Device<'_>)> {
    seq(p.get("devices"))
        .iter()
        .enumerate()
        .filter_map(|(i, x)| {
            let kind = str_at(x, &["kind"]).filter(|k| KINDS.contains(k))?;
            let count = x.get("count").and_then(Value::as_u64).filter(|n| *n >= 1)?;
            Some((
                i,
                Device {
                    kind,
                    count,
                    memory: str_at(x, &["memory"]),
                    optional: x.get("optional").and_then(Value::as_bool) == Some(true),
                },
            ))
        })
        .collect()
}

pub(super) fn part(c: &mut Checker, pn: &str, p: &Value) {
    if block_of(p) != Some("workloads")
        || !matches!(str_at(p, &["kind"]), Some("service" | "process"))
    {
        return;
    }
    let Some(v) = p.get("devices") else { return };
    let pp = format!("parts.{pn}.devices");
    let Some(list) = v.as_sequence() else {
        c.add("unknown_value", pn, &pp, format!("{pp}: a list of {FORM}"));
        return;
    };
    for (i, x) in list.iter().enumerate() {
        let xp = format!("{pp}[{i}]");
        if x.as_mapping().is_none() || !entries(Some(x)).iter().all(|(k, _)| FIELDS.contains(k)) {
            c.add(
                "unknown_value",
                pn,
                &xp,
                format!("{xp}: a device is {FORM}"),
            );
            continue;
        }
        let kind = str_at(x, &["kind"]);
        if !kind.is_some_and(|k| KINDS.contains(&k)) {
            let at = format!("{xp}.kind");
            let given = kind.map_or("none".to_owned(), |k| format!("{k:?}"));
            c.add(
                "device_kind_unknown",
                pn,
                &at,
                format!(
                    "{at}: {given} is no device kind a workload asks for ({})",
                    KINDS.join(", ")
                ),
            );
        }
        let count = x.get("count");
        if !count.and_then(Value::as_u64).is_some_and(|n| n >= 1) {
            let at = format!("{xp}.count");
            let given = count.map_or("none".to_owned(), |n| {
                serde_norway::to_string(n)
                    .unwrap_or_default()
                    .trim()
                    .to_owned()
            });
            c.add(
                "device_count_invalid",
                pn,
                &at,
                format!(
                    "{at}: {given} is no count of devices; a count is a whole number of at least 1"
                ),
            );
        }
        if let Some(m) = x.get("memory") {
            if !m.as_str().is_some_and(crate::config::size_form) {
                let at = format!("{xp}.memory");
                c.add(
                    "unknown_value",
                    pn,
                    &at,
                    format!("{at}: the memory of one device is a size, a whole number of at least 1 then Ki, Mi, Gi or Ti"),
                );
            }
        }
        if x.get("optional").is_some_and(|o| o.as_bool().is_none()) {
            let at = format!("{xp}.optional");
            c.add(
                "unknown_value",
                pn,
                &at,
                format!("{at}: true (the workload runs without the device when its node has none) or false"),
            );
        }
    }
}
