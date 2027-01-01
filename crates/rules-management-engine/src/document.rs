//! Rules, preferences and waivers, as the engine uses them.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::str::FromStr;

use jiff::civil::Date;
use serde::Deserialize;

use crate::categories::{Categories, Category};
use crate::languages;
use crate::scale::RiskScale;

/// The permanent name of a rule or preference, such as `git.no-force-push`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(try_from = "String")]
pub struct RuleId(String);

/// The text is no rule ID.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("'{0}' is not a rule ID, which has the form 'git.no-force-push'")]
pub struct RuleIdError(String);

/// Whether `part` has only lower-case letters, digits and hyphens, and starts
/// with a letter.
pub fn is_slug(part: &str) -> bool {
    part.starts_with(|first: char| first.is_ascii_lowercase()) && is_value(part)
}

/// Whether `part` has only lower-case letters, digits and hyphens, and does not
/// start with a hyphen.
pub fn is_value(part: &str) -> bool {
    let allowed = |one: char| one.is_ascii_lowercase() || one.is_ascii_digit() || one == '-';
    !part.is_empty() && !part.starts_with('-') && part.chars().all(allowed)
}

impl FromStr for RuleId {
    type Err = RuleIdError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if text.contains('.') && text.split('.').all(is_slug) {
            Ok(Self(text.to_owned()))
        } else {
            Err(RuleIdError(text.to_owned()))
        }
    }
}

impl TryFrom<String> for RuleId {
    type Error = RuleIdError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl fmt::Display for RuleId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Whether an entry is binding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    /// It is binding.
    Rule,
    /// It is not binding.
    Preference,
}

/// A rule or a preference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Its permanent name.
    pub id: RuleId,
    /// Whether it is binding.
    pub kind: EntryKind,
    /// The one sentence.
    pub statement: String,
    /// The Markdown below the frontmatter.
    pub body: String,
    /// Whether a nearer layer cannot change it.
    pub locked: bool,
    /// The projects it is for.
    pub applies_to: Categories,
    /// The SHA-256 of its document.
    pub digest: String,
}

/// An exception to a locked rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Waiver {
    /// The rule.
    pub id: RuleId,
    /// The projects that are excused.
    pub projects: BTreeSet<String>,
    /// Why.
    pub reason: String,
    /// Who answers for it.
    pub owner: String,
    /// The first day on which it counts, in UTC, if it has one.
    pub first_day: Option<Date>,
    /// The last day on which it counts, in UTC.
    pub last_day: Date,
}

/// What one document holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Document {
    /// An active rule or preference.
    Entry(Entry),
    /// A waiver.
    Waiver(Waiver),
    /// A risk scale.
    Scale(RiskScale),
    /// An entry that is not active, with its status.
    Unused(Entry, String),
}

#[derive(Deserialize, Default)]
struct AppliesTo {
    languages: Option<BTreeSet<String>>,
    technologies: Option<BTreeSet<String>>,
    forms: Option<BTreeSet<String>>,
    domains: Option<BTreeSet<String>>,
    risk_tiers: Option<BTreeSet<String>>,
    #[serde(default)]
    other: BTreeMap<String, BTreeSet<String>>,
}

impl From<AppliesTo> for Categories {
    fn from(from: AppliesTo) -> Self {
        let known = [
            (Category::Languages, from.languages),
            (Category::Technologies, from.technologies),
            (Category::Forms, from.forms),
            (Category::Domains, from.domains),
            (Category::RiskTier, from.risk_tiers),
        ];
        let known = known
            .into_iter()
            .filter_map(|(category, values)| Some((category, values?)));
        let other = from.other.into_iter();
        known
            .chain(other.map(|(name, values)| (Category::Other(name), values)))
            .collect()
    }
}

/// The fields of a rule or a preference.
#[derive(Deserialize)]
pub struct EntryFields {
    rule_id: RuleId,
    statement: String,
    #[serde(default)]
    locked: bool,
    #[serde(default)]
    applies_to: AppliesTo,
    status: Option<String>,
}

impl EntryFields {
    /// The document that these fields make.
    ///
    /// # Errors
    ///
    /// Returns each fault: more than one "shall", a statement that is not on one
    /// line, and each language that is not known.
    pub fn into_document(self, kind: EntryKind) -> Result<Document, Vec<String>> {
        let mut faults = Vec::new();
        let words = self.statement.split(|one: char| !one.is_alphanumeric());
        let shalls = words
            .filter(|word| word.eq_ignore_ascii_case("shall"))
            .count();
        if shalls != 1 {
            faults.push(format!(
                "entity.statement: a statement has one 'shall', and this one has {shalls}"
            ));
        }
        if self.statement.contains(char::is_control) {
            faults.push("entity.statement: it has a line end or a control character".to_owned());
        }
        let named = self.applies_to.languages.iter().flatten();
        let unknown = named.filter_map(|one| languages::fault(one));
        faults.extend(unknown.map(|fault| format!("entity.applies_to.languages: {fault}")));
        if !faults.is_empty() {
            return Err(faults);
        }
        let entry = Entry {
            id: self.rule_id,
            kind,
            statement: self.statement,
            body: String::new(),
            locked: self.locked,
            applies_to: self.applies_to.into(),
            digest: String::new(),
        };
        Ok(match self.status.filter(|status| status != "active") {
            Some(status) => Document::Unused(entry, status),
            None => Document::Entry(entry),
        })
    }
}

#[derive(Deserialize, Default)]
struct Owner {
    #[serde(default)]
    name: String,
    #[serde(default)]
    role: String,
    #[serde(default)]
    contact: String,
    #[serde(default)]
    department: String,
}

/// The fields of a waiver.
#[derive(Deserialize)]
pub struct WaiverFields {
    rule_id: RuleId,
    projects: BTreeSet<String>,
    reason: String,
    owner: Owner,
    effective_date: Option<String>,
    expiration_date: String,
}

impl WaiverFields {
    /// The document that these fields make.
    ///
    /// # Errors
    ///
    /// Returns each fault: an owner that names nobody, an empty reason, and dates
    /// that are none or that are in the wrong order.
    pub fn into_document(self) -> Result<Document, Vec<String>> {
        let mut faults = Vec::new();
        let owner = self.owner;
        let parts = [owner.name, owner.role, owner.department, owner.contact];
        let parts: Vec<String> = parts
            .iter()
            .map(|one| one_line(one))
            .filter(|one| !one.is_empty())
            .collect();
        if parts.is_empty() {
            faults.push("entity.owner: it names nobody".to_owned());
        }
        let reason = one_line(&self.reason);
        if reason.is_empty() {
            faults.push("entity.reason: it is empty".to_owned());
        }
        let mut day = |key: &str, text: &str| {
            let day = text.parse::<Date>().ok();
            if day.is_none() {
                faults.push(format!("entity.{key}: '{text}' is no date"));
            }
            day
        };
        let first_day = self
            .effective_date
            .and_then(|text| day("effective_date", &text));
        let last_day = day("expiration_date", &self.expiration_date);
        if last_day.is_some() && first_day > last_day {
            faults.push("entity.effective_date: it is after the expiration date".to_owned());
        }
        match last_day {
            Some(last_day) if faults.is_empty() => Ok(Document::Waiver(Waiver {
                id: self.rule_id,
                projects: self.projects,
                reason,
                owner: parts.join(", "),
                first_day,
                last_day,
            })),
            _ => Err(faults),
        }
    }
}

/// `text` on one line, so that it cannot add a heading or a list item to the
/// assembled text.
pub fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rule_id_has_at_least_two_parts_in_lower_case() {
        for good in ["git.no-force-push", "a.b.c", "a1.b2"] {
            assert!(good.parse::<RuleId>().is_ok(), "{good}");
        }
        for bad in [
            "", "git", "git.", ".git", "Git.x", "git.1x", "git x.y", "a..b",
        ] {
            assert!(bad.parse::<RuleId>().is_err(), "{bad}");
        }
    }
}
