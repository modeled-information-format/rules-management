//! The assembled set as Markdown.

use crate::assembly::{AssembledSet, Origin, Selected, Undecided};
use crate::document::EntryKind;
use crate::project::FILE;

impl AssembledSet {
    /// The text for the assistant. The same set gives the same bytes.
    #[must_use]
    pub fn text(&self) -> String {
        let of = |kind| {
            let all = self.selected.iter();
            all.filter(move |one| one.entry.kind == kind)
        };
        let rules: Vec<String> = of(EntryKind::Rule).map(entry).collect();
        let preferences: Vec<String> = of(EntryKind::Preference).map(entry).collect();
        let mut text = format!(
            "# Rules for this project\n\nSet: {}, {}, {} undecided. Part 1 of 1.\n",
            count(rules.len(), "rule"),
            count(preferences.len(), "preference"),
            self.undecided.len(),
        );
        text.push_str(&origin(&self.origin));
        let undecided: Vec<String> = self.undecided.iter().map(undecided).collect();
        let pending = self.pending.iter();
        let pending: Vec<String> = pending
            .map(|one| format!("{one}. It takes effect after a merge and a fetch."))
            .collect();
        for (heading, lines) in [
            ("Rules (binding)", &rules),
            ("Preferences (not binding)", &preferences),
            ("Undecided", &undecided),
            ("Pending on this branch", &pending),
            ("Notes", &self.notes),
        ] {
            if !lines.is_empty() {
                text.extend(["\n## ", heading, "\n\n- ", &lines.join("\n- "), "\n"]);
            }
        }
        text
    }
}

fn count(number: usize, noun: &str) -> String {
    let end = if number == 1 { "" } else { "s" };
    format!("{number} {noun}{end}")
}

fn origin(origin: &Origin) -> String {
    match origin {
        Origin::Folder => String::new(),
        Origin::FolderBecause(why) => {
            format!("Project rules: the working folder, because {why}.\n")
        },
        Origin::Trunk {
            branch,
            commit,
            date,
        } => {
            let short = commit.get(..7).unwrap_or(commit);
            format!("Project rules: {branch} at {short}, {date}.\n")
        },
    }
}

fn entry(one: &Selected) -> String {
    let lock = if one.is_held { ", locked" } else { "" };
    format!(
        "{} `{}`, {}{lock}",
        one.entry.statement, one.entry.id, one.layer
    )
}

fn undecided(one: &Undecided) -> String {
    let missing: Vec<String> = one.missing.iter().map(|it| format!("no {it}")).collect();
    format!(
        "`{}` is left out: the project has {}. `{FILE}` can set it.",
        one.id,
        missing.join(" and ")
    )
}
