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
    /// Whether a nearer layer cannot change it.
    pub locked: bool,
    /// The projects it is for.
    pub applies_to: Categories,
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
    /// An entry that is not active.
    Unused,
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
    /// Returns the fault if the statement has more than one "shall".
    pub fn into_document(self, kind: EntryKind) -> Result<Document, String> {
        let shalls = self
            .statement
            .split(|one: char| !one.is_alphanumeric())
            .filter(|word| word.eq_ignore_ascii_case("shall"))
            .count();
        if shalls != 1 {
            return Err(format!(
                "entity.statement: a statement has one 'shall', and this one has {shalls}"
            ));
        }
        let mut named = self.applies_to.languages.iter().flatten();
        if let Some(fault) = named.find_map(|one| languages::fault(one)) {
            return Err(format!("entity.applies_to.languages: {fault}"));
        }
        if self.status.is_some_and(|status| status != "active") {
            return Ok(Document::Unused);
        }
        Ok(Document::Entry(Entry {
            id: self.rule_id,
            kind,
            statement: self.statement,
            locked: self.locked,
            applies_to: self.applies_to.into(),
        }))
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
    expiration_date: String,
}

impl WaiverFields {
    /// The document that these fields make.
    ///
    /// # Errors
    ///
    /// Returns the fault if the owner names nobody or the date is no date.
    pub fn into_document(self) -> Result<Document, String> {
        let owner = self.owner;
        let parts = [owner.name, owner.role, owner.department, owner.contact];
        let parts: Vec<String> = parts
            .iter()
            .map(|one| one_line(one))
            .filter(|one| !one.is_empty())
            .collect();
        if parts.is_empty() {
            return Err("entity.owner: it names nobody".to_owned());
        }
        let last_day = self.expiration_date.parse().map_err(|_| {
            format!(
                "entity.expiration_date: '{}' is no date",
                self.expiration_date
            )
        })?;
        Ok(Document::Waiver(Waiver {
            id: self.rule_id,
            projects: self.projects,
            reason: one_line(&self.reason),
            owner: parts.join(", "),
            last_day,
        }))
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
