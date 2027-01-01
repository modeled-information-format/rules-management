//! Writing one rule or preference.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use jiff::{Timestamp, Unit};
use mif_frontmatter::FrontmatterShape;
use serde_json::{Map, Value, json};

use crate::categories::{Categories, Category};
use crate::document::{Document, Entry, EntryKind, RuleId};
use crate::engine::{Engine, Sources, USER, View, all_faults};
use crate::error::EngineError;
use crate::folder::{Files, read_documents};
use crate::layer::{Fault, Layer};
use crate::project::{PROJECT, Project, ProjectFiles, RULES};
use crate::write;

/// A layer that can be written. An organization layer never can.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Owner {
    /// The user's own layer.
    User,
    /// The layer of the project, in the working folder.
    Project,
}

impl Owner {
    /// The name of the layer.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::User => USER,
            Self::Project => PROJECT,
        }
    }
}

/// What to do with an entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    /// Add it, or put it in place of the one that the layer has.
    Save {
        /// Whether it is binding.
        kind: EntryKind,
        /// A short name for people.
        title: String,
        /// The one sentence.
        statement: String,
        /// Why it is there.
        reason: String,
        /// Whether a nearer layer cannot change it.
        locked: bool,
        /// The projects it is for.
        applies_to: Categories,
    },
    /// Keep the document, and use it no more.
    Retire,
}

/// A change to one entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Draft {
    /// The layer.
    pub owner: Owner,
    /// The entry.
    pub id: RuleId,
    /// What to do with it.
    pub change: Change,
}

/// A change that was checked, and that is not made yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    /// The file that it writes.
    pub path: PathBuf,
    /// The entry as it is now, if the layer has an active one.
    pub old: Option<Entry>,
    /// The entry as it will be.
    pub new: Entry,
    /// The whole new document.
    pub text: String,
    /// The root of the project, if the file is the project's.
    root: Option<PathBuf>,
}

impl Plan {
    /// Makes the change.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError::Save`] if the file cannot be written, and
    /// [`EngineError::ChangeRefused`] if a link leads out of the project.
    pub fn write(&self) -> Result<(), EngineError> {
        let content = self.text.as_bytes();
        self.root.as_ref().map_or_else(
            || write::for_user(&self.path, content),
            |root| write::in_project(root, &self.path, content),
        )
    }
}

/// A document of the layer that has the ID.
struct Found {
    /// Its name among the files of the layer.
    file: String,
    record: Value,
    entry: Entry,
    is_active: bool,
}

fn refused(fault: impl Into<String>) -> EngineError {
    EngineError::ChangeRefused {
        faults: vec![fault.into()],
    }
}

impl Engine {
    /// Checks a change, and says what it would write. `now` is the time of the
    /// change, and `document` a new UUID, for an entry that is new.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError::ChangeRefused`] if the document would not be valid,
    /// or would give the rules a fault, and another error if the layer cannot be
    /// read.
    pub fn plan(
        &mut self,
        sources: &Sources,
        draft: &Draft,
        now: Timestamp,
        document: &str,
    ) -> Result<Plan, EngineError> {
        let root = match draft.owner {
            Owner::User => None,
            Owner::Project => Some(sources.project.clone().ok_or(EngineError::NoProject)?),
        };
        let files = match &root {
            Some(root) => ProjectFiles::from_folder(root)?.rules,
            None => read_documents(&sources.user_rules, None)?,
        };
        let found = self.find(&files, &draft.id);
        let is_active = found.as_ref().is_some_and(|one| one.is_active);
        if draft.change == Change::Retire && !is_active {
            let (layer, id) = (draft.owner.name(), &draft.id);
            return Err(refused(format!("the {layer} layer has no active '{id}'")));
        }
        let record = found.as_ref().map(|one| one.record.clone());
        let text = document_of(draft, record, now, document)?;
        let read = self.checker.read(text.as_bytes());
        let read = read.map_err(|faults| EngineError::ChangeRefused { faults })?;
        let (Document::Entry(new) | Document::Unused(new, _)) = read else {
            return Err(refused("it is no rule and no preference"));
        };
        let file = match &found {
            Some(found) => found.file.clone(),
            None => new_file(draft, &sources.user_rules, &files)?,
        };
        self.check_with(sources, draft.owner, files, &file, &text)?;
        let path = match &root {
            Some(root) => root.join(&file),
            None => file.into(),
        };
        if let Some(root) = &root {
            write::stays_in(root, &path)?;
        }
        Ok(Plan {
            path,
            old: found.filter(|one| one.is_active).map(|one| one.entry),
            new,
            text,
            root,
        })
    }

    /// The document with this ID: the active one, else the first.
    fn find(&mut self, files: &Files, id: &RuleId) -> Option<Found> {
        let mut first = None;
        for (file, content) in &files.documents {
            let (entry, is_active) = match self.checker.read(content) {
                Ok(Document::Entry(entry)) => (entry, true),
                Ok(Document::Unused(entry, _)) => (entry, false),
                _ => continue,
            };
            if entry.id != *id || (first.is_some() && !is_active) {
                continue;
            }
            let Ok(record) = record_of(content) else {
                continue;
            };
            first = Some(Found {
                file: file.clone(),
                record,
                entry,
                is_active,
            });
            if is_active {
                break;
            }
        }
        first
    }

    /// Refuses a change that gives the rules a fault that they do not have yet.
    fn check_with(
        &mut self,
        sources: &Sources,
        owner: Owner,
        mut files: Files,
        file: &str,
        text: &str,
    ) -> Result<(), EngineError> {
        let mut shared = self.shared(sources)?;
        let mut project = match &sources.project {
            Some(root) => Project::read(ProjectFiles::from_folder(root)?, &mut self.checker),
            None => Project::default(),
        };
        let everywhere = Project::default();
        let mut before = all_faults(&shared, &project);
        before.extend(all_faults(&shared, &everywhere));
        files.documents.retain(|(name, _)| name != file);
        files.documents.push((file.to_owned(), text.into()));
        files.documents.sort();
        let layer = Layer::read(owner.name(), files, &mut self.checker);
        match owner {
            Owner::User => {
                shared.pop();
                shared.push(layer);
            },
            Owner::Project => project.layer = layer,
        }
        let mut after = all_faults(&shared, &project);
        if owner == Owner::User && after.iter().all(|fault| before.contains(fault)) {
            // The user's entries also have to do without the scale of this project.
            after = all_faults(&shared, &everywhere);
        }
        let new = after.iter().filter(|fault| !before.contains(fault));
        let faults: Vec<String> = new.map(Fault::to_string).collect();
        if faults.is_empty() {
            Ok(())
        } else {
            Err(EngineError::ChangeRefused { faults })
        }
    }

    /// Whether a change in the project layer waits for a merge, because the trunk
    /// decides.
    ///
    /// # Errors
    ///
    /// As [`Self::assemble`].
    pub fn waits_for_merge(&mut self, sources: &Sources) -> Result<bool, EngineError> {
        let (_, read) = self.checked(sources, View::InForce)?;
        Ok(read.working.is_some())
    }
}

/// The file for an entry that is new. It has the name of the entry.
fn new_file(draft: &Draft, user_rules: &Path, files: &Files) -> Result<String, EngineError> {
    let name = format!("{}.md", draft.id);
    let (file, path) = match draft.owner {
        Owner::User => {
            let path = user_rules.join(name);
            (path.display().to_string(), path)
        },
        Owner::Project => (format!("{RULES}/{name}"), PathBuf::new()),
    };
    let is_taken = files.documents.iter().any(|(other, _)| *other == file);
    // A broken link is there too.
    if is_taken || path.symlink_metadata().is_ok() {
        let why = format!(
            "'{file}' is there already, and has no valid entry '{}'",
            draft.id
        );
        return Err(refused(why));
    }
    Ok(file)
}

fn record_of(content: &[u8]) -> Result<Value, EngineError> {
    let text = std::str::from_utf8(content).map_err(|fault| refused(fault.to_string()))?;
    let (frontmatter, body) =
        mif_frontmatter::parse_markdown(text).map_err(|fault| refused(fault.to_string()))?;
    mif_frontmatter::md_to_jsonld(&frontmatter, &body).map_err(|fault| refused(fault.to_string()))
}

/// The whole document. What an old one says beyond the entry stays.
fn document_of(
    draft: &Draft,
    old: Option<Value>,
    now: Timestamp,
    document: &str,
) -> Result<String, EngineError> {
    let now = now.round(Unit::Second).unwrap_or(now).to_string();
    let is_new = old.is_none();
    let mut record = old.unwrap_or_else(|| {
        json!({
            "@id": format!("urn:mif:{document}"),
            "conceptType": "semantic",
            "created": now,
            "ontology": {"@type": "OntologyReference", "id": "ai-rules", "version": "0.1.0"},
            "entity": {"rule_id": draft.id.to_string()},
        })
    });
    let Some(fields) = record.as_object_mut() else {
        return Err(refused("the document has no fields"));
    };
    if !is_new {
        fields.insert("modified".to_owned(), json!(now));
    }
    let mut entity = match fields.remove("entity") {
        Some(Value::Object(entity)) => entity,
        _ => Map::new(),
    };
    fill(fields, &mut entity, &draft.change);
    fields.insert("entity".to_owned(), Value::Object(entity));
    // A document can name its identity in the form of JSON-LD.
    let shape = if fields.contains_key("@context") && !fields.contains_key("timestamp") {
        FrontmatterShape::PreProjected
    } else {
        FrontmatterShape::V1Canonical
    };
    let (frontmatter, body) = mif_frontmatter::jsonld_to_md(&record, shape)
        .map_err(|fault| refused(fault.to_string()))?;
    mif_frontmatter::serialize_markdown(&frontmatter, &body)
        .map_err(|fault| refused(fault.to_string()))
}

fn fill(fields: &mut Map<String, Value>, entity: &mut Map<String, Value>, change: &Change) {
    let Change::Save {
        kind,
        title,
        statement,
        reason,
        locked,
        applies_to,
    } = change
    else {
        entity.insert("status".to_owned(), json!("retired"));
        return;
    };
    let (namespace, name) = match kind {
        EntryKind::Rule => ("semantic/rules", "ai-rule"),
        EntryKind::Preference => ("semantic/preferences", "ai-preference"),
    };
    fields.insert("namespace".to_owned(), json!(namespace));
    fields.insert("title".to_owned(), json!(title));
    let body = format!("# {title}\n\n{}", reason.trim());
    fields.insert("content".to_owned(), json!(body));
    entity.insert("name".to_owned(), json!(title));
    entity.insert("entity_type".to_owned(), json!(name));
    entity.insert("statement".to_owned(), json!(statement));
    for optional in ["locked", "applies_to", "status"] {
        entity.remove(optional);
    }
    if *locked {
        entity.insert("locked".to_owned(), json!(true));
    }
    if !applies_to.is_empty() {
        entity.insert("applies_to".to_owned(), asked(applies_to));
    }
}

/// The categories in the form of a document.
fn asked(categories: &Categories) -> Value {
    let mut fields = Map::new();
    let mut other = BTreeMap::new();
    for (category, values) in categories {
        let key = match category {
            Category::Languages => "languages",
            Category::Technologies => "technologies",
            Category::Forms => "forms",
            Category::Domains => "domains",
            Category::RiskTier => "risk_tiers",
            Category::Other(name) => {
                other.insert(name, values);
                continue;
            },
        };
        fields.insert(key.to_owned(), json!(values));
    }
    if !other.is_empty() {
        fields.insert("other".to_owned(), json!(other));
    }
    Value::Object(fields)
}
