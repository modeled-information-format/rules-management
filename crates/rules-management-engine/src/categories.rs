//! The categories of a project, and what an entry asks of them.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// The values of `softwareType` in publiccode.yml.
pub const FORMS: [&str; 9] = [
    "standalone/mobile",
    "standalone/iot",
    "standalone/desktop",
    "standalone/web",
    "standalone/backend",
    "standalone/other",
    "addon",
    "library",
    "configurationFiles",
];

/// One kind of category.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Category {
    /// Programming languages.
    Languages,
    /// Frameworks, platforms and tools.
    Technologies,
    /// Forms of software.
    Forms,
    /// Fields that the software serves.
    Domains,
    /// The risk tier.
    RiskTier,
    /// A category of the owner's own.
    Other(String),
}

impl fmt::Display for Category {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Languages => f.write_str("languages"),
            Self::Technologies => f.write_str("technologies"),
            Self::Forms => f.write_str("forms"),
            Self::Domains => f.write_str("domains"),
            Self::RiskTier => f.write_str("risk tier"),
            Self::Other(name) => write!(f, "`{name}`"),
        }
    }
}

/// Values by category. A category that is not there is not set.
pub type Categories = BTreeMap<Category, BTreeSet<String>>;

/// Whether an entry fits a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fit {
    /// Each category matches.
    Yes,
    /// One category rules it out.
    No,
    /// These categories are not set, and no other one rules it out.
    Unknown(Vec<Category>),
}

/// Compares what an entry asks with what a project has.
pub fn fit(asked: &Categories, project: &Categories) -> Fit {
    let mut missing = Vec::new();
    for (category, values) in asked {
        match project.get(category) {
            None => missing.push(category.clone()),
            Some(set) if set.is_disjoint(values) => return Fit::No,
            Some(_) => {},
        }
    }
    if missing.is_empty() {
        Fit::Yes
    } else {
        Fit::Unknown(missing)
    }
}

/// The categories that rule an entry out: the project has set them, and no value
/// is shared.
pub fn mismatches(asked: &Categories, project: &Categories) -> Vec<Category> {
    let differs = |(category, values): &(&Category, &BTreeSet<String>)| {
        let own = project.get(category);
        own.is_some_and(|own| own.is_disjoint(values))
    };
    let ruled_out = asked.iter().filter(differs);
    ruled_out.map(|(category, _)| category.clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(category: Category, values: &[&str]) -> (Category, BTreeSet<String>) {
        (category, values.iter().map(ToString::to_string).collect())
    }

    #[test]
    fn an_entry_without_categories_fits_every_project() {
        assert_eq!(fit(&Categories::new(), &Categories::new()), Fit::Yes);
    }

    #[test]
    fn one_shared_value_is_a_match() {
        let asked = [set(Category::Languages, &["Rust", "Go"])].into();
        let project = [set(Category::Languages, &["Go", "C"])].into();
        assert_eq!(fit(&asked, &project), Fit::Yes);
    }

    #[test]
    fn every_category_has_to_match() {
        let asked = [
            set(Category::Languages, &["Rust"]),
            set(Category::Forms, &["library"]),
        ]
        .into();
        let project = [
            set(Category::Languages, &["Rust"]),
            set(Category::Forms, &["addon"]),
        ]
        .into();
        assert_eq!(fit(&asked, &project), Fit::No);
    }

    #[test]
    fn a_category_that_is_not_set_leaves_the_entry_undecided() {
        let asked = [
            set(Category::Languages, &["Rust"]),
            set(Category::RiskTier, &["high"]),
        ]
        .into();
        let project = [set(Category::Languages, &["Rust"])].into();
        assert_eq!(
            fit(&asked, &project),
            Fit::Unknown(vec![Category::RiskTier])
        );
    }

    #[test]
    fn a_category_that_rules_out_wins_over_one_that_is_not_set() {
        let asked = [
            set(Category::Languages, &["Rust"]),
            set(Category::RiskTier, &["high"]),
        ]
        .into();
        let project = [set(Category::Languages, &["Go"])].into();
        assert_eq!(fit(&asked, &project), Fit::No);
    }

    #[test]
    fn an_empty_list_is_set_and_matches_nothing() {
        let asked = [set(Category::Domains, &["education"])].into();
        let project = [set(Category::Domains, &[])].into();
        assert_eq!(fit(&asked, &project), Fit::No);
    }
}
