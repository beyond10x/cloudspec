//! The bands of a page whose architecture declares tiers (`docs/layers/composition.md` § Tiers,
//! `crate::arch::tiers`): one band per declared tier, top first, in place of the bands of the
//! layers, and a last band "no tier" for the nodes of no tier (and the binding's node) when there
//! is one. A node sits in the band of its tier; a workload whose `in` names a scope or a group sits
//! in that container's region inside its band.
//!
//! The containers (scopes and groups) nest as on a page without tiers, inside each band that
//! holds a workload in them at any depth: a scope whose workloads lie in three tiers is a region in
//! each of the three bands. The first band (top first) that draws a container gives its region the
//! container's own name as id, so a mark of a check result on the container lands there; each
//! further region of it is `<container>@<band id>`. A container that holds no workload is drawn
//! once, in the band of its own tier (a group's, or the nearest group's above it), else in the
//! band "no tier".

use std::collections::{BTreeMap, BTreeSet};

use agenticspec_render::page::{Panel, Place, Region};
use serde_norway::Value;

use super::map::region;
use crate::arch::{groups, tiers};
use crate::yaml::str_at;

/// One band of the page: the index of its tier (`None` for the band of no tier), its id, label
/// and `in`.
struct Band {
    tier: Option<usize>,
    id: String,
    label: String,
    inside: String,
}

pub struct Bands {
    order: Vec<(String, String)>,
    bands: Vec<Band>,
    /// The tier of each part, as an index of `order`.
    tier: BTreeMap<String, Option<usize>>,
    /// The containers each band draws, closed under the containers above them.
    drawn: BTreeMap<Option<usize>, BTreeSet<String>>,
    /// The id of the region of each container in each band that draws it.
    ids: BTreeMap<(Option<usize>, String), String>,
}

/// `base`, else `base` with `-2`, `-3`, ... after it, whichever no id of `taken` is.
fn free(base: &str, taken: &[String]) -> String {
    let mut id = base.to_owned();
    let mut i = 2;
    while taken.contains(&id) {
        id = format!("{base}-{i}");
        i += 1;
    }
    id
}

impl Bands {
    /// The bands of the page, or `None` when the architecture declares no tier. `all` are the
    /// parts, `nodes` the parts drawn as nodes, `containers` the scopes and groups, `held` each
    /// workload whose `in` names a container with that container, `binding` whether the page
    /// draws a binding's node, and `taken` the ids of every node.
    pub fn of(
        arch: &Value,
        all: &[(&str, &Value)],
        nodes: &[(&str, &Value)],
        containers: &[(&str, &Value)],
        held: &[(&str, &str)],
        binding: bool,
        taken: &[&str],
    ) -> Option<Bands> {
        let order = tiers::declared(arch);
        if order.is_empty() {
            return None;
        }
        let tier: BTreeMap<String, Option<usize>> = all
            .iter()
            .map(|(n, _)| {
                let i = tiers::of(all, n).and_then(|t| order.iter().position(|(x, _)| x == t));
                ((*n).to_owned(), i)
            })
            .collect();
        let is_container = |n: &str| containers.iter().any(|(c, _)| *c == n);
        let above = |n: &str| -> Vec<String> {
            groups::chain(all, n)
                .unwrap_or_default()
                .into_iter()
                .filter(|c| is_container(c))
                .map(String::from)
                .collect()
        };
        let mut drawn: BTreeMap<Option<usize>, BTreeSet<String>> = BTreeMap::new();
        for (w, holder) in held {
            let set = drawn.entry(tier[*w]).or_default();
            set.extend(above(holder));
        }
        for (c, _) in containers {
            if !drawn.values().any(|s| s.contains(*c)) {
                drawn.entry(tier[*c]).or_default().extend(above(c));
            }
        }
        let none =
            binding || nodes.iter().any(|(n, _)| tier[*n].is_none()) || drawn.contains_key(&None);
        let mut ids: Vec<String> = taken.iter().map(|t| (*t).to_owned()).collect();
        let mut bands = Vec::new();
        for (i, (name, _)) in order.iter().enumerate() {
            let id = free(&format!("tier-{name}"), &ids);
            ids.push(id.clone());
            bands.push(Band {
                tier: Some(i),
                id,
                label: name.clone(),
                inside: format!("tier {}", i + 1),
            });
        }
        if none {
            let id = free("tier-none", &ids);
            ids.push(id.clone());
            bands.push(Band {
                tier: None,
                id,
                label: "no tier".into(),
                inside: "outside the tiers".into(),
            });
        }
        let mut region_ids = BTreeMap::new();
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        for b in &bands {
            for (c, _) in containers {
                if !drawn.get(&b.tier).is_some_and(|s| s.contains(*c)) {
                    continue;
                }
                let id = if seen.insert(*c) {
                    (*c).to_owned()
                } else {
                    free(&format!("{c}@{}", b.id), &ids)
                };
                ids.push(id.clone());
                region_ids.insert((b.tier, (*c).to_owned()), id);
            }
        }
        Some(Bands {
            order,
            bands,
            tier,
            drawn,
            ids: region_ids,
        })
    }

    /// The name of the tier of a part, none when it has none.
    pub fn tier(&self, part: &str) -> Option<&str> {
        self.tier
            .get(part)
            .copied()
            .flatten()
            .map(|i| self.order[i].0.as_str())
    }

    fn band(&self, tier: Option<usize>) -> &Band {
        self.bands
            .iter()
            .find(|b| b.tier == tier)
            .expect("a band for every tier and, when used, for no tier")
    }

    /// The id of the band a part sits in when it sits in no container's region.
    pub fn band_of(&self, part: &str) -> String {
        self.band(self.tier.get(part).copied().flatten()).id.clone()
    }

    /// The id of the band of no tier, the binding's node's.
    pub fn untiered(&self) -> String {
        self.band(None).id.clone()
    }

    /// The id of the region of `container` in the band of the workload `part`.
    pub fn region_of(&self, part: &str, container: &str) -> String {
        let tier = self.tier.get(part).copied().flatten();
        self.ids
            .get(&(tier, container.to_owned()))
            .cloned()
            .unwrap_or_else(|| self.band(tier).id.clone())
    }

    /// The region tree of the containers a band draws below `parent`, in document order.
    fn nested(
        &self,
        tier: Option<usize>,
        containers: &[(&str, &Value)],
        all: &[(&str, &Value)],
        parent: Option<&str>,
        label: &str,
    ) -> Vec<Region> {
        let Some(set) = self.drawn.get(&tier) else {
            return Vec::new();
        };
        let names: Vec<&str> = containers
            .iter()
            .map(|(n, _)| *n)
            .filter(|n| set.contains(*n))
            .collect();
        containers
            .iter()
            .filter(|(n, _)| set.contains(*n))
            .filter(|(_, p)| str_at(p, &["in"]).filter(|i| names.contains(i)) == parent)
            .map(|(n, p)| {
                let top = groups::is_group(p) && groups::groups_of(all, n).is_empty();
                region(
                    &self.ids[&(tier, (*n).to_owned())],
                    n,
                    parent.unwrap_or(label).into(),
                    str_at(p, &["per"]).map(Into::into),
                    self.nested(tier, containers, all, Some(n), label),
                    top,
                )
            })
            .collect()
    }

    /// The top-level regions of the page: each band with the containers it draws.
    pub fn regions(&self, containers: &[(&str, &Value)], all: &[(&str, &Value)]) -> Vec<Region> {
        self.bands
            .iter()
            .map(|b| {
                region(
                    &b.id,
                    &b.label,
                    b.inside.clone(),
                    None,
                    self.nested(b.tier, containers, all, None, &b.label),
                    false,
                )
            })
            .collect()
    }

    /// The panel "Tiers": each tier, top first, with its summary, the number of nodes in it and
    /// the tiers a link from it may reach beside itself (`tiers::reach_text`).
    pub fn panel(&self, arch: &Value, nodes: &[(&str, &Value)]) -> Panel {
        let rows = self
            .order
            .iter()
            .enumerate()
            .map(|(i, (name, summary))| {
                let n = nodes
                    .iter()
                    .filter(|(p, _)| self.tier.get(*p).copied().flatten() == Some(i))
                    .count();
                vec![
                    name.clone(),
                    summary.clone(),
                    n.to_string(),
                    tiers::reach_text(arch, &self.order, i),
                ]
            })
            .collect();
        Panel {
            title: "Tiers".into(),
            columns: ["tier", "summary", "parts", "reaches"]
                .map(String::from)
                .to_vec(),
            rows,
            place: Place::Below,
        }
    }
}
