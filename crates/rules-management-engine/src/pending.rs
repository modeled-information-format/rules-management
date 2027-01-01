//! What a merge of the working folder would change.

use std::collections::{BTreeMap, BTreeSet};

use crate::document::{RuleId, Waiver};
use crate::project::Project;
use crate::scale::RiskScale;

/// Each change from `trunk` to `working`, as a sentence without its last part.
pub fn changes(trunk: &Project, working: &Project) -> Vec<String> {
    let mut found = Vec::new();
    if trunk.file.id != working.file.id {
        let name = |one: &Option<String>| one.clone().unwrap_or_else(|| "none".to_owned());
        let (old, new) = (name(&trunk.file.id), name(&working.file.id));
        found.push(format!("The project ID would change from {old} to {new}"));
    }
    let (old, new) = (&trunk.file.categories, &working.file.categories);
    let categories: BTreeSet<_> = old.keys().chain(new.keys()).collect();
    for category in categories {
        let (old, new) = (old.get(category), new.get(category));
        if old != new {
            let (old, new) = (values(old), values(new));
            found.push(format!("The {category} would change from {old} to {new}"));
        }
    }
    let (old, new) = (&trunk.file.exclude, &working.file.exclude);
    let added = new.difference(old);
    found.extend(added.map(|id| format!("`{id}` would be excluded")));
    let removed = old.difference(new);
    found.extend(removed.map(|id| format!("`{id}` would not be excluded any more")));
    entries(trunk, working, &mut found);
    waivers(trunk, working, &mut found);
    let scales = |project: &Project| -> Vec<RiskScale> {
        let all = project.layer.scales.iter();
        all.map(|(_, scale)| scale.clone()).collect()
    };
    if scales(trunk) != scales(working) {
        found.push("The project's risk scale would change".to_owned());
    }
    found
}

fn values(set: Option<&BTreeSet<String>>) -> String {
    match set {
        None => "none".to_owned(),
        Some(set) if set.is_empty() => "an empty list".to_owned(),
        Some(set) => set.iter().cloned().collect::<Vec<_>>().join(", "),
    }
}

fn entries(trunk: &Project, working: &Project, found: &mut Vec<String>) {
    let (old, new) = (&trunk.layer.entries, &working.layer.entries);
    let ids: BTreeSet<&RuleId> = old.keys().chain(new.keys()).collect();
    for id in ids {
        let what = match (old.get(id), new.get(id)) {
            (None, Some(_)) => "be added",
            (Some(_), None) => "be removed",
            (old, new) if old != new => "change",
            _ => continue,
        };
        found.push(format!("The project's entry `{id}` would {what}"));
    }
}

fn waivers(trunk: &Project, working: &Project, found: &mut Vec<String>) {
    let by_id = |project: &Project| {
        let mut all: BTreeMap<RuleId, Vec<Waiver>> = BTreeMap::new();
        for waiver in &project.layer.waivers {
            all.entry(waiver.id.clone())
                .or_default()
                .push(waiver.clone());
        }
        all
    };
    let (old, new) = (by_id(trunk), by_id(working));
    let ids: BTreeSet<&RuleId> = old.keys().chain(new.keys()).collect();
    let changed = ids.into_iter().filter(|id| old.get(id) != new.get(id));
    found.extend(changed.map(|id| format!("The project's waivers for `{id}` would change")));
}
