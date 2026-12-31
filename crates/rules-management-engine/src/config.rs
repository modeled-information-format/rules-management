//! The user's file, and the project file.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::Deserialize;

use crate::categories::{Categories, Category, FORMS};
use crate::document::{RuleId, is_slug, is_value};
use crate::error::EngineError;
use crate::folder::read_optional;
use crate::languages;

/// Reads TOML. A fault names the line, which holds the key.
fn parse<T: for<'de> Deserialize<'de>>(content: &[u8]) -> Result<T, String> {
    let text = std::str::from_utf8(content).map_err(|_| "it is not UTF-8 text".to_owned())?;
    toml::from_str(text).map_err(|fault| {
        let Some(span) = fault.span() else {
            return fault.message().to_owned();
        };
        let before = text.get(..span.start).unwrap_or_default();
        let number = before.matches('\n').count() + 1;
        let line = text.lines().nth(number - 1).unwrap_or_default().trim();
        format!("line {number}, '{line}': {}", fault.message())
    })
}

/// The `[git]` table of the user's file.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct GitChoices {
    /// Whether the trunk decides the project's rules.
    pub trunk: Option<bool>,
    /// Whether a commit gets a trailer.
    pub trailer: Option<bool>,
    /// The trunk, if it is not the one that `origin/HEAD` names.
    pub trunk_ref: Option<String>,
}

/// The switches as they hold.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GitSettings {
    /// Whether the trunk decides the project's rules.
    pub trunk: bool,
    /// Whether a commit gets a trailer.
    pub trailer: bool,
    /// The trunk, if it is not the one that `origin/HEAD` names.
    pub trunk_ref: Option<String>,
}

impl GitChoices {
    /// The switches, where `self` is from the command line and wins over `file`.
    /// Both are off if nobody turns them on.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError::TrunkOff`] if the command line names a trunk that
    /// nothing would read.
    pub fn over(self, file: Self) -> Result<GitSettings, EngineError> {
        let trunk = self.trunk.or(file.trunk).unwrap_or(false);
        if let Some(name) = self.trunk_ref.clone().filter(|_| !trunk) {
            return Err(EngineError::TrunkOff { name });
        }
        Ok(GitSettings {
            trunk,
            trailer: self.trailer.or(file.trailer).unwrap_or(false),
            trunk_ref: self.trunk_ref.or(file.trunk_ref),
        })
    }
}

/// The user's file, `config.toml`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct UserFile {
    /// The organization layers, farthest first.
    pub layers: Vec<String>,
    /// The switches for Git.
    pub git: GitChoices,
}

impl UserFile {
    /// Reads the file. One that is not there sets nothing.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError::UserFile`] if the file is not valid, and
    /// [`EngineError::OrganizationLayers`] if it names a layer.
    pub fn read(path: &Path) -> Result<Self, EngineError> {
        let Some(content) = read_optional(path)? else {
            return Ok(Self::default());
        };
        let file: Self = parse(&content).map_err(|message| EngineError::UserFile {
            path: path.display().to_string(),
            message,
        })?;
        if file.layers.is_empty() {
            return Ok(file);
        }
        let names = file.layers.join(", ");
        Err(EngineError::OrganizationLayers { names })
    }
}

/// The project file, `.config/rules-management/config.toml`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProjectFile {
    /// The name of the project, for waivers.
    pub id: Option<String>,
    /// What the project is.
    pub categories: Categories,
    /// The entries that it does not want.
    pub exclude: BTreeSet<RuleId>,
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct RawProjectFile {
    project: RawProject,
    rules: RawRules,
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct RawProject {
    id: Option<String>,
    languages: Option<BTreeSet<String>>,
    technologies: Option<BTreeSet<String>>,
    forms: Option<BTreeSet<String>>,
    domains: Option<BTreeSet<String>>,
    risk_tier: Option<String>,
    other: BTreeMap<String, BTreeSet<String>>,
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields, default)]
struct RawRules {
    exclude: BTreeSet<RuleId>,
}

impl ProjectFile {
    /// Reads the file, or gives each of its faults.
    pub fn parse(content: &[u8]) -> Result<Self, Vec<String>> {
        let one = |fault: String| vec![fault];
        let mut table: toml::Table = parse(content).map_err(one)?;
        let mut faults: Vec<String> = ["layers", "git"]
            .iter()
            .filter(|key| table.remove(**key).is_some())
            .map(|key| format!("'{key}': only the user's file or the command line can set it"))
            .collect();
        let raw = if faults.is_empty() {
            parse(content)
        } else {
            RawProjectFile::deserialize(table).map_err(|fault| fault.message().to_owned())
        };
        let raw: RawProjectFile = match raw {
            Ok(raw) => raw,
            Err(fault) => {
                faults.push(fault);
                return Err(faults);
            },
        };
        faults.extend(raw.project.faults());
        if !faults.is_empty() {
            return Err(faults);
        }
        Ok(Self {
            id: raw.project.id.clone(),
            categories: raw.project.categories(),
            exclude: raw.rules.exclude,
        })
    }
}

impl RawProject {
    /// A value of the wrong form would match nothing, and nobody would notice.
    fn faults(&self) -> Vec<String> {
        let is_technology = |one: &str| {
            let rest = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || ".+#-".contains(c);
            one.chars().all(rest)
                && one.starts_with(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit())
        };
        let is_name = |one: &str| {
            one.starts_with(|c: char| c.is_ascii_lowercase())
                && one
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        };
        let lower = "it has lower-case letters, digits and hyphens";
        let forms = format!("it is one of {}", FORMS.join(", "));
        let mut faults = Vec::new();
        let mut check = |key: &str, value: &str, good: bool, rule: &str| {
            if !good {
                faults.push(format!("'project.{key}': '{value}' is not valid: {rule}"));
            }
        };
        if let Some(value) = &self.id {
            check("id", value, is_slug(value), lower);
        }
        if let Some(value) = &self.risk_tier {
            check("risk_tier", value, is_value(value), lower);
        }
        for value in self.domains.iter().flatten() {
            check("domains", value, is_value(value), lower);
        }
        for value in self.technologies.iter().flatten() {
            let rule = "it is in lower case, without spaces";
            check("technologies", value, is_technology(value), rule);
        }
        for value in self.forms.iter().flatten() {
            check("forms", value, FORMS.contains(&value.as_str()), &forms);
        }
        for name in self.other.keys() {
            let rule = "it has lower-case letters, digits and underscores";
            check("other", name, is_name(name), rule);
        }
        let named = self.languages.iter().flatten();
        let wrong = named.filter_map(|one| languages::fault(one));
        faults.extend(wrong.map(|fault| format!("'project.languages': {fault}")));
        faults
    }

    fn categories(self) -> Categories {
        let tier = self.risk_tier.map(|tier| BTreeSet::from([tier]));
        let known = [
            (Category::Languages, self.languages),
            (Category::Technologies, self.technologies),
            (Category::Forms, self.forms),
            (Category::Domains, self.domains),
            (Category::RiskTier, tier),
        ];
        let known = known
            .into_iter()
            .filter_map(|(category, values)| Some((category, values?)));
        let other = self.other.into_iter();
        known
            .chain(other.map(|(name, values)| (Category::Other(name), values)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn faults(text: &str) -> String {
        ProjectFile::parse(text.as_bytes()).unwrap_err().join("\n")
    }

    #[test]
    fn both_switches_are_off_until_somebody_turns_them_on() {
        let settings = GitChoices::default().over(GitChoices::default()).unwrap();
        assert_eq!(settings, GitSettings::default());
        assert!(!settings.trunk && !settings.trailer);
    }

    #[test]
    fn the_command_line_wins_over_the_users_file() {
        let file: UserFile = parse(b"[git]\ntrunk = true\ntrailer = true\n").unwrap();
        let line = GitChoices {
            trunk: Some(false),
            ..GitChoices::default()
        };
        let settings = line.over(file.git).unwrap();
        assert!(!settings.trunk);
        assert!(settings.trailer, "one switch works without the other");
    }

    #[test]
    fn a_project_file_cannot_set_what_belongs_to_the_user() {
        assert!(faults("[git]\ntrunk = false\n").contains("'git': only the user's file"));
        assert!(faults("layers = [\"mine\"]\n").contains("'layers': only the user's file"));
    }

    #[test]
    fn a_fault_names_the_line_and_the_key() {
        let unknown = faults("[project]\nid = \"a\"\nlanguage = [\"Rust\"]\n");
        assert!(unknown.starts_with("line 3, 'language = "), "{unknown}");
        let wrong_type = faults("[project]\nlanguages = \"Rust\"\n");
        assert!(wrong_type.contains("line 2, 'languages = "), "{wrong_type}");
        assert!(faults("[rules]\nexclude = [\"nope\"]\n").contains("'nope' is not a rule ID"));
        assert!(!faults("[project").is_empty());
        assert!(!ProjectFile::parse(&[0xff]).unwrap_err().is_empty());
    }

    #[test]
    fn a_value_that_could_never_match_is_a_fault() {
        let text = "[project]\nid = \"A b\"\nlanguages = [\"rust\"]\nrisk_tier = \"High\"\ndomains = [\"Two words\"]\n\
                    technologies = [\"Axum\"]\nforms = [\"backend\"]\n[project.other]\nAud = []\n";
        let found = ProjectFile::parse(text.as_bytes()).unwrap_err();
        assert_eq!(found.len(), 7, "{found:?}");
    }

    #[test]
    fn every_fault_is_named_at_once() {
        let found = faults("[git]\n[project]\nlanguages = [\"rust\", \"golang\"]\n");
        for expected in ["'git'", "'rust'", "'golang'"] {
            assert!(found.contains(expected), "{found}");
        }
        assert!(faults("layers = []\n[projects]\n").contains("projects"));
    }

    #[test]
    fn a_named_trunk_needs_trunk_reading() {
        let named = GitChoices {
            trunk_ref: Some("origin/develop".to_owned()),
            ..GitChoices::default()
        };
        assert!(named.clone().over(GitChoices::default()).is_err());
        // The user's file may name one for the times when the switch is on.
        assert!(GitChoices::default().over(named).is_ok());
    }
}
