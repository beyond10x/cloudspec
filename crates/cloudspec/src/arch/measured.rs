//! The KPIs `cloudspec check --json` measures beside the count per rule
//! (`story:checked-replica-kpis`, `docs/cli.md` § KPIs of the check), each a whole number in
//! `kpis` of an architecture's report, so a search over replica counts ranks its variants:
//!
//! - `requested_cpu` and `requested_memory`: over every workload (not an external part), its
//!   instances times what one instance claims (`claims.cpu_millis`, millicores;
//!   `claims.memory_mib`, MiB). A workload that claims no such figure counts 0, and `kpi_notes`
//!   names it under the KPI.
//! - `spread_headroom`: over every workload, the instances left when the node, zone or pool
//!   holding the most of them fails, by the failure domains `single_point_of_failure` judges
//!   (`journeys::headroom`), summed. A sum, not the least of them: a workload of one instance
//!   leaves 0, so the least is 0 in nearly every architecture whatever the replicas of the rest.
//!
//! Each value a search may change is measured at its `value`.

use std::collections::BTreeMap;

use serde_norway::Value;

use crate::arch::format::block_of;
use crate::yaml::entries;

/// The ids of the measured KPIs.
pub const MEASURED: [&str; 3] = ["requested_cpu", "requested_memory", "spread_headroom"];

/// The claim each requested KPI sums, and the words of its note.
const CLAIMED: [(&str, &str, &str); 2] = [
    (MEASURED[0], "cpu_millis", "millicores"),
    (MEASURED[1], "memory_mib", "MiB"),
];

/// The measured KPIs of an architecture document, and a note per KPI that counted a workload 0
/// for want of a claim.
pub fn measure(
    doc: &Value,
) -> (
    BTreeMap<&'static str, usize>,
    BTreeMap<&'static str, String>,
) {
    let plain = crate::marked::unmark(doc);
    let parts = entries(plain.get("parts"));
    let workloads: Vec<(&str, &Value)> = parts
        .iter()
        .filter(|(_, p)| {
            block_of(p) == Some("workloads")
                && p.get("external").and_then(Value::as_bool) != Some(true)
        })
        .copied()
        .collect();
    let mut kpis = BTreeMap::new();
    let mut notes = BTreeMap::new();
    for (id, claim, unit) in CLAIMED {
        let mut sum: u64 = 0;
        let mut unclaimed = Vec::new();
        for (pn, p) in &workloads {
            match p
                .get("claims")
                .and_then(|c| c.get(claim))
                .and_then(Value::as_u64)
            {
                Some(x) => sum += super::rules::instances(p) * x,
                None => unclaimed.push(*pn),
            }
        }
        kpis.insert(id, sum as usize);
        if !unclaimed.is_empty() {
            notes.insert(
                id,
                format!(
                    "counted 0 for the workloads that claim no {claim} ({unit}): {}",
                    unclaimed.join(", ")
                ),
            );
        }
    }
    let headroom: u64 = workloads
        .iter()
        .map(|(pn, p)| super::journeys::headroom(pn, p, &parts))
        .sum();
    kpis.insert(MEASURED[2], headroom as usize);
    (kpis, notes)
}
