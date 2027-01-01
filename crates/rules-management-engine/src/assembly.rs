//! Which entry wins, and whether it fits the project.

use std::collections::BTreeSet;

use jiff::civil::Date;

use crate::categories::{Category, Fit, fit, mismatches};
use crate::document::{Entry, RuleId, Waiver};
use crate::layer::Layer;
use crate::project::Project;

/// An entry that is in the set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selected {
    /// The entry.
    pub entry: Entry,
    /// The layer it comes from.
    pub layer: String,
    /// Whether its lock holds.
    pub is_held: bool,
}

/// An entry that may fit, if the project said more about itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Undecided {
    /// The entry.
    pub id: RuleId,
    /// What the project does not say.
    pub missing: Vec<Category>,
}

/// Where the project's own files were read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {
    /// In the working folder, because trunk reading is off.
    Folder,
    /// In the working folder, although trunk reading is on, and why.
    FolderBecause(String),
    /// On the trunk.
    Trunk {
        /// The branch, such as `origin/main`.
        branch: String,
        /// The full ID of the commit.
        commit: String,
        /// The day of the commit.
        date: String,
    },
}

/// The rules and preferences for one project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssembledSet {
    /// The entries, by ID.
    pub selected: Vec<Selected>,
    /// The entries that nobody can decide on, by ID.
    pub undecided: Vec<Undecided>,
    /// What locks, waivers and exclusions did.
    pub notes: Vec<String>,
    /// What a merge of the working folder would change.
    pub pending: Vec<String>,
    /// Where the project's own files were read.
    pub origin: Origin,
}

/// Puts the set together. `shared` has the layers before the project's, farthest
/// first.
pub fn assemble(shared: &[Layer], project: &Project, today: Date) -> AssembledSet {
    let layers: Vec<&Layer> = shared.iter().chain([&project.layer]).collect();
    let mut set = AssembledSet {
        selected: Vec::new(),
        undecided: Vec::new(),
        notes: Vec::new(),
        pending: Vec::new(),
        origin: Origin::Folder,
    };
    let ids: BTreeSet<&RuleId> = layers
        .iter()
        .flat_map(|layer| layer.entries.keys())
        .chain(&project.file.exclude)
        .chain(
            layers
                .iter()
                .flat_map(|one| one.waivers.iter().map(|waiver| &waiver.id)),
        )
        .collect();
    for id in ids {
        let one = OneId {
            id,
            layers: &layers,
            project,
            today,
        };
        one.decide(&mut set);
    }
    set
}

/// Whether an entry is in the set, and if not, why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Use {
    /// It is in the set.
    Used {
        /// Whether its lock holds.
        is_held: bool,
    },
    /// A farther layer locked the rule.
    Locked {
        /// The layer.
        by: String,
    },
    /// A nearer layer has an entry with the same ID.
    Replaced {
        /// The layer.
        by: String,
    },
    /// The project file excludes it.
    Excluded,
    /// These categories of the project do not match.
    Unfit(Vec<Category>),
    /// The project does not say enough about itself.
    Undecided(Vec<Category>),
    /// Its status is not `active`.
    Inactive(String),
}

/// An entry of a layer, and what became of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Explained {
    /// The entry.
    pub entry: Entry,
    /// Its layer.
    pub layer: String,
    /// Whether it is used.
    pub used: Use,
}

/// Every entry of every layer, by ID and then with the nearest layer first.
pub fn explain(shared: &[Layer], project: &Project, today: Date) -> Vec<Explained> {
    let layers: Vec<&Layer> = shared.iter().chain([&project.layer]).collect();
    let mut all = Vec::new();
    for (at, layer) in layers.iter().enumerate().rev() {
        let one = |entry: &Entry, used| Explained {
            entry: entry.clone(),
            layer: layer.name.clone(),
            used,
        };
        all.extend(layer.entries.values().map(|entry| {
            let about = OneId {
                id: &entry.id,
                layers: &layers,
                project,
                today,
            };
            one(entry, about.used(at, entry))
        }));
        let unused = layer.unused.iter();
        all.extend(unused.map(|(entry, status)| one(entry, Use::Inactive(status.clone()))));
    }
    // The sort keeps the order of the layers.
    all.sort_by(|one, other| one.entry.id.cmp(&other.entry.id));
    all
}

/// Everything about one ID.
struct OneId<'a> {
    id: &'a RuleId,
    layers: &'a [&'a Layer],
    project: &'a Project,
    today: Date,
}

impl OneId<'_> {
    fn entry(&self, at: usize) -> Option<&Entry> {
        self.layers.get(at)?.entries.get(self.id)
    }

    fn name(&self, at: usize) -> &str {
        self.layers.get(at).map_or("", |layer| &layer.name)
    }

    /// The waivers of one layer for this rule and this project.
    fn waivers(&self, at: usize) -> impl Iterator<Item = &Waiver> {
        let waivers = self.layers.get(at).into_iter();
        let project = self.project.file.id.as_ref();
        waivers.flat_map(|layer| &layer.waivers).filter(move |one| {
            let names = |project| one.projects.contains(project);
            one.id == *self.id && project.is_some_and(names)
        })
    }

    /// The waiver of one layer that counts today, and longest.
    fn waiver(&self, at: usize) -> Option<&Waiver> {
        let has_begun = |one: &Waiver| one.first_day.is_none_or(|day| day <= self.today);
        self.waivers(at)
            .filter(|one| has_begun(one) && self.today <= one.last_day)
            .max_by_key(|one| one.last_day)
    }

    fn locks(&self, at: usize) -> bool {
        self.entry(at).is_some_and(|entry| entry.locked)
    }

    /// The farthest layer whose lock holds.
    fn lock(&self, notes: &mut Vec<String>) -> Option<usize> {
        for at in (0..self.layers.len()).filter(|at| self.locks(*at)) {
            let Some(waiver) = self.waiver(at) else {
                return Some(at);
            };
            notes.push(format!(
                "A waiver of {} lifts its lock on `{}` for this project. Reason: {} \
                 Owner: {}. Last day: {}.",
                self.name(at),
                self.id,
                sentence(&waiver.reason),
                waiver.owner,
                waiver.last_day
            ));
        }
        None
    }

    /// The nearest layer with an entry.
    fn nearest(&self) -> Option<usize> {
        let mut nearest_first = (0..self.layers.len()).rev();
        nearest_first.find(|at| self.entry(*at).is_some())
    }

    /// What becomes of the entry of one layer.
    fn used(&self, at: usize, entry: &Entry) -> Use {
        let lock = self.lock(&mut Vec::new());
        if let Some(held) = lock.filter(|held| *held != at) {
            let by = self.name(held).to_owned();
            return Use::Locked { by };
        }
        if lock.is_none() && self.project.file.exclude.contains(self.id) {
            return Use::Excluded;
        }
        let nearest = self.nearest().filter(|nearest| *nearest != at);
        if let Some(nearest) = nearest.filter(|_| lock.is_none()) {
            let by = self.name(nearest).to_owned();
            return Use::Replaced { by };
        }
        let project = &self.project.file.categories;
        match fit(&entry.applies_to, project) {
            Fit::Yes => Use::Used {
                is_held: lock.is_some(),
            },
            Fit::No => Use::Unfit(mismatches(&entry.applies_to, project)),
            Fit::Unknown(missing) => Use::Undecided(missing),
        }
    }

    fn decide(&self, set: &mut AssembledSet) {
        let lock = self.lock(&mut set.notes);
        self.note_useless_waivers(lock, &mut set.notes);
        let is_excluded = self.project.file.exclude.contains(self.id);
        let Some(at) = lock.or_else(|| self.nearest()) else {
            if is_excluded {
                let note = format!("The project excludes `{}`, which no layer has.", self.id);
                set.notes.push(note);
            }
            return;
        };
        if let Some(held) = lock {
            self.note_defeated(held, is_excluded, &mut set.notes);
        } else if is_excluded {
            return;
        }
        let Some(entry) = self.entry(at) else {
            return;
        };
        match fit(&entry.applies_to, &self.project.file.categories) {
            Fit::No => {},
            Fit::Unknown(missing) => set.undecided.push(Undecided {
                id: self.id.clone(),
                missing,
            }),
            Fit::Yes => set.selected.push(Selected {
                entry: entry.clone(),
                layer: self.name(at).to_owned(),
                is_held: lock.is_some(),
            }),
        }
    }

    /// Reports each waiver that lifts nothing. `held` is the layer whose lock holds.
    fn note_useless_waivers(&self, held: Option<usize>, notes: &mut Vec<String>) {
        let all = (0..self.layers.len()).flat_map(|at| self.waivers(at).map(move |one| (at, one)));
        let useless = all.filter_map(|(at, waiver)| {
            let why = self.why_useless(at, waiver, held)?;
            let (id, layer) = (self.id, self.name(at));
            Some(format!("The waiver of {layer} for `{id}` {why}"))
        });
        notes.extend(useless);
    }

    fn why_useless(&self, at: usize, waiver: &Waiver, held: Option<usize>) -> Option<String> {
        if !self.locks(at) {
            let why = "is ignored. Only a layer that locks the rule can waive its lock.";
            return Some(why.to_owned());
        }
        if let Some(holder) = held.filter(|held| *held < at) {
            let holder = self.name(holder);
            return Some(format!("is ignored. The lock of {holder} holds."));
        }
        if self.waiver(at).is_some() {
            return None;
        }
        let first_day = waiver.first_day.filter(|day| *day > self.today);
        Some(first_day.map_or_else(
            || format!("expired. Its last day was {}.", waiver.last_day),
            |day| format!("has not begun. Its first day is {day}."),
        ))
    }

    fn note_defeated(&self, held: usize, is_excluded: bool, notes: &mut Vec<String>) {
        let (id, holder) = (self.id, self.name(held));
        for at in held + 1..self.layers.len() {
            if self.entry(at).is_some() {
                let layer = self.name(at);
                notes.push(format!(
                    "The entry `{id}` of {layer} is not used. {holder} locked the rule."
                ));
            }
        }
        if is_excluded {
            notes.push(format!(
                "The project excludes `{id}`. {holder} locked it, so the exclusion has no effect."
            ));
        }
    }
}

/// `text` with a period at its end.
fn sentence(text: &str) -> String {
    if text.ends_with(['.', '!', '?']) {
        text.to_owned()
    } else {
        format!("{text}.")
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use jiff::civil::date;

    use super::*;
    use crate::config::ProjectFile;
    use crate::document::EntryKind;

    const NAMES: [&str; 4] = ["far", "near", "user", "project"];
    const TODAY: Date = date(2026, 12, 31);

    /// What one layer can say about one rule.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Says {
        Nothing,
        Entry,
        Locked,
        LockedAndWaived,
        LockedAndExpired,
        WaiverAlone,
    }

    const ALL: [Says; 6] = [
        Says::Nothing,
        Says::Entry,
        Says::Locked,
        Says::LockedAndWaived,
        Says::LockedAndExpired,
        Says::WaiverAlone,
    ];

    fn id() -> RuleId {
        "git.no-force-push".parse().unwrap()
    }

    fn layer(name: &str, says: Says) -> Layer {
        let entry = Entry {
            id: id(),
            kind: EntryKind::Rule,
            statement: format!("The assistant shall follow {name}."),
            body: String::new(),
            locked: !matches!(says, Says::Entry),
            applies_to: BTreeMap::new(),
            digest: String::new(),
        };
        let last_day = match says {
            Says::LockedAndExpired => date(2026, 12, 30),
            _ => TODAY,
        };
        let waiver = Waiver {
            id: id(),
            projects: ["example".to_owned()].into(),
            reason: "a reason".to_owned(),
            owner: "somebody".to_owned(),
            first_day: None,
            last_day,
        };
        let has_entry = !matches!(says, Says::Nothing | Says::WaiverAlone);
        let has_waiver = matches!(
            says,
            Says::LockedAndWaived | Says::LockedAndExpired | Says::WaiverAlone
        );
        Layer {
            name: name.to_owned(),
            entries: has_entry.then_some((id(), entry)).into_iter().collect(),
            waivers: has_waiver.then_some(waiver).into_iter().collect(),
            ..Layer::default()
        }
    }

    fn set_of(says: [Says; 4], is_excluded: bool) -> AssembledSet {
        let (shared, project) = parts_of(says, is_excluded);
        assemble(&shared, &project, TODAY)
    }

    fn parts_of(says: [Says; 4], is_excluded: bool) -> (Vec<Layer>, Project) {
        let mut layers: Vec<Layer> = NAMES
            .iter()
            .zip(says)
            .map(|(name, says)| layer(name, says))
            .collect();
        let file = ProjectFile {
            id: Some("example".to_owned()),
            exclude: is_excluded.then(id).into_iter().collect(),
            ..ProjectFile::default()
        };
        let project = Project {
            file,
            layer: layers.pop().unwrap(),
        };
        (layers, project)
    }

    /// Every set of four layers, with and without an exclusion.
    fn every_case() -> impl Iterator<Item = ([Says; 4], bool)> {
        (0..6 * 6 * 6 * 6 * 2_usize).map(|number| {
            let pick = |divisor: usize| ALL[number / divisor % 6];
            ([pick(2), pick(12), pick(72), pick(432)], number % 2 == 1)
        })
    }

    fn holds(says: Says) -> bool {
        matches!(says, Says::Locked | Says::LockedAndExpired)
    }

    #[test]
    fn a_held_lock_always_wins() {
        let mut seen = 0;
        for (says, is_excluded) in every_case() {
            let Some(at) = says.iter().position(|one| holds(*one)) else {
                continue;
            };
            seen += 1;
            let set = set_of(says, is_excluded);
            assert_eq!(set.selected.len(), 1, "{says:?}");
            assert_eq!(set.selected[0].layer, NAMES[at], "{says:?}");
            assert!(set.selected[0].is_held);
        }
        assert_eq!(seen, 2 * (1296 - 256));
    }

    #[test]
    fn without_a_held_lock_the_nearest_entry_wins_unless_it_is_excluded() {
        for (says, is_excluded) in every_case() {
            if says.iter().any(|one| holds(*one)) {
                continue;
            }
            let set = set_of(says, is_excluded);
            let has_entry = |one: &Says| matches!(one, Says::Entry | Says::LockedAndWaived);
            let nearest = says.iter().rposition(has_entry).filter(|_| !is_excluded);
            let layer = set.selected.first().map(|one| one.layer.as_str());
            assert_eq!(layer, nearest.map(|at| NAMES[at]), "{says:?}");
            assert!(!set.selected.iter().any(|one| one.is_held));
        }
    }

    #[test]
    fn whatever_a_lock_defeats_is_said() {
        for (says, is_excluded) in every_case() {
            let Some(at) = says.iter().position(|one| holds(*one)) else {
                continue;
            };
            let entries = says[at + 1..]
                .iter()
                .filter(|one| !matches!(one, Says::Nothing | Says::WaiverAlone))
                .count();
            let notes = set_of(says, is_excluded).notes;
            let said = notes.iter().filter(|one| one.contains("is not used"));
            assert_eq!(said.count(), entries, "{says:?}");
            let excluded = notes.iter().any(|one| one.contains("has no effect"));
            assert_eq!(excluded, is_excluded, "{says:?}");
        }
    }

    #[test]
    fn what_is_explained_is_what_is_assembled() {
        for (says, is_excluded) in every_case() {
            let (shared, project) = parts_of(says, is_excluded);
            let set = assemble(&shared, &project, TODAY);
            let all = explain(&shared, &project, TODAY);
            let has_entry = |one: &&Says| !matches!(one, Says::Nothing | Says::WaiverAlone);
            assert_eq!(all.len(), says.iter().filter(has_entry).count());
            let used = all.iter().filter_map(|one| match one.used {
                Use::Used { is_held } => Some((one.layer.clone(), is_held)),
                _ => None,
            });
            let selected = set.selected.iter();
            let selected = selected.map(|one| (one.layer.clone(), one.is_held));
            let (used, selected): (Vec<_>, Vec<_>) = (used.collect(), selected.collect());
            assert_eq!(used, selected, "{says:?} {is_excluded}");
        }
    }

    #[test]
    fn a_waiver_from_another_layer_is_ignored_and_reported() {
        let set = set_of(
            [
                Says::Locked,
                Says::Nothing,
                Says::Nothing,
                Says::WaiverAlone,
            ],
            false,
        );
        assert!(set.selected[0].is_held);
        assert!(set.notes[0].starts_with("The waiver of project for"));
    }

    #[test]
    fn a_waiver_in_use_is_shown_with_its_reason_owner_and_last_day() {
        let says = [
            Says::LockedAndWaived,
            Says::Nothing,
            Says::Nothing,
            Says::Nothing,
        ];
        let expected = "A waiver of far lifts its lock on `git.no-force-push` for this project. \
                        Reason: a reason. Owner: somebody. Last day: 2026-12-31.";
        assert_eq!(set_of(says, false).notes, [expected]);
    }

    #[test]
    fn a_waiver_for_another_project_does_nothing() {
        let shared = [layer("far", Says::LockedAndWaived)];
        for name in [None, Some("other".to_owned())] {
            let mut project = Project::default();
            project.file.id = name;
            let set = assemble(&shared, &project, TODAY);
            assert!(set.selected[0].is_held);
            assert!(set.notes.is_empty());
        }
    }

    #[test]
    fn an_exclusion_of_an_unknown_id_is_reported() {
        let set = set_of([Says::Nothing; 4], true);
        assert!(set.notes[0].ends_with("which no layer has."));
    }

    #[test]
    fn a_waiver_counts_only_from_its_first_day() {
        let mut shared = [layer("far", Says::LockedAndWaived)];
        let mut project = Project::default();
        project.file.id = Some("example".to_owned());
        for (day, is_held) in [(TODAY, false), (date(2027, 1, 1), true)] {
            shared[0].waivers[0].first_day = Some(day);
            shared[0].waivers[0].last_day = date(2027, 2, 1);
            let set = assemble(&shared, &project, TODAY);
            assert_eq!(set.selected[0].is_held, is_held, "{day}");
            let is_said = set.notes[0].ends_with("has not begun. Its first day is 2027-01-01.");
            assert_eq!(is_said, is_held, "{:?}", set.notes);
        }
    }

    #[test]
    fn a_waiver_behind_a_farther_lock_is_reported() {
        let says = [
            Says::Locked,
            Says::LockedAndWaived,
            Says::Nothing,
            Says::Nothing,
        ];
        let notes = set_of(says, false).notes;
        let expected =
            "The waiver of near for `git.no-force-push` is ignored. The lock of far holds.";
        assert!(notes.iter().any(|one| one == expected), "{notes:?}");
    }
}
