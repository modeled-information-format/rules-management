//! What a project has not said about itself, and writing down the answers.

use std::collections::{BTreeMap, BTreeSet};

use jiff::civil::Date;
use toml_edit::{Array, DocumentMut, Item, Table, TableLike, value};

use crate::assembly::assemble;
use crate::categories::{Categories, Category, FORMS};
use crate::config::ProjectFile;
use crate::engine::{Engine, Sources, View, all_faults};
use crate::error::EngineError;
use crate::folder::read_optional;
use crate::layer::Layer;
use crate::project::{FILE, Project};
use crate::{scale, write};

/// One value to choose.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    /// The value.
    pub value: String,
    /// What it means, if somebody wrote that down.
    pub meaning: Option<String>,
}

/// A category that the project has not set, and that would settle an entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    /// The category.
    pub category: Category,
    /// The values that the entries use. For the risk tier, the whole scale, from
    /// lowest to highest. For the forms, every form.
    pub offers: Vec<Offer>,
}

impl Engine {
    /// What to ask, so that no entry is undecided. The files in the working
    /// folder count, because the answers go there.
    ///
    /// # Errors
    ///
    /// As [`Self::assemble`], and [`EngineError::NoProject`] if there is none.
    pub fn questions(
        &mut self,
        sources: &Sources,
        today: Date,
    ) -> Result<Vec<Question>, EngineError> {
        if sources.project.is_none() {
            return Err(EngineError::NoProject);
        }
        let (shared, read) = self.checked(sources, View::Working)?;
        let set = assemble(&shared, &read.project, today);
        let missing = set.undecided.into_iter().flat_map(|one| one.missing);
        let missing: BTreeSet<Category> = missing.collect();
        let question = |category| Question {
            offers: offers(&category, &shared, &read.project),
            category,
        };
        Ok(missing.into_iter().map(question).collect())
    }

    /// Sets categories in the project file, and keeps its comments and other keys.
    /// An empty set of values means that the project has none.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError::ChangeRefused`] if a value is not valid. The file is
    /// then as it was.
    pub fn configure(
        &mut self,
        sources: &Sources,
        answers: &Categories,
    ) -> Result<(), EngineError> {
        let root = sources.project.as_ref().ok_or(EngineError::NoProject)?;
        let (shared, read) = self.checked(sources, View::Working)?;
        let path = root.join(FILE);
        let old = read_optional(&path)?.unwrap_or_default();
        let refused = |faults| EngineError::ChangeRefused { faults };
        let new =
            edit(&String::from_utf8_lossy(&old), answers).map_err(|one| refused(vec![one]))?;
        let file = ProjectFile::parse(new.as_bytes()).map_err(refused)?;
        let project = Project {
            file,
            ..read.project
        };
        let faults = all_faults(&shared, &project);
        if !faults.is_empty() {
            let faults = faults.iter().map(ToString::to_string).collect();
            return Err(refused(faults));
        }
        write::in_project(root, &path, new.as_bytes())
    }
}

fn offers(category: &Category, shared: &[Layer], project: &Project) -> Vec<Offer> {
    let plain = |value: &str| Offer {
        value: value.to_owned(),
        meaning: None,
    };
    match category {
        Category::RiskTier => {
            let scale = scale::of(shared, project);
            let tiers = scale.into_iter().flat_map(|scale| &scale.tiers);
            tiers
                .map(|tier| Offer {
                    value: tier.id.clone(),
                    meaning: Some(tier.meaning.clone()),
                })
                .collect()
        },
        Category::Forms => FORMS.into_iter().map(plain).collect(),
        _ => {
            let layers = shared.iter().chain([&project.layer]);
            let entries = layers.flat_map(|layer| layer.entries.values());
            let used = entries.filter_map(|entry| entry.applies_to.get(category));
            let used: BTreeSet<&String> = used.flatten().collect();
            used.into_iter().map(|value| plain(value)).collect()
        },
    }
}

/// The text of the project file with the answers in it.
fn edit(old: &str, answers: &Categories) -> Result<String, String> {
    let mut document: DocumentMut = old
        .parse()
        .map_err(|fault: toml_edit::TomlError| fault.message().to_owned())?;
    let project = table(document.as_table_mut(), "project")?;
    let mut others = BTreeMap::new();
    for (category, values) in answers {
        let list = || value(values.iter().collect::<Array>());
        let key = match category {
            Category::Languages => "languages",
            Category::Technologies => "technologies",
            Category::Forms => "forms",
            Category::Domains => "domains",
            Category::RiskTier => {
                let tier = values.first().ok_or("a risk tier needs a name")?;
                project.insert("risk_tier", value(tier));
                continue;
            },
            Category::Other(name) => {
                others.insert(name, list());
                continue;
            },
        };
        project.insert(key, list());
    }
    if !others.is_empty() {
        let other = table(project, "other")?;
        for (name, list) in others {
            other.insert(name, list);
        }
    }
    Ok(document.to_string())
}

/// The table `name` in `parent`, which is made if it is not there.
fn table<'a>(parent: &'a mut dyn TableLike, name: &str) -> Result<&'a mut dyn TableLike, String> {
    let item = parent
        .entry(name)
        .or_insert_with(|| Item::Table(Table::new()));
    item.as_table_like_mut()
        .ok_or_else(|| format!("'{name}' is not a table"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answers(pairs: &[(Category, &[&str])]) -> Categories {
        let set = |values: &[&str]| values.iter().map(ToString::to_string).collect();
        let pairs = pairs.iter();
        pairs
            .map(|(category, values)| (category.clone(), set(values)))
            .collect()
    }

    #[test]
    fn comments_and_other_keys_stay() {
        let old = "# ours\n[project] # the service\nid = \"example\"\nlanguages = [\"Rust\"] # only\n\n\
                   # not wanted\n[rules]\nexclude = [\"a.b\"]\n";
        let new = edit(old, &answers(&[(Category::RiskTier, &["high"])])).unwrap();
        let expected = old.replace("# only\n", "# only\nrisk_tier = \"high\"\n");
        assert_eq!(new, expected);
    }

    #[test]
    fn a_new_file_holds_every_kind_of_answer() {
        let other = Category::Other("audience".to_owned());
        let given = answers(&[
            (Category::Languages, &["Go", "Rust"]),
            (Category::Domains, &[]),
            (Category::RiskTier, &["high"]),
            (other, &["internal"]),
        ]);
        let text = edit("", &given).unwrap();
        let file = ProjectFile::parse(text.as_bytes()).unwrap();
        assert_eq!(file.categories, given, "{text}");
        assert!(text.contains("languages = [\"Go\", \"Rust\"]\n"), "{text}");
    }

    #[test]
    fn a_table_in_one_line_takes_answers_too() {
        let given = answers(&[(Category::Other("a".to_owned()), &["b"])]);
        for old in ["project = { id = \"x\" }\n", "project.id = \"x\"\n"] {
            let text = edit(old, &given).unwrap();
            let file = ProjectFile::parse(text.as_bytes()).unwrap();
            assert_eq!(file.id.as_deref(), Some("x"), "{text}");
            assert_eq!(file.categories, given, "{text}");
        }
    }
}
